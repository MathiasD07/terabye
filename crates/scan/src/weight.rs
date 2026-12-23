//! Weighs a folder: what the disk really gets back if it is deleted.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::folder::{self, Entry, Shape};
use crate::model::Part;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Weight {
    /// The space given back to the disk.
    pub bytes: u64,
    /// The space Finder shows, with shared copies counted twice.
    pub apparent: u64,
    /// The latest change, in seconds since 1970.
    pub modified: i64,
}

#[derive(Default)]
struct Group {
    /// How many names, or clones, exist on the whole disk.
    all: u32,
    seen: u32,
    allocated: u64,
    private: u64,
}

/// A count in progress; shared files wait until all of them were seen to be settled.
#[derive(Default)]
struct Tally {
    alone: u64,
    apparent: u64,
    modified: i64,
    links: HashMap<(i32, u64), Group>,
    clones: HashMap<(i32, u64), Group>,
}

fn join(into: &mut HashMap<(i32, u64), Group>, from: HashMap<(i32, u64), Group>) {
    for (key, group) in from {
        let known = into.entry(key).or_insert(Group {
            all: group.all,
            seen: 0,
            allocated: group.allocated,
            private: 0,
        });
        known.seen += group.seen;
        known.private += group.private;
    }
}

impl Tally {
    fn add(&mut self, entry: &Entry) {
        self.modified = self.modified.max(entry.modified);
        self.apparent += entry.allocated;
        let one = |all, private| Group {
            all,
            seen: 1,
            allocated: entry.allocated,
            private,
        };
        if entry.links > 1 {
            join(
                &mut self.links,
                HashMap::from([((entry.device, entry.inode), one(entry.links, 0))]),
            );
        } else if let Some(shared) = entry.shared {
            join(
                &mut self.clones,
                HashMap::from([((entry.device, shared.id), one(shared.count, shared.private))]),
            );
        } else {
            self.alone += entry.allocated;
        }
    }

    fn merge(mut self, other: Self) -> Self {
        self.alone += other.alone;
        self.apparent += other.apparent;
        self.modified = self.modified.max(other.modified);
        join(&mut self.links, other.links);
        join(&mut self.clones, other.clones);
        self
    }

    fn weight(&self) -> Weight {
        // A complete group gives its space back once; otherwise only what belongs to it alone.
        let freed = |groups: &HashMap<(i32, u64), Group>| -> u64 {
            groups
                .values()
                .map(|group| {
                    if group.seen >= group.all {
                        group.allocated
                    } else {
                        group.private
                    }
                })
                .sum()
        };
        Weight {
            bytes: self.alone + freed(&self.links) + freed(&self.clones),
            apparent: self.apparent,
            modified: self.modified,
        }
    }
}

/// A folder's files, already counted, and its subfolders. Unreadable, it counts as zero rather than stopping the scan.
fn open(path: &Path) -> (Tally, Vec<(OsString, PathBuf)>) {
    let mut mine = Tally::default();
    let mut folders = Vec::new();
    for entry in folder::read(path).unwrap_or_default() {
        match entry.shape {
            Shape::Folder if entry.mounted => {}
            Shape::Folder => folders.push((entry.name.clone(), path.join(&entry.name))),
            Shape::File | Shape::Link | Shape::Other => mine.add(&entry),
        }
    }
    (mine, folders)
}

fn tally(path: &Path) -> Tally {
    let (mine, folders) = open(path);
    folders
        .into_par_iter()
        .map(|(_, folder)| tally(&folder))
        .reduce(Tally::default, Tally::merge)
        .merge(mine)
}

/// A folder or a file, without following links or changing disks.
fn any(path: &Path) -> Tally {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => tally(path),
        Ok(_) => file(path),
        Err(_) => Tally::default(),
    }
}

/// A single file is read from its folder.
fn file(path: &Path) -> Tally {
    let mut mine = Tally::default();
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return mine;
    };
    if let Some(entry) = folder::read(parent)
        .unwrap_or_default()
        .iter()
        .find(|entry| entry.name == name)
    {
        mine.add(entry);
    }
    mine
}

/// Pieces weighed one by one, then together. What two pieces share goes to the smaller one: their sum makes the total.
fn together(parts: Vec<(String, Tally)>, rest: Tally) -> (Weight, Vec<Part>) {
    let mut by_name: HashMap<String, Tally> = HashMap::new();
    for (name, tally) in parts {
        let known = by_name.remove(&name).unwrap_or_default();
        by_name.insert(name, known.merge(tally));
    }
    let mut parts: Vec<_> = by_name.into_iter().collect();
    parts.sort_by_cached_key(|(name, tally)| {
        (std::cmp::Reverse(tally.weight().bytes), name.clone())
    });
    let mut all = rest;
    let mut named = Vec::new();
    for (name, tally) in parts {
        let before = all.weight().bytes;
        all = all.merge(tally);
        named.push(Part {
            name,
            bytes: all.weight().bytes.saturating_sub(before),
        });
    }
    named.retain(|part| part.bytes > 0);
    (all.weight(), named)
}

/// Weighs several paths, with the details of each.
pub fn weigh_all(paths: &[(String, PathBuf)]) -> (Weight, Vec<Part>) {
    together(
        paths
            .par_iter()
            .map(|(name, path)| (name.clone(), any(path)))
            .collect(),
        Tally::default(),
    )
}

/// Weighs a folder, with the details of its second-level subfolders: `debug/incremental`, `release/build`…
pub fn weigh_inside(path: &Path) -> (Weight, Vec<Part>) {
    let (rest, firsts) = open(path);
    let mut inside = Vec::new();
    let mut parts = Vec::new();
    for (first, path) in firsts {
        let first = first.to_string_lossy().into_owned();
        let (mine, seconds) = open(&path);
        if seconds.is_empty() {
            parts.push((first, mine));
        } else {
            // What lies next to the subfolders, like the programs produced.
            parts.push((format!("{first}/*"), mine));
            inside.extend(
                seconds
                    .into_iter()
                    .map(|(second, path)| (format!("{first}/{}", second.to_string_lossy()), path)),
            );
        }
    }
    parts.par_extend(
        inside
            .into_par_iter()
            .map(|(name, path)| (name, tally(&path))),
    );
    together(parts, rest)
}

pub fn weigh(path: &Path) -> Weight {
    any(path).weight()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;

    use super::*;

    const SIZE: u64 = 4 << 20;

    fn write(path: &Path) {
        let noise: Vec<u8> = (0..SIZE)
            .map(|at| (at.wrapping_mul(2_654_435_761) >> 13) as u8)
            .collect();
        fs::write(path, noise).expect("test file");
    }

    fn clone(from: &Path, to: &Path) {
        assert!(
            Command::new("cp")
                .arg("-c")
                .arg(from)
                .arg(to)
                .status()
                .expect("cp")
                .success()
        );
    }

    #[test]
    fn adds_up_files_and_subfolders() {
        let dir = tempfile::tempdir().expect("folder");
        fs::create_dir_all(dir.path().join("a/b")).expect("subfolder");
        write(&dir.path().join("one"));
        write(&dir.path().join("a/b/two"));
        let weight = weigh(dir.path());
        assert_eq!(weight.bytes, SIZE * 2);
        assert_eq!(weight.apparent, SIZE * 2);
        assert!(weight.modified > 1_700_000_000);
    }

    #[test]
    fn details_a_folder_at_the_second_level_without_missing_anything() {
        let dir = tempfile::tempdir().expect("folder");
        fs::create_dir_all(dir.path().join("debug/deps/plus/far")).expect("subfolder");
        fs::create_dir_all(dir.path().join("doc")).expect("subfolder");
        for file in [
            "root",
            "debug/app",
            "debug/deps/one",
            "debug/deps/plus/far/two",
            "doc/page",
        ] {
            write(&dir.path().join(file));
        }
        let (weight, mut parts) = weigh_inside(dir.path());
        parts.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(weight.bytes, SIZE * 5);
        assert_eq!(
            parts,
            [
                Part {
                    name: "debug/*".into(),
                    bytes: SIZE
                },
                Part {
                    name: "debug/deps".into(),
                    bytes: SIZE * 2
                },
                Part {
                    name: "doc".into(),
                    bytes: SIZE
                }
            ]
        );
    }

    #[test]
    fn a_hard_link_counts_once_and_not_at_all_if_it_exists_elsewhere() {
        let dir = tempfile::tempdir().expect("folder");
        let (inside, outside) = (dir.path().join("inside"), dir.path().join("outside"));
        fs::create_dir_all(&inside).expect("folder");
        fs::create_dir_all(&outside).expect("folder");
        write(&inside.join("one"));
        fs::hard_link(inside.join("one"), inside.join("two")).expect("link");
        assert_eq!(weigh(&inside).bytes, SIZE);
        fs::hard_link(inside.join("one"), outside.join("three")).expect("link");
        assert_eq!(weigh(&inside).bytes, 0);
        let both = weigh_all(&[("inside".into(), inside), ("outside".into(), outside)]);
        assert_eq!(both.0.bytes, SIZE);
        assert_eq!(both.1.iter().map(|part| part.bytes).sum::<u64>(), SIZE);
    }

    #[test]
    fn an_apfs_clone_gives_nothing_back_while_the_original_stays() {
        let dir = tempfile::tempdir().expect("folder");
        let (first, second) = (dir.path().join("original"), dir.path().join("copies"));
        fs::create_dir_all(&first).expect("folder");
        fs::create_dir_all(&second).expect("folder");
        write(&first.join("one"));
        clone(&first.join("one"), &second.join("one"));
        clone(&first.join("one"), &second.join("two"));
        let copies = weigh(&second);
        assert_eq!(copies.apparent, SIZE * 2);
        assert_eq!(copies.bytes, 0);
        assert_eq!(weigh(dir.path()).bytes, SIZE);
    }

    #[test]
    fn a_missing_path_or_a_symbolic_link_weighs_nothing() {
        let dir = tempfile::tempdir().expect("folder");
        write(&dir.path().join("big"));
        std::os::unix::fs::symlink(dir.path().join("big"), dir.path().join("link")).expect("link");
        assert_eq!(weigh(&dir.path().join("absent")).bytes, 0);
        assert_eq!(weigh(&dir.path().join("link")).bytes, 0);
        assert_eq!(weigh(&dir.path().join("big")).bytes, SIZE);
    }
}

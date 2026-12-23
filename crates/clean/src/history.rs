//! Past cleanups, in a file next to the app's settings.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use scan::model::{Item, Tech};
use serde::{Deserialize, Serialize};

use crate::Step;

/// Who started the cleanup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum By {
    #[default]
    Hand,
    Auto,
}

/// A cleanup, updated after each item: an app closed halfway forgets nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Run {
    /// Seconds since 1970.
    pub at: i64,
    #[serde(default)]
    pub by: By,
    /// The space given back right away.
    pub bytes: u64,
    pub count: u32,
    pub techs: Vec<Tech>,
    pub trashed: Vec<Trashed>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Trashed {
    pub bytes: u64,
    pub places: Vec<PathBuf>,
}

/// What the screen shows of a cleanup.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Shown {
    pub id: String,
    pub days: u32,
    pub by: By,
    pub bytes: u64,
    pub count: u32,
    /// What still waits in the Trash.
    pub trash: u64,
    pub techs: Vec<Tech>,
}

impl Run {
    pub fn add(&mut self, item: &Item, step: &Step) {
        if step.bytes == 0 {
            return;
        }
        self.count += 1;
        if !self.techs.contains(&item.tech) {
            self.techs.push(item.tech);
        }
        if step.trashed.is_empty() {
            self.bytes += step.bytes;
        } else {
            self.trashed.push(Trashed {
                bytes: step.bytes,
                places: step.trashed.clone(),
            });
        }
    }

    fn show(self, now: i64) -> Shown {
        // Without full disk access the Trash cannot be read: only "not found" proves it was emptied.
        let waits = |place: &PathBuf| !matches!(place.symlink_metadata(), Err(error) if error.kind() == io::ErrorKind::NotFound);
        let trash = self
            .trashed
            .iter()
            .filter(|trashed| trashed.places.iter().any(waits))
            .map(|trashed| trashed.bytes)
            .sum();
        let days = u32::try_from((now - self.at).max(0) / 86_400).unwrap_or(0);
        Shown {
            id: self.at.to_string(),
            days,
            by: self.by,
            bytes: self.bytes,
            count: self.count,
            trash,
            techs: self.techs,
        }
    }
}

fn file(home: &Path) -> PathBuf {
    crate::folder(home).join("history.json")
}

fn read(home: &Path) -> Vec<Run> {
    fs::read(file(home))
        .ok()
        .and_then(|text| serde_json::from_slice(&text).ok())
        .unwrap_or_default()
}

/// Saves this cleanup in the history, in place of its previous version.
pub fn save(home: &Path, run: &Run) -> io::Result<()> {
    let mut runs = read(home);
    runs.retain(|known| known.at != run.at);
    runs.push(run.clone());
    crate::write(&file(home), &serde_json::to_vec(&runs)?)
}

/// Newest first.
pub fn show(home: &Path, now: i64) -> Vec<Shown> {
    let mut runs = read(home);
    runs.sort_by_key(|run| std::cmp::Reverse(run.at));
    runs.into_iter().map(|run| run.show(now)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_one_cleanup_per_run_and_sees_the_trash_emptied() {
        let dir = tempfile::tempdir().expect("folder");
        let home = dir.path();
        let place = dir.path().join("trash");
        fs::write(&place, "x").expect("file");
        let mut run = Run {
            at: 1_000_000,
            bytes: 5,
            count: 1,
            techs: vec![Tech::Rust],
            by: By::Auto,
            trashed: Vec::new(),
        };
        save(home, &run).expect("write");
        run.trashed.push(Trashed {
            bytes: 7,
            places: vec![place.clone()],
        });
        save(home, &run).expect("write");
        save(
            home,
            &Run {
                at: 2_000_000,
                ..Run::default()
            },
        )
        .expect("write");
        let shown = show(home, 2_000_000);
        assert_eq!(
            shown
                .iter()
                .map(|run| (run.days, run.bytes, run.trash))
                .collect::<Vec<_>>(),
            [(0, 0, 0), (11, 5, 7)]
        );
        fs::remove_file(place).expect("emptied");
        assert_eq!(show(home, 2_000_000)[1].trash, 0);
    }

    #[test]
    fn a_missing_or_broken_file_gives_an_empty_history() {
        let dir = tempfile::tempdir().expect("folder");
        let home = dir.path();
        assert!(show(home, 0).is_empty());
        crate::write(&file(home), b"{").expect("file");
        assert!(show(home, 0).is_empty());
    }
}

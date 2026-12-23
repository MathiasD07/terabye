//! Walks the home folder and recognizes projects, their worktrees and everything that can be rebuilt there.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

use rayon::prelude::*;

use crate::folder::{self, Entry, Shape};
use crate::mac::{Find, Mac, folders, output};
use crate::model::{Kind, Level, Note, Project};
use crate::tools::GO_MODULES;

/// The folders web tools rebuild, next to a `package.json`.
const WEB: [&str; 7] = [
    ".next",
    ".nuxt",
    ".svelte-kit",
    ".turbo",
    ".parcel-cache",
    ".angular",
    ".astro",
];
/// What other languages rebuild: a folder, and the file next to it that proves it. A marker starting with `.` is an extension.
const BUILDS: [(&str, &str); 14] = [
    (".build", "Package.swift"),
    ("Pods", "Podfile"),
    ("build", "build.gradle"),
    ("build", "build.gradle.kts"),
    ("target", "pom.xml"),
    ("bin", ".csproj"),
    ("obj", ".csproj"),
    ("build", "pubspec.yaml"),
    (".dart_tool", "pubspec.yaml"),
    ("_build", "mix.exs"),
    ("deps", "mix.exs"),
    (".zig-cache", "build.zig"),
    (".stack-work", "stack.yaml"),
    ("dist-newstyle", "cabal.project"),
];
/// A newer build would probably be compiled again today.
const FRESH: u32 = 2;
/// A smaller project log does not deserve a line.
const BIG_LOG: u64 = 50_000_000;

/// A git root found along the way.
#[derive(Debug)]
struct Root {
    path: PathBuf,
    /// Where git keeps the history, shared by a repository and its worktrees.
    store: PathBuf,
    is_worktree: bool,
}

impl Root {
    /// A `.git` that is a file leads to a worktree, or to a submodule that belongs to its project.
    fn read(path: &Path) -> Option<Self> {
        let git = path.join(".git");
        if git.is_dir() {
            return Some(Self {
                path: path.to_path_buf(),
                store: git,
                is_worktree: false,
            });
        }
        let text = fs::read_to_string(git).ok()?;
        let target = plain(&path.join(text.strip_prefix("gitdir:")?.trim()));
        let worktrees = target.parent()?;
        (worktrees.file_name()? == "worktrees").then_some(())?;
        Some(Self {
            path: path.to_path_buf(),
            store: worktrees.parent()?.to_path_buf(),
            is_worktree: true,
        })
    }

    /// The main repository. A repository without a working folder (`project.git`) is its own folder.
    fn main(&self) -> PathBuf {
        let inside = self
            .store
            .file_name()
            .is_some_and(|name| name == ".git" || name == ".bare");
        self.store
            .parent()
            .filter(|_| inside)
            .unwrap_or(&self.store)
            .to_path_buf()
    }
}

/// A path without `..`, even if it no longer exists.
fn plain(path: &Path) -> PathBuf {
    path.components().fold(PathBuf::new(), |mut plain, part| {
        if part == Component::ParentDir {
            plain.pop();
        } else {
            plain.push(part);
        }
        plain
    })
}

/// The worktrees a repository knows, wherever they are: it writes down where it put them.
fn worktrees_of(store: &Path) -> Vec<PathBuf> {
    let place = |note: PathBuf| {
        let text = fs::read_to_string(note.join("gitdir")).ok()?;
        fs::canonicalize(plain(&note.join(text.trim())).parent()?).ok()
    };
    folders(&store.join("worktrees"))
        .into_iter()
        .filter_map(|(_, note)| place(note))
        .collect()
}

/// A worktree outside the home folder that its repository does recognize.
pub fn is_known_worktree(home: &Path, path: &Path) -> bool {
    Root::read(path).is_some_and(|root| {
        root.is_worktree
            && root.store.starts_with(home)
            && worktrees_of(&root.store).iter().any(|known| known == path)
    })
}

#[derive(Debug)]
struct Spot {
    kind: Kind,
    path: PathBuf,
}

/// What the walk brings back from one branch of the tree.
#[derive(Default)]
struct Trail {
    roots: Vec<Root>,
    spots: Vec<Spot>,
    crates: Vec<PathBuf>,
    /// The last modified file in each folder, recognized folders aside.
    touched: Vec<(PathBuf, i64)>,
}

impl Trail {
    fn merge(mut self, mut other: Self) -> Self {
        self.roots.append(&mut other.roots);
        self.spots.append(&mut other.spots);
        self.crates.append(&mut other.crates);
        self.touched.append(&mut other.touched);
        self
    }
}

fn follow(mac: &Mac, path: &Path) -> Trail {
    if (mac.stopped)() {
        return Trail::default();
    }
    let Ok(entries) = folder::read(path) else {
        return Trail::default();
    };
    let has = |name: &str| entries.iter().any(|entry| entry.name == name);
    let mut trail = Trail::default();
    // Cargo's marker, whatever the folder is called.
    if has(".rustc_info.json") {
        trail.spots.push(Spot {
            kind: Kind::RustBuild,
            path: path.to_path_buf(),
        });
        return trail;
    }
    if has("pyvenv.cfg") {
        trail.spots.push(Spot {
            kind: Kind::Venv,
            path: path.to_path_buf(),
        });
        return trail;
    }
    // A CMake folder, unless it also holds the code.
    if has("CMakeCache.txt") && !has("CMakeLists.txt") && !has(".git") {
        trail.spots.push(Spot {
            kind: Kind::CodeBuild,
            path: path.to_path_buf(),
        });
        return trail;
    }
    if has(".git") {
        trail.roots.extend(Root::read(path));
    }
    if has("Cargo.toml") {
        trail.crates.push(path.join("Cargo.toml"));
    }
    if let Some(latest) = entries
        .iter()
        .filter(|entry| entry.shape == Shape::File && entry.name != ".DS_Store")
        .map(|entry| entry.modified)
        .max()
    {
        trail.touched.push((path.to_path_buf(), latest));
    }
    let known = |entry: &Entry| match entry.name.to_str()? {
        "node_modules" => Some(Kind::NodeModules),
        "vendor" if has("composer.json") => Some(Kind::Vendor),
        name if WEB.contains(&name) && has("package.json") => Some(Kind::WebBuild),
        name if is_build(name, |mark| {
            entries.iter().any(|entry| proves(&entry.name, mark))
        }) =>
        {
            Some(Kind::CodeBuild)
        }
        _ => None,
    };
    let mut next = Vec::new();
    for entry in entries
        .iter()
        .filter(|entry| entry.shape == Shape::Folder && !entry.mounted)
    {
        let inside = path.join(&entry.name);
        if let Some(kind) = known(entry) {
            trail.spots.push(Spot { kind, path: inside });
        } else if entry.name != ".git"
            && !is_bundle(entry)
            && !mac.is_ignored(&inside)
            && !inside.ends_with(GO_MODULES)
        {
            next.push(inside);
        }
    }
    if has("artisan") {
        trail
            .spots
            .extend(big_logs(&path.join("storage/logs")).map(|path| Spot {
                kind: Kind::ProjectLog,
                path,
            }));
    }
    next.into_par_iter()
        .map(|folder| follow(mac, &folder))
        .reduce(Trail::default, Trail::merge)
        .merge(trail)
}

/// The folder of another language, next to the file that proves it.
fn is_build(name: &str, proven: impl Fn(&str) -> bool) -> bool {
    BUILDS
        .iter()
        .any(|(folder, mark)| *folder == name && proven(mark))
}

fn proves(file: &OsStr, mark: &str) -> bool {
    let file = file.to_string_lossy();
    file == mark || (mark.starts_with('.') && file.ends_with(mark))
}

/// An app or a photo library looks like a file: nothing to search inside.
fn is_bundle(entry: &Entry) -> bool {
    Path::new(&entry.name).extension().is_some_and(|extension| {
        ["app", "photoslibrary", "framework", "bundle"]
            .iter()
            .any(|known| extension == *known)
    })
}

fn big_logs(path: &Path) -> impl Iterator<Item = PathBuf> + use<> {
    let folder = path.to_path_buf();
    folder::read(path)
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| {
            entry.shape == Shape::File
                && entry.allocated >= BIG_LOG
                && Path::new(&entry.name)
                    .extension()
                    .is_some_and(|extension| extension == "log")
        })
        .map(move |entry| folder.join(entry.name))
}

/// The starting points: the home folder without its system folders. A hidden folder only counts for its worktrees.
fn starts(mac: &Mac) -> Vec<PathBuf> {
    let mut starts: Vec<PathBuf> = folder::read(&mac.home)
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| entry.shape == Shape::Folder && !entry.mounted && entry.name != "Library")
        .map(|entry| {
            let path = mac.home.join(&entry.name);
            if entry.name.as_encoded_bytes().starts_with(b".") {
                path.join("worktrees")
            } else {
                path
            }
        })
        .filter(|path| !mac.is_ignored(path))
        .collect();
    let shared = shared_builds(mac).into_iter().filter(|path| {
        path.starts_with(&mac.home) && !starts.iter().any(|start| path.starts_with(start))
    });
    starts.extend(shared.collect::<Vec<_>>());
    starts
}

/// The single folder where Cargo builds every project, when its configuration sets one.
fn shared_builds(mac: &Mac) -> Vec<PathBuf> {
    let text = fs::read_to_string(mac.at(".cargo/config.toml")).unwrap_or_default();
    let place = |line: &str| {
        let (key, value) = line.split_once('=')?;
        let known = [
            "target-dir",
            "build-dir",
            "build.target-dir",
            "build.build-dir",
        ]
        .contains(&key.trim());
        // A template like `{workspace-root}` means one folder per project, already found elsewhere.
        (known && !value.contains('{')).then(|| {
            mac.at(".cargo/..")
                .join(value.trim().trim_matches(['"', '\'']))
        })
    };
    text.lines()
        .filter_map(place)
        .map(|path| plain(&path))
        .collect()
}

/// The worktrees outside the folders walked, on the same disk.
fn elsewhere(mac: &Mac, roots: &[Root]) -> Vec<PathBuf> {
    let known: HashSet<PathBuf> = roots
        .iter()
        .filter_map(|root| fs::canonicalize(&root.path).ok())
        .collect();
    let stores: BTreeSet<&Path> = roots.iter().map(|root| root.store.as_path()).collect();
    let disk = |path: &Path| fs::metadata(path).ok().map(|data| data.dev());
    let found: BTreeSet<PathBuf> = stores.into_iter().flat_map(worktrees_of).collect();
    found
        .into_iter()
        .filter(|path| {
            !known.contains(path) && !mac.is_ignored(path) && disk(path) == disk(&mac.home)
        })
        .collect()
}

/// A short name per repository; two repositories with the same name keep their parent folder.
fn names(paths: &[PathBuf]) -> HashMap<PathBuf, String> {
    let short = |path: &Path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        name.strip_suffix(".git").unwrap_or(&name).to_owned()
    };
    paths
        .iter()
        .map(|path| {
            let name = short(path);
            let twin = paths
                .iter()
                .any(|other| other != path && short(other) == name);
            let label = path.parent().filter(|_| twin).map_or_else(
                || name.clone(),
                |parent| format!("{}/{name}", short(parent)),
            );
            (path.clone(), label)
        })
        .collect()
}

pub struct Code {
    pub projects: Vec<Project>,
    pub finds: Vec<Find>,
}

pub fn explore(mac: &Mac) -> Code {
    let walk = |starts: Vec<PathBuf>| {
        starts
            .into_par_iter()
            .map(|start| follow(mac, &start))
            .reduce(Trail::default, Trail::merge)
    };
    let trail = walk(starts(mac));
    let far = walk(elsewhere(mac, &trail.roots));
    let trail = trail.merge(far);
    let mut mains: Vec<PathBuf> = trail.roots.iter().map(Root::main).collect();
    mains.sort();
    mains.dedup();
    let names = names(&mains);
    // The closest root of a path: a worktree before the repository that contains it.
    let root_of = |path: &Path| {
        trail
            .roots
            .iter()
            .filter(|root| path.starts_with(&root.path))
            .max_by_key(|root| root.path.as_os_str().len())
    };

    let mut touched: HashMap<PathBuf, i64> = HashMap::new();
    for (path, moment) in &trail.touched {
        if let Some(root) = root_of(path) {
            let latest = touched.entry(root.path.clone()).or_default();
            *latest = (*latest).max(*moment);
        }
    }
    let committed = |spot: &&Spot| {
        let packages = matches!(
            spot.kind,
            Kind::NodeModules | Kind::Vendor | Kind::WebBuild | Kind::CodeBuild
        );
        packages && root_of(&spot.path).is_some_and(|root| is_tracked(&root.path, &spot.path))
    };
    let finds = trail
        .spots
        .par_iter()
        .filter(|spot| !committed(spot))
        .map(|spot| {
            let root = root_of(&spot.path);
            let used = root.and_then(|root| touched.get(&root.path)).copied();
            let mut find = describe(mac, spot, used);
            find.project = root.and_then(|root| names.get(&root.main()).cloned());
            find.worktree = root.filter(|root| root.is_worktree).map(|root| {
                root.path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            });
            if let Some(root) = root
                && spot.kind != Kind::ProjectLog
            {
                let owner = find
                    .worktree
                    .clone()
                    .or_else(|| find.project.clone())
                    .unwrap_or_default();
                find.name = if spot.path.parent() == Some(&root.path) {
                    owner
                } else {
                    format!("{owner}/{}", find.name)
                };
            }
            find
        })
        .map(|find| {
            if find.kind == Kind::RustBuild {
                with_formats(find, &trail.crates)
            } else {
                find
            }
        })
        .collect();
    let projects = mains
        .par_iter()
        .map(|main| {
            let mine = || trail.roots.iter().filter(|root| root.main() == *main);
            let latest = mine()
                .filter_map(|root| touched.get(&root.path))
                .max()
                .copied()
                .unwrap_or(0);
            Project {
                id: names.get(main).cloned().unwrap_or_default(),
                path: mac.show(main),
                idle: mac.days_since(latest),
                unpushed: unpushed(&mine().map(|root| root.path.as_path()).collect::<Vec<_>>()),
                worktrees: mine().filter(|root| root.is_worktree).count(),
            }
        })
        .collect();
    Code { projects, finds }
}

/// The folder is still what the scan saw: asked again right before deleting.
pub fn is_still(kind: Kind, path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let beside = |file: &str| {
        path.parent()
            .is_some_and(|parent| parent.join(file).is_file())
    };
    match kind {
        Kind::RustBuild => path.join(".rustc_info.json").is_file(),
        Kind::Venv => path.join("pyvenv.cfg").is_file(),
        Kind::NodeModules => name == "node_modules",
        Kind::Vendor => name == "vendor" && beside("composer.json"),
        Kind::WebBuild => WEB.contains(&name.as_ref()) && beside("package.json"),
        Kind::ProjectLog => name.ends_with(".log"),
        Kind::CodeBuild => {
            let files = || folder::read(path.parent().unwrap_or(path)).unwrap_or_default();
            path.join("CMakeCache.txt").is_file()
                || is_build(&name, |mark| {
                    files().iter().any(|entry| proves(&entry.name, mark))
                })
        }
        _ => true,
    }
}

/// Git tracks files in this folder: it belongs to the project, it is not for cleaning.
fn is_tracked(root: &Path, path: &Path) -> bool {
    !git(root, &["ls-files", "--", &path.display().to_string()]).is_empty()
}

/// The name and level of a find, depending on whether it is still in use.
fn describe(mac: &Mac, spot: &Spot, used: Option<i64>) -> Find {
    let parent = spot.path.parent().unwrap_or(&spot.path);
    let name = if spot.kind == Kind::ProjectLog {
        spot.path.file_name()
    } else {
        parent.file_name()
    }
    .unwrap_or_default()
    .to_string_lossy()
    .into_owned();
    let mut find = Find::new(spot.kind, name, spot.path.clone());
    if mac.is_built(&spot.path) {
        find.notes.push(Note::Building);
    } else if let Some(by) = mac.user(&spot.path) {
        find.notes.push(Note::Running { by: Some(by) });
    }
    let served = !find.notes.is_empty();
    match spot.kind {
        Kind::RustBuild => {
            find.detailed = true;
            let idle = mac.days_since(newest(&spot.path));
            if served || idle < FRESH {
                find.level = Level::Check;
            }
        }
        Kind::NodeModules | Kind::Vendor | Kind::Venv | Kind::CodeBuild => {
            // macOS does not record that a program ran: a project nobody edits may still be used every day.
            find.used = used;
            find.level = Level::Check;
            find.by_hand = has_command(parent);
        }
        Kind::ProjectLog => find.level = Level::Check,
        _ => {}
    }
    find
}

/// The project declares a command to run: its last change says nothing about its last use.
fn has_command(project: &Path) -> bool {
    let read = |name: &str| fs::read_to_string(project.join(name)).unwrap_or_default();
    let has_bin = |name: &str| {
        serde_json::from_str::<serde_json::Value>(&read(name))
            .is_ok_and(|file| file.get("bin").is_some_and(|bin| !bin.is_null()))
    };
    let python = read("pyproject.toml");
    has_bin("composer.json")
        || has_bin("package.json")
        || python.contains("[project.scripts]")
        || python.contains("[tool.poetry.scripts]")
}

/// The last build shows on the first- and second-level folders.
fn newest(path: &Path) -> i64 {
    let latest = |path: &Path| {
        folder::read(path)
            .unwrap_or_default()
            .iter()
            .map(|entry| entry.modified)
            .max()
            .unwrap_or(0)
    };
    folders(path)
        .iter()
        .map(|(_, below)| latest(below))
        .chain([latest(path)])
        .max()
        .unwrap_or(0)
}

/// A desktop app that also builds its iOS and Android formats: what they weigh in this build.
fn with_formats(find: Find, crates: &[PathBuf]) -> Find {
    let Some(root) = find.targets.first().and_then(|target| target.parent()) else {
        return find;
    };
    let mobile = crates
        .iter()
        .filter(|manifest| manifest.starts_with(root))
        .any(|manifest| {
            std::fs::read_to_string(manifest).is_ok_and(|text| {
                text.lines().any(|line| {
                    line.trim_start().starts_with("crate-type")
                        && line.contains("staticlib")
                        && line.contains("cdylib")
                })
            })
        });
    if !mobile {
        return find;
    }
    let bytes = find
        .targets
        .iter()
        .flat_map(|target| folders(target))
        .flat_map(|(_, profile)| folder::read(&profile).unwrap_or_default())
        .filter(|entry| {
            entry.shape == Shape::File
                && Path::new(&entry.name)
                    .extension()
                    .is_some_and(|extension| extension == "a" || extension == "dylib")
        })
        .map(|entry| entry.allocated)
        .sum();
    if bytes > 0 {
        find.note(Note::MobileFormats { bytes })
    } else {
        find
    }
}

/// Git's answer. Without Apple's tools it would open an install dialog, so it is not called.
fn git(root: &Path, args: &[&str]) -> String {
    let places = [
        "/opt/homebrew/bin/git",
        "/usr/local/bin/git",
        "/Library/Developer/CommandLineTools/usr/bin/git",
        "/Applications/Xcode.app/Contents/Developer/usr/bin/git",
    ];
    let Some(git) = places.iter().find(|path| Path::new(path).exists()) else {
        return String::new();
    };
    output(git, &[&["-C", &root.display().to_string()], args].concat())
}

/// The commits of open branches that no server has; an old branch already merged does not count.
fn unpushed(roots: &[&Path]) -> u32 {
    // Two worktrees share their commits: one question for all of them.
    let heads: Vec<String> = roots
        .iter()
        .map(|root| {
            git(root, &["rev-parse", "--verify", "HEAD"])
                .trim()
                .to_owned()
        })
        .filter(|head| !head.is_empty())
        .collect();
    let Some(root) = roots.first().filter(|_| !heads.is_empty()) else {
        return 0;
    };
    let mut args = vec!["rev-list", "--count"];
    args.extend(heads.iter().map(String::as_str));
    args.extend(["--not", "--remotes"]);
    git(root, &args).trim().parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::model::RuleName;

    /// A fake Mac in a temporary folder: each path is created with a small file.
    fn mac(files: &[&str]) -> (tempfile::TempDir, Mac) {
        let dir = tempfile::tempdir().expect("folder");
        for file in files {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            fs::write(path, "x").expect("file");
        }
        let mut mac = Mac::new(dir.path().to_path_buf(), Vec::new());
        mac.processes.clear();
        (dir, mac)
    }

    fn seen(code: &Code) -> Vec<(Kind, &str, Option<&str>, Option<&str>)> {
        let mut seen: Vec<_> = code
            .finds
            .iter()
            .map(|find| {
                (
                    find.kind,
                    find.name.as_str(),
                    find.project.as_deref(),
                    find.worktree.as_deref(),
                )
            })
            .collect();
        seen.sort_by_key(|(_, name, _, _)| *name);
        seen
    }

    #[test]
    fn a_rust_build_is_known_by_its_marker_not_its_name() {
        let (_dir, mac) = mac(&[
            "code/harbor/.git/HEAD",
            "code/harbor/output/.rustc_info.json",
            "code/harbor/tools/target/.rustc_info.json",
            "code/harbor/target/plan.md",
        ]);
        let code = explore(&mac);
        let harbor = Some("harbor");
        assert_eq!(
            seen(&code),
            [
                (Kind::RustBuild, "harbor", harbor, None),
                (Kind::RustBuild, "harbor/tools", harbor, None)
            ]
        );
    }

    #[test]
    fn a_hidden_worktree_belongs_to_its_repository() {
        let (dir, mac) = mac(&[
            "code/harbor/.git/worktrees/fix/HEAD",
            "code/harbor/.claude/worktrees/fix/target/.rustc_info.json",
            ".tool/worktrees/far/target/.rustc_info.json",
        ]);
        let git = dir.path().join("code/harbor/.git/worktrees");
        for (copy, name) in [
            ("code/harbor/.claude/worktrees/fix", "fix"),
            (".tool/worktrees/far", "far"),
        ] {
            fs::write(
                dir.path().join(copy).join(".git"),
                format!("gitdir: {}\n", git.join(name).display()),
            )
            .expect("link");
        }
        let code = explore(&mac);
        let harbor = Some("harbor");
        assert_eq!(
            seen(&code),
            [
                (Kind::RustBuild, "far", harbor, Some("far")),
                (Kind::RustBuild, "fix", harbor, Some("fix"))
            ]
        );
        assert_eq!(
            code.projects
                .iter()
                .map(|project| (project.id.as_str(), project.worktrees))
                .collect::<Vec<_>>(),
            [("harbor", 2)]
        );
    }

    #[test]
    fn vendor_and_web_builds_only_count_next_to_their_tool() {
        let (_dir, mac) = mac(&[
            "code/shop/composer.json",
            "code/shop/vendor/one",
            "code/go/vendor/one",
            "code/site/package.json",
            "code/site/.next/one",
            "code/other/.next/one",
            "code/site/node_modules/package/node_modules/one",
        ]);
        let code = explore(&mac);
        let mut kinds: Vec<_> = code
            .finds
            .iter()
            .map(|find| format!("{:?} {}", find.kind, find.name))
            .collect();
        kinds.sort();
        assert_eq!(kinds, ["NodeModules site", "Vendor shop", "WebBuild site"]);
    }

    #[test]
    fn a_build_in_use_is_flagged_and_an_ignored_folder_is_not_read() {
        let (dir, mut mac) = mac(&[
            "code/a/target/.rustc_info.json",
            "code/b/target/.rustc_info.json",
            "code/c/target/.rustc_info.json",
        ]);
        let inside = |name: &str| {
            dir.path()
                .join("code")
                .join(name)
                .join("target/debug")
                .display()
                .to_string()
        };
        mac.processes = vec![
            format!("/usr/bin/rustc --out-dir {}/deps", inside("a")),
            format!("{}/app", inside("b")),
        ];
        mac.ignored = vec![dir.path().join("code/c")];
        let code = explore(&mac);
        let mut notes: Vec<_> = code
            .finds
            .iter()
            .map(|find| (find.name.as_str(), find.level, find.notes.clone()))
            .collect();
        notes.sort_by_key(|(name, _, _)| *name);
        assert_eq!(
            notes,
            [
                ("a", Level::Check, vec![Note::Building]),
                (
                    "b",
                    Level::Check,
                    vec![Note::Running {
                        by: Some("app".into())
                    }]
                )
            ]
        );
    }

    #[test]
    fn a_vendor_folder_tracked_by_git_belongs_to_the_project() {
        let (dir, mac) = mac(&[
            "code/a/composer.json",
            "code/a/vendor/one",
            "code/b/composer.json",
            "code/b/vendor/one",
        ]);
        for project in ["a", "b"] {
            git(&dir.path().join("code").join(project), &["init", "-q"]);
        }
        git(&dir.path().join("code/a"), &["add", "vendor"]);
        let code = explore(&mac);
        assert_eq!(
            code.finds
                .iter()
                .map(|find| find.name.as_str())
                .collect::<Vec<_>>(),
            ["b"]
        );
    }

    /// A repository with a first commit, otherwise git refuses a worktree.
    fn repository(folder: &Path) {
        fs::create_dir_all(folder).expect("folder");
        git(folder, &["init", "-q"]);
        git(
            folder,
            &[
                "-c",
                "user.name=trial",
                "-c",
                "user.email=trial@localhost",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "one",
            ],
        );
    }

    fn build(folder: &Path) {
        fs::create_dir_all(folder.join("target")).expect("folder");
        fs::write(folder.join("target/.rustc_info.json"), "{}").expect("marker");
    }

    #[test]
    fn a_worktree_is_found_wherever_git_put_it() {
        let (dir, mac) = mac(&["code/read.md"]);
        let far = tempfile::tempdir().expect("folder");
        let (home, far) = (
            fs::canonicalize(dir.path()).expect("path"),
            fs::canonicalize(far.path()).expect("path"),
        );
        let mac = Mac {
            home: home.clone(),
            ..mac
        };
        let main = home.join("code/harbor");
        repository(&main);
        let places = [
            far.join("far"),
            home.join(".assistant/harbor/cache"),
            main.join(".claude/worktrees/near"),
        ];
        for place in &places {
            git(
                &main,
                &[
                    "worktree",
                    "add",
                    "-q",
                    "--detach",
                    &place.display().to_string(),
                ],
            );
            build(place);
        }
        git(
            &main,
            &[
                "-c",
                "worktree.useRelativePaths=true",
                "worktree",
                "add",
                "-q",
                "--detach",
                "../relative",
            ],
        );
        build(&home.join("code/relative"));
        let code = explore(&mac);
        let harbor = Some("harbor");
        let expected = ["cache", "far", "near", "relative"]
            .map(|name| (Kind::RustBuild, name, harbor, Some(name)));
        assert_eq!(seen(&code), expected);
        assert_eq!(code.projects.len(), 1);
        assert!(is_known_worktree(&home, &places[0]));
        assert!(!is_known_worktree(&far, &places[0]));
        assert!(!is_known_worktree(&home, &main));
    }

    #[test]
    fn worktrees_of_a_bare_repository_carry_its_name() {
        let (dir, mac) = mac(&["code/read.md"]);
        let (source, bare) = (
            dir.path().join("source"),
            dir.path().join("code/harbor.git"),
        );
        repository(&source);
        git(
            &source,
            &["clone", "-q", "--bare", ".", &bare.display().to_string()],
        );
        fs::remove_dir_all(source).expect("source");
        let copy = dir.path().join("code/main");
        git(
            &bare,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &copy.display().to_string(),
            ],
        );
        build(&copy);
        assert_eq!(
            seen(&explore(&mac)),
            [(Kind::RustBuild, "main", Some("harbor"), Some("main"))]
        );
    }

    #[test]
    fn the_build_of_another_language_needs_its_neighbor_file() {
        let (_dir, mac) = mac(&[
            "code/app/Package.swift",
            "code/app/.build/x",
            "code/api/Api.csproj",
            "code/api/obj/x",
            "code/engine/build/CMakeCache.txt",
            "code/mixed/CMakeCache.txt",
            "code/mixed/CMakeLists.txt",
            "code/photos/build/x",
        ]);
        let code = explore(&mac);
        assert_eq!(
            code.finds
                .iter()
                .map(|find| find.name.as_str())
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["api", "app", "engine"])
        );
        assert!(
            code.finds
                .iter()
                .all(|find| is_still(find.kind, &find.targets[0]))
        );
    }

    #[test]
    fn a_build_folder_shared_by_every_project_is_found() {
        let (dir, mac) = mac(&[".builds/shared-build/.rustc_info.json"]);
        fs::create_dir(dir.path().join(".cargo")).expect("folder");
        fs::write(
            dir.path().join(".cargo/config.toml"),
            "[build]\ntarget-dir = \".builds/shared-build\"\n",
        )
        .expect("setting");
        let found = explore(&mac).finds;
        assert_eq!(
            found
                .iter()
                .map(|find| find.targets[0].clone())
                .collect::<Vec<_>>(),
            [dir.path().join(".builds/shared-build")]
        );
    }

    #[test]
    fn what_a_project_needs_to_run_is_never_safe_and_a_command_escapes_the_rules() {
        let (dir, mut mac) = mac(&[
            "code/site/composer.json",
            "code/site/vendor/autoload.php",
            "code/cli/composer.json",
            "code/cli/vendor/autoload.php",
            "code/script/package.json",
            "code/script/node_modules/one/index.js",
            "code/robot/pyproject.toml",
            "code/robot/.venv/pyvenv.cfg",
        ]);
        for (file, text) in [
            ("site/composer.json", r#"{"type": "project"}"#),
            ("cli/composer.json", r#"{"bin": ["cli"]}"#),
            ("script/package.json", r#"{"bin": {"script": "run.js"}}"#),
            (
                "robot/pyproject.toml",
                "[project.scripts]\nrobot = \"a:b\"\n",
            ),
        ] {
            fs::write(dir.path().join("code").join(file), text).expect("file");
        }
        mac.now += 200 * 86_400;
        let mut seen: Vec<_> = explore(&mac)
            .finds
            .into_iter()
            .map(|mut find| {
                find.min = 0;
                let item = find.weigh(&mac).expect("item");
                (item.name, item.level, item.rule)
            })
            .collect();
        seen.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            seen,
            [
                ("cli".to_owned(), Level::Check, None),
                ("robot".to_owned(), Level::Check, None),
                ("script".to_owned(), Level::Check, None),
                ("site".to_owned(), Level::Check, Some(RuleName::Sleepers)),
            ]
        );
    }

    #[test]
    fn two_projects_with_the_same_name_keep_their_parent_folder() {
        let paths = ["/x/client/api", "/x/personal/api", "/x/site"].map(PathBuf::from);
        let names = names(&paths);
        assert_eq!(
            paths.each_ref().map(|path| names[path].as_str()),
            ["client/api", "personal/api", "site"]
        );
    }
}

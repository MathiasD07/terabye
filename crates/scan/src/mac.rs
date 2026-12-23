//! What every detector shares: the home folder, the time, the running programs, and how a find is weighed.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::calls;
use crate::model::{App, Item, Kind, Level, Note, Part, Place, Removal, RuleName};
use crate::weight::{Weight, weigh_all, weigh_inside};

/// Below this, an item does not help decide.
const MIN: u64 = 20_000_000;

pub struct Mac {
    pub home: PathBuf,
    /// Seconds since 1970, read once when the scan starts.
    pub now: i64,
    /// Folders the user does not want scanned.
    pub ignored: Vec<PathBuf>,
    /// The running programs: their files and command lines.
    pub processes: Vec<String>,
    /// True once nobody is waiting for the scan.
    pub stopped: Box<dyn Fn() -> bool + Send + Sync>,
}

impl Mac {
    pub fn new(home: PathBuf, ignored: Vec<PathBuf>) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs() as i64);
        let mut processes = calls::programs();
        let lines = output("/bin/ps", &["-axww", "-o", "command="]);
        processes.extend(lines.lines().map(str::to_owned));
        Self {
            home,
            now,
            ignored,
            processes,
            stopped: Box::new(|| false),
        }
    }

    pub fn at(&self, path: &str) -> PathBuf {
        self.home.join(path)
    }

    pub fn is_ignored(&self, path: &Path) -> bool {
        self.ignored.iter().any(|ignored| path.starts_with(ignored))
    }

    /// A running program lives in this folder, works on it, or is this file.
    pub fn is_used(&self, path: &Path) -> bool {
        let path = path.display().to_string();
        self.processes.iter().any(|command| names(command, &path))
    }

    /// The name of the program using it.
    pub fn user(&self, path: &Path) -> Option<String> {
        let path = path.display().to_string();
        self.processes
            .iter()
            .find(|command| names(command, &path))
            .map(|command| program(command))
    }

    /// A Rust build is writing to this folder.
    pub fn is_built(&self, path: &Path) -> bool {
        let path = path.display().to_string();
        let compiles = |command: &str| {
            command
                .split(' ')
                .next()
                .is_some_and(|program| program.ends_with("rustc"))
        };
        self.processes
            .iter()
            .any(|command| compiles(command) && names(command, &path))
    }

    pub fn days_since(&self, moment: i64) -> u32 {
        u32::try_from((self.now - moment).max(0) / 86_400).unwrap_or(0)
    }

    pub fn show(&self, path: &Path) -> String {
        show(&self.home, path)
    }
}

/// A command line names this path, or something inside; `target2` is not `target`.
fn names(command: &str, path: &str) -> bool {
    command.match_indices(path).any(|(at, _)| {
        matches!(
            command.as_bytes().get(at + path.len()),
            None | Some(b'/' | b' ' | b':' | b',')
        )
    })
}

/// The program behind a command line, as people know it: the app first, otherwise the file name.
fn program(command: &str) -> String {
    let path = match command.find(".app/") {
        Some(end) => &command[..end],
        // A path may contain spaces, an option may not.
        None if Path::new(command).exists() => command,
        None => command.split(' ').next().unwrap_or(command),
    };
    path.rsplit('/').next().unwrap_or(path).to_owned()
}

/// One of the folders macOS sets aside for the user in `/var/folders`: `C` for caches, `X` for clones.
pub fn private_folder(name: &str) -> Option<PathBuf> {
    let temporary = output("/usr/bin/getconf", &["DARWIN_USER_TEMP_DIR"]);
    Some(Path::new(temporary.trim()).parent()?.join(name))
}

/// The path as people read it: `~` for the home folder.
pub fn show(home: &Path, path: &Path) -> String {
    path.strip_prefix(home).map_or_else(
        |_| path.display().to_string(),
        |rest| format!("~/{}", rest.display()),
    )
}

/// A tool's output, empty if it is missing or fails.
pub fn output(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default()
}

/// The folders directly in `path`, with their name; empty if it is missing or forbidden.
pub fn folders(path: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(path) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .collect()
}

/// A find, before being weighed. Unless stated otherwise, it is recreated on its own and deleted right away.
pub struct Find {
    pub kind: Kind,
    pub name: String,
    pub targets: Vec<PathBuf>,
    /// The folder shown, when it is not the first one to delete.
    pub shown: Option<PathBuf>,
    pub level: Level,
    pub removal: Removal,
    pub project: Option<String>,
    pub worktree: Option<String>,
    /// The last change, when the dates of the files to delete do not tell.
    pub used: Option<i64>,
    pub notes: Vec<Note>,
    pub owner: Option<App>,
    /// Details the folder's content.
    pub detailed: bool,
    /// Never deleted by an automatic rule.
    pub by_hand: bool,
    /// Too small or used too recently, the item is not shown.
    pub min: u64,
    pub min_idle: u32,
}

impl Find {
    pub fn new(kind: Kind, name: impl Into<String>, target: PathBuf) -> Self {
        Self::many(kind, name, vec![target])
    }

    pub fn many(kind: Kind, name: impl Into<String>, targets: Vec<PathBuf>) -> Self {
        Self {
            kind,
            name: name.into(),
            targets,
            shown: None,
            level: Level::Safe,
            removal: Removal::Delete,
            project: None,
            worktree: None,
            used: None,
            notes: Vec::new(),
            owner: None,
            detailed: false,
            by_hand: false,
            min: MIN,
            min_idle: 0,
        }
    }

    pub fn level(mut self, level: Level) -> Self {
        self.level = level;
        self
    }

    pub fn trash(mut self) -> Self {
        self.removal = Removal::Trash;
        self
    }

    pub fn note(mut self, note: Note) -> Self {
        self.notes.push(note);
        self
    }

    /// Weighs the find; nothing if it is missing, ignored, too small or too recent.
    pub fn weigh(mut self, mac: &Mac) -> Option<Item> {
        self.targets.retain(|target| !mac.is_ignored(target));
        let (weight, parts) = match self.targets.as_slice() {
            [only] if self.detailed => weigh_inside(only),
            targets => weigh_all(&named(targets)),
        };
        let idle = mac.days_since(self.used.unwrap_or(weight.modified));
        (weight.bytes >= self.min && idle >= self.min_idle)
            .then(|| self.into_item(mac, weight, parts, idle))
    }

    fn into_item(mut self, mac: &Mac, weight: Weight, mut parts: Vec<Part>, idle: u32) -> Item {
        if parts.len() < 2 {
            parts.clear();
        }
        parts.sort_by_key(|part| std::cmp::Reverse(part.bytes));
        parts.truncate(5);
        if self.kind == Kind::AppClones {
            self.notes.push(Note::Apparent {
                bytes: weight.apparent,
            });
        }
        let path = self
            .shown
            .as_ref()
            .or(self.targets.first())
            .map(|target| mac.show(target))
            .unwrap_or_default();
        Item {
            id: format!("{:?}:{path}", self.kind),
            tech: self.kind.tech(),
            kind: self.kind,
            name: self.name,
            path,
            bytes: weight.bytes,
            level: self.level,
            removal: self.removal,
            idle: Some(idle),
            project: self.project,
            worktree: self.worktree,
            notes: self.notes,
            parts,
            rule: RuleName::of(self.kind, self.level, Some(idle)).filter(|_| !self.by_hand),
            place: Place::Files(self.targets),
            owner: self.owner,
        }
    }
}

/// Each target with the end of its path, the only part that sets it apart: `Service Worker/CacheStorage`.
fn named(targets: &[PathBuf]) -> Vec<(String, PathBuf)> {
    let short = |target: &Path| {
        let parent = target
            .parent()
            .and_then(Path::file_name)
            .unwrap_or_default();
        Path::new(parent)
            .join(target.file_name().unwrap_or_default())
            .display()
            .to_string()
    };
    targets
        .iter()
        .map(|target| (short(target), target.clone()))
        .collect()
}

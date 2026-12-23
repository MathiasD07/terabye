//! Deletion, item by item. Everything is checked again right before deleting: the scan may be out of date.

mod docker;
mod files;
mod guard;
pub mod history;
pub mod quit;

use std::collections::HashSet;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use scan::mac::Mac;
use scan::model::{Item, Level, Place, Removal};
use serde::Serialize;

pub use files::to_trash;

/// The app's identifier, which also names its folder.
pub const BUNDLE: &str = "app.terabye.mac";

/// Where Terabye keeps its settings and history.
pub fn folder(home: &Path) -> PathBuf {
    home.join("Library/Application Support").join(BUNDLE)
}

/// Writes next to the file, then renames: a crash never leaves it half written.
pub fn write(file: &Path, text: &[u8]) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let draft = file.with_extension("tmp");
    fs::write(&draft, text)?;
    fs::rename(draft, file)
}

/// One cleanup at a time, in the window or automatic; nothing if another is running.
pub fn lock(home: &Path) -> Option<File> {
    fs::create_dir_all(folder(home)).ok()?;
    let lock = File::create(folder(home).join("clean.lock")).ok()?;
    lock.try_lock().ok()?;
    Some(lock)
}

/// Why an item, or part of it, stayed in place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    /// A program is using it, or a build is writing to it.
    Used,
    /// Its app is open.
    Open,
    /// It is no longer what the scan saw.
    Changed,
    /// macOS or Docker refused.
    Refused,
    /// The password was not given.
    Cancelled,
    /// A careful item nobody confirmed.
    Unconfirmed,
}

/// What became of an item.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Step {
    pub id: String,
    /// The space the item no longer takes.
    pub bytes: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kept: Option<Reason>,
    /// Where the Trash put what went there.
    #[serde(skip)]
    pub trashed: Vec<PathBuf>,
}

impl Step {
    /// An item left whole.
    pub fn kept(id: String, reason: Reason) -> Self {
        Self {
            id,
            bytes: 0,
            kept: Some(reason),
            trashed: Vec::new(),
        }
    }
}

pub struct Cleaner<'a> {
    /// The state of the Mac: the home folder and the running programs.
    pub look: &'a dyn Fn() -> Mac,
    /// The careful items confirmed one by one.
    pub confirmed: HashSet<String>,
    /// Also deletes what should have gone to the Trash.
    pub definitive: bool,
    pub trash: &'a dyn Fn(&Path) -> Option<PathBuf>,
}

/// Past this, the running programs may have changed.
const FRESH: Duration = Duration::from_secs(1);

impl Cleaner<'_> {
    /// Deletes the items one by one, and says what became of each.
    pub fn clean(&self, items: &[Item], step: &mut dyn FnMut(&Item, Step)) {
        let mut mac = (self.look)();
        let mut looked = Instant::now();
        for item in items {
            if looked.elapsed() > FRESH {
                mac = (self.look)();
                looked = Instant::now();
            }
            step(item, self.one(&mac, item));
        }
    }

    fn one(&self, mac: &Mac, item: &Item) -> Step {
        let kept = |reason| Step::kept(item.id.clone(), reason);
        if item.level == Level::Careful && !self.confirmed.contains(&item.id) {
            return kept(Reason::Unconfirmed);
        }
        if item.owner.as_ref().is_some_and(|app| app.is_open(mac)) {
            return kept(Reason::Open);
        }
        match &item.place {
            Place::Files(targets) => self.files(mac, item, targets),
            place => match docker::remove(place) {
                Ok(()) => Step {
                    id: item.id.clone(),
                    bytes: item.bytes,
                    kept: None,
                    trashed: Vec::new(),
                },
                Err(reason) => kept(reason),
            },
        }
    }

    /// Each folder of an item is decided on its own: one still in use does not hold back the others.
    fn files(&self, mac: &Mac, item: &Item, targets: &[PathBuf]) -> Step {
        // Weighed now: the size may have changed since the scan, or the item may be gone.
        let before = files::weigh(targets);
        let mut trashed = Vec::new();
        let mut kept = None;
        for target in targets
            .iter()
            .filter(|target| target.symlink_metadata().is_ok())
        {
            let gone = guard::check(mac, item.kind, target).and_then(|_lock| match item.removal {
                Removal::Trash if !self.definitive => (self.trash)(target)
                    .map(|place| trashed.push(place))
                    .ok_or(Reason::Refused),
                Removal::Admin => files::remove_as_admin(target),
                _ => files::remove(item.kind, target),
            });
            kept = kept.or(gone.err());
        }
        let left = if kept.is_some() {
            files::weigh(targets)
        } else {
            0
        };
        Step {
            id: item.id.clone(),
            bytes: before.saturating_sub(left),
            kept,
            trashed,
        }
    }
}

#[cfg(test)]
mod tests;

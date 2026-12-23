//! What the screen can ask for. It points to an item by its identifier, never by a path.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use auto::agent::{self, Refusal};
use auto::calendar::now;
use auto::settings::{Every, Settings};
use clean::history::{self, Run, Shown};
use clean::{Cleaner, Reason, Step};
use scan::Found;
use scan::mac::Mac;
use scan::model::{Disk, Item, RuleName};
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, State, async_runtime};
use tauri_plugin_dialog::DialogExt;

use crate::notices;

/// The macOS setting that opens every folder to an app.
const ACCESS: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles";

#[derive(Default)]
pub struct Session {
    /// The current scan has this number; any older scan stops.
    run: Arc<AtomicU64>,
    /// What the scan found, by identifier.
    items: Arc<Mutex<HashMap<String, Item>>>,
}

/// Lets an app save its work before concluding that it refuses to quit.
const PATIENCE: Duration = Duration::from_secs(10);

pub fn home() -> Result<PathBuf, String> {
    std::env::home_dir().ok_or_else(|| "Home folder not found".to_owned())
}

/// Starts a macOS program without waiting for it.
fn open(args: &[&str]) -> Result<(), String> {
    Command::new("/usr/bin/open")
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn disk() -> Result<Disk, String> {
    scan::calls::disk(&home()?).ok_or_else(|| "Disk not readable".to_owned())
}

/// Only readable with Full Disk Access. The same database in the home folder is gone since macOS 27.
const PROTECTED: [&str; 2] = [
    "/Library/Application Support/com.apple.TCC/TCC.db",
    "/Library/Preferences/com.apple.TimeMachine.plist",
];

#[tauri::command]
pub fn reads_all() -> bool {
    PROTECTED.iter().any(|file| File::open(file).is_ok())
}

#[tauri::command]
pub fn open_access() -> Result<(), String> {
    open(&[ACCESS])
}

#[tauri::command]
pub async fn scan(
    session: State<'_, Session>,
    run: u64,
    found: Channel<Found>,
) -> Result<(), String> {
    let latest = Arc::clone(&session.run);
    latest.fetch_max(run, Ordering::SeqCst);
    let known = Arc::clone(&session.items);
    let home = home()?;
    let task = move || {
        let folders = Settings::read(&home).ignored_folders(&home);
        let mut mac = Mac::new(home, folders);
        mac.stopped = Box::new(move || latest.load(Ordering::SeqCst) != run);
        known.lock().unwrap_or_else(PoisonError::into_inner).clear();
        scan::scan(&mac, &|batch| {
            if let Found::Items(items) = &batch {
                let named = items.iter().map(|item| (item.id.clone(), item.clone()));
                known
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .extend(named);
            }
            // A closed window no longer listens: nothing more to do.
            let _ = found.send(batch);
        });
    };
    async_runtime::spawn_blocking(task)
        .await
        .map_err(|error| error.to_string())
}

/// Stops this scan, unless a newer one already replaced it.
#[tauri::command]
pub fn stop_scan(session: State<'_, Session>, run: u64) {
    session.run.fetch_max(run + 1, Ordering::SeqCst);
}

#[tauri::command]
pub fn reveal(session: State<'_, Session>, id: &str) -> Result<(), String> {
    let items = session.items.lock().unwrap_or_else(PoisonError::into_inner);
    let path = items
        .get(id)
        .and_then(|item| item.place.files().first())
        .ok_or_else(|| "Unknown item".to_owned())?;
    open(&["-R", &path.display().to_string()])
}

#[tauri::command]
pub fn open_trash() -> Result<(), String> {
    open(&[&home()?.join(".Trash").display().to_string()])
}

#[tauri::command]
pub fn history() -> Result<Vec<Shown>, String> {
    Ok(history::show(&home()?, now()))
}

/// Deletes the requested items and says, one by one, what became of them.
#[tauri::command]
pub async fn clean(
    session: State<'_, Session>,
    ids: Vec<String>,
    confirmed: HashSet<String>,
    definitive: bool,
    done: Channel<Step>,
) -> Result<(), String> {
    let home = home()?;
    let folders = Settings::read(&home).ignored_folders(&home);
    let (items, unknown): (Vec<_>, Vec<_>) = {
        let known = session.items.lock().unwrap_or_else(PoisonError::into_inner);
        ids.into_iter()
            .map(|id| known.get(&id).cloned().ok_or(id))
            .partition(Result::is_ok)
    };
    let items: Vec<Item> = items.into_iter().flatten().collect();
    let lock = clean::lock(&home).ok_or_else(|| "A cleanup is already running".to_owned())?;
    let task = move || {
        let _lock = lock;
        let look = || Mac::new(home.clone(), folders.clone());
        let cleaner = Cleaner {
            look: &look,
            confirmed,
            definitive,
            trash: &clean::to_trash,
        };
        let mut run = Run {
            at: now(),
            ..Run::default()
        };
        let mut saved = Ok(());
        cleaner.clean(&items, &mut |item, step| {
            run.add(item, &step);
            if run.count > 0 {
                saved = history::save(&home, &run);
            }
            // A closed window no longer listens: the requested cleanup still runs to the end.
            let _ = done.send(step);
        });
        // The screen expects one answer per item, even for those a new scan forgot.
        for id in unknown.into_iter().filter_map(Result::err) {
            let _ = done.send(Step::kept(id, Reason::Changed));
        }
        saved.map_err(|error| error.to_string())
    };
    async_runtime::spawn_blocking(task)
        .await
        .map_err(|error| error.to_string())?
}

/// True once the app is closed. Only an app that holds a found item can be asked to quit.
#[tauri::command]
pub async fn quit(session: State<'_, Session>, app: String) -> Result<bool, String> {
    let owner = {
        let items = session.items.lock().unwrap_or_else(PoisonError::into_inner);
        items
            .values()
            .filter_map(|item| item.owner.clone())
            .find(|owner| owner.name == app)
    };
    let owner = owner.ok_or_else(|| "App inconnue".to_owned())?;
    async_runtime::spawn_blocking(move || clean::quit::quit(&owner, PATIENCE))
        .await
        .map_err(|error| error.to_string())
}

/// A rule, as the screen shows it and sends it back.
#[derive(Deserialize, Serialize)]
pub struct Rule {
    name: RuleName,
    on: bool,
    every: Every,
    over: u64,
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    last: Option<Last>,
}

#[derive(Serialize)]
struct Last {
    days: i64,
    bytes: u64,
}

#[tauri::command]
pub fn rules() -> Result<Vec<Rule>, String> {
    let days = |at: i64| (now() - at).max(0) / 86_400;
    let show = |rule: auto::settings::Rule| Rule {
        name: rule.name,
        on: rule.on,
        every: rule.every,
        over: rule.over,
        last: rule.last.map(|last| Last {
            days: days(last.at),
            bytes: last.bytes,
        }),
    };
    Ok(Settings::read(&home()?)
        .rules
        .into_iter()
        .map(show)
        .collect())
}

/// Sets or removes the macOS wake-up, depending on whether a rule is on.
pub fn wake(home: &Path, settings: &Settings) -> Result<(), String> {
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let on = settings.rules.iter().any(|rule| rule.on);
    agent::set(home, &program, on).map_err(|refusal| {
        match refusal {
            // The screen knows this word and says what to do.
            Refusal::Moved => "moved".to_owned(),
            Refusal::Failed(why) => why,
        }
    })?;
    if on {
        notices::ask();
    }
    Ok(())
}

/// Nothing is saved if macOS refuses the wake-up: a rule that is on really works.
#[tauri::command]
pub async fn save_rule(rule: Rule) -> Result<(), String> {
    let home = home()?;
    let set =
        |settings: &mut Settings| settings.set(rule.name, rule.on, rule.every, rule.over, now());
    let mut wanted = Settings::read(&home);
    set(&mut wanted);
    wake(&home, &wanted)?;
    Settings::change(&home, set)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Written only when it changes: the screen says it each time it opens.
#[tauri::command]
pub fn save_language(language: String) -> Result<(), String> {
    let home = home()?;
    if Settings::read(&home).language.as_ref() == Some(&language) {
        return Ok(());
    }
    Settings::change(&home, |settings| settings.language = Some(language))
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn ignored() -> Result<Vec<String>, String> {
    Ok(Settings::read(&home()?).ignored)
}

#[tauri::command]
pub fn save_ignored(folders: Vec<String>) -> Result<(), String> {
    Settings::change(&home()?, |settings| settings.ignored = folders)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// A folder chosen in the macOS dialog, written as on screen.
#[tauri::command]
pub async fn pick_folder(app: AppHandle) -> Result<Option<String>, String> {
    let task = move || app.dialog().file().blocking_pick_folder();
    let folder = async_runtime::spawn_blocking(task)
        .await
        .map_err(|error| error.to_string())?;
    let path = folder.and_then(|folder| folder.into_path().ok());
    let home = home()?;
    Ok(path.map(|path| scan::mac::show(&home, &path)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without one of them, the screen would say the access is missing forever.
    #[test]
    fn this_mac_has_a_file_that_proves_full_disk_access() {
        assert!(PROTECTED.iter().any(|file| Path::new(file).exists()));
    }
}

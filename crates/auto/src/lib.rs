//! Automatic cleanup. macOS wakes Terabye every hour, without a window: a rule that is due cleans, then it closes.

pub mod agent;
pub mod calendar;
pub mod settings;
pub mod words;

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use clean::Cleaner;
use clean::history::{self, By, Run};
use scan::Found;
use scan::docker::Local;
use scan::mac::Mac;
use scan::model::{Item, RuleName};

use calendar::Today;
use settings::{Last, Settings};

/// A size in gigabytes, the way macOS counts them.
const GIGA: u64 = 1_000_000_000;

/// Runs the rules that are due, and says what each one gave back.
pub fn tick(home: &Path) -> std::io::Result<Vec<(RuleName, u64)>> {
    let settings = Settings::read(home);
    let now = calendar::now();
    let today = Today::read(now);
    let due: Vec<RuleName> = settings
        .rules
        .iter()
        .filter(|rule| rule.on && today.is_past(rule.every, rule.checked))
        .map(|rule| rule.name)
        // When Docker is off, the rule waits until it is back on.
        .filter(|name| *name != RuleName::Docker || Local::find().is_some())
        .collect();
    if due.is_empty() {
        return Ok(Vec::new());
    }
    // The window is already cleaning: try again in an hour.
    let Some(_lock) = clean::lock(home) else {
        return Ok(Vec::new());
    };
    // Written down before starting: an interrupted cleanup does not start again every hour.
    Settings::change(home, |settings| {
        for rule in settings
            .rules
            .iter_mut()
            .filter(|rule| due.contains(&rule.name))
        {
            rule.checked = now;
        }
    })?;
    let look = || Mac::new(home.to_path_buf(), settings.ignored_folders(home));
    let found = search(&look());
    let over = |name: RuleName| {
        settings
            .rules
            .iter()
            .find(|rule| rule.name == name)
            .map_or(u64::MAX, |rule| rule.over * GIGA)
    };
    let chosen: Vec<Item> = due
        .iter()
        .flat_map(|name| {
            let mine: Vec<&Item> = found
                .iter()
                .filter(|item| item.rule == Some(*name) && !item.is_locked())
                .collect();
            let total: u64 = mine.iter().map(|item| item.bytes).sum();
            if total > over(*name) {
                mine
            } else {
                Vec::new()
            }
        })
        .cloned()
        .collect();
    let mut run = Run {
        at: now,
        by: By::Auto,
        ..Run::default()
    };
    let mut freed: Vec<(RuleName, u64)> = due.iter().map(|name| (*name, 0)).collect();
    let mut saved = Ok(());
    // Nothing is confirmed: a careful item would stay in place even if a rule targeted it by mistake.
    let cleaner = Cleaner {
        look: &look,
        confirmed: HashSet::new(),
        definitive: false,
        trash: &clean::to_trash,
    };
    cleaner.clean(&chosen, &mut |item, step| {
        run.add(item, &step);
        if step.bytes > 0 {
            saved = history::save(home, &run);
            for (_, bytes) in freed
                .iter_mut()
                .filter(|(name, _)| item.rule == Some(*name))
            {
                *bytes += step.bytes;
            }
        }
    });
    freed.retain(|(_, bytes)| *bytes > 0);
    Settings::change(home, |settings| {
        for rule in &mut settings.rules {
            if let Some((_, bytes)) = freed.iter().find(|(name, _)| *name == rule.name) {
                rule.last = Some(Last {
                    at: now,
                    bytes: *bytes,
                });
            }
        }
    })?;
    saved.map(|()| freed)
}

fn search(mac: &Mac) -> Vec<Item> {
    let items = Mutex::new(Vec::new());
    scan::scan(mac, &|batch| {
        if let Found::Items(found) = batch {
            items
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend(found);
        }
    });
    items.into_inner().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use settings::Every;

    /// A fake home folder with two 25 MB Rust builds and a brand-new `node_modules`.
    fn home() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("folder");
        for (file, size) in [
            ("code/one/target/.rustc_info.json", 2),
            ("code/one/target/debug/app", 25 << 20),
            ("code/two/target/.rustc_info.json", 2),
            ("code/two/target/debug/app", 25 << 20),
            ("code/one/node_modules/package/index.js", 25 << 20),
        ] {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            fs::write(path, vec![7_u8; size]).expect("file");
        }
        dir
    }

    fn turn_on(home: &Path, over: u64, checked: i64) {
        Settings::change(home, |settings| {
            for rule in settings
                .rules
                .iter_mut()
                .filter(|rule| matches!(rule.name, RuleName::Rust | RuleName::Sleepers))
            {
                (rule.on, rule.every, rule.over, rule.checked) = (true, Every::Day, over, checked);
            }
        })
        .expect("settings");
    }

    #[test]
    fn a_due_rule_cleans_only_what_it_targets() {
        let home = home();
        turn_on(home.path(), 0, 0);
        let freed = tick(home.path()).expect("run");
        assert!(!home.path().join("code/one/target").exists());
        assert!(!home.path().join("code/two/target").exists());
        assert!(
            home.path()
                .join("code/one/node_modules/package/index.js")
                .exists()
        );
        let shown = history::show(home.path(), calendar::now());
        assert_eq!(
            shown
                .iter()
                .map(|run| (run.by, run.count))
                .collect::<Vec<_>>(),
            [(By::Auto, 2)]
        );
        let rules = Settings::read(home.path()).rules;
        let last = |name| {
            rules
                .iter()
                .find(|rule| rule.name == name)
                .and_then(|rule| rule.last.as_ref())
                .map(|last| last.bytes)
        };
        assert_eq!(last(RuleName::Rust), Some(shown[0].bytes));
        assert_eq!(freed, [(RuleName::Rust, shown[0].bytes)]);
        assert_eq!(last(RuleName::Sleepers), None);
    }

    #[test]
    fn a_sleeping_project_that_is_a_command_keeps_its_packages() {
        let home = home();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(200 * 86_400);
        for (project, text) in [("one", r#"{"bin": "cli.js"}"#), ("two", "{}")] {
            let folder = home.path().join("code").join(project);
            fs::create_dir_all(folder.join("node_modules/package")).expect("folder");
            fs::write(
                folder.join("node_modules/package/index.js"),
                vec![7_u8; 25 << 20],
            )
            .expect("file");
            fs::write(folder.join("package.json"), text).expect("file");
            for file in ["package.json", "node_modules/package/index.js"] {
                fs::File::options()
                    .write(true)
                    .open(folder.join(file))
                    .and_then(|file| file.set_modified(old))
                    .expect("date");
            }
        }
        turn_on(home.path(), 0, 0);
        tick(home.path()).expect("run");
        assert!(home.path().join("code/one/node_modules").exists());
        assert!(!home.path().join("code/two/node_modules").exists());
    }

    #[test]
    fn nothing_goes_below_the_threshold_twice_a_day_or_without_a_rule() {
        for (over, checked) in [(1, 0), (0, calendar::now())] {
            let home = home();
            turn_on(home.path(), over, checked);
            assert_eq!(tick(home.path()).expect("run"), []);
            assert!(home.path().join("code/one/target/debug/app").exists());
        }
        let home = home();
        tick(home.path()).expect("run");
        assert!(home.path().join("code/one/target/debug/app").exists());
        assert!(!clean::folder(home.path()).exists());
    }

    #[test]
    fn an_ignored_folder_or_a_cleaning_window_holds_everything() {
        let home = home();
        turn_on(home.path(), 0, 0);
        let lock = clean::lock(home.path()).expect("lock");
        tick(home.path()).expect("run");
        assert!(home.path().join("code/one/target/debug/app").exists());
        drop(lock);
        Settings::change(home.path(), |settings| {
            settings.ignored = vec!["~/code/one".into()]
        })
        .expect("settings");
        tick(home.path()).expect("run");
        assert!(home.path().join("code/one/target/debug/app").exists());
        assert!(!home.path().join("code/two/target").exists());
    }
}

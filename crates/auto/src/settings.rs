//! What the user chose and must be known even with the app closed: the rules, and the folders never scanned.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use scan::model::RuleName;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Every {
    Day,
    Monday,
    Month,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Last {
    pub at: i64,
    pub bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Rule {
    pub name: RuleName,
    pub on: bool,
    pub every: Every,
    /// In gigabytes; below it, the rule does nothing.
    pub over: u64,
    /// The last check, even with nothing to clean.
    #[serde(default)]
    pub checked: i64,
    /// The last cleanup.
    #[serde(default)]
    pub last: Option<Last>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Settings {
    /// Written as on screen, with `~`.
    pub ignored: Vec<String>,
    pub rules: Vec<Rule>,
    /// The language of the screens, for the notifications.
    #[serde(default)]
    pub language: Option<String>,
}

/// At first, nothing cleans itself.
impl Default for Settings {
    fn default() -> Self {
        let rule = |name, every, over| Rule {
            name,
            on: false,
            every,
            over,
            checked: 0,
            last: None,
        };
        Self {
            ignored: Vec::new(),
            rules: vec![
                rule(RuleName::Rust, Every::Monday, 10),
                rule(RuleName::Simulators, Every::Day, 0),
                rule(RuleName::Docker, Every::Month, 5),
                rule(RuleName::Caches, Every::Month, 5),
                rule(RuleName::Sleepers, Every::Monday, 0),
            ],
            language: None,
        }
    }
}

impl Settings {
    fn file(home: &Path) -> PathBuf {
        clean::folder(home).join("settings.json")
    }

    pub fn read(home: &Path) -> Self {
        fs::read(Self::file(home))
            .ok()
            .and_then(|text| serde_json::from_slice(&text).ok())
            .unwrap_or_default()
    }

    /// Reads, changes and saves: the window and the automatic cleanup never overwrite each other.
    pub fn change(home: &Path, change: impl FnOnce(&mut Self)) -> io::Result<Self> {
        let mut settings = Self::read(home);
        change(&mut settings);
        clean::write(&Self::file(home), &serde_json::to_vec_pretty(&settings)?)?;
        Ok(settings)
    }

    /// Applies the choice made on screen. A rule turned on or moved waits for its next date: it does not clean right away.
    pub fn set(&mut self, name: RuleName, on: bool, every: Every, over: u64, now: i64) {
        for rule in self.rules.iter_mut().filter(|rule| rule.name == name) {
            if (on && !rule.on) || every != rule.every {
                rule.checked = now;
            }
            (rule.on, rule.every, rule.over) = (on, every, over);
        }
    }

    pub fn ignored_folders(&self, home: &Path) -> Vec<PathBuf> {
        let read = |folder: &String| {
            folder
                .strip_prefix("~/")
                .map_or_else(|| PathBuf::from(folder), |rest| home.join(rest))
        };
        self.ignored.iter().map(read).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_starts_off_and_a_choice_is_kept() {
        let home = tempfile::tempdir().expect("folder");
        assert!(
            Settings::read(home.path())
                .rules
                .iter()
                .all(|rule| !rule.on)
        );
        Settings::change(home.path(), |settings| {
            settings.set(RuleName::Rust, true, Every::Monday, 20, 50)
        })
        .expect("write");
        let rust = Settings::read(home.path()).rules.remove(0);
        assert_eq!((rust.on, rust.over, rust.checked), (true, 20, 50));
    }

    #[test]
    fn only_a_new_schedule_postpones_the_rule() {
        let mut settings = Settings::default();
        let checked = |settings: &Settings| settings.rules[0].checked;
        settings.set(RuleName::Rust, true, Every::Monday, 10, 50);
        settings.set(RuleName::Rust, true, Every::Monday, 20, 60);
        assert_eq!(checked(&settings), 50);
        settings.set(RuleName::Rust, true, Every::Day, 20, 70);
        assert_eq!(checked(&settings), 70);
    }
}

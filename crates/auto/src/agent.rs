//! The wake-up macOS keeps for Terabye: a file in `~/Library/LaunchAgents`, there only while a rule is on.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use plist::{Dictionary, Value};

/// What Terabye is given to work without a window.
pub const ARGUMENT: &str = "--auto";
const LABEL: &str = "app.terabye.auto";
const HOUR: i64 = 3600;

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The app runs from its disk image: macOS could not find it again.
    Moved,
    Failed(String),
}

fn file(home: &Path) -> PathBuf {
    home.join("Library/LaunchAgents")
        .join(format!("{LABEL}.plist"))
}

/// macOS runs an app from a temporary place when it was opened before being moved.
pub fn is_settled(program: &Path) -> bool {
    !program.starts_with("/Volumes")
        && !program
            .components()
            .any(|part| part.as_os_str() == "AppTranslocation")
}

fn description(program: &Path) -> Value {
    let program = [program.display().to_string(), ARGUMENT.to_owned()]
        .map(Value::from)
        .to_vec();
    let entries: [(&str, Value); 7] = [
        ("Label", LABEL.into()),
        ("ProgramArguments", Value::Array(program)),
        ("RunAtLoad", true.into()),
        ("StartInterval", HOUR.into()),
        // macOS puts it behind everything else.
        ("ProcessType", "Background".into()),
        ("LowPriorityIO", true.into()),
        ("AssociatedBundleIdentifiers", clean::BUNDLE.into()),
    ];
    Value::Dictionary(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect::<Dictionary>(),
    )
}

fn launchctl(args: &[&str]) -> Result<(), Refusal> {
    let answer = Command::new("/bin/launchctl")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| Refusal::Failed(error.to_string()))?;
    if answer.status.success() {
        Ok(())
    } else {
        Err(Refusal::Failed(
            String::from_utf8_lossy(&answer.stderr).trim().to_owned(),
        ))
    }
}

/// Sets or removes the wake-up. Touches nothing when nothing changed.
pub fn set(home: &Path, program: &Path, on: bool) -> Result<(), Refusal> {
    let file = file(home);
    let user = format!("gui/{}", rustix::process::getuid().as_raw());
    let service = format!("{user}/{LABEL}");
    if !on {
        if file.exists() {
            let _ = launchctl(&["bootout", &service]);
            fs::remove_file(file).map_err(|error| Refusal::Failed(error.to_string()))?;
        }
        return Ok(());
    }
    if !is_settled(program) {
        return Err(Refusal::Moved);
    }
    let wanted = description(program);
    let known = Value::from_file(&file).is_ok_and(|current| current == wanted);
    if known && launchctl(&["print", &service]).is_ok() {
        return Ok(());
    }
    let mut text = Vec::new();
    wanted
        .to_writer_xml(&mut text)
        .map_err(|error| Refusal::Failed(error.to_string()))?;
    clean::write(&file, &text).map_err(|error| Refusal::Failed(error.to_string()))?;
    let _ = launchctl(&["bootout", &service]);
    launchctl(&["bootstrap", &user, &file.display().to_string()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_not_moved_yet_sets_no_wake_up() {
        let home = tempfile::tempdir().expect("folder");
        for program in [
            "/Volumes/Terabye/Terabye.app/Contents/MacOS/terabye",
            "/private/var/folders/x/AppTranslocation/y/d/Terabye.app/Contents/MacOS/terabye",
        ] {
            assert_eq!(
                set(home.path(), Path::new(program), true),
                Err(Refusal::Moved)
            );
        }
        assert!(!home.path().join("Library").exists());
    }

    #[test]
    fn turning_off_without_a_wake_up_does_nothing() {
        let home = tempfile::tempdir().expect("folder");
        assert_eq!(
            set(home.path(), Path::new("/Applications/Terabye.app"), false),
            Ok(())
        );
        assert!(!home.path().join("Library").exists());
    }

    #[test]
    fn the_wake_up_runs_terabye_without_a_window_every_hour() {
        let description = description(Path::new(
            "/Applications/Terabye.app/Contents/MacOS/terabye",
        ));
        let get = |key: &str| {
            description
                .as_dictionary()
                .and_then(|all| all.get(key))
                .cloned()
        };
        assert_eq!(
            get("ProgramArguments"),
            Some(Value::Array(vec![
                "/Applications/Terabye.app/Contents/MacOS/terabye".into(),
                "--auto".into()
            ]))
        );
        assert_eq!(get("StartInterval"), Some(3600.into()));
    }
}

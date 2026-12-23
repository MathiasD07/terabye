//! The ways to remove a file or a folder from the disk.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use objc2_foundation::{NSFileManager, NSString, NSURL};
use scan::mac::{folders, output};
use scan::model::Kind;
use scan::tools::GO_MODULES;

use crate::Reason;

/// What these paths still weigh.
pub fn weigh(targets: &[PathBuf]) -> u64 {
    let named: Vec<_> = targets
        .iter()
        .map(|target| (String::new(), target.clone()))
        .collect();
    scan::weight::weigh_all(&named).0.bytes
}

/// Deletes right away, without following any link.
pub fn remove(kind: Kind, target: &Path) -> Result<(), Reason> {
    if kind == Kind::Simulator
        && let Some(simctl) = simctl()
    {
        // Xcode keeps the list of its simulators: only Xcode should remove one.
        let device = target.file_name().unwrap_or_default();
        let gone = Command::new(simctl)
            .arg("delete")
            .arg(device)
            .stdin(Stdio::null())
            .output();
        return gone
            .is_ok_and(|answer| answer.status.success())
            .then_some(())
            .ok_or(Reason::Refused);
    }
    if target.ends_with(GO_MODULES) {
        unlock(target);
    }
    let gone = if target.is_dir() {
        fs::remove_dir_all(target)
    } else {
        fs::remove_file(target)
    };
    match gone {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(Reason::Refused),
        _ => Ok(()),
    }
}

/// Gives the user back the right to delete in their own folders.
fn unlock(folder: &Path) {
    let _ = fs::set_permissions(folder, fs::Permissions::from_mode(0o755));
    for (_, below) in folders(folder) {
        unlock(&below);
    }
}

/// Only the full Xcode ships it.
fn simctl() -> Option<PathBuf> {
    let developer = output("/usr/bin/xcode-select", &["-p"]);
    Some(Path::new(developer.trim()).join("usr/bin/simctl")).filter(|path| path.is_file())
}

/// Moves to the Trash and says where; nothing if macOS refuses.
pub fn to_trash(target: &Path) -> Option<PathBuf> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(target.to_str()?));
    let mut place = None;
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&url, Some(&mut place))
        .ok()?;
    Some(PathBuf::from(place?.path()?.to_string()))
}

/// The script gets the path separately: no character of its name can become a command.
const AS_ADMIN: [&str; 3] = [
    "on run argv",
    "do shell script \"/bin/rm -rf \" & quoted form of (item 1 of argv) with administrator privileges",
    "end run",
];

/// Asks for the Mac's password, in the macOS dialog.
pub fn remove_as_admin(target: &Path) -> Result<(), Reason> {
    let mut script = Command::new("/usr/bin/osascript");
    for line in AS_ADMIN {
        script.args(["-e", line]);
    }
    let answer = script
        .arg(target)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| Reason::Refused)?;
    if answer.status.success() {
        return Ok(());
    }
    // -128: the dialog was closed without a password.
    Err(
        if String::from_utf8_lossy(&answer.stderr).contains("-128") {
            Reason::Cancelled
        } else {
            Reason::Refused
        },
    )
}

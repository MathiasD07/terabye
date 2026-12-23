//! The questions asked about a folder right before deleting it. When in doubt, it stays.

use std::fs::{self, File, TryLockError};
use std::path::{Component, Path};

use scan::mac::{Mac, folders, output, private_folder};
use scan::model::Kind;
use scan::{code, tools};

use crate::Reason;

/// Nothing stands in the way. The locks returned keep Cargo from building there during the deletion.
pub fn check(mac: &Mac, kind: Kind, target: &Path) -> Result<Vec<File>, Reason> {
    if mac.is_ignored(target)
        || !is_allowed(&mac.home, kind, target)
        || !code::is_still(kind, target)
        || holds_too_much(target)
    {
        return Err(Reason::Changed);
    }
    if is_busy(mac, kind, target) {
        return Err(Reason::Used);
    }
    if kind == Kind::RustBuild {
        locks(target).ok_or(Reason::Used)
    } else {
        Ok(Vec::new())
    }
}

/// A whole repository, or another disk mounted inside: never.
fn holds_too_much(target: &Path) -> bool {
    let mounted = |line: &str| {
        line.split_once(" on ").is_some_and(|(_, place)| {
            Path::new(place.rsplit_once(" (").map_or(place, |(path, _)| path)).starts_with(target)
        })
    };
    target.join(".git").exists() || output("/sbin/mount", &[]).lines().any(mounted)
}

/// The path is under `root`, deep enough, and no link leads elsewhere.
fn is_under(root: &Path, depth: usize, target: &Path) -> bool {
    let Ok(rest) = target.strip_prefix(root) else {
        return false;
    };
    let plain = rest
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    let same = || {
        let (real, root) = (fs::canonicalize(target).ok()?, fs::canonicalize(root).ok()?);
        // A Mac's disk ignores case.
        Some(
            real.to_string_lossy().to_lowercase()
                == root.join(rest).to_string_lossy().to_lowercase(),
        )
    };
    plain && rest.components().count() >= depth && same() == Some(true)
}

/// The only places where Terabye deletes.
fn is_allowed(home: &Path, kind: Kind, target: &Path) -> bool {
    let private =
        |name: &str| private_folder(name).is_some_and(|folder| is_under(&folder, 1, target));
    let is_folder = target.is_dir();
    let at_home = || {
        // A top-level folder, or `~/Library/Caches` as a whole, never goes in one block, except for a known cache.
        let library = target.starts_with(home.join("Library"));
        is_under(
            home,
            if library {
                3
            } else if is_folder && !tools::is_cache(home, target) {
                2
            } else {
                1
            },
            target,
        )
    };
    match kind {
        Kind::MacInstaller => {
            let name = target.file_name().unwrap_or_default().to_string_lossy();
            is_under(Path::new("/Applications"), 1, target)
                && name.starts_with("Install macOS")
                && name.ends_with(".app")
        }
        Kind::AppClones => private("X"),
        Kind::AppCache => at_home() || private("C"),
        Kind::AiCache => {
            at_home()
                || (target.starts_with("/private/tmp")
                    && is_under(Path::new("/private/tmp"), 3, target))
        }
        Kind::RustBuild
        | Kind::NodeModules
        | Kind::Vendor
        | Kind::Venv
        | Kind::WebBuild
        | Kind::CodeBuild => at_home() || is_in_far_worktree(home, target),
        _ => at_home(),
    }
}

/// Outside the home folder, only a worktree known to its repository counts.
fn is_in_far_worktree(home: &Path, target: &Path) -> bool {
    let root = target
        .ancestors()
        .skip(1)
        .find(|folder| folder.join(".git").exists());
    root.is_some_and(|root| code::is_known_worktree(home, root) && is_under(root, 1, target))
}

fn is_busy(mac: &Mac, kind: Kind, target: &Path) -> bool {
    let beside = |name: &str| {
        target
            .parent()
            .is_some_and(|parent| mac.is_used(&parent.join(name)))
    };
    let served = match kind {
        // A development server reads its build without naming it: it runs from `node_modules`.
        Kind::WebBuild => beside("node_modules"),
        Kind::Emulator => tools::is_running(target),
        // …/Devices/<device>/data/Containers/Bundle/Application/<install>
        Kind::SimulatorApps => target
            .ancestors()
            .nth(5)
            .is_none_or(|device| mac.is_used(device)),
        _ => false,
    };
    served || mac.is_used(target)
}

/// Takes Cargo's locks; nothing if a build holds one.
fn locks(target: &Path) -> Option<Vec<File>> {
    let profiles = folders(target).into_iter().flat_map(|(_, folder)| {
        [folder.clone()]
            .into_iter()
            .chain(folders(&folder).into_iter().map(|(_, below)| below))
    });
    let mut held = Vec::new();
    for folder in profiles {
        for name in [".cargo-lock", ".cargo-build-lock", ".cargo-artifact-lock"] {
            let Ok(lock) = File::open(folder.join(name)) else {
                continue;
            };
            match lock.try_lock() {
                Ok(()) => held.push(lock),
                Err(TryLockError::WouldBlock) => return None,
                Err(TryLockError::Error(_)) => {}
            }
        }
    }
    Some(held)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_home_or_top_level_folder_never_goes() {
        let home = tempfile::tempdir().expect("folder");
        let make = |path: &str| {
            let path = home.path().join(path);
            fs::create_dir_all(&path).expect("folder");
            path
        };
        let allowed = |path: &Path| is_allowed(home.path(), Kind::AppCache, path);
        assert!(!allowed(home.path()));
        assert!(!allowed(&make("Documents")));
        assert!(!allowed(&make("Library/Caches")));
        assert!(!allowed(Path::new("/")));
        assert!(!allowed(Path::new("/System/Library")));
        assert!(!allowed(&make("code/site").join("../../Documents")));
        assert!(allowed(&make("Library/Caches/app")));
        assert!(allowed(&make("code/target")));
    }

    #[test]
    fn a_link_leading_elsewhere_is_refused() {
        let home = tempfile::tempdir().expect("folder");
        let precious = home.path().join("Documents/photos");
        fs::create_dir_all(&precious).expect("folder");
        fs::create_dir_all(home.path().join("Library/Caches")).expect("folder");
        let link = home.path().join("Library/Caches/app");
        std::os::unix::fs::symlink(&precious, &link).expect("link");
        assert!(!is_allowed(home.path(), Kind::AppCache, &link));
        std::os::unix::fs::symlink(
            home.path().join("Documents"),
            home.path().join("Library/Caches/folder"),
        )
        .expect("link");
        assert!(!is_allowed(
            home.path(),
            Kind::AppCache,
            &home.path().join("Library/Caches/folder/photos")
        ));
    }

    #[test]
    fn an_installer_is_only_deleted_in_applications() {
        assert!(!is_allowed(
            Path::new("/Users/x"),
            Kind::MacInstaller,
            Path::new("/Applications/Safari.app")
        ));
        assert!(!is_allowed(
            Path::new("/Users/x"),
            Kind::MacInstaller,
            Path::new("/Applications")
        ));
    }
}

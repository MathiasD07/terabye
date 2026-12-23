//! Apps: their caches, the updates they keep, and what removed apps leave behind.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::mac::{Find, Mac, folders, private_folder};
use crate::model::{App, Kind, Level, Note};
use crate::tools;

/// The caches Electron and Chromium rebuild on their own, wherever they sit in an app's folders.
const WEB_CACHES: [&str; 17] = [
    "Cache",
    "Cache.noindex",
    "Code Cache",
    "Code Cache.noindex",
    "GPUCache",
    "CachedData",
    "DawnCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "GraphiteDawnCache",
    "GrShaderCache",
    "ShaderCache",
    "CacheStorage",
    "ScriptCache",
    "component_crx_cache",
    "extensions_crx_cache",
    "crx_cache",
];
/// Where an app puts the update it just downloaded.
const UPDATES: [&str; 2] = ["autoupdate", "Updates"];
/// macOS folders, or data, that look like app leftovers.
const NOT_LEFTOVERS: [&str; 6] = [
    "MobileSync",
    "CrashReporter",
    "FileProvider",
    "SyncServices",
    "AddressBook",
    "CloudDocs",
];
/// A smaller or more recently touched leftover is not worth the doubt.
const LEFTOVER: u64 = 100_000_000;
const LEFT: u32 = 30;

impl App {
    fn read(path: PathBuf) -> Option<Self> {
        let info = plist::Value::from_file(path.join("Contents/Info.plist")).ok()?;
        let id = info
            .as_dictionary()?
            .get("CFBundleIdentifier")?
            .as_string()?
            .to_owned();
        Some(Self {
            name: path.file_stem()?.to_string_lossy().into_owned(),
            id,
            path,
        })
    }

    pub fn is_open(&self, mac: &Mac) -> bool {
        mac.is_used(&self.path)
    }

    /// The first two words of the identifier: the vendor.
    fn maker(&self) -> String {
        maker(&self.id)
    }

    /// A settings or cache folder named after the app, or its identifier.
    fn owns(&self, folder: &str) -> bool {
        let (folder, name, id) = (
            folder.to_lowercase(),
            self.name.to_lowercase(),
            self.id.to_lowercase(),
        );
        folder == name
            || folder == id
            || folder.starts_with(&format!("{id}."))
            || id.ends_with(&format!(".{folder}"))
    }
}

fn maker(id: &str) -> String {
    id.split('.')
        .take(2)
        .collect::<Vec<_>>()
        .join(".")
        .to_lowercase()
}

fn installed(mac: &Mac) -> Vec<App> {
    let roots = [
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
        mac.at("Applications"),
    ];
    let mut apps = Vec::new();
    for (name, path) in roots.iter().flat_map(|root| folders(root)) {
        if name.ends_with(".app") {
            apps.extend(App::read(path));
        } else {
            apps.extend(
                folders(&path)
                    .into_iter()
                    .filter(|(name, _)| name.ends_with(".app"))
                    .filter_map(|(_, path)| App::read(path)),
            );
        }
    }
    apps
}

/// The web caches inside an app's folders, without entering a cache already found.
fn web_caches(folder: &Path, depth: usize) -> Vec<PathBuf> {
    folders(folder)
        .into_par_iter()
        .flat_map_iter(|(name, path)| match name.as_str() {
            name if WEB_CACHES.contains(&name) => vec![path],
            _ if depth > 0 => web_caches(&path, depth - 1),
            _ => Vec::new(),
        })
        .collect()
}

/// The name of the app that owns a folder; `Google/Chrome` also reads as "Google Chrome".
fn owner<'a>(apps: &'a [App], folder: &str) -> Option<&'a App> {
    apps.iter().find(|app| app.owns(folder))
}

/// Terabye does not clean itself while running.
fn is_mine(folder: &str) -> bool {
    folder == "terabye" || folder.starts_with("app.terabye.")
}

/// The folders to sort by app: a vendor's folder is opened when each of its apps has its own inside.
fn by_app(apps: &[App], root: &Path) -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    for (folder, path) in folders(root) {
        if folder.starts_with("com.apple.") || is_mine(&folder) || tools::claims(&path) {
            continue;
        }
        if let Some(app) = owner(apps, &folder) {
            found.push((app.name.clone(), path));
            continue;
        }
        let below: Vec<_> = folders(&path)
            .into_iter()
            .map(|(inner, path)| {
                (
                    owner(apps, &format!("{folder} {}", inner.replace('-', " ")))
                        .map(|app| app.name.clone()),
                    path,
                )
            })
            .collect();
        if below.iter().any(|(app, _)| app.is_some()) {
            found.extend(
                below
                    .into_iter()
                    .map(|(app, path)| (app.unwrap_or_else(|| folder.clone()), path)),
            );
        } else {
            found.push((folder.trim_end_matches(".app").to_owned(), path));
        }
    }
    found
}

pub fn find(mac: &Mac) -> Vec<Find> {
    let apps = installed(mac);
    let mut caches: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    let mut finds = Vec::new();
    for (name, path) in by_app(&apps, &mac.at("Library/Caches")) {
        // Squirrel and electron-updater keep the last downloaded update there.
        let folder = path.file_name().unwrap_or_default().to_string_lossy();
        if let Some(app) = folder
            .strip_suffix(".ShipIt")
            .or_else(|| folder.strip_suffix("-updater"))
        {
            finds.push(
                Find::new(
                    Kind::AppUpdate,
                    owner(&apps, app).map_or(app, |app| &app.name),
                    path.clone(),
                )
                .level(Level::Check),
            );
        } else {
            caches.entry(name).or_default().push(path);
        }
    }
    // The cache macOS gives each program, outside the home folder.
    if let Some(private) = private_folder("C") {
        for (name, path) in by_app(&apps, &private) {
            caches.entry(name).or_default().push(path);
        }
    }
    for (name, path) in by_app(&apps, &mac.at("Library/Application Support")) {
        let updates: Vec<PathBuf> = UPDATES
            .iter()
            .map(|folder| path.join(folder))
            .filter(|path| path.is_dir())
            .collect();
        if !updates.is_empty() {
            finds.push(Find::many(Kind::AppUpdate, name.clone(), updates).level(Level::Check));
        }
        let found = web_caches(&path, 4);
        if !found.is_empty() {
            caches.entry(name).or_default().extend(found);
        }
    }
    // The cache folder of command-line tools: everything there can be rebuilt, sometimes with a large download.
    let tools = folders(&mac.at(".cache"))
        .into_iter()
        .filter(|(_, path)| !tools::claims(path));
    finds.extend(
        tools.map(|(name, path)| Find::new(Kind::AppCache, name, path).level(Level::Check)),
    );
    finds.extend(
        caches
            .into_iter()
            .map(|(name, targets)| Find::many(Kind::AppCache, name, targets)),
    );
    finds.extend(clones(&apps));
    for find in &mut finds {
        find.owner = apps.iter().find(|app| app.name == find.name).cloned();
        match &find.owner {
            Some(app) if app.is_open(mac) => find.notes.push(Note::Open {
                app: app.name.clone(),
            }),
            Some(_) => {}
            // A tool without an app keeps the cache it is using.
            None => find.targets.retain(|target| !mac.is_used(target)),
        }
    }
    finds.extend(leftovers(mac, &apps));
    finds
}

/// The copies Chrome and its cousins leave at each update: huge in Finder, far less on disk.
fn clones(apps: &[App]) -> Vec<Find> {
    let Some(private) = private_folder("X") else {
        return Vec::new();
    };
    folders(&private)
        .into_iter()
        .filter_map(|(name, path)| {
            let id = name.strip_suffix(".code_sign_clone")?;
            Some(Find::new(
                Kind::AppClones,
                owner(apps, id).map_or(id, |app| &app.name),
                path,
            ))
        })
        .collect()
}

/// A large folder whose name and vendor match no installed app, and that nothing touches anymore.
fn leftovers(mac: &Mac, apps: &[App]) -> Vec<Find> {
    let known = |folder: &str| {
        let lower = folder.to_lowercase();
        let dotted = folder.matches('.').count() >= 2;
        let tool = mac.at(&format!(".{lower}")).exists();
        tool || apps.iter().any(|app| {
            app.owns(folder)
                || (dotted && app.maker() == maker(folder))
                || app.name.to_lowercase().contains(&lower)
                || app.id.to_lowercase().contains(&lower)
        })
    };
    ["Library/Application Support", "Library/Containers"]
        .iter()
        .flat_map(|root| folders(&mac.at(root)))
        .filter(|(folder, path)| {
            !folder.starts_with("com.apple.")
                && !NOT_LEFTOVERS.contains(&folder.as_str())
                && !known(folder)
                && !mac.is_used(path)
        })
        .map(|(folder, path)| {
            let mut find = Find::new(Kind::AppLeftover, folder, path)
                .level(Level::Check)
                .trash();
            (find.min, find.min_idle) = (LEFTOVER, LEFT);
            find
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn app(name: &str, id: &str) -> App {
        App {
            name: name.into(),
            id: id.into(),
            path: PathBuf::from("/Applications").join(name),
        }
    }

    fn mac(folders: &[&str]) -> (tempfile::TempDir, Mac) {
        let dir = tempfile::tempdir().expect("folder");
        for folder in folders {
            fs::create_dir_all(dir.path().join(folder)).expect("folder");
        }
        let mut mac = Mac::new(dir.path().to_path_buf(), Vec::new());
        mac.processes.clear();
        (dir, mac)
    }

    #[test]
    fn a_folder_is_sorted_by_app_name_identifier_or_vendor() {
        let apps = [
            app("Google Chrome", "com.google.Chrome"),
            app("Slack", "com.tinyspeck.slackmacgap"),
        ];
        let (dir, _mac) = mac(&[
            "Google/Chrome",
            "com.tinyspeck.slackmacgap",
            "com.apple.Safari",
            "unknown/inside",
        ]);
        let mut found: Vec<_> = by_app(&apps, dir.path())
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        found.sort();
        assert_eq!(found, ["Google Chrome", "Slack", "unknown"]);
    }

    #[test]
    fn a_leftover_belongs_to_no_installed_app_vendor_or_tool() {
        let root = "Library/Application Support";
        let folders = [
            "Slack",
            "com.tinyspeck.other",
            "com.apple.thing",
            "MobileSync",
            "tool",
            "BlueStacks",
        ]
        .map(|name| format!("{root}/{name}"));
        let mut all: Vec<&str> = folders.iter().map(String::as_str).collect();
        all.push(".tool");
        let (_dir, mac) = mac(&all);
        let found = leftovers(&mac, &[app("Slack", "com.tinyspeck.slackmacgap")]);
        assert_eq!(
            found
                .iter()
                .map(|find| find.name.as_str())
                .collect::<Vec<_>>(),
            ["BlueStacks"]
        );
        assert!(
            found
                .iter()
                .all(|find| find.min_idle == LEFT && find.level == Level::Check)
        );
    }

    #[test]
    fn the_caches_of_an_electron_app_are_found_without_touching_the_rest() {
        let (dir, _mac) = mac(&[
            "App/Cache/Cache_Data",
            "App/Partitions/x/Code Cache",
            "App/Local Storage",
            "App/IndexedDB",
        ]);
        let mut found = web_caches(&dir.path().join("App"), 4);
        found.sort();
        assert_eq!(
            found,
            ["App/Cache", "App/Partitions/x/Code Cache"].map(|path| dir.path().join(path))
        );
    }
}

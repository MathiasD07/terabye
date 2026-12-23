//! Caches and leftovers of development tools, each at its known place.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::mac::{Find, Mac, folders};
use crate::model::{Kind, Level, Note};

/// Go stores its modules read-only.
pub const GO_MODULES: &str = "go/pkg/mod";
/// Maven also keeps there what was only built on this Mac.
const MAVEN: &str = "Maven";

/// Displayed name, kind, folders that make up a single item.
const CACHES: [(&str, Kind, &[&str]); 27] = [
    (
        "Cargo",
        Kind::CargoRegistry,
        &[".cargo/registry", ".cargo/git"],
    ),
    ("npm", Kind::NodeCache, &[".npm/_cacache", ".npm/_npx"]),
    (
        "pnpm",
        Kind::NodeCache,
        &["Library/pnpm/store", "Library/Caches/pnpm", ".pnpm-store"],
    ),
    (
        "Yarn",
        Kind::NodeCache,
        &["Library/Caches/Yarn", ".yarn/berry/cache"],
    ),
    ("Bun", Kind::NodeCache, &[".bun/install/cache"]),
    ("node-gyp", Kind::NodeCache, &["Library/Caches/node-gyp"]),
    (
        "Playwright",
        Kind::TestBrowsers,
        &[
            "Library/Caches/ms-playwright",
            "Library/Caches/ms-playwright-go",
        ],
    ),
    ("Puppeteer", Kind::TestBrowsers, &[".cache/puppeteer"]),
    ("Cypress", Kind::TestBrowsers, &["Library/Caches/Cypress"]),
    (
        "Composer",
        Kind::ComposerCache,
        &["Library/Caches/composer", ".composer/cache"],
    ),
    ("pip", Kind::PipCache, &["Library/Caches/pip", ".cache/pip"]),
    ("uv", Kind::PipCache, &[".cache/uv", "Library/Caches/uv"]),
    ("Poetry", Kind::PipCache, &["Library/Caches/pypoetry"]),
    (
        "Gradle",
        Kind::GradleCache,
        &[".gradle/caches", ".gradle/wrapper/dists"],
    ),
    (
        "Go",
        Kind::CodeCache,
        &["Library/Caches/go-build", GO_MODULES],
    ),
    (MAVEN, Kind::CodeCache, &[".m2/repository"]),
    (
        "Swift",
        Kind::CodeCache,
        &["Library/Caches/org.swift.swiftpm"],
    ),
    ("CocoaPods", Kind::CodeCache, &["Library/Caches/CocoaPods"]),
    (".NET", Kind::CodeCache, &[".nuget/packages"]),
    ("Dart", Kind::CodeCache, &[".pub-cache/hosted"]),
    ("Hex", Kind::CodeCache, &[".hex/packages"]),
    (
        "sccache",
        Kind::CodeCache,
        &["Library/Caches/Mozilla.sccache"],
    ),
    (
        "ccache",
        Kind::CodeCache,
        &["Library/Caches/ccache", ".ccache"],
    ),
    ("Deno", Kind::NodeCache, &["Library/Caches/deno"]),
    ("Codex", Kind::AiCache, &[".codex/cache"]),
    ("Homebrew", Kind::AppCache, &["Library/Caches/Homebrew"]),
    (
        "Electron",
        Kind::AppCache,
        &["Library/Caches/electron", "Library/Caches/electron-builder"],
    ),
];

/// AI models have their own line.
const MODELS: [&str; 2] = [".cache/huggingface", ".cache/lm-studio"];

/// The cache folders already sorted here: apps must not claim them again.
pub fn claims(folder: &Path) -> bool {
    CACHES
        .iter()
        .flat_map(|(_, _, paths)| paths.iter())
        .chain(&MODELS)
        .any(|path| folder.ends_with(path))
        || is_npm(folder)
}

/// A known cache, at its exact place.
pub fn is_cache(home: &Path, folder: &Path) -> bool {
    CACHES
        .iter()
        .flat_map(|(_, _, paths)| paths.iter())
        .any(|path| folder == home.join(path))
}

/// An npm cache placed somewhere other than `~/.npm`.
fn is_npm(folder: &Path) -> bool {
    folder.join("_cacache").is_dir()
}

pub fn find(mac: &Mac) -> Vec<Find> {
    let mut finds: Vec<Find> = CACHES
        .iter()
        .map(|(name, kind, paths)| {
            let targets = paths
                .iter()
                .map(|path| mac.at(path))
                .filter(|path| path.exists())
                .collect();
            let level = if *name == MAVEN {
                Level::Check
            } else {
                Level::Safe
            };
            Find::many(*kind, *name, targets).level(level)
        })
        .collect();
    finds.extend(
        folders(&mac.at("Library/Caches"))
            .into_iter()
            .filter(|(_, path)| is_npm(path))
            .map(|(name, path)| Find::new(Kind::NodeCache, name, path)),
    );
    finds.extend(toolchains(mac));
    finds.extend(assistants(mac));
    finds.extend(models(mac));
    finds.extend(xcode(mac));
    finds.extend(android(mac));
    finds.extend(system(mac));
    // A tool running from a cache keeps its own; the rest can go.
    for find in &mut finds {
        find.targets.retain(|target| !mac.is_used(target));
    }
    finds
}

/// The Rust versions that are neither the default nor asked for by a folder.
fn toolchains(mac: &Mac) -> Vec<Find> {
    let settings = fs::read_to_string(mac.at(".rustup/settings.toml")).unwrap_or_default();
    folders(&mac.at(".rustup/toolchains"))
        .into_iter()
        .filter(|(name, path)| !settings.contains(&format!("\"{name}\"")) && !mac.is_used(path))
        .map(|(name, path)| {
            // Without this file, Rustup would think the version is still up to date.
            let hash = mac.at(".rustup/update-hashes").join(&name);
            let targets = [Some(path), hash.is_file().then_some(hash)]
                .into_iter()
                .flatten()
                .collect();
            Find::many(Kind::RustToolchain, name, targets).level(Level::Check)
        })
        .collect()
}

/// Coding assistants: what they leave behind, and their conversations.
fn assistants(mac: &Mac) -> Vec<Find> {
    let history = |name: &str, paths: &[&str]| {
        Find::many(
            Kind::AiHistory,
            name,
            paths
                .iter()
                .map(|path| mac.at(path))
                .filter(|path| path.exists())
                .collect(),
        )
        .level(Level::Careful)
        .trash()
    };
    vec![
        Find::many(
            Kind::AiCache,
            "Claude Code",
            [
                old_versions(mac),
                old_sessions(mac, Path::new("/private/tmp")),
            ]
            .concat(),
        ),
        history("Claude Code", &[".claude/projects"]),
        history("Codex", &[".codex/sessions", ".codex/archived_sessions"]),
    ]
}

/// The Claude Code versions that are neither the latest nor in use.
fn old_versions(mac: &Mac) -> Vec<PathBuf> {
    let current = fs::canonicalize(mac.at(".local/bin/claude")).ok();
    let number = |path: &Path| -> Vec<u32> {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .split('.')
            .filter_map(|part| part.parse().ok())
            .collect()
    };
    let mut versions: Vec<PathBuf> = fs::read_dir(mac.at(".local/share/claude/versions"))
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    versions.sort_by_key(|path| number(path));
    versions.pop();
    versions
        .into_iter()
        .filter(|path| Some(path) != current.as_ref() && !mac.is_used(path))
        .collect()
}

/// The temporary session folders nothing has touched for two days.
fn old_sessions(mac: &Mac, temporary: &Path) -> Vec<PathBuf> {
    folders(temporary)
        .into_iter()
        .filter(|(name, _)| name.starts_with("claude-"))
        .flat_map(|(_, user)| folders(&user))
        .flat_map(|(_, project)| folders(&project))
        .map(|(_, session)| session)
        .filter(|session| {
            !mac.is_used(session) && mac.days_since(crate::weight::weigh(session).modified) >= 2
        })
        .collect()
}

/// Downloaded AI models. Ollama stores each model in pieces: a piece another model also uses stays.
fn models(mac: &Mac) -> Vec<Find> {
    let store = mac.at(".ollama/models");
    let all: Vec<(PathBuf, Vec<PathBuf>)> = manifests(&store.join("manifests"))
        .into_iter()
        .map(|manifest| (manifest.clone(), blobs(&manifest, &store)))
        .collect();
    let mut finds: Vec<Find> = all
        .iter()
        .map(|(manifest, mine)| {
            let elsewhere = |blob: &PathBuf| {
                all.iter()
                    .any(|(other, blobs)| other != manifest && blobs.contains(blob))
            };
            let own = mine.iter().filter(|blob| !elsewhere(blob)).cloned();
            let targets = [manifest.clone()].into_iter().chain(own).collect();
            let tag = manifest
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let name = manifest
                .parent()
                .and_then(Path::file_name)
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            Find::many(Kind::AiModel, format!("{name}:{tag}"), targets).level(Level::Check)
        })
        .collect();
    let hub = mac.at(".cache/huggingface/hub");
    finds.extend(folders(&hub).into_iter().filter_map(|(name, path)| {
        Some(
            Find::new(
                Kind::AiModel,
                name.strip_prefix("models--")?.replace("--", "/"),
                path,
            )
            .level(Level::Check),
        )
    }));
    let studio = [".lmstudio/models", ".cache/lm-studio/models"];
    finds.extend(
        studio
            .iter()
            .flat_map(|path| folders(&mac.at(path)))
            .flat_map(|(_, maker)| folders(&maker))
            .map(|(name, path)| Find::new(Kind::AiModel, name, path).level(Level::Check)),
    );
    finds
}

fn manifests(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .flat_map(|entry| {
            if entry.path().is_dir() {
                manifests(&entry.path())
            } else {
                vec![entry.path()]
            }
        })
        .collect()
}

fn blobs(manifest: &Path, store: &Path) -> Vec<PathBuf> {
    let read = || -> Option<serde_json::Value> {
        serde_json::from_str(&fs::read_to_string(manifest).ok()?).ok()
    };
    let Some(json) = read() else {
        return Vec::new();
    };
    let layers = json
        .get("layers")
        .and_then(|layers| layers.as_array())
        .into_iter()
        .flatten();
    layers
        .chain(json.get("config"))
        .filter_map(|layer| {
            Some(
                store
                    .join("blobs")
                    .join(layer.get("digest")?.as_str()?.replace(':', "-")),
            )
        })
        .collect()
}

fn xcode(mac: &Mac) -> Vec<Find> {
    let developer = mac.at("Library/Developer");
    let derived = folders(&developer.join("Xcode/DerivedData"))
        .into_iter()
        .map(|(name, path)| {
            // Xcode adds a code after the project name.
            let label = name
                .rsplit_once('-')
                .map_or(name.as_str(), |(project, _)| project)
                .to_owned();
            Find::new(Kind::DerivedData, label, path)
        });
    let support = [
        "iOS DeviceSupport",
        "watchOS DeviceSupport",
        "tvOS DeviceSupport",
    ]
    .iter()
    .flat_map(|folder| folders(&developer.join("Xcode").join(folder)))
    .map(|(name, path)| Find::new(Kind::DeviceSupport, name, path).level(Level::Check));
    let devices = folders(&developer.join("CoreSimulator/Devices"));
    let simulators = devices.iter().map(|(id, path)| {
        Find::new(
            Kind::Simulator,
            device_name(path).unwrap_or_else(|| id.clone()),
            path.clone(),
        )
        .level(Level::Check)
    });
    let old = abandoned(devices.iter().map(|(_, path)| path.as_path()));
    let count = old.len();
    let installs = (count > 0).then(|| {
        Find::many(Kind::SimulatorApps, "iOS Simulator", old)
            .level(Level::Check)
            .note(Note::Orphans { count })
    });
    derived
        .chain(support)
        .chain(simulators)
        .chain(installs)
        .collect()
}

fn device_name(device: &Path) -> Option<String> {
    plist::Value::from_file(device.join("device.plist"))
        .ok()?
        .as_dictionary()?
        .get("name")?
        .as_string()
        .map(str::to_owned)
}

/// A reinstalled app leaves its old folder in the simulator: only the newest is still in use.
fn abandoned<'a>(devices: impl Iterator<Item = &'a Path>) -> Vec<PathBuf> {
    let mut old = Vec::new();
    for device in devices {
        let mut installs: Vec<(String, std::time::SystemTime, PathBuf)> =
            folders(&device.join("data/Containers/Bundle/Application"))
                .into_iter()
                .filter_map(|(_, path)| {
                    let owner = plist::Value::from_file(
                        path.join(".com.apple.mobile_container_manager.metadata.plist"),
                    )
                    .ok()?;
                    let owner = owner
                        .as_dictionary()?
                        .get("MCMMetadataIdentifier")?
                        .as_string()?
                        .to_owned();
                    Some((owner, fs::metadata(&path).ok()?.modified().ok()?, path))
                })
                .collect();
        installs.sort_by_key(|(_, moment, _)| std::cmp::Reverse(*moment));
        let mut seen = HashSet::new();
        old.extend(
            installs
                .into_iter()
                .filter(|(owner, _, _)| !seen.insert(owner.clone()))
                .map(|(_, _, path)| path),
        );
    }
    old
}

fn android(mac: &Mac) -> Vec<Find> {
    let emulators = folders(&mac.at(".android/avd"))
        .into_iter()
        .filter_map(|(name, path)| {
            let name = name.strip_suffix(".avd")?;
            // Android Studio keeps the emulator's record next to its folder.
            let card = mac.at(".android/avd").join(format!("{name}.ini"));
            let running = is_running(&path);
            let targets = [Some(path), card.is_file().then_some(card)]
                .into_iter()
                .flatten()
                .collect();
            let find = Find::many(Kind::Emulator, name.replace('_', " "), targets)
                .level(Level::Check)
                .trash();
            Some(if running {
                find.note(Note::Running { by: None })
            } else {
                find
            })
        });
    let images = folders(&mac.at("Library/Android/sdk/system-images"))
        .into_iter()
        .map(|(name, path)| {
            Find::new(Kind::Emulator, name, path)
                .level(Level::Check)
                .trash()
        });
    emulators.chain(images).collect()
}

/// A running emulator puts locks in its folder.
pub fn is_running(emulator: &Path) -> bool {
    emulator.join("hardware-qemu.ini.lock").exists() || emulator.join("multiinstance.lock").exists()
}

fn system(mac: &Mac) -> Vec<Find> {
    let installers = folders(Path::new("/Applications"))
        .into_iter()
        .filter(|(name, _)| name.starts_with("Install macOS"))
        .map(|(name, path)| {
            let mut find = Find::new(
                Kind::MacInstaller,
                name.trim_start_matches("Install ").trim_end_matches(".app"),
                path,
            );
            find.removal = crate::model::Removal::Admin;
            find
        });
    let crashes = fs::read_dir(&mac.home)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "hprof")
        })
        .map(|path| {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            Find::new(Kind::CrashReport, name, path)
                .level(Level::Check)
                .trash()
        });
    let folder = mac.at("Library/Logs");
    let mut logs = Find::many(Kind::MacLogs, "macOS", inside(&folder));
    logs.shown = Some(folder);
    installers.chain(crashes).chain([logs]).collect()
}

/// What a folder contains when macOS forbids deleting the folder itself.
fn inside(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mac(files: &[(&str, &str)]) -> (tempfile::TempDir, Mac) {
        let dir = tempfile::tempdir().expect("folder");
        for (file, text) in files {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            fs::write(path, text).expect("file");
        }
        let mut mac = Mac::new(dir.path().to_path_buf(), Vec::new());
        mac.processes.clear();
        (dir, mac)
    }

    #[test]
    fn keeps_the_default_rust_version_and_those_a_folder_asks_for() {
        let settings = "default_toolchain = \"stable-x\"\n[overrides]\n\"/code\" = \"1.90-x\"\n";
        let (_dir, mac) = mac(&[
            (".rustup/settings.toml", settings),
            (".rustup/toolchains/stable-x/one", ""),
            (".rustup/toolchains/1.90-x/one", ""),
            (".rustup/toolchains/1.80-x/one", ""),
        ]);
        assert_eq!(
            toolchains(&mac)
                .iter()
                .map(|find| find.name.as_str())
                .collect::<Vec<_>>(),
            ["1.80-x"]
        );
    }

    #[test]
    fn keeps_the_latest_claude_code_version_and_the_running_one() {
        let folder = ".local/share/claude/versions";
        let (dir, mut mac) = mac(&["2.1.9", "2.1.10", "2.1.11"]
            .map(|version| (format!("{folder}/{version}"), ""))
            .each_ref()
            .map(|(path, text)| (path.as_str(), *text)));
        assert_eq!(
            old_versions(&mac),
            ["2.1.9", "2.1.10"].map(|version| dir.path().join(folder).join(version))
        );
        mac.processes = vec![dir.path().join(folder).join("2.1.9").display().to_string()];
        assert_eq!(old_versions(&mac), [dir.path().join(folder).join("2.1.10")]);
    }

    #[test]
    fn an_ollama_model_is_read_from_its_manifest() {
        let manifest = r#"{"config":{"digest":"sha256:cc"},"layers":[{"digest":"sha256:aa"},{"digest":"sha256:bb"}]}"#;
        let (dir, mac) = mac(&[(
            ".ollama/models/manifests/registry/library/mistral/7b",
            manifest,
        )]);
        let found = models(&mac);
        assert_eq!(
            found
                .iter()
                .map(|find| find.name.as_str())
                .collect::<Vec<_>>(),
            ["mistral:7b"]
        );
        let blob = |name: &str| dir.path().join(".ollama/models/blobs").join(name);
        let manifest = dir
            .path()
            .join(".ollama/models/manifests/registry/library/mistral/7b");
        assert_eq!(
            found[0].targets,
            [
                manifest,
                blob("sha256-aa"),
                blob("sha256-bb"),
                blob("sha256-cc")
            ]
        );
    }

    #[test]
    fn a_piece_shared_by_two_ollama_models_stays() {
        let layers = |own: &str| {
            format!(r#"{{"layers":[{{"digest":"sha256:commun"}},{{"digest":"sha256:{own}"}}]}}"#)
        };
        let (small, large) = (layers("small"), layers("large"));
        let folder = ".ollama/models/manifests/registry/library/llama";
        let (dir, mac) = mac(&[
            (&format!("{folder}/1b"), &small),
            (&format!("{folder}/8b"), &large),
        ]);
        let shared = dir.path().join(".ollama/models/blobs/sha256-shared-build");
        let found = models(&mac);
        assert_eq!(found.len(), 2);
        assert!(
            found
                .iter()
                .all(|find| find.targets.len() == 2 && !find.targets.contains(&shared))
        );
    }

    #[test]
    fn in_a_simulator_only_the_last_install_of_an_app_is_used() {
        let metadata = |id: &str| {
            format!(
                "<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>MCMMetadataIdentifier</key><string>{id}</string></dict></plist>"
            )
        };
        let (notes, other) = (metadata("app.notes"), metadata("app.other"));
        let file = |install: &str| {
            format!(
                "d/data/Containers/Bundle/Application/{install}/.com.apple.mobile_container_manager.metadata.plist"
            )
        };
        let (first, second, third) = (file("1"), file("2"), file("3"));
        let (dir, _mac) = mac(&[(&first, &notes), (&second, &notes), (&third, &other)]);
        let install = |name: &str| {
            dir.path()
                .join("d/data/Containers/Bundle/Application")
                .join(name)
        };
        let long_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        fs::File::open(install("1"))
            .and_then(|folder| folder.set_modified(long_ago))
            .expect("date");
        assert_eq!(
            abandoned([dir.path().join("d").as_path()].into_iter()),
            [install("1")]
        );
    }
}

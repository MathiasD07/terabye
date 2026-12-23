//! New versions, taken from the public releases on GitHub and signed with the project's own key.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use auto::agent::is_settled;
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::commands::home;

#[derive(Serialize)]
pub struct Newer {
    version: String,
}

/// The version published after this one. A development build never looks.
async fn find(app: &AppHandle) -> Result<Option<Update>, String> {
    if cfg!(debug_assertions) {
        return Ok(None);
    }
    let updater = app.updater().map_err(|error| error.to_string())?;
    updater.check().await.map_err(|error| error.to_string())
}

#[tauri::command]
pub fn version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
pub async fn find_update(app: AppHandle) -> Result<Option<Newer>, String> {
    let update = find(&app).await?;
    Ok(update.map(|update| Newer {
        version: update.version,
    }))
}

/// Downloads the new version, checks its signature, puts it in place and opens it. The screen knows the words `moved` and `busy`.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    if !is_settled(&program) {
        return Err("moved".into());
    }
    let _lock = clean::lock(&home()?).ok_or("busy")?;
    let update = find(&app).await?.ok_or("No new version")?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|error| error.to_string())?;
    reopen(app)
}

/// Closes the app and opens it again. macOS only applies a new permission to an app it opens itself.
#[tauri::command]
pub fn reopen(app: AppHandle) -> Result<(), String> {
    let Some(bundle) = bundle() else {
        app.restart()
    };
    // Opened once this one is gone, otherwise two icons show in the Dock.
    Command::new("/bin/sh")
        .args([
            "-c",
            r#"while kill -0 "$1" 2>/dev/null; do sleep 0.2; done; exec /usr/bin/open "$2""#,
            "reopen",
        ])
        .arg(std::process::id().to_string())
        .arg(bundle)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
    app.exit(0);
    Ok(())
}

/// The `.app` this program lives in; none during development.
pub fn bundle() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    program
        .ancestors()
        .find(|folder| {
            folder
                .extension()
                .is_some_and(|extension| extension == "app")
        })
        .map(PathBuf::from)
}

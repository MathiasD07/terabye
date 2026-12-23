#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod notices;
mod updates;

use auto::agent::ARGUMENT;
use auto::settings::Settings;
use auto::words::summary;

fn main() {
    if std::env::args().nth(1).as_deref() == Some(ARGUMENT) {
        // Woken by macOS with nobody watching: the next run will try again.
        if let Ok(home) = commands::home()
            && let Ok(freed) = auto::tick(&home)
            && !freed.is_empty()
        {
            let (title, text) = summary(&freed, Settings::read(&home).language.as_deref());
            notices::send(&title, &text);
        }
        return;
    }
    // The app may have moved since: the wake-up follows. A refusal will show when a rule is turned on.
    let _ = commands::home().and_then(|home| commands::wake(&home, &Settings::read(&home)));
    let _listener = notices::listen();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(commands::Session::default())
        .invoke_handler(tauri::generate_handler![
            commands::disk,
            commands::reads_all,
            commands::open_access,
            updates::reopen,
            updates::version,
            updates::find_update,
            updates::install_update,
            commands::scan,
            commands::stop_scan,
            commands::reveal,
            commands::open_trash,
            commands::history,
            commands::clean,
            commands::quit,
            commands::rules,
            commands::save_rule,
            commands::save_language,
            notices::watch_notices,
            commands::ignored,
            commands::save_ignored,
            commands::pick_folder,
        ])
        .run(tauri::generate_context!())
        .expect("Terabye could not start");
}

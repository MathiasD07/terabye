//! Asks an app to quit, like ⌘Q. Never by force: it may have work to save.

use std::thread::sleep;
use std::time::{Duration, Instant};

use objc2_app_kit::NSRunningApplication;
use objc2_foundation::NSString;
use scan::calls::programs;
use scan::model::App;

const PAUSE: Duration = Duration::from_millis(200);

/// True once the app is closed; false if it is still there after `patience`.
pub fn quit(app: &App, patience: Duration) -> bool {
    let running =
        NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(&app.id));
    for running in running.to_vec() {
        running.terminate();
    }
    let inside = format!("{}/", app.path.display());
    let start = Instant::now();
    while programs()
        .iter()
        .any(|program| program.starts_with(&inside))
    {
        if start.elapsed() > patience {
            return false;
        }
        sleep(PAUSE);
    }
    true
}

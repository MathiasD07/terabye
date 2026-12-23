//! Terabye's engine: finds what fills the disk. It only reads.

mod apps;
pub mod calls;
pub mod code;
pub mod docker;
mod folder;
pub mod mac;
pub mod model;
pub mod tools;
pub mod weight;

use rayon::prelude::*;
use serde::Serialize;

use mac::{Find, Mac};
use model::{Item, Project};

/// What the scan brings back, as it goes.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Found {
    Items(Vec<Item>),
    Projects(Vec<Project>),
    Done,
}

/// Scans the Mac and returns each item as soon as it is weighed.
pub fn scan(mac: &Mac, found: &(dyn Fn(Found) + Sync)) {
    std::thread::scope(|scope| {
        // Docker takes a second to count: it answers while projects are being searched.
        let docker = scope.spawn(|| docker::ask(mac));
        let code = code::explore(mac);
        found(Found::Projects(code.projects.clone()));
        let (tools, apps) = rayon::join(|| tools::find(mac), || apps::find(mac));
        if let Ok(Some(usage)) = docker.join() {
            found(Found::Items(docker::items(usage, &code.projects)));
        }
        let finds: Vec<Find> = code.finds.into_iter().chain(tools).chain(apps).collect();
        finds.into_par_iter().for_each(|find| {
            if !(mac.stopped)()
                && let Some(item) = find.weigh(mac)
            {
                found(Found::Items(vec![item]));
            }
        });
    });
    found(Found::Done);
}

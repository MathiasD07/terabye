//! Debugging tool: scans the Mac and prints what was found, without the interface. With `json`, exactly what the screen receives.
use std::sync::Mutex;
use std::time::Instant;

use scan::Found;
use scan::mac::Mac;

fn main() {
    let start = Instant::now();
    let mac = Mac::new(std::env::home_dir().expect("home folder"), Vec::new());
    if std::env::args().nth(1).as_deref() == Some("json") {
        scan::scan(&mac, &|found| {
            println!("{}", serde_json::to_string(&found).expect("json"))
        });
        return;
    }
    let (items, projects) = (Mutex::new(Vec::new()), Mutex::new(Vec::new()));
    scan::scan(&mac, &|found| match found {
        Found::Items(found) => items.lock().expect("list").extend(found),
        Found::Projects(found) => projects.lock().expect("list").extend(found),
        Found::Done => {}
    });
    let mut items = items.into_inner().expect("list");
    items.sort_by_key(|item| std::cmp::Reverse(item.bytes));
    println!(
        "{} items, {:.1} GB, in {} ms",
        items.len(),
        items.iter().map(|item| item.bytes).sum::<u64>() as f64 / 1e9,
        start.elapsed().as_millis()
    );
    for item in &items {
        let days = item.idle.map_or("?".to_owned(), |days| days.to_string());
        println!(
            "{:>7.2} GB  {:<8} {:<14} {days:>4}d {}  {}  {:?} {:?}",
            item.bytes as f64 / 1e9,
            format!("{:?}", item.level),
            format!("{:?}", item.kind),
            item.name,
            item.path,
            item.project,
            item.notes
        );
    }
    for project in projects.into_inner().expect("list") {
        println!(
            "project {} idle {}d unpushed {} worktrees {}",
            project.id, project.idle, project.unpushed, project.worktrees
        );
    }
}

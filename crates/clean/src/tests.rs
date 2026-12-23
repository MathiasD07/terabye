use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

use scan::mac::{Find, Mac};
use scan::model::{App, Item, Kind, Level, Place};
use tempfile::TempDir;

use crate::{Cleaner, Reason, Step};

/// A fake home folder; each file created weighs 4 MB.
struct Home {
    dir: TempDir,
    processes: RefCell<Vec<String>>,
    confirmed: Vec<String>,
    definitive: bool,
}

impl Home {
    fn with(files: &[&str]) -> Self {
        let dir = tempfile::tempdir().expect("folder");
        for file in files {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            fs::write(path, vec![7_u8; 4 << 20]).expect("file");
        }
        Self {
            dir,
            processes: RefCell::default(),
            confirmed: Vec::new(),
            definitive: false,
        }
    }

    fn at(&self, path: &str) -> PathBuf {
        self.dir.path().join(path)
    }

    fn mac(&self) -> Mac {
        let mut mac = Mac::new(self.dir.path().to_path_buf(), Vec::new());
        mac.processes = self.processes.borrow().clone();
        mac
    }

    fn item(&self, kind: Kind, targets: &[&str]) -> Item {
        let mut find = Find::many(
            kind,
            "trial",
            targets.iter().map(|target| self.at(target)).collect(),
        );
        find.min = 0;
        find.weigh(&self.mac()).expect("item")
    }

    fn clean(&self, items: &[Item]) -> Vec<Step> {
        let trash = |path: &Path| {
            let place = self.at("trash").join(path.file_name()?);
            fs::create_dir_all(place.parent()?).ok()?;
            fs::rename(path, &place).ok()?;
            Some(place)
        };
        let cleaner = Cleaner {
            look: &|| self.mac(),
            confirmed: self.confirmed.iter().cloned().collect(),
            definitive: self.definitive,
            trash: &trash,
        };
        let mut steps = Vec::new();
        cleaner.clean(items, &mut |_, step| steps.push(step));
        steps
    }
}

fn kept(steps: &[Step]) -> Vec<Option<Reason>> {
    steps.iter().map(|step| step.kept).collect()
}

const FILE: u64 = 4 << 20;

#[test]
fn deletes_what_is_recreated_and_nothing_next_to_it() {
    let home = Home::with(&[
        "code/app/target/.rustc_info.json",
        "code/app/target/debug/app",
        "code/app/src/main.rs",
    ]);
    let steps = home.clean(&[home.item(Kind::RustBuild, &["code/app/target"])]);
    assert_eq!((steps[0].bytes, steps[0].kept), (FILE * 2, None));
    assert!(!home.at("code/app/target").exists());
    assert!(home.at("code/app/src/main.rs").exists());
}

#[test]
fn does_not_follow_a_link_inside_what_it_deletes() {
    let home = Home::with(&[
        "code/site/node_modules/package/index.js",
        "code/shared/precious",
    ]);
    std::os::unix::fs::symlink(
        home.at("code/shared"),
        home.at("code/site/node_modules/shared"),
    )
    .expect("link");
    assert_eq!(
        kept(&home.clean(&[home.item(Kind::NodeModules, &["code/site/node_modules"])])),
        [None]
    );
    assert!(!home.at("code/site/node_modules").exists());
    assert!(home.at("code/shared/precious").exists());
}

#[test]
fn a_folder_that_changed_since_the_scan_stays() {
    let home = Home::with(&[
        "code/app/target/.rustc_info.json",
        "code/app/target/debug/app",
    ]);
    let item = home.item(Kind::RustBuild, &["code/app/target"]);
    fs::remove_file(home.at("code/app/target/.rustc_info.json")).expect("marker");
    assert_eq!(kept(&home.clean(&[item])), [Some(Reason::Changed)]);
    assert!(home.at("code/app/target/debug/app").exists());
}

#[test]
fn a_git_repository_never_goes() {
    let home = Home::with(&["Library/Caches/tool/.git/HEAD", "Library/Caches/tool/file"]);
    assert_eq!(
        kept(&home.clean(&[home.item(Kind::AppCache, &["Library/Caches/tool"])])),
        [Some(Reason::Changed)]
    );
    assert!(home.at("Library/Caches/tool/file").exists());
}

#[test]
fn what_is_in_use_stays_without_holding_the_rest_of_the_item() {
    let home = Home::with(&[".npm/_cacache/one", ".npm/_npx/two"]);
    let item = home.item(Kind::NodeCache, &[".npm/_cacache", ".npm/_npx"]);
    home.processes.borrow_mut().push(format!(
        "node {}/bin/server",
        home.at(".npm/_npx").display()
    ));
    let steps = home.clean(&[item]);
    assert_eq!((steps[0].bytes, steps[0].kept), (FILE, Some(Reason::Used)));
    assert!(!home.at(".npm/_cacache").exists());
    assert!(home.at(".npm/_npx/two").exists());
}

#[test]
fn a_build_held_by_cargo_stays() {
    let home = Home::with(&[
        "code/app/target/.rustc_info.json",
        "code/app/target/debug/.cargo-lock",
    ]);
    let item = home.item(Kind::RustBuild, &["code/app/target"]);
    let lock = fs::File::open(home.at("code/app/target/debug/.cargo-lock")).expect("lock");
    lock.lock().expect("lock");
    assert_eq!(
        kept(&home.clean(std::slice::from_ref(&item))),
        [Some(Reason::Used)]
    );
    drop(lock);
    assert_eq!(kept(&home.clean(&[item])), [None]);
}

#[test]
fn the_cache_of_an_open_app_stays_until_it_is_closed() {
    let home = Home::with(&["Library/Caches/notes/one"]);
    let mut item = home.item(Kind::AppCache, &["Library/Caches/notes"]);
    item.owner = Some(App {
        name: "Notes".into(),
        id: "app.notes".into(),
        path: "/Applications/Notes.app".into(),
    });
    home.processes
        .borrow_mut()
        .push("/Applications/Notes.app/Contents/MacOS/Notes".into());
    assert_eq!(
        kept(&home.clean(std::slice::from_ref(&item))),
        [Some(Reason::Open)]
    );
    home.processes.borrow_mut().clear();
    assert_eq!(kept(&home.clean(&[item])), [None]);
}

#[test]
fn a_careful_item_waits_for_confirmation_then_goes_to_the_trash() {
    let mut home = Home::with(&[".codex/sessions/one"]);
    let mut item = home.item(Kind::AiHistory, &[".codex/sessions"]);
    (item.level, item.removal) = (Level::Careful, scan::model::Removal::Trash);
    assert_eq!(
        kept(&home.clean(std::slice::from_ref(&item))),
        [Some(Reason::Unconfirmed)]
    );
    home.confirmed.push(item.id.clone());
    let steps = home.clean(&[item]);
    assert_eq!(
        (steps[0].kept, steps[0].trashed.clone()),
        (None, vec![home.at("trash/sessions")])
    );
    assert!(home.at("trash/sessions/one").exists());
}

#[test]
fn the_permanent_setting_skips_the_trash() {
    let mut home = Home::with(&["Library/Application Support/Leftover/one"]);
    home.definitive = true;
    let mut item = home.item(Kind::AppLeftover, &["Library/Application Support/Leftover"]);
    item.removal = scan::model::Removal::Trash;
    let steps = home.clean(&[item]);
    assert!(steps[0].kept.is_none() && steps[0].trashed.is_empty());
    assert!(!home.at("trash").exists());
}

#[test]
fn a_refusal_by_macos_is_told_and_only_what_went_counts() {
    use std::os::unix::fs::PermissionsExt;
    let home = Home::with(&[
        "Library/Caches/tool/free/one",
        "Library/Caches/tool/closed/two",
    ]);
    let item = home.item(Kind::AppCache, &["Library/Caches/tool"]);
    let closed = home.at("Library/Caches/tool/closed");
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o500)).expect("permissions");
    let steps = home.clean(&[item]);
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o700)).expect("permissions");
    assert_eq!(steps[0].kept, Some(Reason::Refused));
    assert!(closed.join("two").exists());
    assert!(steps[0].bytes <= FILE);
}

#[test]
fn an_item_already_gone_bothers_nobody() {
    let home = Home::with(&["Library/Caches/tool/one"]);
    let item = home.item(Kind::AppCache, &["Library/Caches/tool"]);
    fs::remove_dir_all(home.at("Library/Caches/tool")).expect("already gone");
    let steps = home.clean(&[item]);
    assert_eq!((steps[0].bytes, steps[0].kept), (0, None));
}

#[test]
fn a_running_simulator_keeps_its_old_installs() {
    let install = "Library/Developer/CoreSimulator/Devices/A1/data/Containers/Bundle/Application/X";
    let home = Home::with(&[&format!("{install}/App")]);
    let item = home.item(Kind::SimulatorApps, &[install]);
    home.processes.borrow_mut().push(format!(
        "launchd_sim {}/data/var/run/launchd.plist",
        home.at("Library/Developer/CoreSimulator/Devices/A1")
            .display()
    ));
    assert_eq!(
        kept(&home.clean(std::slice::from_ref(&item))),
        [Some(Reason::Used)]
    );
    home.processes.borrow_mut().clear();
    assert_eq!(kept(&home.clean(&[item])), [None]);
}

#[test]
fn docker_never_receives_a_path() {
    let home = Home::with(&["code/a/one"]);
    let mut item = home.item(Kind::NodeModules, &["code/a"]);
    item.place = Place::Files(vec![home.at("code/a")]);
    assert_eq!(kept(&home.clean(&[item])), [Some(Reason::Changed)]);
    assert!(home.at("code/a/one").exists());
}

#[test]
fn go_modules_go_even_when_read_only() {
    use std::os::unix::fs::PermissionsExt;
    let home = Home::with(&["go/pkg/mod/lib/one.go"]);
    let item = home.item(Kind::CodeCache, &["go/pkg/mod"]);
    fs::set_permissions(home.at("go/pkg/mod/lib"), fs::Permissions::from_mode(0o555))
        .expect("permissions");
    assert_eq!(kept(&home.clean(&[item])), [None]);
    assert!(!home.at("go/pkg/mod").exists());
    assert!(home.at("go/pkg").exists());
}

#[test]
fn outside_the_home_folder_only_a_known_worktree_is_cleaned() {
    let home = Home::with(&["code/harbor/one"]);
    let real = fs::canonicalize(home.dir.path()).expect("path");
    let far = Home::with(&[
        "far/target/.rustc_info.json",
        "alone/target/.rustc_info.json",
    ]);
    let far = fs::canonicalize(far.dir.keep()).expect("path");
    let note = real.join("code/harbor/.git/worktrees/far");
    fs::create_dir_all(&note).expect("folder");
    fs::write(
        note.join("gitdir"),
        far.join("far/.git").display().to_string(),
    )
    .expect("note");
    fs::write(far.join("far/.git"), format!("gitdir: {}", note.display())).expect("link");
    fs::write(
        far.join("alone/.git"),
        format!("gitdir: {}", note.display()),
    )
    .expect("link");
    let mac = Mac::new(real, Vec::new());
    let check = |name: &str| {
        crate::guard::check(&mac, Kind::RustBuild, &far.join(name).join("target")).map(|_| ())
    };
    assert_eq!(check("far"), Ok(()));
    assert_eq!(check("alone"), Err(Reason::Changed));
    fs::remove_dir_all(far).expect("cleanup");
}

# Terabye

A macOS app (Tauri 2, Rust engine, React + Tailwind interface) that shows what fills up a developer's Mac and deletes it without breaking anything.

This file is the guide for coding agents and for people. `CLAUDE.md` points to it.

## Never in this repository

This repository is public. Whatever you commit is there for good.

- No personal data: real name, e-mail address, `/Users/<name>` path, real project or company name. Fake data uses made-up projects (`harbor`, `tide-api`…).
- No screenshot of a real Mac: take them on the fake data (`npm run dev`).
- No key, token or password.
- `npm run installer` fails if the `.dmg` contains the name of the Mac's user. Do not work around it.

## Where things go

- `crates/scan/`: the scan, no interface. It only reads. `folder.rs` reads a folder, `weight.rs` weighs it, `code.rs` finds projects, `tools.rs`, `apps.rs` and `docker.rs` find the rest, `model.rs` holds the shapes sent to the screen.
- `crates/clean/`: deletion. `guard.rs` asks the last questions before deleting, `files.rs` and `docker.rs` delete, `quit.rs` closes an app, `history.rs` keeps track of cleanups.
- `crates/auto/`: automatic cleanup. `settings.rs` keeps the rules and the ignored folders, `calendar.rs` tells if a rule is due, `agent.rs` sets the macOS wake-up, `words.rs` writes the notification, `lib.rs` does one run.
- `src-tauri/`: the window, its commands (`commands.rs`), the notifications (`notices.rs`) and the updates (`updates.rs`). The screen sends an identifier, never a path.
- `src/core/core.ts`: the only way to the engine. In its window the app talks to the real one (`macCore.ts`); in a browser, to `src/fake/fakeCore.ts`.
- `src/model/`: data shapes and pure rules (filters, groups, treemap), tested next to the code.
- `src/features/<screen>/`: one folder per screen. `src/shared/ui/`: shared components.
- `src/i18n/`: every text, in English and French. No text written directly in a screen; only the notification is written elsewhere (`words.rs`), because no screen is open then; `en.ts` has the same keys as `fr.ts`.

## Commands

You need macOS, the latest stable Rust and Node 22 or later.

```bash
npm ci
npm run dev                        # the interface alone on fake data, http://localhost:1430
npm run tauri dev -- --no-watch    # the real app, on your real Mac
npm run check                      # types, linter, tests, formatting
npm run build                      # needed once before the Rust commands: the window embeds it
cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace
cargo run --release -p scan --example scan-mac    # the scan without the interface; it only reads
npm run installer                  # the .dmg, in target/release/bundle/dmg/, and the update files if this Mac has the signing key
```

A change is done when `npm run check`, clippy (no warning) and the Rust tests pass. For a screen, also look at it in light, dark and in a narrow window.

## Scan rules

- **Size shown = space really given back**: APFS clones and hard links only count when the item holds all of them. `unsafe` code lives in `folder.rs` and `calls.rs`, and in `notices.rs` for the notifications, nowhere else.
- **A Rust build is known by its `.rustc_info.json`**, not by the name `target`, hidden folders and worktrees included.
- **A worktree is found wherever git put it**: each repository writes down where its own are, `/tmp` and hidden folders included. Outside the home folder, only a worktree known to its repository can be cleaned.
- **Another language** takes one line in `BUILDS` (`code.rs`: a folder, and the file next to it that proves it) or `CACHES` (`tools.rs`).
- **A mounted folder is not walked** (`mounted`): `~/OrbStack` is a view of Docker images, not files on the disk.
- **Three levels**: safe (recreated on its own), check first, careful (may lose data). A careful item never goes without being confirmed one by one.
- **When in doubt, don't show it**: a leftover from a removed app must have been idle for 30 days, with no app, vendor or tool of the same name on the Mac.
- **What a project needs to run is never safe** (`vendor`, `node_modules`, virtual environments, builds of other languages): macOS does not record that a program ran, so a tool used every day can look idle. A date only ever means "last changed". A project that declares a command (`bin`, `[project.scripts]`) is also left out of the automatic rules.
- **Never while in use**: neither a build in progress nor the cache of an open app.
- What is recreated is deleted right away. Conversations, emulators, crash reports and app leftovers go to the Trash, unless the "Permanent" setting is on. Docker and Xcode simulators have no Trash.

## Deletion rules

- **Everything is checked again right before deleting**, folder by folder (`guard.rs`): the place is allowed, no link leads elsewhere, it is still what the scan saw, no git repository or mounted disk inside, no program is using it, Cargo is not building there. At the slightest doubt the folder stays and the screen says why.
- **Nothing is forced**: an app gets a normal request to quit, and Docker itself refuses what is still in use.
- **A named Docker image is never "safe"**: it does not always come back.
- The space announced is weighed at the time of deletion, and what goes to the Trash does not count as reclaimed.
- **A test only touches what it created**: never a real cache, a real image, or Docker's build cache, which goes all at once. Use a temporary home folder, as in `crates/clean/src/tests.rs`.

## Automatic cleanup rules

- **Everything is off by default**, and a rule only targets what can be rebuilt or reinstalled (`RuleName::of` in `model.rs`). It goes through the same checks as the window.
- **The wake-up exists only while a rule is on**: `~/Library/LaunchAgents/app.terabye.auto.plist` runs `terabye --auto` every hour. With nothing to do, it closes right away. A Mac that was off on Monday catches up the next day.
- **The threshold is a total**, across all projects.
- **A run that deleted something says so** in a notification, and a click on it opens the history. macOS asks for the permission when a first rule is turned on, and keeps it from one version to the next. It refuses it to an app in a temporary folder: test from another place.
- A rule that is turned on waits for its next date. One cleanup at a time, window included (`clean::lock`).

## Update rules

- **The only network request**: `latest.json` of the latest GitHub release, when the app opens and then at most once a day. Turned off in the settings, nothing is asked. A development build never looks.
- **Nothing is installed without a click**, during a cleanup, or without the project's signature: its public key is in `tauri.conf.json`, the private one never enters the repository.
- To see the button on fake data: `http://localhost:1430/?update`.

## Design

Same spirit as shadcn/ui: calm, dense, Geist typeface, cards without borders.

- **A level reads the same everywhere** (`shared/ui/fill.ts`): teal, safe; gray, check first; hollow, careful. Teal is also the color of reclaimed space, and nothing else.
- No text that explains the screen. A piece of information appears once. One main action per screen.

## Code style

- Comments: one short line in English, or none.
- No dead code, no duplication. Never delete a test to make a change pass.
- A dependency has an exact or locked version, published at least two weeks ago, including the indirect ones in `Cargo.lock`.
- Commits in English, one topic each, in the [Conventional Commits](https://www.conventionalcommits.org) format: `fix(scan): find worktrees of bare repositories`.

## Skills

- `.claude/skills/add-detector`: make Terabye find something new.
- `.claude/skills/release`: publish a version.

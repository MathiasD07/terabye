<div align="center">

<img src="docs/images/banner-en.png" alt="Terabye: say bye to the terabytes your Mac doesn’t need." width="100%">

[![release](https://img.shields.io/github/v/release/MathiasD07/terabye?label=release&color=74bfb0)](https://github.com/MathiasD07/terabye/releases/latest)
[![Check](https://github.com/MathiasD07/terabye/actions/workflows/check.yml/badge.svg)](https://github.com/MathiasD07/terabye/actions/workflows/check.yml)
![macOS 13+](https://img.shields.io/badge/macOS-13%2B-17191a)
[![license](https://img.shields.io/badge/license-MIT-17191a)](LICENSE)

**[Download](https://github.com/MathiasD07/terabye/releases/latest)** · [What it finds](#what-it-finds) · [How it stays safe](#how-it-stays-safe) · [Contribute](CONTRIBUTING.md) · [Français](README.fr.md)

</div>

Every Rust build, forgotten git worktree, Docker image and `node_modules` stays on your Mac until you go looking for it. Terabye finds them all, tells you what each one is, and deletes them without breaking your projects.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/overview-en-dark.webp">
  <img src="docs/images/overview-en-light.webp" alt="Overview: a map of everything that can be reclaimed, sized to scale and colored by risk">
</picture>

## Install

For a Mac with an Apple chip, on macOS 13 or later.

1. Download the `.dmg` from the [latest release](https://github.com/MathiasD07/terabye/releases/latest), open it, and drag **Terabye** into **Applications**.
2. Open Terabye from Applications. macOS blocks it the first time, because the app is not signed with a paid Apple developer account: click **Done**.
3. Go to **System Settings › Privacy & Security**, scroll down to “Terabye was blocked” and click **Open Anyway**. macOS will not ask again.
4. Terabye offers to turn on **Full Disk Access**, so it misses nothing. Switch it on in the list, then click **Reopen Terabye**: macOS only applies it when the app starts. You can also scan without it.

On an Intel Mac, you can [build it yourself](#build-it-yourself); that has not been tested yet.

## What it finds

|                     |                                                                                                   |
| ------------------- | ------------------------------------------------------------------------------------------------- |
| **Rust**            | Builds of every project and worktree, shared `target-dir`, unused toolchains, Cargo registry      |
| **JavaScript**      | `node_modules`, npm, pnpm and Yarn caches, web builds, Playwright browsers                        |
| **Docker**          | Images and volumes without a container, build cache, databases left in volumes                    |
| **Xcode**           | DerivedData, old app installs in simulators, simulators, support files of old iOS versions        |
| **Android**         | Gradle cache, emulators                                                                           |
| **PHP and Python**  | `vendor`, Composer cache, large project logs, virtual environments, pip and uv caches             |
| **AI**              | Ollama models, temporary files and conversations of Claude Code and Codex                         |
| **Other languages** | Go, Swift, Java, .NET, Dart, Elixir, Zig, Haskell, C and C++                                      |
| **Apps and macOS**  | App caches, updates already installed, leftovers of removed apps, macOS installers, crash reports |

Git worktrees are found wherever git put them, including hidden folders such as `.claude/worktrees`.

## See before you delete

Filter by technology, project, age, size or risk. Open an item to see what is inside, why it is there, what happens once it is gone, and how to stop it from growing back.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/rust-en-dark.webp">
  <img src="docs/images/rust-en-light.webp" alt="The Rust screen: builds grouped by project, with the details of a worktree’s build">
</picture>

## How it stays safe

- **Three levels.** _Safe_ is recreated on its own. _Check first_ needs something from you to come back, such as reinstalling a project’s packages. _Careful_ may lose data, and never goes without being confirmed one by one.
- **Everything is checked again right before deletion.** A folder in use, being built, or changed since the scan stays where it is, and Terabye tells you why.
- **You know what is gone for good.** Conversations, Android emulators and leftovers of removed apps go to the Trash. Docker and Xcode simulators have no Trash, so theirs is final. The screen says which is which before you confirm.
- **Nothing is forced.** An open app is asked to quit normally, and Docker has the last word on what it still uses.
- **The sizes are real.** Finder counts shared copies several times. Terabye shows the space you actually get back.
- **Nothing leaves your Mac.** No account, no statistics. Terabye only asks GitHub if a new version is out, when it opens and then once a day. You can turn that off in the settings.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/clean-en-dark.webp">
  <img src="docs/images/clean-en-light.webp" alt="Before deleting: the apps to close, then what will be deleted for good">
</picture>

## Let it run on its own

Turn on a rule, and Terabye cleans every day, every Monday or every month, once a threshold is passed, even when the app is closed. Everything is off by default, and a rule only touches what can be rebuilt or reinstalled. A project that is a command-line tool is always left alone.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/automatic-en-dark.webp">
  <img src="docs/images/automatic-en-light.webp" alt="Automatic cleanup: five rules, each with its schedule and threshold">
</picture>

## Good to know

- Projects on external disks are not scanned.
- When a new version is out, a button appears at the bottom of the menu: one click installs it and reopens Terabye. Versions 0.1.0 and 0.1.1 do not have it, so replace them by hand once.
- After an update, macOS may ignore the Full Disk Access you gave to the previous one, because the app is not signed by Apple. In the list, remove Terabye with the **−** button, then allow it again.
- To remove Terabye, turn its automatic rules off first, then move the app to the Trash.
- The screenshots show made-up projects.

## Build it yourself

You need the latest stable [Rust](https://rustup.rs) and Node 22 or later.

```bash
git clone https://github.com/MathiasD07/terabye.git
cd terabye
npm ci
npm run installer    # the .dmg lands in target/release/bundle/dmg/
```

To work on it, start with [CONTRIBUTING.md](CONTRIBUTING.md). `npm run dev` opens the interface on fake data, without touching your files.

**Working with a coding agent?** [AGENTS.md](AGENTS.md) gives it the map of the code, the rules of deletion and every check to run. For Claude Code, the repository also includes a skill to [make Terabye find something new](.claude/skills/add-detector/SKILL.md).

Built with [Tauri](https://tauri.app), Rust, React and Tailwind CSS.

## License

[MIT](LICENSE)

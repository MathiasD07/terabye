# Contributing

Thanks for helping. Terabye deletes files on other people's Macs, so one rule comes before all others: **when in doubt, it stays on the disk.**

## Start

You need macOS, the latest stable [Rust](https://rustup.rs) and Node 22 or later.

```bash
npm ci
npm run dev                        # the interface alone, on fake data: http://localhost:1430
npm run tauri dev -- --no-watch    # the real app, on your real Mac
```

[AGENTS.md](AGENTS.md) explains where things go, the rules of the scan and of deletion, and the design. It is written for coding agents as much as for people.

## Make Terabye find something new

It is often a single line. [This guide](.claude/skills/add-detector/SKILL.md) covers the three cases: a tool's cache, a language's build folder, a new kind of item.

## Before opening a pull request

```bash
npm run check && npm run build
cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

- One topic per pull request, with a test for what changes.
- A test only touches files it created itself.
- Texts exist in English and in French. If you don't speak French, say so in the pull request and leave the English text in both files.
- Nothing personal in code, tests or screenshots: no real name, path or project.

## Report a problem

Open an [issue](../../issues/new/choose). If Terabye deleted something it should not have, or could, see [SECURITY.md](SECURITY.md).

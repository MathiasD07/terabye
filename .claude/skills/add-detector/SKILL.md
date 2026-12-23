---
name: add-detector
description: Make Terabye find something new on the disk, such as the cache of a tool, the build folder of a language, or a new kind of item. Use when asked to support, detect or clean another tool, language or app.
---

# Add a detector

First answer three questions, with proof (the tool's documentation, or its source code):

1. **Is it recreated on its own?** Yes: `safe`. Only if the user does something: `check`. No: `careful`.
2. **Where does the tool put it**, and can the user move it?
3. **What proves the folder is what you think?** A folder name alone is never enough outside the tool's own location.

If you cannot prove the first answer, do not mark it `safe`.

## A cache at a fixed place

Add a line to `CACHES` in `crates/scan/src/tools.rs`: the name shown, its `Kind`, and its folders relative to the home folder. `Kind::CodeCache` suits a language without its own section. The deletion guard reads the same table, so there is nothing else to allow.

## The build folder of a language

Add a pair to `BUILDS` in `crates/scan/src/code.rs`: the folder, and the file next to it that proves it. A marker starting with `.` is an extension (`.csproj`).

## A new kind

Only when the text shown (why it is there, what happens once deleted) must differ from every existing kind:

1. `Kind` and `Kind::tech` in `crates/scan/src/model.rs`; `RuleName::of` if an automatic rule may delete it, which requires that it is recreated on its own.
2. `KINDS` in `src/model/types.ts`.
3. Its texts in `src/i18n/kinds.en.ts` and `src/i18n/kinds.fr.ts`.
4. If it lives outside the home folder, its allowed place in `is_allowed` (`crates/clean/src/guard.rs`), as narrow as possible.
5. An example in `src/fake/`, with a made-up project.

## Prove it

- A test that finds the folder in a temporary home, and one that leaves a look-alike alone.
- For a new place in `guard.rs`, a test that deletes it and one that refuses its parent folder.
- `cargo run --release -p scan --example scan-mac` on a real Mac that has the tool. It only reads. Never delete real files to test.
- Then the checks listed in `AGENTS.md`.

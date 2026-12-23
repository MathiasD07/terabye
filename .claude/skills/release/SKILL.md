---
name: release
description: Publish a new version of Terabye on GitHub, with its .dmg and its update files. Use only when the maintainer explicitly asks to release or publish a version.
disable-model-invocation: true
---

# Publish a version

1. The working tree is clean, on an up-to-date `main`.
2. Set the same version in `package.json`, `package-lock.json` (`npm version <x.y.z> --no-git-tag-version`), `Cargo.toml` (`[workspace.package]`) and `src-tauri/tauri.conf.json`. Run `cargo check` to update `Cargo.lock`.
3. Run every check listed in `AGENTS.md`, then `npm run installer`. It fails if a file contains the name of this Mac's user. It must also write `target/release/bundle/updater/`: without the signing key it does not, and installed apps would never see the version.
4. Try the app from the `.dmg`, not from the build folder: open the image, copy the app out, run `codesign --verify --deep --strict` on it, open it.
5. Commit `chore: release <x.y.z>`, and push. The GitHub check is paused, so the checks of step 3 are the only ones.
6. Publish:

   ```bash
   gh release create v<x.y.z> target/release/bundle/dmg/Terabye_<x.y.z>_aarch64.dmg target/release/bundle/updater/* --title "Terabye <x.y.z>" --notes-file <notes>
   ```

   The notes say what changes for the person using the app, in plain words, and end with the install steps from the README.

7. Download the `.dmg` from the release page and compare its SHA-256 with the local file. Check that `https://github.com/MathiasD07/terabye/releases/latest/download/latest.json` gives the new version, then update an older installed app with its button.

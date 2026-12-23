#!/bin/sh
# Builds the .dmg outside the home folder, because Finder writes its path inside, then checks that nothing personal is left.
set -eu
cd "$(dirname "$0")/.."
WORK=$(mktemp -d /private/tmp/terabye.XXXXXX)
DISK="$WORK/disk"
trap 'hdiutil detach "$DISK" >/dev/null 2>&1 || true; rm -rf "$WORK"' EXIT

RUSTFLAGS="--remap-path-prefix=$HOME=/build" npx tauri build --no-bundle
mkdir -p "$WORK/release" target/release/bundle/dmg
cp target/release/terabye "$WORK/release/"
CARGO_TARGET_DIR="$WORK" npx tauri bundle --bundles app,dmg

hdiutil attach -readonly -nobrowse -mountpoint "$DISK" "$WORK"/release/bundle/dmg/*.dmg >/dev/null 2>&1
if grep -rqaiE "Users[:/]$(id -un)" "$DISK/.DS_Store" "$DISK/Terabye.app"; then
  echo "The .dmg contains the name of this Mac's user: do not publish it." >&2
  exit 1
fi
codesign --verify --deep --strict "$DISK/Terabye.app"
mv "$WORK"/release/bundle/dmg/*.dmg target/release/bundle/dmg/
ls target/release/bundle/dmg/*.dmg

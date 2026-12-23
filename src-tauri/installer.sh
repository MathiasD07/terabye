#!/bin/sh
# Builds the .dmg outside the home folder, because Finder writes its path inside, then checks that nothing personal is left.
# With the project's signing key, also makes the files that installed apps update from.
set -eu
cd "$(dirname "$0")/.."
WORK=$(mktemp -d /private/tmp/terabye.XXXXXX)
DISK="$WORK/disk"
KEY="$HOME/.tauri/terabye.key"
PERSONAL="Users[:/]$(id -un)"
trap 'hdiutil detach "$DISK" >/dev/null 2>&1 || true; rm -rf "$WORK"' EXIT

RUSTFLAGS="--remap-path-prefix=$HOME=/build" npx tauri build --no-bundle
mkdir -p "$WORK/release" target/release/bundle/dmg
cp target/release/terabye "$WORK/release/"
if [ -f "$KEY" ]; then
  TAURI_SIGNING_PRIVATE_KEY=$(cat "$KEY")
  TAURI_SIGNING_PRIVATE_KEY_PASSWORD=$(security find-generic-password -s app.terabye.release -a signing-key-password -w)
  export TAURI_SIGNING_PRIVATE_KEY TAURI_SIGNING_PRIVATE_KEY_PASSWORD
  CARGO_TARGET_DIR="$WORK" npx tauri bundle --bundles app,dmg --config '{"bundle":{"createUpdaterArtifacts":true}}'
else
  CARGO_TARGET_DIR="$WORK" npx tauri bundle --bundles app,dmg
fi

hdiutil attach -readonly -nobrowse -mountpoint "$DISK" "$WORK"/release/bundle/dmg/*.dmg >/dev/null 2>&1
if grep -rqaiE "$PERSONAL" "$DISK/.DS_Store" "$DISK/Terabye.app"; then
  echo "The .dmg contains the name of this Mac's user: do not publish it." >&2
  exit 1
fi
codesign --verify --deep --strict "$DISK/Terabye.app"
mv "$WORK"/release/bundle/dmg/*.dmg target/release/bundle/dmg/
ls target/release/bundle/dmg/*.dmg

[ -f "$KEY" ] || exit 0
UPDATER=target/release/bundle/updater
ARCHIVE="$WORK/release/bundle/macos/Terabye.app.tar.gz"
if gunzip -c "$ARCHIVE" | grep -qaiE "$PERSONAL|$(id -un)"; then
  echo "The update contains the name of this Mac's user: do not publish it." >&2
  exit 1
fi
rm -rf "$UPDATER"
mkdir -p "$UPDATER"
cp "$ARCHIVE" "$UPDATER/"
node -e '
  const [version, signature] = [require("./package.json").version, require("fs").readFileSync(process.argv[1], "utf8")]
  const url = `https://github.com/MathiasD07/terabye/releases/download/v${version}/Terabye.app.tar.gz`
  console.log(JSON.stringify({ version, pub_date: new Date().toISOString(), platforms: { "darwin-aarch64": { signature, url } } }, null, 2))
' "$ARCHIVE.sig" >"$UPDATER/latest.json"
ls "$UPDATER"/*

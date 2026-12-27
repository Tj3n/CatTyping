#!/bin/sh
# update-package.sh VERSION DMG SETUP_EXE: makes what the in-app update downloads (K66) in target/update/:
# CatTyping-VERSION-macos-arm64.app.tar.gz (the app inside DMG) and latest.json with both packages' signatures.
# Signs with ~/.tauri/cattyping.key, its password in the login Keychain (cattyping-updater-key). Uploads nothing.
# BASE_URL overrides where latest.json says the packages are (for a local test).
set -eu
[ $# -eq 3 ] || { sed -n '2,5p' "$0"; exit 2; }
version=$1; dmg=$2; exe=$3
cd "$(dirname "$0")/.."
TEAM=3WU962LK4A
base=${BASE_URL:-https://github.com/Tj3n/CatTyping/releases/download/v$version}
out=target/update
tarball=$out/CatTyping-$version-macos-arm64.app.tar.gz
rm -rf "$out"; mkdir -p "$out"

mnt=$(mktemp -d)
trap 'hdiutil detach -quiet "$mnt" 2>/dev/null || true; rmdir "$mnt" 2>/dev/null || true' EXIT
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$mnt" "$dmg"
app=$mnt/CatTyping.app
got=$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$app/Contents/Info.plist")
[ "$got" = "$version" ] || { echo "the DMG holds $got, not $version"; exit 1; }
codesign --verify --deep --strict "$app"
scripts/check-build-kind.sh release "$app/Contents/MacOS/CatTyping"
# Another identity would lose every user's Input Monitoring / Accessibility grants on update.
codesign -dv "$app" 2>&1 | grep -q "^TeamIdentifier=$TEAM$" || { echo "the app is not signed by team $TEAM"; exit 1; }
COPYFILE_DISABLE=1 tar -czf "$tarball" -C "$mnt" CatTyping.app

TAURI_SIGNING_PRIVATE_KEY_PASSWORD=$(security find-generic-password -s cattyping-updater-key -w)
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD
cp "$exe" "$out/setup.exe"
for f in "$tarball" "$out/setup.exe"; do
  npx tauri signer sign -f "$HOME/.tauri/cattyping.key" --app-version "$version" "$f" > /dev/null
done
python3 - "$version" "$base" "$tarball" "$(basename "$exe")" "$out" <<'PY'
import json, os, sys
version, base, tarball, exe, out = sys.argv[1:]
sig = lambda path: open(path + ".sig").read().strip()
manifest = {"version": version, "platforms": {
    "darwin-aarch64": {"url": f"{base}/{os.path.basename(tarball)}", "signature": sig(tarball)},
    "windows-x86_64": {"url": f"{base}/{exe}", "signature": sig(f"{out}/setup.exe")},
}}
json.dump(manifest, open(f"{out}/latest.json", "w"), indent=2)
PY
rm "$out"/setup.exe "$out"/*.sig
echo "Upload to the v$version release: $tarball $out/latest.json"

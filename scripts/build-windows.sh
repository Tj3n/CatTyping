#!/bin/sh
# A Windows installer with CatTyping+, built on this Mac with cargo-xwin, for trying things only: releases come from
# .github/workflows/release.yml. The tools and their licence terms are in plus/docs/maintainer.md.
#   scripts/build-windows.sh           locked without a license key, as a release is
#   scripts/build-windows.sh --test    everything open without a key for 7 days: for the maintainer only, never hand it out
set -eu
case ${1:-} in
  --test) CAT_PLUS_TEST_UNTIL=$(($(date +%s) + 7 * 86400)); export CAT_PLUS_TEST_UNTIL ;;
  '') unset CAT_PLUS_TEST_UNTIL ;;
  *) sed -n '2,6p' "$0"; exit 2 ;;
esac
cd "$(dirname "$0")/.."
PATH="$(brew --prefix)/opt/llvm/bin:$PATH"
export PATH CARGO_TARGET_DIR="$PWD/target/xwin"
for tool in cargo-xwin makensis llvm-rc lld-link; do
  command -v "$tool" >/dev/null || { echo "$tool is missing: brew install llvm lld makensis; cargo install --locked cargo-xwin" >&2; exit 1; }
done
[ -f plus/scene3d/modules.rs ] || { echo "plus/ is empty: git submodule update --init plus" >&2; exit 1; }
out=$CARGO_TARGET_DIR/x86_64-pc-windows-msvc/release/bundle/nsis
npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis --features plus
if [ -n "${CAT_PLUS_TEST_UNTIL:-}" ]; then
  # Out of the way of the real installers, under a name that says what it is.
  mkdir -p "$CARGO_TARGET_DIR/test"
  setup=$(ls -t "$out"/*-setup.exe | head -1)
  out=$CARGO_TARGET_DIR/test
  mv "$setup" "$out/$(basename "$setup" -setup.exe)-TEST-until-$(date -r "$CAT_PLUS_TEST_UNTIL" +%Y-%m-%d)-setup.exe"
fi
ls -lht "$out"/*.exe | head -1  # the newest: older versions stay beside it

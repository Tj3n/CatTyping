#!/bin/sh
# A Windows installer with CatTyping+, built on this Mac with cargo-xwin, for trying things only: releases come from
# .github/workflows/release.yml. The tools and their licence terms are in plus/docs/maintainer.md.
#   scripts/build-windows.sh
set -eu
cd "$(dirname "$0")/.."
PATH="$(brew --prefix)/opt/llvm/bin:$PATH"
export PATH CARGO_TARGET_DIR="$PWD/target/xwin"
for tool in cargo-xwin makensis llvm-rc lld-link; do
  command -v "$tool" >/dev/null || { echo "$tool is missing: brew install llvm lld makensis; cargo install --locked cargo-xwin" >&2; exit 1; }
done
[ -f plus/scene3d/modules.rs ] || { echo "plus/ is empty: git submodule update --init plus" >&2; exit 1; }
out=$CARGO_TARGET_DIR/x86_64-pc-windows-msvc/release/bundle/nsis
npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis --features plus
ls -lht "$out"/*.exe | head -1  # the newest: older versions stay beside it

#!/bin/sh
# A Windows installer with CatTyping+, built on this Mac with cargo-xwin. One flag is required, so nobody gets the wrong
# kind by leaving it out. The tools and their licence terms are in plus/docs/maintainer.md.
#   scripts/build-windows.sh --release   what a release ships (scripts/release.sh runs this): locked without a license key
#   scripts/build-windows.sh --test      everything open without a key for a year: for the maintainer only, never hand it out
set -eu
unset CAT_PLUS_TEST_UNTIL CAT_PLUS_RELEASE
case ${1:-} in
  --release) kind=release; export CAT_PLUS_RELEASE=1 ;;
  --test) kind=test; CAT_PLUS_TEST_UNTIL=$(($(date +%s) + 365 * 86400)); export CAT_PLUS_TEST_UNTIL ;;
  *) sed -n '2,5p' "$0" >&2; exit 2 ;;
esac
cd "$(dirname "$0")/.."
PATH="$(brew --prefix)/opt/llvm/bin:$PATH"
export PATH CARGO_TARGET_DIR="$PWD/target/xwin"
for tool in cargo-xwin makensis llvm-rc lld-link; do
  command -v "$tool" >/dev/null || { echo "$tool is missing: brew install llvm lld makensis; cargo install --locked cargo-xwin" >&2; exit 1; }
done
[ -f plus/scene3d/modules.rs ] || { echo "plus/ is empty: git submodule update --init plus" >&2; exit 1; }
version=$(node -p "require('./package.json').version")
built=$CARGO_TARGET_DIR/x86_64-pc-windows-msvc/release
setup=$built/bundle/nsis/CatTyping_${version}_x64-setup.exe
rm -f "$setup"  # never an earlier build's, of the other kind
npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis --features plus
scripts/check-build-kind.sh "$kind" "$built/CatTyping.exe"
if [ "$kind" = test ]; then
  # Out of the way of the real installers, under a name that says what it is.
  name=CatTyping_${version}_x64-TEST-until-$(date -r "$CAT_PLUS_TEST_UNTIL" +%Y-%m-%d)-setup.exe
else
  name=CatTyping-$version-x64-setup.exe
fi
mkdir -p "$CARGO_TARGET_DIR/$kind"
mv "$setup" "$CARGO_TARGET_DIR/$kind/$name"
ls -lh "$CARGO_TARGET_DIR/$kind/$name"

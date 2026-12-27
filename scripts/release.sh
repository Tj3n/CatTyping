#!/bin/bash
# release.sh X.Y.Z WHATS_NEW: the whole release (K0.6, CLAUDE.md "Releasing"), from a clean main equal to origin/main.
# WHATS_NEW holds only the "What's new" bullets; the notes get the update, install and download text around them.
# The tests with CatTyping+ first (CI has no access to it), then the version commit and the tag; then CI on that commit,
# beside the signed DMG and the Windows installer, both built here as release builds and checked to be that; the update
# package and the draft release with everything in it; published once CI is green; the Homebrew cask. Stops at the first failure and says where. Run it again with the same
# arguments after fixing the cause: with the version commit and the tag already out, it starts at the DMG.
# COMMIT_TRAILER, when set, ends both commit messages (Claude Code passes its Co-Authored-By line).
set -euo pipefail
[ $# -eq 2 ] || { sed -n '2,8p' "$0"; exit 2; }
version=$1
whats_new=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
cd "$(dirname "$0")/.."
repo=Tj3n/CatTyping
tag=v$version
team=3WU962LK4A
tap=$HOME/Documents/homebrew-tap
cask=$tap/Casks/cattyping.rb
out=target/release-$version
dmg=$out/CatTyping-$version-macos-arm64.dmg

step() { printf '\n== %s\n' "$*"; }
die() { echo "release: $*" >&2; exit 1; }
trailer() { [ -z "${COMMIT_TRAILER:-}" ] || printf '\n%s\n' "$COMMIT_TRAILER"; }
# The commit a tag on origin points to (empty when origin has no such tag).
origin_tag() {
  git ls-remote origin |
    awk -v a="refs/tags/$1" -v b="refs/tags/$1^{}" '$2 == a { x = $1 } $2 == b { y = $1 } END { print (y ? y : x) }'
}

step "Checks"
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "$version is not X.Y.Z"
[ -s "$whats_new" ] || die "$2 is missing or empty"
[ "$(uname -m)" = arm64 ] || die "the DMG is for Apple Silicon: run this on an arm64 Mac"
gh auth status >/dev/null 2>&1 || die "gh is not logged in"
[ "$(git rev-parse --abbrev-ref HEAD)" = main ] && [ -z "$(git status --porcelain)" ] || die "not on a clean main"
git fetch -q origin main
[ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || die "main is not origin/main"
# CatTyping+ (K112): the commit this repo points to, on its origin, with Polar's live ids (without them the release
# build stops, but only after the tag is out).
[ "$(git -C plus rev-parse HEAD)" = "$(git rev-parse HEAD:plus)" ] || die "plus/ is not at the commit main points to"
git -C plus fetch -q origin main
[ "$(git -C plus rev-parse HEAD)" = "$(git -C plus rev-parse origin/main)" ] || die "plus/ is not at its origin/main"
! grep -q '^const LIVE.*""' plus/app/license.rs || die "plus/app/license.rs has no live Polar ids"
[ -z "${CAT_PLUS_SANDBOX:-}" ] || die "CAT_PLUS_SANDBOX is set: the app would ask Polar's sandbox"
for tool in cargo-xwin makensis; do command -v "$tool" >/dev/null || die "$tool is missing (scripts/build-windows.sh)"; done
[ -z "${CAT_PLUS_TEST_UNTIL:-}" ] || die "CAT_PLUS_TEST_UNTIL is set: the app would need no key"
[ "$(git -C "$tap" rev-parse --abbrev-ref HEAD)" = main ] && [ -z "$(git -C "$tap" status --porcelain)" ] ||
  die "the tap clone $tap is not on a clean main"
git -C "$tap" pull -q --ff-only origin main
[ "$(git -C "$tap" rev-parse HEAD)" = "$(git -C "$tap" rev-parse origin/main)" ] ||
  die "the tap clone has unpushed commits"
[ -f "$HOME/.tauri/cattyping.key" ] && security find-generic-password -s cattyping-updater-key >/dev/null 2>&1 ||
  die "the updater key ~/.tauri/cattyping.key or its Keychain password is missing"
# The personal-team "Apple Development" identity, picked by its certificate's team so no name lives here.
identity=
while IFS= read -r name; do
  [ -n "$name" ] || continue
  case $(security find-certificate -c "$name" -p | openssl x509 -noout -subject) in
    *"OU=$team"*) identity=$name; break ;;
  esac
done <<< "$(security find-identity -v -p codesigning | sed -n 's/.*"\(Apple Development: .*\)"$/\1/p')"
[ -n "$identity" ] || die "no Apple Development identity of team $team in the keychain"
if [ "$(gh release view "$tag" -R "$repo" --json isDraft -q .isDraft 2>/dev/null)" = false ]; then
  die "$tag is already published"
fi

if [ "$(node -p "require('./package.json').version")" = "$version" ]; then
  step "Version commit and $tag already out: going on from the DMG"
  [ "$(origin_tag "$tag")" = "$(git rev-parse HEAD)" ] ||
    die "package.json is at $version already, but $tag on origin is not HEAD"
else
  [ -z "$(origin_tag "$tag")" ] || die "$tag is already on origin"
  step "Rust tests with CatTyping+ (log in target/plus-tests.log)"
  mkdir -p target
  CARGO_TARGET_DIR=$PWD/target/plus FEATURES="kuro-cat-pet/plus cat-render/plus" scripts/test-rust.sh \
    > target/plus-tests.log 2>&1 || { tail -30 target/plus-tests.log >&2; die "the tests with CatTyping+ failed"; }
  step "Version commit $version"
  # A local tag of that name is upstream KuroCat's (their v1.0.0 to v5.1.8); upstream keeps theirs.
  if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then git tag -d "$tag"; fi
  # A new repo has no release yet: then no backlog item is marked.
  prev=$(gh release list -R "$repo" --exclude-drafts --limit 1 --json tagName -q '.[].tagName')
  prev_plus=
  if [ -n "$prev" ]; then
    prev_sha=$(origin_tag "$prev")
    [ -n "$prev_sha" ] || die "the last release's tag $prev is not on origin"
    prev_plus=$(git rev-parse "$prev_sha:plus")
  fi
  npm version "$version" --no-git-tag-version >/dev/null
  items=$(python3 scripts/release-edits.py bump "$version" "$prev_plus")
  # The backlog is in plus/: its commit goes out first, and the version commit points to it.
  if [ -n "$items" ]; then
    { echo "K0.1: $items shipped in $version"; trailer; } | git -C plus commit -q -F - docs/backlog.md docs/backlog
    git -C plus push -q origin HEAD:main
  fi
  git add package.json package-lock.json src-tauri/Cargo.toml src-tauri/tauri.conf.json Cargo.lock plus
  { echo "K0.1: Version $version"; echo
    echo "- package.json, Cargo.toml, tauri.conf.json and the lock files at $version"
    [ -z "$items" ] || echo "- Backlog: $items shipped in $version"
    trailer; } | git commit -q -F -
  git push -q origin main
  git tag -a "$tag" -m "CatTyping $version"
  git push -q origin "$tag"
fi
sha=$(git rev-parse HEAD)

step "Side by side: CI, and the DMG then the Windows installer (logs in $out)"
rm -rf "$out"
mkdir -p "$out"
# The newest push run of workflow $1 on this commit, once GitHub lists it; then waits for it to end green.
await_run() {
  local id=
  for _ in $(seq 1 30); do
    id=$(gh run list -R "$repo" --workflow "$1" --commit "$sha" --event push --limit 1 \
      --json databaseId -q '.[].databaseId')
    [ -z "$id" ] || break
    sleep 5
  done
  [ -n "$id" ] || { echo "no $1 run for $sha"; return 1; }
  echo "run $id: gh run view $id -R $repo --log-failed"
  gh run watch "$id" -R "$repo" --exit-status --interval 30 >/dev/null
}
await_run ci.yml > "$out/ci.log" 2>&1 &
ci_job=$!
failed() { echo "release: $1 failed; the end of $2:" >&2; tail -15 "$2" >&2; exit 1; }

# One after the other: both builds write dist/.
( export CAT_PLUS_RELEASE=1 APPLE_SIGNING_IDENTITY=$identity
  npx tauri build --bundles dmg --features plus ) > "$out/dmg.log" 2>&1 || failed "the DMG build" "$out/dmg.log"
cp "target/release/bundle/dmg/CatTyping_${version}_aarch64.dmg" "$dmg"
dmg_sha=$(shasum -a 256 "$dmg" | cut -d' ' -f1)
echo "DMG built: $dmg_sha"
scripts/build-windows.sh --release > "$out/windows.log" 2>&1 || failed "the Windows build" "$out/windows.log"
setup=$out/CatTyping-$version-x64-setup.exe
cp "target/xwin/release/$(basename "$setup")" "$setup"
echo "Windows installer built: $(shasum -a 256 "$setup" | cut -d' ' -f1)"

step "Update package and uploads"
# Refuses a DMG whose app is not a release build; build-windows.sh did the same for the installer.
scripts/update-package.sh "$version" "$dmg" "$setup"
gh release view "$tag" -R "$repo" >/dev/null 2>&1 ||
  gh release create "$tag" -R "$repo" --draft --verify-tag --title "CatTyping $version" --notes "" >/dev/null
gh release upload "$tag" -R "$repo" --clobber "$dmg" "$setup" \
  "target/update/CatTyping-$version-macos-arm64.app.tar.gz" target/update/latest.json

step "Waiting for CI"
wait $ci_job || failed "CI on $sha" "$out/ci.log"

step "Publish"
python3 scripts/release-edits.py notes "$version" "$dmg_sha" "$whats_new" > "$out/notes.md"
gh release edit "$tag" -R "$repo" --title "CatTyping $version" --notes-file "$out/notes.md" \
  --draft=false --latest >/dev/null
[ "$(gh api "repos/$repo/releases/latest" -q .tag_name)" = "$tag" ] ||
  die "$tag is published but not the latest release"

step "Homebrew tap"
python3 scripts/release-edits.py cask "$cask" "$version" "$dmg_sha"
brew style "$cask"
{ echo "Update CatTyping to $version"; trailer; } | git -C "$tap" commit -q -a -F -
git -C "$tap" push -q origin main
brew_tap=$(brew --repository tj3n/tap)
[ ! -d "$brew_tap" ] || git -C "$brew_tap" pull -q --ff-only
brew fetch --cask --force tj3n/tap/cattyping >/dev/null
brew audit --cask --online tj3n/tap/cattyping

step "Released: https://github.com/$repo/releases/tag/$tag (DMG $dmg_sha)"

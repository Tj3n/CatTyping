#!/bin/sh
# check.sh: every check in CLAUDE.md plus the port's (plus/docs/wgpu-port.md), one line each. Fails when a check fails
# or a warning count passes its baseline. Logs in target/check-logs. Takes a few minutes (clippy on two targets).
#   scripts/check.sh --lint   only the front end's type check and clippy on both targets: what CI runs
set -u
case ${1:-} in --lint) lint=1 ;; '') lint= ;; *) sed -n '2,4p' "$0"; exit 2 ;; esac
cd "$(dirname "$0")/.."
ROOT=$(pwd)
L=$ROOT/target/check-logs
mkdir -p "$L"
WIN="$ROOT/scripts/check-windows:$PATH"
# CI turns colours on, and a coloured "warning" does not start its line: the counts below would all be 0.
export CARGO_TERM_COLOR=never
fail=0
ok() { echo "OK   $*"; }
bad() { echo "FAIL $*"; fail=1; }
# run NAME LOG CMD...: exit status only.
run() {
  name=$1; log=$2; shift 2
  if "$@" > "$L/$log" 2>&1; then ok "$name"; else bad "$name (see $L/$log)"; fi
}
# warn NAME LOG MAX CMD...: exit status and the count of lines starting with "warning" against MAX.
warn() {
  name=$1; log=$2; max=$3; shift 3
  if "$@" > "$L/$log" 2>&1; then
    n=$(grep -c '^warning' "$L/$log")
    if [ "$n" -le "$max" ]; then ok "$name: $n warnings (baseline $max)"; else bad "$name: $n warnings, baseline $max (see $L/$log)"; fi
  else
    bad "$name: failed (see $L/$log)"
  fi
}
run "npm run build" npm-build.log npm run build
[ -n "$lint" ] || run "node --test scripts/test-*.mjs" node-test.log sh -c 'node --test scripts/test-*.mjs'
cd src-tauri
[ -n "$lint" ] || run "cargo build" cargo-build.log cargo build
# Baselines for the app crate (CLAUDE.md); workspace crates are linted as path dependencies and must add none.
warn "clippy macOS" clippy-mac.log 9 cargo clippy
warn "clippy --tests macOS" clippy-mac-tests.log 12 cargo clippy --tests
warn "clippy Windows" clippy-win.log 6 env PATH="$WIN" cargo clippy --target x86_64-pc-windows-msvc
warn "clippy --tests Windows" clippy-win-tests.log 11 env PATH="$WIN" cargo clippy --tests --target x86_64-pc-windows-msvc
[ -n "$lint" ] || warn "cargo test --lib --no-run" test-norun.log 0 cargo test --lib --no-run
cd "$ROOT"
for toml in crates/*/Cargo.toml; do
  c=$(basename "$(dirname "$toml")")
  warn "clippy $c macOS" "clippy-$c-mac.log" 0 cargo clippy -p "$c" --all-targets
  warn "clippy $c Windows" "clippy-$c-win.log" 0 env PATH="$WIN" cargo clippy -p "$c" --all-targets --target x86_64-pc-windows-msvc
done
[ -z "$lint" ] || exit $fail
run "check-deps.sh" check-deps.log scripts/check-deps.sh
if scripts/test-rust.sh > "$L/test-rust.log" 2>&1; then ok "$(tail -n 1 "$L/test-rust.log")"; else bad "test-rust.sh (see $L/test-rust.log)"; fi
scripts/size-report.sh > "$L/size-report.log" 2>&1
echo "INFO size-report: $(grep -c '^over 800' "$L/size-report.log") files over 800 lines, $(grep -c '^over 500' "$L/size-report.log") over 500 ($L/size-report.log)"
exit $fail

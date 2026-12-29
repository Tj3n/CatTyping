#!/bin/sh
# Runs the workspace's Rust tests with a throwaway HOME: some app tests write plugin files into
# config::app_data_dir(), which is ~/Library/Application Support/com.tienvu.cat on macOS.
# Setting HOME on `cargo test` itself would also move ~/.cargo, so build first, then run each test binary
# from its package directory, as cargo does. Arguments go to every test binary (a name filter, --nocapture).
# PYTHON names the interpreter (default python3; Windows CI sets python).
# FEATURES adds cargo features in package/feature form, e.g. FEATURES=cat-render/gpu-tests.
set -eu
cd "$(dirname "$0")/.."
# One work dir for the throwaway HOME and the lists, removed on any exit (failure and interrupt included).
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
trap 'exit 130' INT TERM HUP
home="$work/home"
list="$work/list"
mkdir "$home"
# Cargo never deletes old build files (this folder once reached 21 GB), so over 10 GB start again: a full build takes about a minute.
debug="${CARGO_TARGET_DIR:-target}/debug"
if [ -d "$debug" ] && [ "$(du -sk "$debug" | cut -f1)" -gt 10485760 ]; then
  echo "test-rust.sh: $debug is over 10 GB, deleting it" >&2
  rm -rf "$debug"
fi
cargo test --workspace --no-run --message-format=json-render-diagnostics ${FEATURES:+--features "$FEATURES"} > "$list" \
  || { echo "test build failed; run: cargo test --workspace --no-run" >&2; exit 1; }
"${PYTHON:-python3}" -c '
import json, os, sys
sys.stdout.reconfigure(newline="\n")  # no CRLF on Windows: read would keep the CR in the path
for line in open(sys.argv[1]):
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m["profile"]["test"] and m.get("executable"):
        print(os.path.dirname(m["manifest_path"]) + "\t" + m["executable"])
' "$list" > "$list.bins"
status=0
count=0
while IFS="	" read -r dir bin; do
  count=$((count + 1))
  # APPDATA: config::app_data_dir() on Windows.
  (cd "$dir" && HOME="$home" APPDATA="$home" "$bin" "$@") || status=1
done < "$list.bins"
if [ "$status" = 0 ]; then echo "test-rust.sh: $count test binaries passed"; else echo "test-rust.sh: FAILED (see above)"; fi
exit "$status"

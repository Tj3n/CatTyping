#!/bin/sh
# Runs the Rust unit tests with a throwaway HOME: some mcp tests write plugin files into
# config::app_data_dir(), which is ~/Library/Application Support/com.tienvu.cat on macOS.
# FEATURES=native3d adds cargo features to the test build.
# Setting HOME on `cargo test` itself would also move ~/.cargo, so run the test binary directly.
set -eu
cd "$(dirname "$0")/../src-tauri"
bin=$(cargo test --lib --no-run ${FEATURES:+--features "$FEATURES"} 2>&1 | grep -o 'target/debug/deps/kuro_cat_pet_lib-[0-9a-f]*' | tail -n 1)
[ -n "$bin" ] || { echo "test build failed; run: cargo test --lib --no-run" >&2; exit 1; }
home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
HOME="$home" "./$bin" "$@"

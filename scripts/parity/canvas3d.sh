#!/bin/sh
# Canvas parity fixtures (docs/wgpu-port.md §8): runs the JS canvas painters in a WKWebView with a recording 2D
# context and writes crates/cat-scene3d/tests/fixtures/canvas/<case>.json (op lists, measureText widths, PNGs).
# macOS only. scripts/parity/canvas3d.sh [case ...]   (no case: all of scripts/parity/canvas/cases.mjs)
set -eu
cd "$(dirname "$0")/../.."
out=target/parity-canvas
mkdir -p "$out" crates/cat-scene3d/tests/fixtures/canvas
npx --no-install esbuild scripts/parity/canvas/entry.mjs --bundle --format=iife --outfile="$out/bundle.js" --log-level=warning
swiftc -O scripts/parity/canvas/probe.swift -o "$out/probe" 2>&1 | grep -v "^$" || true
if [ $# -eq 0 ]; then
  set -- $(node -e "import('./scripts/parity/canvas/cases.mjs').then((m) => console.log(m.CASES.map((c) => c.name).join(' ')))")
fi
"$out/probe" "$PWD/scripts/parity/canvas/page.html" "$PWD/crates/cat-scene3d/tests/fixtures/canvas" "$@"

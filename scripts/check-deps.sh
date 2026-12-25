#!/bin/sh
# check-deps.sh: fails when a workspace crate depends on what plus/docs/wgpu-port.md §4 forbids for it.
# Pure crates (core, canvas, scenes) are checked on their whole dependency tree; crates that wrap a platform
# library (render, audio, ui) on their direct dependencies only, since wgpu itself uses objc2 / windows.
set -u
cd "$(dirname "$0")/.."
fail=0
OS='tauri.*|wry|winit|tao|objc2.*|windows|windows-sys|windows-core|cocoa|core-foundation.*|block2'
GPU='wgpu.*|naga|lyon.*|egui.*|ab_glyph|rodio|cpal'
# check CRATE DEPTH PATTERN: DEPTH is "all" or 1.
check() {
  [ -f "crates/$1/Cargo.toml" ] || return 0
  if [ "$2" = all ]; then depth=""; else depth="--depth $2"; fi
  if ! tree=$(cargo tree -q -e normal --target all --prefix none -p "$1" $depth 2>&1); then
    echo "check-deps: cargo tree failed for $1"; echo "$tree"; fail=1; return
  fi
  bad=$(printf '%s\n' "$tree" | tail -n +2 | awk '{print $1}' | grep -E "^($3)$" | sort -u | tr '\n' ' ')
  if [ -n "$bad" ]; then echo "check-deps: $1 depends on forbidden crates: $bad"; fail=1; else echo "check-deps: $1 ok"; fi
}
check cat-core all "$OS|$GPU|cat-.*|kuro-cat-pet"
check cat-canvas all "$OS|$GPU|cat-.*|kuro-cat-pet"
check cat-scene3d all "$OS|wgpu.*|naga|egui.*|cat-scene2d|cat-render|cat-ui|cat-audio|kuro-cat-pet"
check cat-scene2d all "$OS|wgpu.*|naga|lyon.*|egui.*|cat-scene3d|cat-render|cat-ui|cat-audio|kuro-cat-pet"
# cat-text and cat-raster wrap the system's text and 2D graphics (CoreText, CoreGraphics), so objc2 is theirs.
check cat-text 1 "tauri.*|wry|winit|tao|$GPU|cat-core|cat-scene.*|cat-render|cat-ui|cat-audio|cat-raster|kuro-cat-pet"
check cat-raster 1 "tauri.*|wry|winit|tao|$GPU|cat-core|cat-scene.*|cat-render|cat-ui|cat-audio|kuro-cat-pet"
check cat-render 1 "tauri.*|wry|winit|tao|objc2.*|windows|windows-sys|cat-core|cat-scene2d|cat-ui|cat-audio|kuro-cat-pet"
check cat-audio 1 "$OS|wgpu.*|egui.*|cat-render|cat-ui|cat-scene.*|kuro-cat-pet"
check cat-ui 1 "$OS|wgpu.*|cat-render|cat-scene.*|cat-audio|kuro-cat-pet"
exit $fail

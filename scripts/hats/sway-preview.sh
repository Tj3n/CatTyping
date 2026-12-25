#!/bin/bash
# K63: one accessory at a trial sway, rendered off screen: <out>/sheet-<id>.png (two rows of frames after a key and a
# head turn), <out>/poses-<id>.png (the head straight, full left, right, up, down) and <out>/<id>-1x.mp4 (typing, a fast burst, a mouse reach, a head turn). Needs ffmpeg.
#   scripts/hats/sway-preview.sh <id> [sway] [out dir, default target/sway-preview/renders]
# The amount multiplies the manifest's "sway" through CAT_SWAY, which only a build with debug assertions reads, so the
# example (crates/cat-render/examples/sway_preview.rs) builds with them on, in its own target folder.
set -eu
[ $# -ge 1 ] || { echo "usage: $0 <id> [sway] [out dir]" >&2; exit 2; }
id=$1
cd "$(dirname "$0")/../.."
export CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true CARGO_TARGET_DIR=target/sway-preview
out=${3:-target/sway-preview/renders}
frames=$(mktemp -d)
trap 'rm -rf "$frames"' EXIT
mkdir -p "$out"
cargo build -q --release -p cat-render --features plus --example sway_preview
bin=target/sway-preview/release/examples/sway_preview
export CAT_SWAY="$id=${2:-1}"
$bin sheet "$out/sheet-$id.png" "$id"
$bin poses "$out/poses-$id.png" "$id"
$bin clip "$frames" "$id" 1
ffmpeg -y -loglevel error -framerate 30 -i "$frames/%03d.png" -c:v libx264 -pix_fmt yuv420p -crf 18 "$out/$id-1x.mp4"
ls -la "$out/sheet-$id.png" "$out/poses-$id.png" "$out/$id-1x.mp4"

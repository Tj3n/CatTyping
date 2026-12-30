#!/bin/bash
# K104: films an idle scene with the real renderer, off screen, to <out>/<scene>.mp4 (60 fps, the cat at 2x over white,
# grey and near black side by side) and <out>/<scene>-sheet.png (a thumbnail every second). Needs ffmpeg.
#   scripts/scene-video.sh <butterfly|keyboard|robot|party|arcade|leaf|coffee|sushi|groove|music> [out dir, default target/scene-video] [--trackpad] [--left] [--coat <id>] [--hat <id>] [--collar <strap>] [--music-box <fish|record|radio|boombox>] [--layout <tkl|108>] [--asleep] [--from <ms>] [--to <ms>]
# --from / --to (ms of scene time) cut the video to a part; the scene still plays from its start. --trackpad also films
# the half second before the scene, where the pad turns into the robot. --music-box plays that box meanwhile (`music` is only the box).
set -eu
[ $# -ge 1 ] || { echo "usage: $0 <butterfly|keyboard|robot|party|arcade|leaf|coffee|sushi|groove|music> [out dir] [--trackpad] [--left] [--coat <id>] [--hat <id>] [--collar <strap>] [--music-box <fish|record|radio|boombox>] [--layout <tkl|108>] [--asleep] [--from <ms>] [--to <ms>]" >&2; exit 2; }
scene=$1
shift
out=target/scene-video
case ${1:-} in "" | --*) ;; *) out=$1; shift ;; esac
cd "$(dirname "$0")/.."
export PATH="$PATH:/opt/homebrew/bin"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"
cargo build -q --release -p cat-render --features plus --example scene_video
"${CARGO_TARGET_DIR:-target}/release/examples/scene_video" "$scene" "$work" "$@"
ffmpeg -y -loglevel error -framerate 60 -i "$work/frames/%05d.png" -c:v libx264 -pix_fmt yuv420p -crf 18 "$out/$scene.mp4"
mv "$work/sheet.png" "$out/$scene-sheet.png"
ls -la "$out/$scene.mp4" "$out/$scene-sheet.png"

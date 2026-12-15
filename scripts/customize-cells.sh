#!/bin/bash
# K71: bakes the Customize tab's cell pictures: renders them, crops head or body, one sheet of 18 cells side by side
# (markings, chests, faces, in the order of CoatLayers). Needs ImageMagick. Look at the result before committing it.
set -euo pipefail
cd "$(dirname "$0")/.."
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
cargo run -q -p cat-render --example customize_cells -- "$out"
for f in "$out"/*.png; do
  case "$f" in
    *-chest-*) crop=560x496+350+420 ;;
    *-face-*) crop=560x496+350+215 ;;
    *) crop=640x566+310+345 ;;
  esac
  magick "$f" -crop "$crop" +repage -resize 112x99\! "$f.cell.png"
done
magick "$out"/*.cell.png +append -quality 80 src/menu/customize-cells.webp
ls -l src/menu/customize-cells.webp

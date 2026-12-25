#!/bin/sh
# Makes the Windows icon, the PNG icons, the tray icon and the installer art from the master icon,
# src-tauri/icons/icon.icns. Runs on macOS (iconutil); needs ImageMagick 7 (`magick`) and `npm ci`.
set -eu
cd "$(dirname "$0")/.."
icons=src-tauri/icons
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
iconutil -c iconset -o $tmp/icon.iconset $icons/icon.icns
src=$tmp/icon.iconset/icon_512x512@2x.png

# Every size and format from Tauri's own generator; keep only the files this app uses.
npx tauri icon $src -o $tmp/out >/dev/null 2>&1
for f in icon.ico 32x32.png 128x128.png 128x128@2x.png icon.png; do cp "$tmp/out/$f" "$icons/$f"; done
magick $src -resize 64x64 $icons/tray-icon.png

# Windows installer art (NSIS wants 24-bit BMP): sidebar 164x314, header 150x57.
bold="/System/Library/Fonts/Supplemental/Arial Bold.ttf"
regular="/System/Library/Fonts/Supplemental/Arial.ttf"
ink="#2f2a28"
magick -size 164x314 gradient:'#fbf8f3-#f1ebe2' \
  \( $src -resize 112x112 \) -gravity north -geometry +0+44 -composite \
  -fill $ink -font "$bold" -pointsize 21 -annotate +0+174 CatTyping \
  -fill '#6f6a66' -font "$regular" -pointsize 11 -annotate +0+202 'Desktop Companion' \
  -fill '#f0913a' -draw 'roundrectangle 54,230 92,236 3,3' \
  -fill '#6b4330' -draw 'roundrectangle 98,230 110,236 3,3' \
  -alpha off -type TrueColor BMP3:$icons/nsis-sidebar.bmp
magick -size 150x57 xc:white \
  \( $src -resize 52x52 \) -gravity east -geometry +4+0 -composite \
  -fill $ink -font "$bold" -pointsize 17 -gravity west -annotate +8+0 CatTyping \
  -alpha off -type TrueColor BMP3:$icons/nsis-header.bmp
echo "icons made from $icons/icon.icns"

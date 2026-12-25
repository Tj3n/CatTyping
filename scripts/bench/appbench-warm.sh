#!/bin/sh
# appbench-warm.sh APP LABEL HOME_DIR [OUT_DIR]
# Launches APP (a CatTyping.app bundle) with HOME_DIR as a throwaway HOME, waits 8 s, moves the real pointer in a
# 60 Hz circle for 40 s, and samples 10 s starting 25 s into the circle: instructions/s of the app plus its WebKit
# GPU and WebContent processes (bench2.py), and CPU % / wakeups / memory (scripts/bench.py TOTAL row). Then a
# screenshot of the pet window region (x 300, the K53 home3d settings) and quit. Prints one row per process.
# Method and numbers: plus/docs/perf.md. Run A B B A in one sitting.
set -u
[ $# -ge 3 ] || { echo "usage: $0 APP LABEL HOME_DIR [OUT_DIR]" >&2; exit 2; }
B=$(cd "$(dirname "$0")" && pwd)
S=$(cd "$B/.." && pwd)
OUT=${4:-$(cd "$S/.." && pwd)/target/bench}
mkdir -p "$OUT"
HOME=$3 "$1/Contents/MacOS/CatTyping" > "$OUT/app-$2.log" 2>&1 &
P=$!
sleep 8
kill -0 $P 2>/dev/null || { echo "app exited"; exit 1; }
python3 "$S/synth.py" circle 960 540 200 40 60 > /dev/null &
SY=$!
sleep 25
python3 "$B/bench2.py" $P 10 "$2" | grep -v Network &
B2=$!
python3 "$S/bench.py" $P 10 "$2" | grep TOTAL
wait $B2 $SY
screencapture -x -R 300,307,630,660 "$OUT/shot-$2.png"
kill $P; wait $P 2>/dev/null

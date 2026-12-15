# K37: 3D frame rate: pointer alone and sleep

Status: done (local, 2026-12-04)

Effort: small

## Problem

The 3D cat drew 60 fps while the pointer moved (pointer moves reach the page at only ~30 Hz) and 8 fps while asleep; Activity Monitor showed `tauri://localhost` (the WebContent process) high

## Work

`frameGap3dMs` in `cat3dMap.ts`: pointer travel alone 30 fps (keys, clicks, wheel, waking, pounce, petting, moods keep the full rate for 2.2 s, as in 2D), asleep 8 fps while curling up then 4 fps. Pointer 25.6 → 19.2 % total CPU, asleep 9.7 → 5.7 % (`docs/perf.md`)

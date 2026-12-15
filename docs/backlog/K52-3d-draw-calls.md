# K52: 3D draw calls

Status: done (local, 2026-12-09)

Effort: small

## Problem

The 3D cat used 15-25 % CPU while the pointer moved; 106 draw calls a frame, 60 of them keycaps, and the canvas resolved its own MSAA under a scene that already has it

## Work

`catModel3d.js`: the canvas has no MSAA (`antialias: false`); the scene keeps 4x MSAA in `sceneTarget`, and with the outline off it still goes through it (`on = 0`). The 60 keycaps are one `InstancedMesh` per key width (8 draws), colour and press through `setColorAt` / `setMatrixAt`, written only when a key changes; `keyAt` reads `instanceId`. 106 → 54 draw calls, 403 → 300 WebGL calls a frame. Real app, warm: 0.406 → 0.366 G instructions/s (−10 %), CPU 21.0 → 19.2 %, memory 227 → 200 MB (`docs/perf.md`, K52). Same frame before and after (fixed clock and seed): 6 of 7 scenarios identical to the byte, 1 pixel at a key edge while a glow fades; outline off differs in ~128 px of key gaps (the target's 16-bit depth), and the app never turns the outline off. A WebGL1-only context would lose antialiasing

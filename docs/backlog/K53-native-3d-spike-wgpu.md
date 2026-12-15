# K53: Native 3D spike (wgpu)

Status: closed (2026-12-12): the spike made the case, K54 ported the cat to wgpu and shipped it in 1.1.0

Effort: large

## Problem

The 3D cat's per-frame cost is mostly WebKit's path (WebContent JS + WebGL + the GPU process), not draw calls (K52)

## Work

Branch `k53-wgpu-spike`, cargo feature `native3d` (off by default; default build unchanged): `src-tauri/src/native3d/` ports the default cat at its keyboard to Rust (geometry pinned to three r124 by fixture tests) and draws it with wgpu 31 on Metal in an `NSView` under the transparent webview; one render thread paced like `frameGap3dMs`, input straight from the hook and the cursor poll, `keyVk` in `kuro-cursor` for key hover and clicks. Pointer circling, after round 3 removed the `key_at` raycast cost (bounding-sphere early-outs, same results): instructions 0.365 → 0.205 G/s (-44 %), cycles -41 %, CPU 19 → 10.4 %, energy 44 → 23 mW, memory 194 → 113 MB, binary +1.55 MB; the rest of the gap to the Metal floor is mostly WebKit's libpas scavenger running twice as often (`docs/perf.md`, K53). Not ported: scenes, acts, moods, sleep, petting, glass paws, pad, chips, collar, other coats, key labels, Windows

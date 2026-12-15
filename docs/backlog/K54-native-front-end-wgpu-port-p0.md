# K54: Native front end (wgpu port), P0 + P1 + P2

Status: P2, the perf round, P3 (2D removed) and P4 (sound in Rust, `cat-audio`) done (2026-12-11); P7 minimal (wgpu on DX12 by default on Windows, textures through tiny-skia and fontdb, checked on a CI runner) and P6 (the JS 3D model, three.js and the `renderBackend` setting removed) done; P5 dropped

Effort: large

## Problem

Tien wants the front end in Rust + wgpu: 3D, then 2D, sound, menus; the JS layers were the fallback until P6 (`docs/wgpu-port.md`)

## Work

Branch `k54-wgpu-port`. P0: root Cargo workspace (target at `./target`), `cat-core` (Rng, pacing, keys, input events, draw list), `scripts/check.sh` / `check-deps.sh` / `size-report.sh` / `test-gpu.sh`, bench scripts in `scripts/bench/`. P1: `cat-scene3d` (the spike model split by feature, `PickScene`), `cat-render` (device, surface, 3D + outline passes, offscreen PNG, golden test), app `runtime/` (one cat thread, `HitSnapshot` via arc-swap, scene dump) and `view/`; hidden setting `renderBackend` (`js` default, `native`), env `CATTYPING_RENDER_BACKEND`; the `native3d` feature is gone. Same cost as K53 r3 (+2.7 % instructions, same CPU and memory); the libpas scavenger is driven by webview emits, not the renderer (`docs/perf.md`, K54); round 5 took the +2.7 % back to 0 (shared indices, no per-frame bounds). P2.1: `cat-core::behaviour` ports the 3D adapter's behaviour, checked call for call against eight traces of the JS adapter (`scripts/parity/behaviour.mjs`). P2.2: `Cat3d` ports the whole model but its textures (acts, moods, sleep, petting, glass paws, tail keys, options, privacy, reduced motion, autoActs, trackpad, collar plane, idle scenes, frame pacing), checked against fifteen traces of `catModel3d.js` in node (`scripts/parity/model3d.mjs`, world matrices within 1e-4); textures go to P2.3, bubble headroom and the trackpad wiring to P2.4

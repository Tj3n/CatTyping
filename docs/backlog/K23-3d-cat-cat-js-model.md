# K23: 3D cat (cat.js model)

Status: done (local, merged to `main` 2026-12-03; the "trial" label and the `trial*` settings keys dropped in `c46ba05`, now `renderer` / `coat3d`)

Effort: large

## Problem

We want to see the Three.js cat from `cat.js` inside the real pet window, next to the 2D cat

## Work

Spec `docs/superpowers/specs/2026-12-02-3d-cat-trial-design.html`, plan `docs/superpowers/plans/2026-12-02-3d-cat-trial.md`. The model is imported as a readable module (`src/cat3d/`, `three@0.124.0`) and driven by the app's real input through an adapter (`Cat3dEngine`). Opt-in "Renderer" row (2D / 3D (trial)) in both menus, setting `trialRenderer` (default `2d`); three, the adapter and the model load only in 3D, and if WebGL is missing the pet stays in 2D. Off in 3D: name tag, headphones, gamepad, keyboard layouts, tail keys and peek. Cost, measured 2026-12-02 on the Mac mini with `bench.py` (20 s, total CPU % / memory MB; idle starts 12 s after the last input, so the cat is awake; another KuroCat instance was running): 2D idle 11.7 / 103, pointer 60 Hz 16.9 / 105, typing 10 cps 23.1 / 111; 3D idle 11.8 / 186, pointer 60 Hz 34.3 / 185, typing 10 cps 30.0 / 205. The 3D chunk (`catModel3d`, three included) is 598 kB (154 kB gzip) and loads only in 3D; the adapter chunk is 7 kB. Switching 2D → 3D → 2D five times keeps memory flat (172–228 MB) since the 2D engine got `destroy()`; before that every switch leaked a 2D engine (about +66 MB per round)

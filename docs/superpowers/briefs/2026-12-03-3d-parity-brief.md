# Brief: bring the 3D cat closer to 2D (K30–K33)

Handed off on 2026-12-03 from the session that shipped K27–K29. Read `CLAUDE.md` and `docs/backlog.md` (rows K23 and K29–K33) first.

## What the user asked

> "thử option 1, còn phần 3d thì làm tail key (chỉ phím bên phải) -> angry typing -> collar bell -> expression"

Option 1 (the 2D angry-typing rate, 12 keys/s) is done in K29 (`02b9320`). The rest is yours, in this order:

1. **K30**: the 3D tail presses keys, on the right side of the screen only.
2. **K31**: angry typing in 3D.
3. **K32**: collar, bell and fish tag in 3D.
4. **K33**: 3D expressions.

Each is its own K number and its own commits (`K<n>: <subject>`, see `CLAUDE.md`). Follow the user's global CLAUDE.md for the process: a design spec as one HTML file (brainstorming), a Markdown plan, then the work. One spec covering K30–K33 is fine, since they all touch `src/cat3d/catModel3d.js` and `src/cat3d/cat3dEngine.ts`. Get the user's approval of the spec before building. Ask the user before creating any worktree. Commit locally only.

## Where things are

- 3D model: `src/cat3d/catModel3d.js`, a port of the deobfuscated `~/Downloads/cat.js` Three.js cat. Its handle API is typed in `src/cat3d/catModel3d.d.ts`. Methods marked "added in the port" there are ours. Add new ones the same way.
- Adapter: `src/cat3d/cat3dEngine.ts`. It turns app input, emotions, agent actions and settings into handle calls; `main.ts` drives it like the 2D engine. Its tests use a fake handle: `scripts/test-cat3d-engine.mjs`. Model tests: `scripts/test-cat3d-model.mjs`; mapping tests: `scripts/test-cat3d-map.mjs`.
- Earlier 3D spec and plans: `docs/superpowers/specs/2026-12-02-3d-cat-trial-design.html` (with its 2026-12-03 addendum), `docs/superpowers/plans/2026-12-02-3d-cat-trial.md`, `docs/superpowers/plans/2026-12-03-3d-skins-chips-trackpad.md`.
- Menu rows that 3D greys out: `TWO_D_ONLY_SELECTOR` in `src/menu2dOnly.ts`. Remove a row from it once 3D supports that setting.

## K30: tail presses keys

- 2D: the tail is a third hand. `shouldUseTailForKey` in `src/catEngine.ts` has the modes smart (both paws busy), custom (`tailKeyIds`), edge (keys at the screen-right edge, except the WASD area in `EDGE_PROTECTED_WASD_IDS`) and off. Settings: `tailKeyMode`, `tailKeyIds` (2D key ids such as `enter`, `bs`, `tab`, from `src/keyboardLayout.ts`). The tail picker draws the 2D keyboard and stays 2D-only.
- 3D today: the tail is a tube on a 6-point CatmullRom curve (`tailCurve`, `poseTail(down, sway)`), posed only between "up" and "down" (`tailUpPoints`, `tailDownPoints`). `pressKey(code)` always sends a paw (`pawSideFor`, `reachForKey`).
- Geometry. The 3D keyboard faces the cat, like the 2D default orientation `cat`.
  - `keyX = KEYBOARD_X + (7.5 - (rowCursor + keyWidth / 2)) * 0.18`, so Backquote, Tab, CapsLock, ShiftLeft and ControlLeft sit at +x (the right of the screen). Enter and Backspace sit at -x (the left of the screen).
  - The tail grows from the +x hip at (0.3, 0.36, -0.75). Its "down" pose already wraps forward to (1.3, 0.12, 0.52). Keys run z 0.92–1.82.
  - "Right side only" therefore means the tail's side, +x. Enter and Backspace are out of reach; there is no Esc on this 60% board.
- Shape of the change:
  - Add a third tail pose that bends the curve to a key position from `keyByCode`, taps on press and stays down while the key is held.
  - `pressKey` routes a chosen key to the tail instead of a paw; `releaseKey` returns the tail.
  - The adapter maps the 2D key ids to 3D codes (`tab` → `Tab`, …) and keeps only keys on the tail's side. Take a threshold like 2D edge mode, which uses the outer third of the board.
  - Remove `[data-tailmode]` from `TWO_D_ONLY_SELECTOR`.
- Watch for the tube cutting through the body or the board.

## K31: angry typing in 3D

- 2D rules (`src/catEngine.ts`):
  - `MASH_MIN_KEYS` 8 within `MASH_WINDOW_MS` 200 adds annoyance (in `onKeyDown`).
  - So does a sustained rate above `ANNOY_TYPING_CPS` 12 keys/s (in the frame loop).
  - The cat turns cross at annoyance 0.62, calms below 0.26 after 3.2 s, and cools 2.2 s after the last poke.
- 3D has no annoyance. The model's `excitement` is hard-coded to 0, and `triggerCrossDemo` in the adapter only plays the `ear` act, then the `tail` act.
- Shape of the change: move the constants to a shared module, run the same accumulator in `Cat3dEngine.onKeyDown`, and show "cross" in 3D until it cools down. For K31 that can be the current ear and tail acts plus flattened ears (`earPivots`) and a lashing tail; K33 makes the face cross.

## K32: collar, bell and fish tag

- 2D: `src/catNameTag2d.ts` draws a strap or ball chain, a gold bell and a fish tag with the cat's engraved name. Springs swing them (2.4 Hz and 2.9 Hz, damping 0.36 and 0.32), kicked by typing (`onTypingImpulse`). The settings are `collarColor` and the name-tag config in `src/catNameTag.ts`.
- Upstream's removed 3D engine had all three. `git show 12c8a3b^:src/catEngine3d.ts` has the collar band and the swinging bell (around line 1689); `git show 12c8a3b^:src/catNameTag3d.ts` has the 3D fish tag (630 lines, shader materials, engraved text). That engine used a different body, so fit them to this model's neck (`SHAPE.neckW`, the head group).
- Remove `#collar-row`, `#nametag-row` and `#nametag-mat-row` from `TWO_D_ONLY_SELECTOR` once they work in 3D.

## K33: expressions

- `applyPetInteraction` in `src/petInteraction.ts` dispatches emotions from the menu, the MCP `trigger_action` tool and the digit expression hotkeys (`resolve_expression_hotkey` in `src-tauri/src/input_hook.rs`). 2D shows each one fully (`triggerCrossDemo`, `triggerBoopDemo`, `triggerDizzyDemo`, `triggerChinScratchDemo` in `src/catEngine.ts`).
- 3D maps them onto stock acts: angry = ear + tail, boop = ear, chin = the same as happy (`pet`), dizzy = a camera spin, curious = `stare`.
- What the model can drive:
  - eye decals with lids (`lid`, `lidDir` for the happy arch)
  - blush
  - a mouth decal (used only for yawns)
  - the tongue
  - ear pivots
  - head nod, tilt and shake
  - tail flicks
- Shape of the change: a `setMood(mood, ms)` on the handle.
  - cross: ears back, flat half-closed lids, low head, lashing tail, a yowl mouth.
  - boop: cross-eyed, a sneeze jerk.
  - dizzy: spiral eyes and a wobble.
  - chin and happy: hearts, as a DOM overlay like the key chips.

## Checking your work

- Gates and baselines: `CLAUDE.md`. Clippy at `02b9320` is lower than the documented baseline: macOS 110, Windows 66, `--tests` 124/77, `cargo test --lib --no-run` 14. Node: 81 tests pass.
- See it in the app:
  - Build with `npx tauri build --bundles app`.
  - Set `"renderer": "3d"` in `/tmp/kurocat-run-home/Library/Application Support/com.tienvu.cat/settings.json`.
  - Launch `HOME=/tmp/kurocat-run-home src-tauri/target/release/bundle/macos/CatTyping.app/Contents/MacOS/CatTyping &`.
  - Get the window bounds with `swift scripts/windows.swift CatTyping` and take screenshots with `screencapture -x -R x,y,w,h`.
  - Type with `python3 scripts/synth.py type "..." --front <App> --cps 14 --seconds 5` (see `docs/perf.md`). Right-click the cat to open the menu.
- The user installs a signed DMG to try changes: the signed-build recipe in `CLAUDE.md`, with `--bundles app,dmg`.
- Report to the user in Vietnamese, tersely. Code, commits and files stay in English.

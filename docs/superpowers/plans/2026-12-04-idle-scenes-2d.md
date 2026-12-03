# Idle Scenes, Step 2 (2D) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The 2D cat plays the same two idle scenes as the 3D cat (butterfly hunt, keyboard push), and sleeps after 2.5 minutes instead of 28 s.

**Architecture:** The 2D engine (`src/catEngine.ts`, class `KuroCatEngine`) schedules and runs scenes itself inside `update()`: a scene is an `idleAct` with a new kind, its per-scene state lives in an engine field, and a few "scene output" fields (look point, crouch, paw, cross-eyes, pupils, tail) feed the existing gaze, hunch, paw, eye and tail code. Pure helpers (scene planning, beat maths, butterfly colour and drawing) live in small new files with `node --test` tests. The butterfly reuses the 3D flight maths from `src/cat3d/butterfly3d.js`, in logical pixels divided by a unit.

**Tech Stack:** TypeScript, 2D canvas, Vite, `node --test` (Node 26 strips TS types).

**Spec:** `docs/superpowers/specs/2026-12-03-idle-scenes-design.html` (section "Step 2, after the 3D review: the 2D cat"; the scheduling, beats and stop rules above it apply to both renderers). Step 1 (3D) is done: `docs/superpowers/plans/2026-12-03-idle-scenes-3d.md`, commits `d118941..ffd2861`. Facts about the 2D engine gathered for this plan: `.superpowers/sdd/2026-12-04-idle-scenes-2d/2d-facts.md`.

## Global Constraints

- Timings, desktop (non-embedded) only: first scene 10 000 ms after the last input; length 15 000–30 000 ms; gap 20 000–40 000 ms; a scene starts only if it ends at least 5 000 ms before the yawn, and it may shorten to fit, never below 15 000 ms. Reuse `SCENE_FIRST_MS`, `SCENE_MIN_MS`, `SCENE_MAX_MS`, `SCENE_GAP_MIN_MS`, `SCENE_GAP_MAX_MS`, `SCENE_YAWN_MARGIN_MS`, `yawnDelayMs`, `sleepDelayMs` from `src/cat3d/cat3dMap.ts`; don't copy the numbers.
- `idleMilestonesMs()` desktop: yawn `yawnDelayMs(hour)` (120 000, night 95 000), doze `sleepDelayMs(hour) - 10_000` (140 000, night 110 000), sleep `sleepDelayMs(hour)` (150 000, night 120 000). Night is hour ≥ 23 or < 5. Embedded (website) timings stay 10 000 / 13 500 / 20 000, and embedded mode plays no scenes.
- Kind: 50/50 from one random draw. The keyboard push is replaced by the butterfly while the keyboard is away from an earlier push (until the next input), in gamepad mode (`gamepadActive`), and while the desk is hidden by edge-peek.
- No scene starts, and a running one ends at once (keyboard back in place), in: privacy mode, asleep, a mood (`isCross`, boop, chin, dizzy, scruff), petting (`petEnergy >= 0.15`), edge-peek wanted, curious (laser-pointer) look, dragging, Reduce Motion (`window.matchMedia('(prefers-reduced-motion: reduce)').matches`).
- Any input ends a scene through `wakeCat()`: the butterfly vanishes and the keyboard is back in its home position before the input is handled, so a key typed mid-push lands on the keyboard where it normally is.
- Scenes draw at 30 fps (the pointer-only action tier path). CPU budget during a scene: no more than 2D typing (21.1 % total in `docs/perf.md`); over budget → ambient tier (~23 fps), measure again.
- The push goes right, away from the mouse (the 2D mouse is always on the left), with `rightPaw`.
- No new settings, menu rows, MCP actions, Rust, locale keys or sound.
- `src/catEngine.ts`, `src/catEngineShared.ts`, `src/catDrawDesk.ts`, `src/catDrawCat.ts`, `src/catDrawCustom.ts`, `src/catDrawPaws.ts` use CRLF line endings: keep them. New files use LF. Don't reformat code you don't touch.

## Review Focus

1. A key, click or mouse move mid-scene: keyboard back in place at once, paws and gaze back to normal, no offset left over (`wakeCat` path), and the next scene 10 s later.
2. The still-frame pacing (K2) must wake up for the next scene: `msUntilScheduledChange()` includes it, or a calm cat starts its scene up to 10 s late.
3. Switching keyboard layout (65/98/108/macbook) or gamepad mode while the keyboard is away or mid-push: no keyboard stuck off-screen after the next input.
4. Custom skins (`catDrawCustom.ts`) get the same cross-eyes and tail swish as the default skin.
5. Privacy mode turned on mid-scene ends it (privacy typing does not call `wakeCat`).

---

## Wave 1 (parallel: disjoint files)

### Task 1: Scene runtime, scheduling and the keyboard push

**Files:**
- Create: `src/cat2dScenes.ts`, `scripts/test-cat2d-scenes.mjs`
- Modify: `src/catEngine.ts`, `src/catEngineShared.ts`, `src/catDrawDesk.ts`, `src/catDrawPaws.ts` (only if a new paw mode needs a draw case)

**Interfaces:**
- Consumes: `src/cat3d/cat3dMap.ts` exports listed in Global Constraints.
- Produces (Task 3 relies on these exact names):
  - `src/cat2dScenes.ts`: `export type Scene2dKind = 'butterfly' | 'pushKeyboard';` `export function planScene(roomMs: number, keyboardOk: boolean, rKind: number, rLen: number, rGap: number): { kind: Scene2dKind; len: number; gap: number } | null;` `export function pushBeats(lenMs: number): { nudges: number; pauseMs: number };`
  - `IdleFidget['kind']` gains `'butterfly' | 'pushKeyboard'`; `PawMode` gains `'swat' | 'push'`.
  - Engine fields, reset to rest at the start of every `update()` before the scene stepper runs: `sceneLook: { x: number; y: number } | null` (logical px; head and eyes turn to it), `sceneCrouch: number` (0..1, added to the hunch target), `scenePaw: { side: 'left' | 'right'; mode: 'swat' | 'push'; x: number; y: number; rate: number } | null`, `sceneCrossEye: number`, `sceneDilate: number`, `sceneExcite: number` (the last three are declared here and wired in Task 3).
  - Engine: `private sceneState: Record<string, any> | null` (fresh `{}` per scene), `private sceneNextAt: number`, `kbSceneX`, `kbSceneY`, `kbSceneTilt` (public, read by `drawKeyboard`), `kbAway: boolean`, `private endScene(returnKeyboard: boolean): void`, and a stepper dispatch `private stepScene(now: number, dt: number): void` that calls `this.stepPushKeyboard(now, dt)` or `this.stepButterfly(now, dt)` (Task 3 adds the second; leave a stub that does nothing).

- [ ] **Step 1: Write the failing tests** in `scripts/test-cat2d-scenes.mjs` for `planScene` and `pushBeats`:
  - `planScene(30_000, true, 0.2, 0, 0)` → `{ kind: 'butterfly', len: 15_000, gap: 20_000 }`; `planScene(30_000, true, 0.7, 1, 1)` → `{ kind: 'pushKeyboard', len: 30_000, gap: 40_000 }`.
  - `planScene(14_999, true, 0, 0, 0)` → `null`; `planScene(20_000, true, 0.5, 1, 0)` → `len: 20_000` (capped by the room).
  - `planScene(30_000, false, 0.9, 0.5, 0.5).kind` → `'butterfly'`.
  - `pushBeats(15_000)` → `{ nudges: 3, pauseMs: 1_300 }`; `pushBeats(22_000).nudges` → 4; `pushBeats(30_000)` → `{ nudges: 5, pauseMs: 3_000 }`.
- [ ] **Step 2: Run** `node --test scripts/test-cat2d-scenes.mjs` → FAIL (module missing).
- [ ] **Step 3: Implement `src/cat2dScenes.ts`.** Same maths as the 3D adapter's `startScene` (`src/cat3d/cat3dEngine.ts`): kind `rKind < 0.5 || !keyboardOk ? 'butterfly' : 'pushKeyboard'`; `len = round(SCENE_MIN_MS + rLen * (min(SCENE_MAX_MS, room) - SCENE_MIN_MS))`; `gap = round(SCENE_GAP_MIN_MS + rGap * (SCENE_GAP_MAX_MS - SCENE_GAP_MIN_MS))`; `null` when `room < SCENE_MIN_MS`. `pushBeats` as in the 3D keyboard stepper: `nudges = len < 20_000 ? 3 : len < 25_000 ? 4 : 5`, `pauseMs = clamp((len - 7200 - 1400 * nudges - 1000) / (nudges - 1), 1000, 3000)`. Run the test → PASS.
- [ ] **Step 4: Milestones and scheduling in `catEngine.ts`.**
  - `idleMilestonesMs()` per Global Constraints.
  - `wakeCat()`: `this.endScene(true)`; `this.sceneNextAt = this.embedded ? Infinity : now + SCENE_FIRST_MS`.
  - In `update()`, before the idle-fidget block: if a scene is running and any stop condition in Global Constraints holds → `endScene(true)`. If no `idleAct`, `now >= sceneNextAt`, and no stop condition holds: `planScene(yawnStartMs - SCENE_YAWN_MARGIN_MS - (now - lastInputAt), keyboardOk, Math.random(), Math.random(), Math.random())`; `null` → `sceneNextAt = Infinity`; else `idleAct = { kind, t0: now, dur: len, side }`, `sceneState = {}`, `sceneNextAt = now + len + gap`. A blocked start leaves `sceneNextAt` as is (it retries next frame).
  - Natural end (the existing `now > t0 + dur` check): for a scene kind call `endScene(false)` (the keyboard stays away).
  - `durMap` gets entries for the new kinds (never picked from the pool); the mood strings near `getDebugState` get `'扑蝴蝶 🦋'` and `'推键盘 ⌨️'`; add both kinds to the `blockingSleep` list.
  - `msUntilScheduledChange()`: push `sceneNextAt + 1` when finite.
  - `computePacingTier()`: a running scene counts in `pointerAction` (30 fps through `eco30`), with a one-line comment why.
- [ ] **Step 5: Scene outputs.** Reset the six scene fields every frame before `stepScene`. `sceneLook` overrides `targetGazeX/Y` and the face turn the way the `look` act blends them (fully, while set): gaze `clamp((x - catCenterX) / 70, -1, 1)`, `clamp((y - eyeRefY) / 60, -1, 1)` with `eyeRefY = catTopY + 0.24 * catHeight`, face turn `clamp(gazeX, -1, 1) * 5.5`. `sceneCrouch` adds to the `hunchSpring` target. `scenePaw`: a new branch in `updatePaw` after privacy/scruff/peek and before groom, for `paw.side === scenePaw.side`: `paw.mode = scenePaw.mode`, target `(x, y)`, follow rate `scenePaw.rate`; add both modes to the reset and exclusion lists in `updatePaw`. Both new modes draw through `drawPlumpCatArm` like groom; add a draw case only if the default branch does not cover them.
- [ ] **Step 6: Keyboard push stepper** `stepPushKeyboard(now, dt)`, same beats as the 3D `sceneSteppers.keyboard` in `src/cat3d/catModel3d.js` (read it): look at the keyboard 1500 ms, stare at the viewer (gaze 0,0) 1500 ms, then `pushBeats(dur)` nudges: the right paw hovers over the keys and lands 350 ms, slides the keyboard 1000 ms (smoothstep), lifts 400 ms, stare for `pauseMs`; the last nudge is a 700 ms push (ease-in) that leaves the keyboard sliding right with friction until its centre passes the tip point; it tips clockwise about its bottom-right corner, leaves the "edge" at about 0.5 rad and falls with gravity until all of it is below `logicalH`; then `kbAway = true`, peer down at where it fell 2000 ms with `sceneCrouch = 0.3`, then stare at the viewer with one blink (force the next blink), nothing more until the scene ends. Starting values, as named constants with one-line comments, tuned by eye in the app: `KB2_NUDGE = 16` px, `KB2_NUDGE_SPAN = 48`, `KB2_PUSH = 24`, `KB2_FRICTION = 30` px/s², `KB2_CREEP = 40` px/s, tip point `logicalW - 10` (the keyboard centre past the frame's right edge zone), `KB2_TIP_ACCEL = 6` rad/s², `KB2_TIP_FREE = 0.5` rad, `KB2_GRAVITY = 900` px/s², paw reach `catCenterX + 120`, paw rate 30. Paw landing point: `kbCenterX + kbSceneX - kbWidth * 0.2` clamped to the reach, on the near rows (`kbCenterY - kbHeight * 0.36`, as knead). Skip the scene (end it) if `gamepadActive` turns on.
- [ ] **Step 7: Draw the moved keyboard.** In `drawKeyboard` (`src/catDrawDesk.ts`), add `kbSceneX/kbSceneY` to the translate and rotate by `kbSceneTilt` about the keyboard's bottom-right corner; draw nothing while `kbAway`. `endScene(true)` zeroes the three offsets and `kbAway`.
- [ ] **Step 8: Check.** `npm run build` succeeds; `node --test scripts/test-cat2d-scenes.mjs scripts/test-cat2d-math.mjs` passes.
- [ ] **Step 9: In-app check and commit** (main session): 2D renderer, release build, throwaway HOME. The push starts 10 s after the last input (or the butterfly stub: nothing visible); nudges go right; it tips and drops out of the bottom; the cat looks down; a key press puts it back. Commit `K36: 2D scene runtime and keyboard push; sleep after 2.5 minutes`.

### Task 2: Butterfly drawing and flight types

**Files:**
- Create: `src/catDrawButterfly.ts`, `src/cat3d/butterfly3d.d.ts`, `scripts/test-cat2d-butterfly.mjs`

**Interfaces:**
- Produces:
  - `src/cat3d/butterfly3d.d.ts`: declarations for every export of `butterfly3d.js` (`Vec3`, `Box`, `Flight` per its JSDoc; `createFlight`, `stepFlight`, `dodgeFlight`, `landFlight`, `leaveFlight`; `createButterflyMesh(THREE: unknown, color: string): { group: any; flap(nowMs: number, perched: boolean): void }`), so TypeScript can import the flight maths.
  - `src/catDrawButterfly.ts`: `export const BUTTERFLY_COLORS = ['#ff9f1c', '#4cc9f0', '#ffd23f', '#f15bb5'] as const;` `export function pickButterflyColor(furHex: string): string` (the colour farthest in RGB from `furHex`; accepts `#rgb` and `#rrggbb`); `export function wingOpen(nowMs: number, perched: boolean, phase: number): number` (0 closed .. 1 open: about 6 Hz in flight, a slow 0.6 Hz open-close when perched); `export function drawButterfly2D(ctx: CanvasRenderingContext2D, x: number, y: number, o: { open: number; tilt: number; color: string; span: number }): void`.

- [ ] **Step 1: Write the failing tests** in `scripts/test-cat2d-butterfly.mjs`: `pickButterflyColor('#111111')` → `'#ffd23f'`; `pickButterflyColor('#ffd23f')` → `'#4cc9f0'`; `pickButterflyColor('#fff')` is one of the four; `wingOpen` stays in [0, 1] over 2 s at 1 ms steps for both `perched` values, and its perched value changes by less than 0.01 per 16 ms; `drawButterfly2D` on a stub context (every method a no-op that records its name) throws nothing and balances `save`/`restore`. Also import `createFlight` from `../src/cat3d/butterfly3d.js` in the test to prove the module still loads.
- [ ] **Step 2: Run** `node --test scripts/test-cat2d-butterfly.mjs` → FAIL.
- [ ] **Step 3: Implement.** The butterfly is seen from the front-top: a dark body (small ellipse, two short antennae), a larger upper and a smaller lower wing on each side in `color` with a darker edge stroke and one pale spot per upper wing. `open` scales the wings' width (`0.15 + 0.85 * open`, never fully flat). `tilt` rotates the whole butterfly (lean into its flight). `span` is the full wingspan in px when open. Pure canvas calls, no state, `save`/`restore` around it.
- [ ] **Step 4: Run** the test and `npm run build` → PASS / build succeeds. (`npm run build` type-checks the `.d.ts` once Task 3 imports it; until then just make sure it builds.)
- [ ] **Step 5: Commit** (main session): `K36: 2D butterfly drawing; flight types for TypeScript`.

## Wave 2

### Task 3: Butterfly scene in the 2D engine (after Tasks 1 and 2)

**Files:**
- Modify: `src/catEngine.ts`, `src/catDrawCat.ts`, `src/catDrawCustom.ts`

**Interfaces:**
- Consumes: Task 1's scene fields, `stepScene`, `endScene`, `PawMode` `'swat'`; Task 2's `pickButterflyColor`, `wingOpen`, `drawButterfly2D`; `createFlight`, `stepFlight`, `dodgeFlight`, `landFlight`, `leaveFlight` from `./cat3d/butterfly3d.js`.
- Produces: `stepButterfly(now, dt)` and the butterfly draw call.

- [ ] **Step 1: Wire the three butterfly outputs.** `sceneCrossEye`: where `boopCrossEye` is computed in `update()`, take the max with it (one place; every eye draw site reads `boopCrossEye`). `sceneDilate`: added to `dilate` in the `curiousEye` getter. `sceneExcite` (0..1): adds to the tail drift frequency in `update()` (`+ 1.6 * sceneExcite` rad/s) and to the tail sway amplitude in both `catDrawCat.ts` and `catDrawCustom.ts` (`+ 2.5 * sceneExcite` px).
- [ ] **Step 2: Flight in logical px.** Flight space is centred on the frame, in units of `BF2_UNIT = 80` logical px, y flipped: `fx = (x - logicalW / 2) / BF2_UNIT`, `fy = -y / BF2_UNIT`, z always 0 (box `z0 = z1 = 0`); `createFlight` treats the frame as symmetric about x = 0, so `outsideX = (logicalW / 2 + 20) / BF2_UNIT`. Box around the head: x `headX ± 150` px clamped 25 px inside the frame, y from 110 px above to 60 px below the head centre (`catCenterX`, `catTopY + 0.24 * catHeight`).
- [ ] **Step 3: Stepper** `stepButterfly(now, dt)`, same beats as the 3D `sceneSteppers.butterfly` in `src/cat3d/catModel3d.js` (read it; same constants where they are times): colour from `pickButterflyColor(<the cat's main fur colour for the current skin>)` at scene start; each frame `stepFlight`; `sceneLook` = butterfly; `sceneDilate = 1`; `sceneExcite = 1`. Swats every 2500–4500 ms when within reach: 400 ms `sceneCrouch = 0.55`, then `scenePaw = { side, mode: 'swat', x, y, rate: 26 }` for 350 ms, side = the butterfly's side of `catCenterX`, the other paw if that one is in `'mouse'` mode; target clamped to the reach box (x `catCenterX ± 110`, y from 70 px above the head centre to 90 px below); dodge (`dodgeFlight`) when the paw is within 28 px; always a miss; no swat during landing or perch, and none right after leaving the perch. Once per scene, from 40–60 % of the length: `landFlight` on the nose or an ear tip, the point recomputed every frame from the head centre and `headTilt`: nose `(faceTurnX * 0.72, 11)`, ear tips `(±36, -49)` (default-skin geometry, used for custom skins too). Perched 2000–3000 ms from touchdown: `sceneCrossEye = 1` on the nose only (on an ear the cat looks up at it); then twitch that ear (`earTwitchLeft`/`earTwitchRight = 1`, both for the nose) and `dodgeFlight`. At `until - 3000`: `leaveFlight`; keep looking toward it for 1000 ms after `done`.
- [ ] **Step 4: Draw.** In `render()`, right after `drawCatAliveFx` (outside the outlined cat layer): while the butterfly scene has a flight that is not `done`, `drawButterfly2D(ctx, x, y, { open: wingOpen(now, perched, phase), tilt: clamp(vx * 0.004, -0.5, 0.5), color, span: 30 })`. `endScene` drops the flight.
- [ ] **Step 5: Check.** `npm run build`; `node --test scripts/test-cat2d-*.mjs` → pass.
- [ ] **Step 6: In-app check and commit** (main session): enters from a side, head/eyes/pupils follow, swats miss, lands once, cross-eyed on the nose, leaves the frame; a mouse move mid-scene removes it at once; privacy on mid-scene ends it. Commit `K36: 2D cat hunts a butterfly`.

---

## Handoff gate (main session, once, covers steps 1 and 2)

- [ ] `npm run build`; `node --test scripts/test-*.mjs`; `cd src-tauri && ../scripts/test-rust.sh` — all pass.
- [ ] Release build, throwaway HOME. `python3 scripts/bench.py <pid> 20 scene` during a scene and `… 20 gap` during a gap, in 3D and in 2D. Budgets: 3D scene ≤ 30.0 % (K23 typing), 2D scene ≤ 21.1 % (2D typing). Over budget → that renderer's fallback frame rate, measure again. Add a "K36 idle scenes" section with the numbers to `docs/perf.md`.
- [ ] `docs/backlog.md` K36: status "done (local), user review pending", with what was checked in the app.
- [ ] Commit: `K36: Idle scenes checks and notes`.

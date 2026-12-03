# Idle Scenes, Step 1 (3D) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The 3D cat plays a 15–30 s butterfly or keyboard-push scene after 10 s idle, sleeps after 150 s instead of 28 s, stares for only ~3.5 s, and runs four animations the model had but never started (pounce, stretch, loaf, tail flick).

**Architecture:** The adapter (`Cat3dEngine`) decides *when*: a timer re-armed by every input calls a new handle method `idleScene(kind, ms)`. The model (`catModel3d.js`) decides *how*: a scene runtime ends scenes on its own idle rules and lets per-scene steppers fill a shared `sceneOut` record (look target, paw target, crouch, cross-eyes) that the existing head, eye and paw code reads. The butterfly's flight maths and mesh live in a new module so they can be built and tested in parallel.

**Tech Stack:** TypeScript adapter, plain-JS Three.js 0.124 model, `node --test` (Node 26 strips TS types natively), Vite build.

**Spec:** `docs/superpowers/specs/2026-12-03-idle-scenes-design.html`

## Global Constraints

- Day: first scene at 10 000 ms idle; scene length 15 000–30 000 ms; gap 20 000–40 000 ms; yawn 120 000 ms; sleep 150 000 ms.
- Night (hour ≥ 23 or < 5): yawn 95 000 ms; sleep 120 000 ms.
- A scene must end at least 5 000 ms before the yawn; it may be shortened to fit but never below 15 000 ms.
- Any input ends a scene at once: butterfly gone, keyboard back in place, before the key that caused it is posed.
- No scene and none of the four revived animations while privacy (`secure`) is on, paused, asleep, a mood plays, petting, or `prefers-reduced-motion: reduce`.
- Scene frames at 30 fps: frame gap `Math.max(activeFrameMs, 33)`. Budget: a scene costs no more total CPU than 3D typing (30.0 % in `docs/backlog.md` K23); else 20 fps.
- Keyboard push goes away from the mouse (`mouseSign`), with the paw that is not `mousePawSide`.
- No new setting, menu row, MCP action, sound or locale key. No Rust changes.
- Files are LF. Don't reformat code you don't touch. Commit messages: `K36: <subject>`, bullets, then `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Implementer subagents write files and run the named test files only; no git, no project-wide `tsc`/lint.

## Review Focus

1. **Typing during the keyboard fall.** The first key must press the keyboard at home, not in mid-air. Covered: Task 1 test "input during a scene ends it" (adapter sends `idleScene(null)` before `setInput`); Task 4 in-app check.
2. **Privacy or pause switched on mid-scene.** Scene ends, keyboard back, butterfly hidden, no new scenes until it is off. Task 1 tests; Task 2 model end rule on `secure`.
3. **Sleep demo (MCP `trigger_action` "sleep") or `fastForwardToSleep` mid-scene.** Scene ends, no new ones while asleep. Task 1 test.
4. **Renderer switch / dispose mid-scene.** No timer fires after `dispose()`. Task 1 test.
5. **Left-hand mouse (`setLeftMouse(true)`).** Push direction and push paw flip. Task 4 in-app check (temporary `leftMouse: true`; the menu row is K15).

---

## Wave 1 (parallel: disjoint files)

### Task 1: Adapter scheduling and timings

**Files:**
- Modify: `src/cat3d/cat3dMap.ts` (replace `SLEEP_MS`, change `yawnDelayMs`, add constants and `sleepDelayMs`)
- Modify: `src/cat3d/catModel3d.d.ts` (add `Cat3dScene`, `idleScene` on `Cat3dHandle`)
- Modify: `src/cat3d/cat3dEngine.ts` (env, fields, `touch`, `startScene`, privacy/pause/sleep/tap paths, `dispose`)
- Test: `scripts/test-cat3d-map.mjs`, `scripts/test-cat3d-engine.mjs`

**Interfaces:**
- Produces (`cat3dMap.ts`): `yawnDelayMs(hour: number): number`, `sleepDelayMs(hour: number): number`, `SCENE_FIRST_MS = 10_000`, `SCENE_MIN_MS = 15_000`, `SCENE_MAX_MS = 30_000`, `SCENE_GAP_MIN_MS = 20_000`, `SCENE_GAP_MAX_MS = 40_000`, `SCENE_YAWN_MARGIN_MS = 5_000`. `SLEEP_MS` is removed.
- Produces (`catModel3d.d.ts`): `export type Cat3dScene = 'butterfly' | 'keyboard';` and on `Cat3dHandle`: `idleScene(scene: Cat3dScene | null, ms?: number): void; // added in the port`
- Produces (`Cat3dEnv`): `random(): number` (default `Math.random`), `reducedMotion(): boolean` (default `typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches`).
- Task 2 implements `idleScene` in the model.

- [ ] **Step 1: Update the map tests** in `scripts/test-cat3d-map.mjs`: import `sleepDelayMs` instead of `SLEEP_MS`; replace the two timing tests with:

```js
test('yawn and sleep delays: 2 to 2.5 minutes by day, sooner late at night', () => {
  for (const h of [5, 12, 22]) { assert.equal(yawnDelayMs(h), 120_000); assert.equal(sleepDelayMs(h), 150_000); }
  for (const h of [23, 0, 3, 4]) { assert.equal(yawnDelayMs(h), 95_000); assert.equal(sleepDelayMs(h), 120_000); }
});
```

- [ ] **Step 2: Write the adapter tests** in `scripts/test-cat3d-engine.mjs`. Add `'idleScene'` to `ACTIONS`. Make `setup` pass `random: () => 0` and `reducedMotion: () => false` unless overridden. Add helpers `const scenes = (h) => h.calls.filter(([m]) => m === 'idleScene');` and `const seq = (...v) => { let i = 0; return () => v[i++ % v.length]; };`. Tests:
  - `first scene starts after 10 s idle`: tick 9 999 → `scenes(h)` is `[]`; tick 1 → `[['idleScene', 'butterfly', 15_000]]`.
  - `input restarts the 10 s wait`: tick 9 000, `cat.onMouseWheel(1)`, tick 9 999 → `[]`; tick 1 → one scene.
  - `input during a scene ends it before the key is posed`: tick 10 000, clear, `cat.onKeyDown(0x41)` → `h.calls[0]` is `['idleScene', null]` and a `setInput` call comes after it.
  - `scenes repeat after the gap and stop before the yawn`: `random: () => 0`; scenes start at 10 000, 45 000 and 80 000 ms (three `idleScene` calls, each `'butterfly', 15_000`), none more by 150 000; `['playAct', 'yawn']` at 120 000.
  - `the keyboard scene does not repeat while the keyboard is away`: `random: () => 0.99`; first call `['idleScene', 'keyboard', 29_850]`; tick to 79 650 → second call `['idleScene', 'butterfly', 29_850]`.
  - `a scene shortens to fit before a late-night yawn`: `hour: () => 23`, `random: seq(0, 0, 1, 0, 1, 0)` → calls `['idleScene', 'butterfly', 15_000]` at 10 000 and `['idleScene', 'butterfly', 25_000]` at 65 000; yawn at 95 000.
  - `no scenes while private, paused, asleep or with reduced motion`: four setups (`setPrivacyMode(true)`; `setPaused(true)`; `triggerSleepDemo()`; `reducedMotion: () => true`), tick 60 000 → `scenes(h)` has no non-null call.
  - `privacy, pause and the sleep demo end a running scene`: for each, tick 10 000, clear, act → calls include `['idleScene', null]`.
  - `turning privacy or pause off re-arms the wait`: on at 0, off at 30 000 → first scene at 40 000.
  - `a body tap wakes the model clock`: `h.pet = true`, `cat.onCatTapAtClientPoint(…)` → calls include `['wake']` and `['playAct', 'ear']`.
  - `night sends the night sleep delay once`: `hour: () => 23` → exactly one `['setOptions', { sleepMs: 120_000 }]` after construction and after a key press.
  - `no scene after dispose`: tick 5 000, dispose, tick 60 000 → no `idleScene` after `destroy`.
  - Update the existing yawn tests to 120 000 (day) / 95 000 (night) and filter out `idleScene` calls (and, at hour 23, the construction-time `setOptions` call) where they compare `h.calls` after ticking past 10 s; `create passes … initial options` expects `sleepMs: 150000`. Tap tests gain a `['wake']` call.

- [ ] **Step 3: Run them to see them fail**

Run: `node --test scripts/test-cat3d-map.mjs scripts/test-cat3d-engine.mjs`
Expected: FAIL (`sleepDelayMs` not exported; no `idleScene` calls).

- [ ] **Step 4: Implement**
  - `cat3dMap.ts`: the constants and both delay functions with the values above; `INITIAL_OPTIONS.sleepMs` in `cat3dEngine.ts` becomes `sleepDelayMs(12)` (150 000).
  - `Cat3dEngine` fields: `sceneTimer`, `sceneAt = 0` (idle ms at which the pending scene timer fires), `sceneSinceTouch = false` (a scene started since the last input), `keyboardAway = false`, `sleepMs = 150_000`. Idle time comes from adding up the timer delays, not from `env.now()`: the tests' mock timers do not move `env.now()`.
  - `touch()`: if `sceneSinceTouch` → `handle.idleScene(null)` (also covers a keyboard left away after its scene ended); clear `sceneSinceTouch` and `keyboardAway`; send `setOptions({ sleepMs })` only when `sleepDelayMs(hour)` differs from `this.sleepMs`; unless paused, private or disposed, set `sceneAt = SCENE_FIRST_MS` and re-arm `sceneTimer` for it.
  - `startScene()`: stop (no re-arm) if paused, private, `reducedMotion()`, or `handle.state() === 'sleeping'`. Draw `random()` three times, always in this order: `rKind`, `rLen`, `rGap`. `kind = rKind < 0.5 || keyboardAway ? 'butterfly' : 'keyboard'`. `room = yawnDelayMs(hour) - SCENE_YAWN_MARGIN_MS - sceneAt`; stop if `room < SCENE_MIN_MS`. `len = Math.round(SCENE_MIN_MS + rLen * (Math.min(SCENE_MAX_MS, room) - SCENE_MIN_MS))`, `gap = Math.round(SCENE_GAP_MIN_MS + rGap * (SCENE_GAP_MAX_MS - SCENE_GAP_MIN_MS))`. Call `handle.idleScene(kind, len)`; `sceneSinceTouch = true`; `keyboardAway ||= kind === 'keyboard'`; `sceneAt += len + gap`; arm `sceneTimer` for `len + gap`.
  - `setPrivacyMode(on)` / `setPaused(on)`: on → end the scene as `touch()` does and clear `sceneTimer`; off → `touch()`. `triggerSleepDemo()`: end the scene and clear `sceneTimer` (it already stops the yawn).
  - `onCatTapAtClientPoint` and `applyRemoteTap`: call `this.wake()` instead of `this.touch()` so the model's own idle clock moves too.
  - `dispose()`: clear `sceneTimer`.

- [ ] **Step 5: Run the tests**

Run: `node --test scripts/test-cat3d-map.mjs scripts/test-cat3d-engine.mjs`
Expected: PASS, all tests.

- [ ] **Step 6: Commit** (main session, at the wave checkpoint): `K36: Schedule 3D idle scenes; sleep after 2.5 minutes`.

### Task 2: Model scene runtime, shorter stare, four revived animations

**Files:**
- Modify: `src/cat3d/catModel3d.js`
- Test: `scripts/test-cat3d-model.mjs`

**Interfaces:**
- Consumes: `Cat3dScene` and the `idleScene` signature from Task 1 (`catModel3d.d.ts`).
- Produces (inside `createCat3d`, for Tasks 4 and 5):
  - `state.scene`: `null | { kind: 'butterfly' | 'keyboard', t0: number, until: number, data: {} }` (`data` is the stepper's scratch space). `state.sceneEndAt: number`. `state.kbAway: boolean`.
  - `const sceneOut = { look: null, stare: false, crouch: 0, crossEyes: 0, pupil: 1, paw: null }` — reset right before the stepper runs (just after `isIdle` is computed); code above that point in the frame, such as the `state.low` ease, sees the previous frame's values. `look`: world-space `THREE.Vector3` or null. `paw`: `null | { side: 'L' | 'R', mode: 'swat' | 'push', target: THREE.Vector3, speed: number }`.
  - `const sceneSteppers = {}` — Tasks 4/5 assign `sceneSteppers.keyboard` / `.butterfly`: `(scene, now, dt) => void`, filling `sceneOut`.
  - `const sceneCleanups = {}` — Task 5 assigns `sceneCleanups.butterfly = () => void`.
  - `const kbScene = { x: 0, y: 0, tilt: 0 }` — applied every frame as `keyboardGroup.position.x = kbScene.x; keyboardGroup.position.y = kbScene.y - keyboardDip; keyboardGroup.rotation.z = kbScene.tilt`.
  - `function resetKeyboard()`: zero `kbScene`, `keyboardGroup.visible = !!options.showKeyboard` (use whatever the model calls its current options), `state.kbAway = false`.
  - `function endScene(returnKeyboard)`: run `sceneCleanups[kind]?.()`, `state.scene = null`, `state.sceneEndAt = now`; if `returnKeyboard || !state.kbAway` → `resetKeyboard()`.

- [ ] **Step 1: Write the failing static checks** in `scripts/test-cat3d-model.mjs` (same AST style as the existing tests):
  - `HANDLE_KEYS` includes `'idleScene'`.
  - `the stare is time-limited`: the `isStaring` declarator references an identifier `STARE_FOR_MS`.
  - `idle pool has stretch and tail`: the `idleActs` array literal contains `"stretch"` and `"tail"`.
  - `pounce has a trigger`: some assignment sets `state.act = "pounce"`.
  - `loaf is not pinned to 0`: no assignment `state.loaf = 0`.
  - `stretch after waking`: `markInput` assigns `state.stretchBy`; `wantStretch` no longer appears.
  - `scenes are quiet-exempt`: the `isQuiet` declarator references `state.scene`.

- [ ] **Step 2: Run to see them fail**

Run: `node --test scripts/test-cat3d-model.mjs`
Expected: FAIL on the seven new checks.

- [ ] **Step 3: Implement the scene runtime**
  - Handle method `idleScene(scene, ms)`: `null` → `endScene(true)` if a scene runs or `state.kbAway`. Otherwise, unless `prefersReducedMotion`, `secure` or asleep: clear `state.act`, set `state.scene = { kind: scene, t0: now, until: now + (ms ?? 20000), data: {} }`, `resumeLoop()`.
  - Frame, right after `isIdle` is computed: reset `sceneOut`; if `state.scene`: `now > until` → `endScene(false)`; else if `!isIdle || secure || prefersReducedMotion` → `endScene(true)`; else `sceneSteppers[kind]?.(state.scene, now, dt)`.
  - The small-act scheduler and the pounce trigger also require `!state.scene`.
  - `isQuiet` is false while `state.scene`; while a scene runs the frame gap is `Math.max(activeFrameMs, 33)`.
  - Replace `keyboardGroup.position.y = -keyboardDip` with the `kbScene` lines above.
  - `sceneOut.look`: project it like the pointer (`headScreenTemp`, `softLimit`), with `dx = p.x - head.x`, `dy = head.y - p.y` in NDC, and use it with the `trackingPointer` weights in `turnGoal`, `nodGoal`, `gazeGoalX`, `gazeGoalY`, ahead of the pointer cases (asleep still wins).
  - `sceneOut.stare` forces `isStaring`. `sceneOut.crouch` is the `state.low` target when no stretch or pounce crouch applies. `pupilBoost *= sceneOut.pupil`. Pupils converge by `Math.max(state.boopAmt, sceneOut.crossEyes)` where the boop lerp uses `state.boopAmt` today.
  - Paw loop: a branch after the held/mouse branches and before the lick branch: `sceneOut.paw && side === sceneOut.paw.side && sinceTap > PAW_STROKE_MS + 110` → `paw.mode = sceneOut.paw.mode; paw.pos.lerp(sceneOut.paw.target, damp(sceneOut.paw.speed))`.

- [ ] **Step 4: Implement the stare rule.** `const STARE_AFTER_MS = 9000, STARE_FOR_MS = 3500;` quiet time counts from `Math.max(state.lastMouse, state.lastKey, lastLookAt || 0, state.sceneEndAt || 0)`; the automatic stare holds only while quiet time is in `[STARE_AFTER_MS, STARE_AFTER_MS + STARE_FOR_MS)` and no scene runs. The `"stare"` act and `sceneOut.stare` still force it.

- [ ] **Step 5: Implement the revived animations**
  - Pounce: next to the near-cursor ear twitch: `pointerNear > 0.55 && isIdle && !state.act && !state.scene && !prefersReducedMotion && now > (state.pounceAt || 0)` → `state.act = "pounce"; state.actUntil = now + 1400; state.pounceAt = now + rand(10000, 15000)`. In the swat branch, use the paw on the cursor's side unless it is `mousePawSide` while `mouseInUse`, then the other paw.
  - Stretch: in `markInput`, when it wakes a sleeping cat, `state.stretchBy = now + 10000`. In the frame, replacing the `wantStretch` block: `state.stretchBy && now < state.stretchBy && isIdle && !state.act && !state.scene && !prefersReducedMotion` → stretch for 1700 ms (as today) and `state.stretchBy = 0`; drop it once past the deadline. Remove `wantStretch`.
  - Pool: `idleActs` gains `"stretch"` and `"tail"`; durations map gains `tail: 1400`.
  - Loaf: replace `state.loaf = 0` with `state.loaf += ((asleep ? 1 : 0) - state.loaf) * damp(asleep ? 1.5 : 6)`, snapping to 0 below 0.003.

- [ ] **Step 6: Run the tests**

Run: `node --test scripts/test-cat3d-model.mjs scripts/test-cat3d-engine.mjs`
Expected: PASS.

- [ ] **Step 7: Commit** (main session): `K36: 3D scene runtime, short stare, pounce/stretch/loaf/tail come back`. Checkpoint: release build in 3D; see pounce (cursor near the head), stretch after waking, loaf while asleep, tail flick in the idle pool, stare ~3.5 s. Show the user.

### Task 3: Butterfly flight and mesh module

**Files:**
- Create: `src/cat3d/butterfly3d.js`
- Test: `scripts/test-cat3d-butterfly.mjs`

**Interfaces:**
- Produces (all plain JS, JSDoc-typed; no `import 'three'`, THREE is passed in):
  - `createFlight(rand: () => number, box: {x0,x1,y0,y1,z0,z1}, side: -1 | 1, outsideX: number): Flight` — `Flight = { pos:{x,y,z}, vel:{x,y,z}, mode:'enter'|'wander'|'land'|'perch'|'exit', target:{x,y,z}|null, done:boolean }`. Starts at `x = side * outsideX`, high in the box's y range, mode `'enter'`.
  - `stepFlight(f: Flight, dt: number /* s */, rand): void` — enter: fly into the box, then `'wander'`; wander: steer toward a waypoint redrawn every 0.8–1.6 s inside the box, max speed ~1.6 units/s, plus a vertical flutter bob; land: steer to `f.target`, switch to `'perch'` within 0.03; perch: `pos = target` (the model updates `target` each frame); exit: fly to `x = ±(outsideX + 0.5)` on the nearer side, `done = true` beyond `outsideX`.
  - `dodgeFlight(f, awayX: number, rand): void` — dart up and away from `awayX`, new waypoint, back to `'wander'` (also leaves `'perch'`).
  - `landFlight(f, point:{x,y,z}): void`, `leaveFlight(f): void`.
  - `createButterflyMesh(THREE, color: string): { group: THREE.Group, flap(nowMs: number, perched: boolean): void }` — thin dark body, two pairs of flat double-sided `MeshBasicMaterial` wings in `color` with a darker edge, wingspan ~0.22 units; flap ~9 Hz with a short glide every ~1.5 s; perched: slow open/close ~0.6 Hz. Faces its velocity (the model sets `group.rotation.y`).

- [ ] **Step 1: Write the tests** (seeded rand: `let s = 7; const rand = () => (s = s * 16807 % 2147483647) / 2147483647;`, box `{x0:-1.2,x1:1.2,y0:1.6,y1:3.0,z0:0.6,z1:1.5}`, `outsideX = 2.6`, dt 1/30):
  - `starts outside on its side`: `side 1` → `pos.x >= 2.6`; `side -1` → `<= -2.6`.
  - `enters, then wanders inside the box`: within 5 s mode is `'wander'`; then for 30 s every position is inside the box grown by 0.25 on each axis.
  - `dodge goes up and away`: after `dodgeFlight(f, f.pos.x - 0.3, rand)`, 0.3 s later `y` and `x` have both increased.
  - `lands and stays perched`: `landFlight(f, {x:0,y:2.2,z:1.0})` → within 4 s mode `'perch'` and distance < 0.03; 1 s more of steps keeps `pos` equal to `target`.
  - `leaves the frame`: `leaveFlight(f)` → within 6 s `done` and `|x| > 2.6`.
  - `mesh builds`: `createButterflyMesh` with a stub THREE is out of scope; instead check the export exists and has arity 2.

- [ ] **Step 2: Run to see them fail**

Run: `node --test scripts/test-cat3d-butterfly.mjs`
Expected: FAIL (module missing).

- [ ] **Step 3: Implement `src/cat3d/butterfly3d.js`** to the signatures above.

- [ ] **Step 4: Run the tests**

Run: `node --test scripts/test-cat3d-butterfly.mjs`
Expected: PASS.

- [ ] **Step 5: Commit** (main session): `K36: Butterfly flight and mesh for the 3D cat`.

---

## Wave 2

### Task 4: Keyboard-push scene

**Files:**
- Modify: `src/cat3d/catModel3d.js`

**Interfaces:**
- Consumes: `state.scene`, `sceneOut`, `sceneSteppers`, `kbScene`, `state.kbAway`, `endScene` (Task 2); `mouseSign`, `mousePawSide`, `keyboardGroup`, `keyGrid`, `KEYBOARD_X`, `keyboardBase`.
- Produces: `sceneSteppers.keyboard`.

- [ ] **Step 1: Implement `sceneSteppers.keyboard(scene, now, dt)`** with direction `dir = mouseSign` (the keyboard sits at `KEYBOARD_X * mouseSign`, the mouse at the other side) and push paw `mousePawSide === 'L' ? 'R' : 'L'`. Beats from `L = until - t0`: nudges `n = L < 20000 ? 3 : L < 25000 ? 4 : 5`; look at the keyboard centre 1.5 s; stare 1.5 s; each nudge = paw lands on the keyboard top near its inner end, slides with it 1.0 s (`kbScene.x += dir * NUDGE` with NUDGE ≈ 0.18), lifts 0.4 s, then a stare pause `p = clamp((L - 7200 - 1400 * n - 1000) / (n - 1), 1000, 3000)` ms; last push 0.7 s leaves a velocity that slides past the paw's reach with friction, then the keyboard tips about its far edge (`kbScene.tilt` toward `-dir`, `kbScene.x/y` adjusted to pivot) and falls with gravity; below the frame → `keyboardGroup.visible = false; state.kbAway = true`. Then look down at the fall point 2 s, look back with a slow blink (`state.blinkUntil = now + 500`), then nothing until `until`. Constants for NUDGE, reach, tip offset and gravity are yours to tune against the real window.

- [ ] **Step 2: Check the build and tests**

Run: `npm run build && node --test scripts/test-cat3d-model.mjs scripts/test-cat3d-engine.mjs`
Expected: build succeeds; PASS.

- [ ] **Step 3: In-app check** (main session): release build, throwaway HOME, renderer 3D. Wait 10 s idle; a keyboard scene comes half the time (if the first scene was the keyboard, the next one is the butterfly). Check: 3–5 nudges away from the mouse, fall out of the bottom, cat looks down; press a key mid-fall → keyboard at home and the key lands. Left-hand mouse: one run with a temporary, uncommitted `leftMouse: true` in `INITIAL_OPTIONS` → direction and paw flip.

- [ ] **Step 4: Commit** (main session): `K36: 3D cat pushes the keyboard off the desk`.

### Task 5: Butterfly scene (after Task 4: same file)

**Files:**
- Modify: `src/cat3d/catModel3d.js`

**Interfaces:**
- Consumes: Task 2's runtime; Task 3's `createFlight`, `stepFlight`, `dodgeFlight`, `landFlight`, `leaveFlight`, `createButterflyMesh` (import from `./butterfly3d.js`); `headGroup`, `earPivots`, `materials.fur`, `scene`, `state.earTw`, `SHAPE.headSize`.
- Produces: `sceneSteppers.butterfly`, `sceneCleanups.butterfly`.

- [ ] **Step 1: Implement**
  - Mesh built on first use, added to the three.js scene, hidden otherwise. Colour: of `['#ff9f1c', '#4cc9f0', '#ffd23f', '#f15bb5']`, the one farthest in RGB from `materials.fur.color` at scene start.
  - Box: in front of and around the head, from `headGroup`'s world position and `SHAPE.headSize` (never inside the head); `outsideX` just past the frame edge for the current camera.
  - Each frame: `stepFlight`, place the mesh, `flap`, face its velocity; `sceneOut.look` = butterfly position, `sceneOut.pupil = 1.5`.
  - Swats every 2.5–4.5 s when the butterfly is within reach: 0.4 s `sceneOut.crouch = 0.55`, then `sceneOut.paw = { side: x > 0 ? 'R' : 'L', mode: 'swat', target: butterfly position clamped to the paw's reach, speed: 26 }` for 0.35 s; when the paw is within 0.35 of the butterfly → `dodgeFlight`. Always a miss.
  - Once per scene, starting between 40 % and 60 % of `L`: `landFlight` on the nose or an ear tip (world point recomputed each frame as `target`); while perched 2–3 s: `sceneOut.crossEyes = 1`, look at it; then `state.earTw = now + 420` and `dodgeFlight`.
  - At `until - 3000`: `leaveFlight`; keep looking toward the exit for 1 s after `done`.
  - `sceneCleanups.butterfly`: hide the mesh.

- [ ] **Step 2: Check the build and tests**

Run: `npm run build && node --test scripts/test-cat3d-model.mjs scripts/test-cat3d-butterfly.mjs`
Expected: build succeeds; PASS.

- [ ] **Step 3: In-app check** (main session): the butterfly enters from a side, the head and eyes follow, swats miss, it lands once and the cat goes cross-eyed, it leaves the frame; move the mouse mid-scene → it vanishes at once; privacy on mid-scene → it vanishes.

- [ ] **Step 4: Commit** (main session): `K36: 3D cat hunts a butterfly`.

---

## Handoff gate (main session)

- [ ] `npm run build`; `node --test scripts/test-*.mjs`; `cd src-tauri && ../scripts/test-rust.sh` (no Rust changes, but this is the one whole-project run) — all pass.
- [ ] `python3 scripts/bench.py <pid> 20 scene` during a scene and `… 20 gap` in a gap, 3D, release build. Compare with K23 (awake idle 11.8 %, typing 30.0 %). Over budget → scene frame gap 50 ms (20 fps), measure again. Add a "3D idle scenes" section with the numbers to `docs/perf.md`.
- [ ] `docs/backlog.md` K36: status "step 1 (3D) done (local), 2D open" with what was checked.
- [ ] User reviews the 3D cat in the app. Step 2 (2D) gets its own plan after that review.
- [ ] Commit: `K36: Idle scenes step 1 checks and notes`.

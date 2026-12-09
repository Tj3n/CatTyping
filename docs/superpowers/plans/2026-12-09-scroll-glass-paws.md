# Scroll Glass Paws Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** When the user scrolls nearly vertically, the cat keeps its mouse paw on the mouse and presses the other paw to the glass in front of its face, swiping in the scroll direction. With the pointer at rest for 1 s the cat lets go of the mouse, sits upright and only swipes; while it moves the body keeps the mouse pose.

**Architecture:** The Rust hook's message loop decides. It tracks stillness and scroll angle, looks up the window under the pointer and under the cat (no Accessibility needed), and adds `glass: i8` and `still: bool` (1 up, -1 down, 0 off) to the `mouseWheel` event. A shared TS phase helper drives the alternating paws in the 3D model first, then in the 2D engine.

**Tech Stack:** Rust (Tauri v2, objc2, CoreGraphics, windows-sys), TypeScript, three.js 0.124 (`catModel3d.js`), 2D canvas.

**Spec:** `docs/superpowers/specs/2026-12-09-scroll-glass-paws-design.html`

> **Revision after the 3D review (2026-12-09):** the window lookup is gone (`window/scroll_target.rs`, `GlassCache`, the macOS and Windows list code); glass fires for any nearly vertical scroll. Task 1 below describes the first build. The 3D pose details live in the spec's Technical design.

## Global Constraints

- Stillness 1000 ms; dead zone 4 px; window answer cached 500 ms; axis sums decay with 150 ms; vertical when `sum_dy >= 2.0 * sum_dx` and `sum_dy > 0`.
- Glass hold 250 ms after the last glass wheel event (600 ms in the first build), then the swiping paw rests at the chest for `GLASS_SETTLE_MS = 700`, as after typing; a wheel event with `glass = 0` ends it at once.
- Paw cycle 1000 ms (700 ms in the first build), pressed for the first 0.6 of it; only the paw that is not on the mouse swipes (changed after the 3D review, 2026-12-09); the paw takes a new direction only when a new press starts; reduced motion holds `u = 0.3`.
- `glass` sign: positive = scroll up (page direction), same as `delta`.
- No new setting, no sound, no new locale strings.
- No Tauri window API calls (`outer_position`, `is_visible`, …) on the hook dispatcher thread.
- Keep CRLF line endings in CRLF files (`git ls-files --eol | grep w/crlf`): `lib.rs`, `input/hook.rs`, most of `window/`, most of `src/cat2d/`. New files use LF.
- Do not `cargo fmt`. No new clippy warnings over the baselines (macOS 109, Windows 66; `--tests` 123 / 77).
- Never run `cargo test` directly; use `scripts/test-rust.sh <filter>`.
- Implementers run no git commands.

## Review Focus

1. Slow two-finger trackpad scroll, where the line delta (axis 1) is 0: glass must still turn on, with the right direction, from the point deltas. The tap read is not unit-testable, so this is a manual check at the checkpoint.
2. Pet hidden, on another Space, or click-through (`WS_EX_TRANSPARENT` set by hit testing): never glass, never a panic. Pinned by `same_window_under` tests "pet missing" (Task 1). The Windows list builder always keeps the pet entry.
3. Key latency: the lookup runs on the thread that also carries key events. It runs only when still and vertical, at most once per 500 ms. Time it once at the checkpoint (expect < 3 ms).
4. Momentum scroll continuing after the pointer starts moving: the pose switches to the mouse pose at once (`still` false) and the window is looked up again. Pinned by `ScrollStill` "move resets" + `GlassCache` "clear" tests (Task 1).
5. Direction flip mid-run (scroll down, then up without pausing): the paw switches at its next press, never mid-stroke. Pinned by `stepGlassPaw` "latches only on a new press" (Task 2).

---

## Wave 1 (parallel): Task 1 and Task 2 share no files

### Task 1: Rust: the `glass` flag

**Files:**
- Create: `src-tauri/src/input/scroll_glass.rs`: `ScrollStill`, `ScrollAxes`, `GlassCache` with `#[cfg(test)] mod tests`
- Create: `src-tauri/src/window/scroll_target.rs`: `WinInfo`, `same_window_under`, `scroll_target_under_pet`, tests
- Modify: `src-tauri/src/input/mod.rs`, `src-tauri/src/window/mod.rs` (module lines)
- Modify: `src-tauri/src/input/hook.rs`: `RawHookMsg::MouseWheel`, `InputEvent::MouseWheel`, macOS tap, both Windows senders, dispatcher loop in `start_global_hooks`
- Modify: `src-tauri/src/window/macos.rs`: window-number cache + CG list builder
- Modify: `src-tauri/src/window/windows_zorder.rs`: HWND cache + `EnumWindows` list builder
- Modify: `src-tauri/src/lib.rs`: cache the handle in setup (next to `window::macos::make_pet_panel(&win)`, plus a `#[cfg(windows)]` twin)

**Interfaces:**
- Produces (JS event payload): `{ kind: 'mouseWheel', delta: number, glass: -1 | 0 | 1 }`.
- Produces (Rust):
  ```rust
  // input/scroll_glass.rs
  pub(crate) struct ScrollStill { .. }   // impl Default: "moved just now"
  impl ScrollStill { pub fn on_move(&mut self, p: (i32, i32), now: Instant) -> bool /* counted */; pub fn still_for(&self, now: Instant) -> Duration; }
  pub(crate) struct ScrollAxes { .. }    // impl Default: dir = -1
  impl ScrollAxes { pub fn on_scroll(&mut self, dx: i32, dy: i32, now: Instant); pub fn vertical(&self) -> bool; pub fn dir(&self) -> i8; }
  pub(crate) struct GlassCache { .. }    // impl Default
  impl GlassCache { pub fn get(&mut self, now: Instant, compute: impl FnOnce() -> bool) -> bool; pub fn clear(&mut self); }
  // window/scroll_target.rs
  pub(crate) struct WinInfo { pub id: u64, pub pid: u32, pub layer: i32, pub alpha: f64, pub rect: (f64, f64, f64, f64) } // x, y, w, h, top-left origin
  pub(crate) struct Insets { pub top: f64, pub left: f64, pub right: f64 }
  pub(crate) fn same_window_under(windows: &[WinInfo], our_pid: u32, pet_id: u64, insets: Insets, cursor: (f64, f64)) -> bool;
  pub(crate) fn scroll_target_under_pet(app: &AppHandle) -> bool;
  ```

- [ ] **Step 1: Write the failing tests** in `scroll_glass.rs` and `scroll_target.rs`:
  - `still_counts_only_moves_past_dead_zone`: `on_move((0,0),t0)`, then `on_move((3,0),t0+1500ms)` returns false and `still_for(t0+1500ms) >= 1500ms`. `on_move((5,0),…)` returns true and resets `still_for` to 0.
  - `still_starts_as_just_moved`: `ScrollStill::default().still_for(now) < 1s`.
  - `axes_vertical_diagonal_sideways`: `(0,-10)` → vertical, `dir() == -1`. `(10,10)` on fresh axes → not vertical. `(10,0)` → not vertical. `(3,10)` → vertical.
  - `axes_decay`: `(10,0)` at t0, then `(0,10)` at t0+1000ms → vertical (the old sideways travel decayed).
  - `axes_dir_survives_zero_dy`: `(0,5)` → `dir()==1`, then `(2,0)` → `dir()` still 1.
  - `cache_reuses_then_expires_then_clears`: compute is called once inside 500 ms, again after 500 ms, and again right after `clear()`.
  - `same_window_under` (build `WinInfo` lists front to back; pet id 1, our pid 7; the pet rect contains the cursor in the first two cases):
    - `same_window`: `[pet, B]` with B under both points → true.
    - `different_window`: `[pet, A (cursor only), B (cat only)]` → false.
    - `desktop_only`: `[pet]` → false.
    - `pet_missing`: `[B]` → false.
    - `our_menu_under_cursor`: `[menu (pid 7, id 2, cursor), pet, B]` → false.
    - `full_screen_dock_is_looked_through`: `[dock (layer 20, whole screen), pet, B]` → true. (Found at the checkpoint: the Dock's window covers the whole screen.)
    - `alpha_zero_overlay_skipped`: `[overlay (alpha 0, both points), pet, B]` → true.
    - `insets_move_cat_point`: a pet rect whose top inset pushes the centre below a window edge picks the lower window.

- [ ] **Step 2: Run them and see them fail**
  Run: `scripts/test-rust.sh scroll_glass` and `scripts/test-rust.sh scroll_target`.
  Expected: compile errors / FAIL (types not defined).

- [ ] **Step 3: Implement `scroll_glass.rs` and `same_window_under`**
  - `ScrollAxes::on_scroll`: decay both sums by `exp(-elapsed_ms / 150)`, add `|dx|`, `|dy|`; if `dy != 0`, `dir = dy.signum()`.
  - `same_window_under` algorithm: find the pet entry by `id == pet_id` (none → false). Cat point = centre of `(x + left, y + top, w - left - right, h - top)`. For each point, its target is the first window containing the point, skipping `id == pet_id` and `alpha <= 0`. Other apps' windows with `layer != 0` are skipped too; a target with `pid == our_pid` means no target. Return true only when both targets exist and their ids are equal.

- [ ] **Step 4: Run them and see them pass**
  Run: `scripts/test-rust.sh scroll_glass` and `scripts/test-rust.sh scroll_target`. Expected: all pass.

- [ ] **Step 5: Platform list builders and handle caches**
  - `macos.rs`: `static PET_WINDOW_NUMBER: AtomicU64` (0 = unset); `pub fn cache_pet_window_number(win: &WebviewWindow)` reads `windowNumber` through `with_native_window` (main thread). `pub(crate) fn scroll_target_under_pet(insets: Insets) -> bool` reads `CGWindowListCopyWindowInfo(OnScreenOnly | ExcludeDesktopElements, 0)` inside `autoreleasepool` into `WinInfo` (`kCGWindowNumber`, `kCGWindowOwnerPID`, `kCGWindowLayer`, `kCGWindowAlpha`, `kCGWindowBounds` via `cg_dict_i32`, `cg_dict_f64`, `cg_window_bounds`, `CfRefGuard`). The cursor comes from `crate::input::hook::macos_hook::cursor_pos_points()`. Then it calls `same_window_under` with `std::process::id()`.
  - `windows_zorder.rs`: `static PET_HWND: AtomicIsize`; `pub(crate) fn cache_pet_hwnd(win: &WebviewWindow)`. `pub(crate) fn scroll_target_under_pet(insets: Insets) -> bool` builds the list with `EnumWindows` (top to bottom). It skips `!IsWindowVisible`, `IsIconic`, `win_is_window_cloaked`, `WS_EX_TRANSPARENT` and `is_ignored_shell_window_class`, except the pet hwnd, which is always kept. Each entry gets layer 0, alpha 1, pid from `GetWindowThreadProcessId`, rect from `GetWindowRect`. The cursor comes from `GetCursorPos`.
  - `scroll_target.rs::scroll_target_under_pet(app)`: reads insets with `bubble_headroom::insets_log(app)` on macOS and `sanitize_insets_for_window(insets_phys(app), w, h)` on Windows. Both are managed-state reads, not window calls; on Windows `w`/`h` come from the pet entry, so the sanitizing can sit in the Windows builder. Then it dispatches to the platform function; other targets return false.
  - `lib.rs` setup: call `window::macos::cache_pet_window_number(&win)` right after `make_pet_panel(&win)`, and `window::windows_zorder::cache_pet_hwnd(&win)` in the Windows branch.

- [ ] **Step 6: Wire `hook.rs`**
  - `RawHookMsg::MouseWheel { delta: i16, dx: i32, dy: i32 }`.
  - macOS tap (`K_CG_EVENT_SCROLL_WHEEL`): also read `CGEventGetIntegerValueField(event, 96)` (PointDeltaAxis1, vertical) as `dy` and `97` (PointDeltaAxis2, horizontal) as `dx`; name them `K_CG_SCROLL_WHEEL_EVENT_POINT_DELTA_AXIS_1/2` next to the existing constant.
  - Both Windows senders (raw input `RI_MOUSE_WHEEL`, LL hook `WM_MOUSEWHEEL`): `dy: delta as i32, dx: 0`, with the comment `// shortcut: horizontal wheel (WM_MOUSEHWHEEL / RI_MOUSE_HWHEEL) is not tracked, so a diagonal Windows touchpad swipe can still show glass; track it once tested on a real Windows touchpad`.
  - `InputEvent::MouseWheel { delta: i16, glass: i8 }`.
  - Dispatcher: add `let mut still = ScrollStill::default(); let mut axes = ScrollAxes::default(); let mut glass_cache = GlassCache::default();` beside `moves`. In `RawHookMsg::MouseMove`, before `moves.on_move`: `if still.on_move((x, y), now) { glass_cache.clear(); }`. In `RawHookMsg::MouseWheel`, call `axes.on_scroll(dx, dy, now)`, then `glass = if still.still_for(now) >= GLASS_STILL && axes.vertical() && glass_cache.get(now, || crate::window::scroll_target::scroll_target_under_pet(&app)) { axes.dir() } else { 0 }`.

- [ ] **Step 7: Build and test**
  Run: `cd src-tauri && cargo build` → compiles. Then `scripts/test-rust.sh scroll_` → all pass.
  The controller runs clippy (macOS + Windows target) at the checkpoint.

---

### Task 2: 3D glass paws + shared phase helper

**Files:**
- Create: `src/cat/glassPaws.ts`
- Create: `scripts/test-glass-paws.mjs`
- Modify: `src/main.ts`: `InputEvent` `mouseWheel` member; `case 'mouseWheel'` passes `p.glass` to `cat3d` only (2D gets it in Task 3)
- Modify: `src/cat3d/cat3dEngine.ts`: `onMouseWheel`
- Modify: `src/cat3d/catModel3d.d.ts`: `wheel`
- Modify: `src/cat3d/catModel3d.js`: state, `wheel`, paw loop, feet, pads
- Modify: `scripts/test-cat3d-engine.mjs`

**Interfaces:**
- Consumes: event `{ kind: 'mouseWheel'; delta: number; glass: -1 | 0 | 1 }` (Task 1).
- Produces:
  ```ts
  // src/cat/glassPaws.ts
  export type GlassDir = -1 | 0 | 1;
  export const GLASS_HOLD_MS = 250;
  export const GLASS_SETTLE_MS = 700;
  export const GLASS_PERIOD_MS = 1000;
  export const GLASS_PRESS = 0.6;
  export interface GlassPawState { u: number; dir: -1 | 1 } // start: { u: -1, dir: -1 }
  /** Moves one paw to `t` ms into the glass run. Pressed: sliding along the glass, s 0..1. Lifted: returning, s 0..1. A paw takes `dir` only when a new press starts. */
  export function stepGlassPaw(st: GlassPawState, t: number, dir: -1 | 1, reducedMotion: boolean): { pressed: boolean; s: number };
  ```
  `Cat3dEngine.onMouseWheel(delta = 0, glass: GlassDir = 0): void`; `Cat3dHandle.wheel(delta: number, glass?: GlassDir): void`.

- [ ] **Step 1: Write the failing tests**
  - `scripts/test-glass-paws.mjs`:
    - `presses at the start, lifts after 600 ms`: at `t = 0` pressed with `s = 0`, at `t = 300` pressed with `s = 0.5`, at `t = 600` lifted with `s = 0`.
    - `latches only on a new press`: one state stepped with dir -1 at t = 0, then dir 1 at t = 200 → `st.dir === -1`. Stepped at t = 1010 (wrapped) with dir 1 → `st.dir === 1`.
    - `reduced motion holds a press`: any `t` gives `pressed: true, s: 0.5`.
  - `scripts/test-cat3d-engine.mjs`: change the wheel test to expect `[['wheel', -3, 0], ['wheel', 0, 0]]`. Add `glass passes through, off while paused or peeking`: `onMouseWheel(-3, -1)` gives `['wheel', -3, -1]`. After pausing (use the engine's pause entry the existing pause test uses) it gives `['wheel', -3, 0]`. Same for peeking, set up as the existing peek tests do.

- [ ] **Step 2: Run and see them fail**
  Run: `node --test scripts/test-glass-paws.mjs scripts/test-cat3d-engine.mjs`. Expected: FAIL (module missing; call shape differs).

- [ ] **Step 3: Implement `glassPaws.ts`, the engine, the `.d.ts` and `main.ts`**
  `stepGlassPaw`: `u = reducedMotion ? 0.3 : (t / GLASS_PERIOD_MS) % 1`. If `st.u < 0` or `u < st.u` (a wrap, which means a new press), set `st.dir = dir`. Store `st.u = u`. Pressed iff `u < GLASS_PRESS`, with `s = u / GLASS_PRESS`; otherwise `s = (u - GLASS_PRESS) / (1 - GLASS_PRESS)`. With reduced motion, latch on the first call only.
  Engine: `this.handle.wheel(delta, this.paused || this.peeking ? 0 : glass)`.

- [ ] **Step 4: Run and see them pass**
  Run: `node --test scripts/test-glass-paws.mjs scripts/test-cat3d-engine.mjs scripts/test-cat3d-model.mjs`. Expected: all pass. `test-cat3d-model.mjs`'s handle-key list does not change.

- [ ] **Step 5: Model: glass run state and the paw branch** in `catModel3d.js`
  - `state`: `glassAt: 0, glassUntil: 0, glassDir: -1`. `wheel(deltaY, glass = 0)`: call `scrollWheel(...)` as now. If `glass !== 0`: when `now > state.glassUntil`, set `state.glassAt = now` and reset both legs' glass states to `{ u: -1, dir: glass }`. Then `state.glassUntil = now + GLASS_HOLD_MS` and `state.glassDir = glass`. Otherwise `state.glassUntil = 0`.
  - Each leg gets `glass: { u: -1, dir: -1 }` and `glassAmt: 0`.
  - `const glassOn = now < state.glassUntil && !secure;` In the paw loop, a new branch right after `if (paw.held) {…}` and before the mouse-paw branch: `else if (glassOn && side !== mousePawSide && sinceTap > PAW_STROKE_MS + 110)`. In it: `paw.mode = "glass"`, `const { pressed, s } = stepGlassPaw(paw.glass, now - state.glassAt, state.glassDir, prefersReducedMotion)`, and the target from the constants below, then `paw.pos.lerp(pawTargetTemp, damp(22))`.
  - Target constants (starting values, tuned at the checkpoint): `GLASS_X = 0.3`, `GLASS_Y_HIGH = 1.45`, `GLASS_Y_LOW = 1.0`, `GLASS_Z = 1.15`, `GLASS_LIFT_Z = 0.14`, `GLASS_DRIFT_X = 0.04`. Pressed: `y` eases from start to end, where down runs HIGH→LOW and up runs LOW→HIGH (`paw.glass.dir`); `z = GLASS_Z`; `x = sideSign * (GLASS_X - GLASS_DRIFT_X * s)`. Lifted: `y` eases from end back to start, `z = GLASS_Z - GLASS_LIFT_Z * Math.sin(Math.PI * s)`, `x` eases back to `sideSign * GLASS_X`. Use the file's existing easing helper if one exists, otherwise `smoothstep(0, 1, s)`.
  - The head faces the viewer while `glassOn`: add a `glassOn ? 0 :` case early in the `nodGoal` chain. Do the same for the yaw goal, whichever variable drives the head's left/right turn.

- [ ] **Step 6: Model: sole to the viewer and pads**
  - Per leg: `paw.glassAmt += ((paw.mode === "glass" ? 1 : 0) - paw.glassAmt) * damp(12)`, then `paw.foot.rotation.x = GLASS_SOLE_TILT * paw.glassAmt` with `GLASS_SOLE_TILT = -1.9`. Set this next to `poseLeg`, which only sets the position today.
  - Pads: when the legs are built, add to each `footGroup` one palm pad (`makeEllipsoid`, about `0.085 × 0.02 × 0.075` at `(0, -0.105, -0.04)`) and four toe beans (about `0.035 × 0.015 × 0.035`, in an arc at `z ≈ 0.13…0.17`, `x ≈ ±0.045, ±0.12`, `y = -0.1`). They use a new `materials.pad` (`MeshBasicMaterial`, `#f2a0b0`) and are visible only while `paw.glassAmt > 0.3`. Match the foot meshes' `renderOrder` (pads above `footFill`).
  - Frame pacing: `wheel` already marks input, so the full frame rate holds during glass. Do not touch the pacing.

- [ ] **Step 7: Re-run tests**
  Run: `node --test scripts/test-glass-paws.mjs scripts/test-cat3d-engine.mjs scripts/test-cat3d-model.mjs`. Expected: all pass.
  The controller runs `npm run build` and the visual tuning at the checkpoint.

---

## Checkpoint A (controller)

- [ ] Read both diffs. Check CRLF in edited CRLF files (`git diff --stat` + `git ls-files --eol` on the touched files).
- [ ] `npm run build`; `cd src-tauri && cargo build && cargo clippy` (≤ 109), `PATH="$PWD/../scripts/check-windows:$PATH" cargo clippy --target x86_64-pc-windows-msvc` (≤ 66), `cargo clippy --tests` (≤ 123 / 77); `../scripts/test-rust.sh`; `node --test scripts/test-*.mjs`.
- [ ] `npx tauri build --bundles app`, then launch with `HOME=/tmp/kurocat-run-home` with 3D on. Park the pointer in a window behind the cat, wait 1 s, run `scripts/synth.py scroll down 20`, then `scroll up 20`, and screenshot with `screencapture -x -R` (bounds from `swift scripts/windows.swift CatTyping`). Tune the Task 2 constants until both paws sit on the glass in front of the chest with pads showing.
- [ ] Time `scroll_target_under_pet` once (temporary `eprintln!` of the elapsed time; remove it after).
- [ ] Commit `K50: Glass paws when scrolling the window behind the cat (Rust + 3D)`, with the spec and plan.
- [ ] Ask the user to try it: a real trackpad (slow scroll, sideways swipe, natural scrolling on) and a mouse wheel. 2D waits for their OK on the 3D look.

---

## Wave 2: Task 3: 2D glass paws (after the user's 3D review)

**Files:**
- Modify: `src/cat2d/catEngineShared.ts`: `PawMode` gains `'glass'`; `PawState` gains `glass: GlassPawState`
- Modify: `src/cat2d/catEngine.ts`: `onMouseWheel`, glass run fields, `updatePaw`
- Modify: `src/cat2d/catDrawPaws.ts`: `drawPaw` glass case, drawn with `drawGlassPaw`
- Modify: `src/main.ts`: `engine?.onMouseWheel(p.delta, p.glass, p.still)`

**Interfaces:**
- Consumes: `stepGlassPaw`, `GlassPawState`, `GlassDir`, `GLASS_HOLD_MS`, `GLASS_SETTLE_MS` from `src/cat/glassPaws.ts` (Task 2). After a run, the swiping paw takes the typing-raised target for `GLASS_SETTLE_MS`, then rests, as in 3D.
- Produces: `KuroCatEngine.onMouseWheel(delta = 0, glass: GlassDir = 0, still = false): void`.

- [ ] **Step 1: Engine state and `onMouseWheel`**
  Fields `glassAt = 0`, `glassUntil = 0`, `glassDir: -1 | 1 = -1`, `glassStill = false` (from the event's `still`; upright pose when true, as in 3D). In `onMouseWheel`, glass ≠ 0 goes first, before the `mouseVisible` early return. It runs the same run start/extend logic as in 3D; when `still` is true it calls `wakeCat(now, 'abrupt')`, sets a `leftPaw` in `'mouse'` mode back to `'idle'` and returns (upright: no `mouseScrollFlash`, no `pad.onScroll`, as 3D skips `scrollWheel`; the 2D mouse lean follows `leftPaw.mode`, so the cat sits upright); otherwise it falls through to today's body so the mouse paw keeps scrolling the mouse. No `glassStill` field is needed in 2D. With glass = 0, it sets `glassUntil = 0` and runs today's body unchanged.

- [ ] **Step 2: `updatePaw` branch**
  After the `scenePaw` branch and before `groom`: `else if (paw !== this.leftPaw && now < this.glassUntil && !heldKey && !this.gamepadActive && !this.privacyMode)` (only the paw that is not on the mouse swipes; `leftPaw` keeps its mouse mode). In it: `paw.mode = 'glass'`; take `stepGlassPaw(paw.glass, now - this.glassAt, this.glassDir, reducedMotion)`. Use the reduced-motion flag the engine already reads; if there is none, use `matchMedia('(prefers-reduced-motion: reduce)').matches`, cached. The target uses the same rules as 3D in 2D coordinates, in front of the face: `x` stays a little out to the paw's side of the face for the whole stroke, and the paw is drawn 0.85× at the bottom. `y` runs between a high point at eye level and a low point at the chin, starting values to tune on screenshots. Lifted, `y` returns and the paw shrinks slightly instead of moving in z.
  Add `'glass'` to the list that resets special modes to `poke` / `idle`, and to the guard before the poke/idle logic.

- [ ] **Step 3: Drawing**
  In `drawPaw`, after `drawPlumpCatArm` for the glass arm, draw the paw with `drawGlassPaw(ctx, px, py, size, fill, outline)` from `src/cat/glassPaws.ts` (the function the 3D sprite uses), with the paw fill and the outline colour `drawPrivacyPawCap` uses (custom skins and ragdoll included), tilted outward a little like 3D. No new paw-drawing function.

- [ ] **Step 4: Wire `main.ts`, then test**
  Run: `node --test scripts/test-glass-paws.mjs scripts/test-cat2d-math.mjs`. Expected: pass. The controller runs `npm run build` and a 2D screenshot check as in Checkpoint A (2D renderer), then commits `K51: Glass paws in 2D`.

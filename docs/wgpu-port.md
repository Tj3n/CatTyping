# K54 wgpu port: plan

Port CatTyping's whole front end (3D cat, 2D cat, menus and overlays, sounds) from TypeScript in a webview to Rust, with
wgpu as the one renderer. 3D first, then 2D, then sounds, then the UI. The JS layers (three.js, the 2D engine, the
HTML UI) stay in the build as a selectable fallback until the last phase deletes them (Tien, 2026-12-10).

Status: decided, phase 0 ready to start. Base: branch `k53-wgpu-spike` at `baa6dab` (spike, on top of K50-K52, which
are not on `main` yet). Work branch: `k54-wgpu-port`. This file goes into the repo as `docs/wgpu-port.md` in P0.

---

## 1. What the project is, from the port's point of view

**What it does.** A transparent always-on-top window with a cat at a keyboard. A global input hook (Rust) sees every
key, mouse move, click, wheel, trackpad and gamepad event; the cat reacts (paws press the matching keys, eyes follow the
pointer, idle acts, moods, sleep, petting, AI-agent status bubbles). Two looks: a 2D canvas cat and a 3D three.js cat.
A side menu window holds the settings. Settings persist in Rust.

**Main flow today.**

```
OS hooks (Rust: input/hook.rs, trackpad, gamepad, privacy, game_detect)
   │ app.emit("kuro-input" | "kuro-cursor" | 20+ more events)
   ▼
WebContent process: main.ts ──► KuroCatEngine (2D, catEngine.ts)  ──► <canvas> 2D
                         └────► Cat3dEngine adapter ──► catModel3d.js (three r124) ──► WebGL
                         └────► DOM overlays: name tag, agent bubbles, chips, inline menu, toast
   │ invoke(47 commands): update_settings, window moves, MCP config, ...
   ▼
Rust: config.rs (settings, the single persisted copy), window/*, tray, agents/mcp.rs
Side menu window (menu.html → menuMain.ts + style.css) ── invoke / listen ──► Rust
```

**Where the code is** (lines today):

| Part | Files | Lines | Kind |
|---|---|---|---|
| 2D engine | `src/cat2d/catEngine.ts` | 4,549 | behaviour state + pacing + pose + drawing in one class; `update()` alone is ~950 lines |
| 2D drawing | `src/cat2d/catDraw*.ts`, `catEngineShared.ts`, `cat2dMath.ts`, `cat2dScenes.ts`, `devices/*` | ~5,700 | Canvas 2D: quadratic/bezier/ellipse paths, 25 linear + 3 radial gradients, 39 `shadowBlur`, 15 `clip`, `globalAlpha`, a little text |
| 3D model | `src/cat3d/catModel3d.js`, `butterfly3d.js` | 3,502 | three r124 scene graph, geometry generators, animation, picking, canvas-painted coat textures |
| 3D adapter | `src/cat3d/cat3dEngine.ts`, `cat3dMap.ts`, `modelCoats.ts` | 1,042 | behaviour scheduling (acts, scenes, sleep), vk maps, pacing (`frameGap3dMs`) |
| Shared behaviour | `src/cat/*` | 1,234 | pet interaction, annoyance, glass paws, shake detector, skins, DOM name tag |
| Orchestration | `src/main.ts` | 1,986 | event routing, engine switching, hit tests, settings copy |
| UI | `src/menu/*`, `pet.css`, `index.html`, `menu.html`, `agents/*`, `updateToast.ts` | ~6,700 | side menu window, inline menu, bubbles, name tag, toasts |
| Sound | `src/audio.ts` | 1,422 | Web Audio: oscillators, gains, biquads, 4 mp3 buffers |
| Rust app | `src-tauri/src/**` | 33,834 | hooks, windows, MCP, settings, tray. 15 files use Tauri; 134 `AppHandle` lines, 68 emits, 47 commands |

**Logic, render, UI.**
- Pure logic: what the cat does and when (typing state, moods, acts, scenes, sleep, petting, glass paws, pacing tiers,
  agent bubble lifecycle), settings rules, keyboard layouts, i18n. Today it is spread across `catEngine.ts`,
  `cat3dEngine.ts`, `src/cat/*` and `agentCompanion.ts`, partly duplicated between 2D and 3D.
- The command set both engines already share is the de facto behaviour API: `PetInteractionTarget` and
  `AgentCompanionTarget` (`triggerHappyDemo`, `triggerSleepDemo`, `applyRemotePet`, `setDragging`, `onKeyDown`, ...).
  The core's commands copy this set.
- Presentation logic: how a state looks (poses, paw paths, tubes, decals, spline motion). CPU only, no GPU.
- Render: three.js/WebGL and Canvas 2D calls.
- UI: DOM + CSS menus and overlays.

**Important state today.** Persisted settings: Rust `config.rs`, mirrored in `main.ts`. Behaviour state: inside each
engine object (2D and 3D separately). Window state (peek edge, drag, visibility, scale): Rust `window/*`, pushed to JS
by events. Agent sessions: Rust `agents/*` → `agentCompanion.ts`.

**Hardest parts.**
1. `catEngine.ts`: 4.5k lines with behaviour, pacing and drawing mixed; one 950-line `update()`.
2. 2D drawing semantics: `shadowBlur` (no GPU vector library has it), gradients, clip, thin strokes at 1x.
3. 3D coats painted with canvas into textures, key labels (text).
4. Replacing Tauri: once the webview is gone, Tauri gives Rust windows no mouse, keyboard or IME events, and Tauri also
   does the bundling (DMG, NSIS) and signing flow.
5. Text everywhere in the UI, in 9 locales including ja, ko, zh-CN, zh-TW.

**What to drop or simplify.** The JS↔Rust event layer (25 events, 47 commands) disappears: everything runs in one
process. `main.ts` routing becomes a typed event enum. The 2D name tag drawn in the canvas and the DOM name tag
become one UI overlay. Two pacing implementations (2D tiers, `frameGap3dMs`) become one module.

**Spike evidence (K53, `docs/perf.md`).** Native wgpu 3D vs three.js K52, same scene: instructions −44 %, CPU 19 % →
10 %, memory 194 → 113 MB, 0.1-0.15 ms CPU per frame. The webview kept for the UI idles at 0.010 G instructions/s.

---

## 2. Architecture decisions

| # | Question | Decision | Why, and what was rejected |
|---|---|---|---|
| A1 | Render the 3D cat with pure wgpu? | **Yes, wgpu (31, Metal; DX12 later).** | The spike drew the same scene for about half the cost. Bevy: an engine around an unlit 60-mesh scene, owns the loop. |
| A2 | Menu and UI in what? | **Superseded 2026-12-11 (§11.7): not built.** **egui on the same wgpu device** (`egui`, `egui-wgpu`, `egui-winit`). Not GPUI, not a hand-written wgpu UI. | Overlays (bubbles, name tag, inline menu) draw in the pet window over the cat: egui paints into our own render pass. GPUI cannot share a window or a wgpu surface (its `surface()` takes YCbCr only, no custom shaders upstream), owns the event loop, and is a git-pinned API with no semver. A hand-written wgpu UI means writing text shaping, CJK fonts, IME, accessibility and widgets. egui has text, IME, AccessKit and a headless test harness (`egui_kittest`). Cost: the menus get restyled (same palette and spacing, not pixel-identical CSS). |
| A3 | App shell | **Superseded 2026-12-11 (§11.7): not built.** **Tauri until P5, then winit + `tray-icon` + `muda`** (the crates Tauri uses) and **`cargo-packager`** for DMG/NSIS. P5.1 swaps the shell while the HTML UI keeps running in `wry` (Tauri's webview crate) behind a temporary IPC shim, so the app works at every step. | Without a webview Tauri delivers no input events to our windows. Big-bang (shell + whole UI in one phase) leaves no working app for weeks and nothing to verify against. |
| A4 | 2D vector backend | **Superseded 2026-12-11 (§11.7): not built.** **lyon tessellation + our wgpu pipelines (4x MSAA, already used in 3D)**, gradients in the shader, clip with the stencil, `shadowBlur` as an offscreen layer + separable Gaussian blur. | Predictable CPU cost (tessellating a few hundred paths: well under 1 ms), small stable dependency, one pipeline style for 2D and 3D. tiny-skia: CPU raster of 1.6 MP at 30 fps costs more CPU than the whole spike frame. vello: compute pipeline, memory and maturity unknown. **Exit criterion:** if P3.3's pixel diff fails on thin strokes at 1x after one AA fix round, switch the backend to vello behind the same `Canvas2d` trait. |
| A4b | Canvas textures of the 3D model (round 8 ruling) | **`cat-raster`: the canvas op list replayed with CoreGraphics** (the engine under WebKit's canvas), text with CoreText through `cat-text`, which resolves fonts as WebKit does. Windows (P7): the same op list through tiny-skia (`cat_raster::skia`), text from the font files through fontdb and ttf-parser, both also checked on macOS against WebKit's PNGs. | Pixel parity with the webview's canvas for free (worst texture 0.68 % of pixels over 24/255), Painters stay `Canvas2d` calls, so a backend swap does not touch them. |
| A5 | Text | **`ab_glyph` glyph atlas** for key labels (the rasteriser egui itself uses); everything else is UI text through egui. The 2D canvas name tag moves to the UI overlay. | One font stack. System fonts loaded by path, CJK fallback list per platform. |
| A6 | Sound | **`rodio`** (cpal output, symphonia mp3) with a small synth module (oscillator, envelope, biquad) for the Web Audio recipes. | Covers mixing and mp3; the synth part is ~300 lines. |
| A7 | Threads and state | Main thread: OS events and windows. **One `cat` thread owns core + scene + renderer (+ the pet window's UI)**, fed by a channel, paced by the core. Other threads read an immutable **`HitSnapshot`** published each frame (`arc-swap`). No `Arc<Mutex<Cat>>`, no new statics. | The spike's global `Sender` and mutex go away; the cursor-poll thread never blocks on the renderer. |
| A8 | Settings ownership | **`SettingsStore` in the app is the only writer** (load, migrate, patch, persist). Core, scenes and UI get immutable copies or patches; UI sends `UiAction::SetSetting(patch)`. The `Settings` type moves to `cat-core`. | One writer, no drift between copies. |
| A9 | Behaviour during the port | **Port 1:1, no behaviour changes.** Shared where the TS already shares (`src/cat/*`, the two Target interfaces, pacing). Where 2D and 3D differ today, both variants stay, named, in the core. Unifying them is separate work after P6. | Parity tests can only pin a 1:1 port. |
| A9a | Exception to A9: native pacing (Tien, round 9) | **The native backend draws at the fps cap, min(cap, 30) fps while asleep; no activity-based throttling.** Frames sit on the cap's grid (late wakes don't add up); cap 0 ("Unlimited") is held to the display's rate by the swap chain (Fifo), with a 240 fps floor. `Cat3d::set_fixed_pacing`, on in the app only. Pause (game mode, GPU eco), the renderer switched off and the hidden view still stop frames. The `js` backend and the model parity keep `frameGap3dMs`. | Tien's request: steady motion over the JS heuristics. Costs instructions in step with the frame rate; the per-frame cost under the pointer is the collar repaint (Perf backlog). Its own commit (2c2215d), so it reverts alone. |
| A9b | Native 3D emits (Tien, round 9) | **With the native cat active, the webview gets only what it still reads:** `kuro-input` without trackpad contacts or privacy typing, mouse moves once per 180 ms (every move while dragging); `kuro-cursor` only when the hover state or the key under the pointer changes. Keys, clicks and the wheel still go out (sounds, taps, agent activity). Trackpad contacts are filtered since P6 (before, only the doc said so). | Rust feeds the native cat directly; the webview's 3D path is gone in this mode. Own commit (4a3e58b). |
| A10 | Fallback while porting | The JS renderers and HTML UI stay until P6. Selection: hidden setting `render_backend = native | js` (env `CATTYPING_RENDER_BACKEND` overrides). macOS default flips to `native` per renderer when it passes its phase gate. Windows default stays `js` until P6 (untested native; Tien accepts testing Windows later). If wgpu fails to start, the app falls back to `js` (and after P6 to the 2D native renderer's error screen + log). **P6 removed the setting, the env and the `js` path; a failed start shows `toast.renderer_unavailable` in the pet.** | Keeps a working comparison and a safety net. |
| A11 | Workspace | **Root `Cargo.toml` workspace**, crates in `crates/`, the app stays `src-tauri/` (package `kuro-cat-pet`) until P6 renames it `crates/cat-app` (not done: Tauri stays since P5 was dropped, and `src-tauri/` is its layout). Target dir moves to `./target`; scripts and CLAUDE.md follow in P0. | One `cargo test --workspace`, one lockfile. |
| A12 | Dependency rules are checked, not hoped for | `scripts/check-deps.sh` runs `cargo tree -e normal -p <crate>` and fails on any forbidden crate (table in §4). Part of `scripts/check.sh`. | Keeps core and scenes free of GPU/UI/OS by construction. |

---

## 3. Architecture

```
            ┌──────────────────────────── cat-app (src-tauri → crates/cat-app) ─────────────────────────────┐
 OS events ─►  shell (Tauri → winit)   input/ window/ agents/ tray   config::SettingsStore (only writer)   │
            │        │ CoreEvent (channel)                         ▲ UiAction / AppCommand (channel)       │
            │        ▼                                             │                                       │
            │  runtime: cat thread ── CatCore.handle/tick ──► CatSnapshot ──► Cat3d / Cat2d .update()      │
            │        │                       │ Effects (sounds, bubbles)          │ DrawList / Canvas2d ops   │
            │        │                       ▼                                    ▼                          │
            │        │                   cat-audio                         cat-render (wgpu) ◄─ cat-ui (egui)│
            │        └── publishes HitSnapshot (arc-swap) ◄── read by hit_test / cursor poll thread          │
            └───────────────────────────────────────────────────────────────────────────────────────────────┘
```

Dependency graph (arrow = "depends on"):

```
cat-app ──► cat-ui ──► cat-core
   │  ├──► cat-audio ──► cat-core
   │  ├──► cat-render ──► cat-scene3d ──► cat-core
   │  │         │   └───► cat-canvas      └──► cat-canvas
   │  │         └──► (wgpu, lyon, ab_glyph, egui-wgpu)
   │  ├──► cat-scene2d ──► cat-core, cat-canvas
   │  └──► cat-scene3d
cat-canvas ──► (nothing but std; serde for the recorder)
```

---

## 4. Crates: responsibility, API, allowed dependencies

Signatures are names and shapes only; the implementing phase fixes details.

**`cat-core`**: what the cat does and when, plus shared data. Pure: no IO, no clock reads, no threads.
- `CatCore::new(settings: &Settings, seed: u64, now_ms: f64) -> CatCore`
- `CatCore::handle(&mut self, ev: CoreEvent, now_ms: f64) -> Effects`
- `CatCore::tick(&mut self, now_ms: f64) -> Effects`
- `CatCore::snapshot(&self) -> &CatSnapshot`
- `CatCore::next_frame_in_ms(&self, now_ms: f64) -> Option<f64>` (None = no frames needed)
- `enum CoreEvent { Key{vk, down, repeat}, Button{button, down}, MouseMove{x, y}, Wheel{dy}, Cursor{rel_x, rel_y, inside}, Trackpad(TrackpadEvent), Gamepad(GamepadSnapshot), Pet(PetCommand), Agent(AgentEvent), Settings(SettingsPatch), Window(WindowState), Privacy{active}, Pause{reason, on}, GameActive(bool) }`
- `enum PetCommand` mirrors `PetInteractionTarget` + `AgentCompanionTarget` (Happy, Cross, Boop, ChinScratch, Dizzy, Sleep, Curious, Wake, TailPat, RemotePet{zone, x}, RemoteTap{zone}, CallName, Drag{on, vel}).
- `struct Effects { sounds: Vec<SoundId>, bubbles: Vec<BubbleChange>, ... }`
- `Settings`, `SettingsPatch`, `settings::rules::applies(option, renderer) -> bool`; `i18n::Catalog::{load, t}`; `keys::{code_for_vk, vk_for_code}`; `devices::KeyboardLayout`; `skins::{Coat, Breed}`; `agents::AgentBoard::{apply, expire, bubbles}`; `time::Rng`.
- May depend on: `serde`, `serde_json`, `glam`. **Never:** wgpu, lyon, egui*, winit, tauri, wry, objc2*, windows*, rodio, any IO.

**`cat-canvas`**: the Canvas 2D drawing contract shared by 2D drawing, coat painting and tests.
- `trait Canvas2d { save, restore, translate, rotate, scale, set_transform, begin_path, move_to, line_to, quad_to, cubic_to, arc, ellipse, close_path, fill(&Paint), stroke(&Paint, &StrokeStyle), clip, set_alpha, set_shadow(Option<Shadow>), fill_text(&str, x, y, &TextStyle) }`
- `Paint::{Solid, Linear, Radial}`, `StrokeStyle{width, cap, join, dash}`, `Shadow{blur, color, dx, dy}`
- `Recorder: Canvas2d` → `Vec<Op>` (serde JSON, same shape as the node recorder in `scripts/parity/lib/recorder.mjs`).
- May depend on: `serde`. **Never:** anything else in the workspace, GPU, UI, OS.

**`cat-scene3d`**: the 3D cat as CPU data: build, animate from `CatSnapshot`, pick, anchors.
- `Cat3d::new(look: &Look3d, aspect: f32) -> Cat3d`; `update(&mut self, snap: &CatSnapshot, now_ms: f64)`; `draw_list(&self) -> DrawList<'_>`; `pick(&self, ndc: Vec2) -> Pick`; `anchors(&self) -> Anchors`; `meshes(&self) -> &MeshSet`
- `Pick::{Key(u32), Body(Zone), None}`, `Anchors { head, chin, collar, paws, stage_rect }` in window pixels.
- `coat::paint_layers(coat: &Coat, c: &mut dyn Canvas2d)`.
- May depend on: `cat-core`, `cat-canvas`, `glam`. **Never:** wgpu, egui, OS, `cat-scene2d`.

**`cat-scene2d`**: the 2D cat as CPU data: pose and paws from `CatSnapshot`, drawing through `Canvas2d`, picking.
- `Cat2d::new(look: &Look2d, viewport: Viewport) -> Cat2d`; `update(&mut self, snap: &CatSnapshot, now_ms: f64)`; `paint(&self, c: &mut dyn Canvas2d)`; `pick(&self, p: Vec2) -> Pick`; `anchors(&self) -> Anchors`
- May depend on: `cat-core`, `cat-canvas`, `glam`. **Never:** wgpu, lyon, egui, OS, `cat-scene3d`.

**`cat-render`**: everything wgpu; draws what scenes and UI describe; no decisions.
- `Gpu::new() -> Result<Gpu>`; `WindowSurface::new(&Gpu, handle: impl HasWindowHandle + HasDisplayHandle, size_px, scale) -> Result<WindowSurface>`; `WindowSurface::resize`
- `Renderer3d::new(&Gpu, &MeshSet)`, `draw(&mut self, frame: &mut Frame, list: &DrawList)`
- `Renderer2d::canvas(&mut self) -> LyonCanvas<'_>` (impl `Canvas2d`), `draw(&mut self, frame: &mut Frame)`
- `Outline`, `Blur`, `TextureCache`, `GlyphAtlas`, `UiPainter` (P5), `FrameStats`, `Offscreen::{render, read_png}`
- May depend on: `cat-canvas`, `cat-scene3d` (DrawList, MeshSet types), `wgpu`, `lyon`, `ab_glyph`, `egui-wgpu` (P5), `raw-window-handle`. **Never:** `cat-core` behaviour calls, tauri, winit, objc2, windows.

**`cat-audio`** (P4): plays sounds the core asks for.
- `AudioEngine::new() -> Result<AudioEngine>`; `play(&self, id: SoundId, params: SoundParams)`; `set_volume(&self, v: f32)`
- May depend on: `cat-core` (SoundId only), `rodio`. **Never:** render, UI, scenes.

**`cat-ui`** (P5): egui views. Model in, actions out; never mutates state.
- `PetOverlay::show(ctx: &egui::Context, m: &OverlayModel) -> Vec<UiAction>`; `InlineMenu::show(...)`; `SettingsWindow::show(ctx, m: &SettingsModel) -> Vec<UiAction>`; `fonts::install(ctx, locale)`; `theme::apply(ctx)`
- `enum UiAction { SetSetting(SettingsPatch), PressVirtualKey(u32), Pet(PetCommand), OpenSettings, CloseMenu, CopyMcpConfig, ..., Quit }`
- May depend on: `cat-core`, `egui`. **Never:** wgpu, `cat-render`, scenes, OS crates.

**`cat-app`** (today `src-tauri`, package `kuro-cat-pet`): wiring and lifecycle; all OS code.
- `runtime::CatRuntime::spawn(view: PetView, settings: Settings) -> RuntimeHandle`; `RuntimeHandle::{send(CoreEvent), hits() -> Arc<HitSnapshot>, stop()}`
- `HitSnapshot::{key_at(rel), zone_at(rel), ui_rects()}`; `config::SettingsStore::{load, patch, subscribe}`; `view::{macos, windows}::PetView`
- P5: `shell::run(app)` (winit `ApplicationHandler`), `shell::tray`, `shell::ipc_shim` (temporary, deleted in P6)
- May depend on: everything. Business rules found here during the port move down to `cat-core`.

---

## 5. Directory tree (end state, after P6)

```
Cargo.toml                          workspace: members, [workspace.dependencies], shared lints
docs/wgpu-port.md                   this plan
crates/cat-core/src/
  lib.rs                            re-exports, crate rule in the doc comment
  time.rs                           Rng (xorshift, seeded); time is always passed in
  input.rs                          CoreEvent and input types
  keys.rs                           vk <-> code maps, coding-key pools per paw
  pacing.rs                         frame gap tiers (frameGap3dMs + computePacingTier), fps cap
  settings/mod.rs                   Settings, SettingsPatch, defaults, normalisers (from config.rs)
  settings/rules.rs                 which options apply to 2D/3D/desk (menu2dOnly, deskOptions)
  i18n.rs                           Catalog over locales/*.json (i18n.ts + src-tauri i18n.rs)
  skins.rs                          coats and breeds (catSkins.ts, modelCoats.ts)
  devices.rs                        keyboard, MacBook, trackpad layouts (devices/*.ts)
  agents.rs                         AgentBoard: agent sessions and bubble lifecycle
  behaviour/mod.rs                  CatCore: handle, tick, snapshot, next_frame_in_ms
  behaviour/snapshot.rs             CatSnapshot: everything presenters read
  behaviour/typing.rs               held keys, paw choice, tail keys, key bubbles
  behaviour/pointer.rs              gaze target, pointer speed, curious, buttons, wheel
  behaviour/mood.rs                 moods, annoyance, cross
  behaviour/petting.rs              pet, tap, boop, chin, dizzy, drag, scruff, shake
  behaviour/sleep.rs                idle milestones, sleep, loaf, wake
  behaviour/acts.rs                 small idle acts, scene scheduler
  behaviour/glass_paws.rs           glass paws
  behaviour/window.rs               peek edge/preview, visibility, privacy, pause, game mode
crates/cat-core/tests/              scenarios.rs (scripted timelines), parity_behaviour.rs, fixtures/
crates/cat-canvas/src/              lib.rs (trait, paints), path.rs, recorder.rs
crates/cat-scene3d/src/
  lib.rs                            Cat3d
  math.rs, curves.rs, geom.rs       three r124 conventions, curves, geometry generators
  draw_list.rs                      DrawList, DrawItem, CapInstance, MeshSet, dirty ranges
  pick.rs                           ray picking with bounding-sphere early-out
  coat.rs                           coat looks; textured layers painted through Canvas2d
  model/mod.rs                      scene build and per-frame update order
  model/keyboard.rs, mouse.rs       desk devices
  model/body.rs, head.rs, face.rs   body, head, ears, decals, eyes, mouth, whiskers
  model/legs.rs, tail.rs            leg tubes and paw poses, tail
  model/acts.rs                     act, mood, sleep and petting poses
  model/extras.rs                   collar, glass paws, pad, chip anchors
  scenes/butterfly.rs               butterfly flight
crates/cat-scene3d/tests/           fixtures/ (three r124), geometry + parity_model.rs
crates/cat-scene2d/src/
  lib.rs                            Cat2d
  viewport.rs                       viewport and peek transforms, client <-> logical
  pose.rs                           spine, shoulders, live motion, pad, drag tilt
  paws.rs                           paw targets and strokes
  hit.rs                            cat zones, key hit
  draw/cat.rs, draw/custom.rs       body, head, face; custom breeds
  draw/desk.rs                      desk, keyboard, MacBook, trackpad, mouse, gamepad
  draw/scenes.rs, draw/outline.rs   butterfly and scenes; outline layer
crates/cat-scene2d/tests/           parity_draw.rs, fixtures/
crates/cat-render/src/
  lib.rs, gpu.rs, surface.rs, frame.rs   device, surfaces (alpha, MSAA), frame + stats
  r3d/mod.rs, r3d/shader.wgsl       3D pipelines and uploads
  outline.rs, outline.wgsl          outline pass
  r2d/mod.rs, tess.rs, paint.rs, clip.rs, shadow.rs, shader.wgsl, blur.wgsl   lyon backend
  texture.rs, glyphs.rs             texture cache, glyph atlas
  ui.rs                             egui-wgpu painter
  offscreen.rs                      render to texture + readback
crates/cat-render/examples/render_fixture.rs   DrawList / op JSON -> PNG
crates/cat-render/tests/gpu_golden.rs          feature `gpu-tests`, goldens in tests/golden/
crates/cat-audio/src/               lib.rs, synth.rs, sounds.rs;  tests/offline.rs
crates/cat-ui/src/
  lib.rs, theme.rs, fonts.rs        actions, models, look, system fonts with CJK fallback
  overlay/{mod,bubbles,name_tag,chips,toast}.rs
  inline_menu.rs
  settings/mod.rs + one file per menu section
crates/cat-ui/tests/                egui_kittest UI tests
crates/cat-app/                     (src-tauri until P6)
  src/main.rs, lib.rs               startup and wiring
  src/runtime/{mod,hits,dump}.rs    cat thread, HitSnapshot, CATTYPING_DUMP
  src/view/{macos,windows}.rs       NSView + CAMetalLayer; HWND child (compile-only until P7)
  src/shell/{mod,windows,tray,menus}.rs   winit app, windows, tray-icon, muda
  src/config.rs                     SettingsStore: IO + migration
  src/input/, window/, agents/, tray.rs, startup.rs, cats.rs, ...   existing modules (taps only)
scripts/
  check.sh                          every check in CLAUDE.md + check-deps + size-report
  check-deps.sh                     forbidden-dependency check per crate
  size-report.sh                    files over 500 / 800 lines
  test-rust.sh                      cargo test --workspace with a throwaway HOME
  test-gpu.sh                       GPU golden tests (macOS)
  bench/{appbench-warm.sh,bench2.py,metalfloor.swift}                    ABBA tools (from the K53 handoff)
```

---

## 6. Map: JS today → Rust

| Today | Goes to |
|---|---|
| `cat3d/catModel3d.js` | `cat-scene3d` (`model/*`, `geom`, `curves`, `pick`, `coat`) |
| `cat3d/cat3dEngine.ts` | `cat-core::behaviour` (acts, scenes, sleep, input mapping) + `cat-app::runtime` (wiring) |
| `cat3d/butterfly3d.js` | `cat-scene3d::scenes::butterfly` |
| `cat3d/cat3dMap.ts`, `modelCoats.ts` | `cat-core::keys`, `cat-core::skins` |
| `cat2d/catEngine.ts` | `cat-core::behaviour` + `cat-core::pacing` (decisions) and `cat-scene2d::{pose,paws,viewport,hit}` (presentation) |
| `cat2d/catDraw*.ts`, `catEngineShared.ts`, `cat2dMath.ts`, `cat2dScenes.ts` | `cat-scene2d::draw::*` |
| `cat2d/catNameTag2d.ts`, `cat/catNameTag.ts` | `cat-ui::overlay::name_tag` |
| `cat/petInteraction.ts`, `annoyance.ts`, `glassPaws.ts`, `shakeDetector.ts`, `tailKeyTypes.ts` | `cat-core::behaviour::*` |
| `cat/catSkins.ts` | `cat-core::skins` (IO stays in `cats.rs`) |
| `devices/*` | `cat-core::devices` (data) + `cat-scene2d::draw::desk` (drawing) |
| `agents/agentCompanion.ts`, `remoteAgents.ts` | `cat-core::agents` |
| `agents/agentBubbleLayout.ts` | `cat-ui::overlay::bubbles` |
| `menu/inlineMenu.ts` | `cat-ui::inline_menu` |
| `menu/menuMain.ts`, `style.css`, `menu.html`, `menu2dOnly.ts`, `deskOptions.ts` | `cat-ui::settings::*`, `cat-ui::theme`, `cat-core::settings::rules` |
| `main.ts` | `cat-app::runtime` (routing) + `cat-ui` (DOM parts) |
| `audio.ts` | `cat-audio` |
| `i18n.ts` (+ `src-tauri/src/i18n.rs`) | `cat-core::i18n` |
| `updateToast.ts`, `pet.css`, `index.html` | `cat-ui::overlay::toast`, `cat-ui::theme` |
| `src-tauri/src/config.rs` | settings model → `cat-core::settings`; IO + migration stay in `cat-app::config` |
| spike `src-tauri/src/native3d/*` | `cat-scene3d` (geom, math, cat, pick), `cat-render` (gpu, shader), `cat-app::{runtime, view}` |

---

## 7. Phases

Every phase ends with: `scripts/check.sh` green, `scripts/size-report.sh` output in the phase report, one fresh
`ponytail:ponytail-review` over the phase diff with each finding fixed or declined, a commit per task
(`K54: P<n>: <subject>`), and a cleanup phase `P<n>c` if a new or touched file passed 800 lines (split as the report
proposes; nothing else in that phase).

### P0: workspace, cat-core, one test

- **Goal:** the workspace exists, `cat-core` builds and tests without a window or GPU, checks are one command.
- **Files:** create root `Cargo.toml`, `crates/cat-core/{Cargo.toml,src/lib.rs,src/time.rs,src/pacing.rs}`,
  `scripts/{check.sh,check-deps.sh,size-report.sh}`, `scripts/bench/*` (copied from the K53 handoff `tools/`),
  `docs/wgpu-port.md`. Modify `src-tauri/Cargo.toml` (workspace member, `[workspace.dependencies]`),
  `scripts/test-rust.sh` (`--workspace`), `CLAUDE.md` + `docs/perf.md` paths (`target/` moved), `.gitignore`.
- **Tests:** `pacing::frame_gap_ms` cases from `frameGap3dMs` (the spike's `frame_gap_matches_ts`), `Rng` determinism.
- **Verify:** `scripts/check.sh`; `scripts/test-rust.sh`; `npx tauri build --bundles app` launches with a throwaway HOME.
- **Accept:** default app identical to `baa6dab`; clippy baselines unchanged for the app crate, 0 warnings in `cat-core`;
  `check-deps.sh` passes and fails when a forbidden crate is added to `cat-core` (try once, revert).
- **Risk:** Tauri CLI and scripts with a moved target dir; Cargo.lock churn.

### P1: the spike, layered

- **Goal:** the spike's code lives in `cat-scene3d` / `cat-render` / `cat-app::{runtime,view}`, no globals, no mutex
  on the model; the `native3d` cargo feature is gone (macOS always builds native; Windows compiles it, runtime off).
  `render_backend` setting + env override exist (A10).
- **Files:** create `crates/cat-scene3d/*` (geom, math, curves, draw_list, pick, `model/*` split from `cat.rs` by
  feature), `crates/cat-render/{gpu,surface,frame,r3d,outline,offscreen}`, `src-tauri/src/runtime/{mod,hits,dump}.rs`,
  `src-tauri/src/view/{macos,windows}.rs`, `crates/cat-render/examples/render_fixture.rs`; move fixtures; delete
  `src-tauri/src/native3d/`. Modify `lib.rs`, `input/hook.rs`, `window/hit_test.rs`, `main.ts` (backend switch).
- **Also:** find what drives the JavaScriptCore libpas scavenger in B (2x A's samples; B has 44 threads vs 33) and
  whether the new runtime changes it. Report the cause with evidence, fix only if local.
- **Tests:** all spike tests moved and green; `Cat3d` determinism (same snapshot sequence → same DrawList);
  `HitSnapshot` key_at equals the spike's `key_at` on its fixture grid; `CATTYPING_DUMP=scene` output parses.
- **Verify:** `scripts/check.sh`; `scripts/test-gpu.sh` (first golden: spike pose); ABBA
  `scripts/bench/appbench-warm.sh` A = K53 r3 app, B = P1 app.
- **Accept:** B within ±5 % of K53 r3 (0.205 G instructions/s, 10.4 % CPU, 113 MB); screenshots same as K53's
  `side-B.png`; no `static`/`OnceLock` state in the new crates or `runtime/`.
- **Risk:** threading change alters pacing; Windows compile of `view/windows.rs`.

### P2: 3D parity (four sub-phases, each its own round)

- **P2.1 behaviour core.** Port decisions from `cat3dEngine.ts` and `src/cat/*` into `cat-core::behaviour`
  (acts, scenes scheduler, sleep, moods, petting, glass paws, window states, pacing tiers, agent board).
  Parity harness: `scripts/parity/behaviour.mjs` runs `Cat3dEngine` in node with a recording fake `Cat3dFactory` and
  an injected `Cat3dEnv` (fixed clock, seeded random) over scripted timelines, writes the handle calls as JSON; Rust
  maps `CatSnapshot` changes to the same call log and compares. **Accept:** all timelines equal; scenario tests for
  each `PetCommand`.
  **Done (2026-12-10):** `cat-core::behaviour::CatCore` (events and timers in, one `ModelCall` per handle call out,
  `ModelProbe` for the model's hit tests, `sleep::ModelClock` for its `state()`); eight traces (typing, four idle,
  pointer, pet commands, window) equal call for call. Left for later phases: coats and chip colours from skins (P2.3),
  collar painting and the name tag (P2.3), trackpad frames (the model P2.2, their wiring P2.4), the agent board (P5). Not wired into the app yet
  (P2.4 switches to it). Settings: `BehaviourSettings` is the subset of the app's `Settings` the behaviour reads; the
  full settings model moves to `cat-core` in P5, when the UI needs it.
- **P2.2 the rest of the model.** Acts, moods, sleep and loaf, petting and boop, glass paws, pad, collar, tongue and
  mouth, tail key presses, privacy, butterfly scenes, bubble headroom. Parity harness `scripts/parity/model3d.mjs`:
  `catModel3d.js` in node with three 0.124.0, `WebGLRenderer` and canvas stubbed, fixed clock/random, dumps world
  matrices + visibility of named nodes per sampled frame. **Accept:** matrices within 1e-4 on all timelines; side-by-side
  screenshots (JS vs native) for every act, mood and scene. If node cannot run the model, fall back to the K52 WKWebView
  probe (det mode) to produce the same JSON; say so in the report.
  **Done (2026-12-10, rounds 6-7):** node runs the model (three aliased to a shim that counts `generateUUID` and
  stubs `WebGLRenderer`; one virtual queue for rAF and timers, rAF attempts recorded). Fifteen timelines (awake,
  sleep, acts, glass, tail, moods, options, privacy, reduced, collar, pad, autoacts, scene-kb, scene-kb-long,
  butterfly; `tests/fixtures/model/`) match the Rust model on every attempt's drawn flag and every 8th drawn frame:
  the named nodes' world matrices, visibility and flat material colours, every 23rd vertex of moved meshes, lit keys,
  within the 1e-4 tolerance. Ported: frame pacing (cut-short attempts run lazily, no extra wake; the scene tier),
  sleep and loaf with `ModelClock::framed`, the eight acts, stare and pounce, the `autoActs` pool, the four moods,
  petting and boop, tongue and mouth, glass paws, tail key presses, the options the behaviour core sends
  (`leftMouse`, `showMouse`, `showKeyboard`, `showTail`, `boardColor`, `fpsCap`, `everywhere`, `collarPaint`),
  privacy (`setSecure`), reduced motion, the trackpad (`set_pad_source`, `set_pad_frame`), the collar plane's
  geometry, and the idle scenes (keyboard push with `cat-core::behaviour::push::push_beats`, butterfly flight and
  mesh). Screenshots (WKWebView probe for the JS side, `render_png` for the native; rounds 6 and 7) match except
  textures. Peek: the model only sees the `show*` options and the clock, both covered.
  Moved out of P2.2: textures to P2.3 (the list there); not the model's, to P2.4: bubble headroom (the app's window
  code, `window/bubble_headroom.rs`), the trackpad frames' wiring from the input hook, the handle's `tap(userHand)`,
  `clear()` and `state()`'s "mouse" answer (not `ModelCall`s), the DOM overlays (zzz, hearts, vein, stars, peek paws).
- **P2.3 coats and key labels.** (Plan as written; what was built is under Done.) `cat-render::r2d` basics (fills, gradients) render `coat::paint_layers` into textures;
  textured materials in `r3d`; `GlyphAtlas` key labels. From P2.2: the coat patches (`chestPatch`, `chinPatch`), the
  body and leg vertex colours and the iris gradient, `peekColors`, the dizzy spiral eyes, the glass paw-pad sprite
  and the glass arm's no-depth pass, the pad click ring's opacity (a transparent pass), and the collar: its paint
  callback (bell, `collarBand`) and the name tag the caller draws into it (`CatNameTag2D`). With coats, the butterfly's
  wing colour (the one farthest from the fur) is picked at each scene's start again, as in the JS; the port picks it
  once at build from the tuxedo. **Accept:** every coat and label setting matches JS screenshots
  by eye; GPU goldens added; coat switch costs no frame hitch over 50 ms.
  **Done (2026-12-10):** the JS painters are ported call for call onto `cat-canvas::Canvas2d` (coats, spiral, glass
  paw, key labels, the collar's `CatNameTag2D`). Their op lists equal the JS canvas, recorded in a hidden WKWebView
  (`scripts/parity/canvas3d.sh`) and in node. `cat-raster` (A4b) replays them; WebKit's own PNGs are the pixel
  reference (at most 1 % of a texture's pixels may differ by more than 24/255; worst 0.68 %).
  Fonts come from the system as WebKit resolves them (`cat-text`, CoreText):
  - key labels: SF Pro Rounded (ui-rounded, weight 700);
  - default name tag: PingFang SC (weight 700);
  - other tag styles: Courier New Bold, Songti SC Bold.
  Labels are canvas textures as in the JS, so no `GlyphAtlas` (A5 stays for P5's UI).
  The model carries coats, colour tweaks, vertex colours, uvs, a texture table, the collar painted each frame, and
  the draw flags (blend, depth, opacity, three's opaque-then-transparent order). Model parity covers 19 timelines,
  including materials, texture op lists and uvs. r3d draws textures (a box mip chain), vertex colours and three's
  blending.
  Acceptance: JS pairs of every coat, the custom-coat layers, the tweaks, the collar, the cap letters, the glass paw
  and the spiral match by eye (`runs/r8-shots`). Same-size pixel diff: at most 1 % of pixels over 24/255, worst
  0.97 %, on edges and small texture detail. GPU goldens: 7 new. Coat switch worst 1.45 ms. ABBA vs round 7: app
  instructions +1.2 %, wakeups about 0 %, memory +4.2 MB.
  Left:
  - Windows raster and fonts (stubs, P7).
  - The Windows ctrl/win/alt label row (done 2026-12-11: `Cat3d::set_windows_keys`).
  - The label planes are not raycast (the JS `keyAt` answers from a shown label).
  - Behaviour settings (coat, collar, letters) reach the native model only once P2.4 wires the core into the runtime.
- **P2.4 switch.** Clicks, petting, virtual key press, hover cursor through `HitSnapshot`; DOM overlays positioned from
  a temporary `kuro-cat-anchors` event (deleted in P5). macOS default `render_backend = native` for 3D.
  **Accept:** ABBA native 3D vs `js` 3D in the same build (same numbers as the spike or better); every 3D-only menu
  option works by hand from settings.json; `js` still selectable.
  **Done (2026-12-10):** the cat thread runs `cat-core::behaviour::CatCore`.
  - Hook input and the cursor poll go to it directly. The webview's events (menu and agent pet commands, taps,
    virtual keys, settings, name tag, privacy, pause, peek, drag, left mouse, trackpad on) come through
    `native3d_events`, in the behaviour parity timelines' JSON (`behaviour::json`).
  - The core's calls drive the model. Sounds went out as `kuro-cat-sound` (played by `cat-audio` since P4). Overlay anchors (`Cat3d::take_anchors`)
    go out as `kuro-cat-anchors`, and `NativeOverlays` draws zzz, vein, stars, hearts, key chips and the peek paws.
  - The probes (`PickScene::over_head/over_pet/over_body/over_collar`) answer the core. On grids at seven moments
    they equal the JS, 0 of 18,272 points differing.
  - The webview reports its stage rect (`native3d_stage`). With the core's peek pose, eased as pet.css eases it,
    this becomes a clip-space transform, so bubble headroom, side pads and the edge peek place the native cat
    where `#pet-3d` was. Hit tests undo it.
  - The trackpad state is ported (`cat-core::trackpad`).
  - A left click on a 3D key presses the key, not the toy mouse.
  - macOS defaults to `render_backend = native`; `js` stays selectable (setting or env).
  - The handle's `tap(code)` and `clear()` have no callers in the app, and of `state()` only "sleeping" is read
    (`ModelClock`), so there is nothing to wire.
  Acceptance:
  - Every 3D-only option from settings.json works: coats, colour tweaks, white keyboard, name tag material and
    hidden, trackpad, left mouse, fps cap, 2D/3D switches (`runs/r9-shots/options-sheet.png`).
  - ABBA native vs `js` in the same build, under the pointer circle at the default cap:
    - instructions: native 1.94 Ginstr/s, js 0.75 (app + WebKit);
    - wakeups: native 222-240/s, js 539-543;
    - memory: native 141 MB, js 214;
    - CPU: native 23-32 %, js 29-31 %.
  - The instruction gap is the collar repaint under the pointer, at A9a's frame rate (Perf backlog); not comparable
    with `js` anyway (§10b). Round 8's 0.19 Ginstr/s had no collar (no behaviour settings reached the runtime then).
  Review (rounds 8 and 9, 196d332..140519c), fixed:
  - privacy typing never reached the native cat (it stays awake while you type in a password field again);
  - overlays went missing after a 3D → 2D → 3D switch (the anchors are sent again to a new `NativeCat3d`);
  - a trackpad click showed the mouse chip;
  - a bubble inset on one side moved the stage without a size change, and the native cat stayed put;
  - Rust kept a left click on a 3D key the webview would not press (privacy, drag), so the click was lost;
  - the left button could stay held after a window drag (the synthetic release reaches the native cat again).
  Declined: one shared `cat_text::Fonts` instead of three (perf, after parity).
  Parity gaps closed after the review (48fbebc): chips fade in over 80 ms; the glass sprite draws with its ±0.15
  rotation; trackpad contacts call the core's `touch()` (`CoreEvent::PadContact`).
  Perf fixes after the review (Tien asked, 2026-12-10; native measured against itself, `runs/prof-r10/bench.txt`):
  - pacing on the cap's grid (33a40d7): cap 60 draws 60.0 fps, cap 30 30.0;
  - the collar's bell and tag swing on the GPU, painted once (dd98fca): under the pointer circle at cap 60
    0.36 Ginstr/s, at cap 30 0.21 (1.94 and 0.93 before);
  - fpsCap "Unlimited" (0) draws at the display's rate (120 fps on a 120 Hz screen, 0.65 Ginstr/s under the
    circle); 60 is the default now; a Show FPS readout in the pet window's corner (444a94c).
  Idle CPU per frame (Tien: 25-30 % on an M1 at 60 fps, "without lowering the fps"; `runs/prof-r11`, awake idle at
  cap 60, instructions and cycles of the whole app process):
  - the frame's buffer writes go through a `StagingBelt` into the frame's encoder (one command buffer per frame, no
    Metal buffer made and freed per write); the collar strap's body point computed once (a `BodyShape` was built per
    frame); unchanged decals skip the upload; the hit test loop looks the window up once (8edb3bd): 0.32 → 0.26
    Ginstr/s, 0.26 → 0.21 Gcycles/s;
  - the per-frame crates (`cat-scene3d`, `cat-core`, `cat-render`, `wgpu-core`, `wgpu-hal`, `glam`) at opt-level 3,
    the rest still "z": 0.23 Ginstr/s, 0.18 Gcycles/s, frame 0.8 ms (was 1.0), binary +0.3 MB. All of it at opt-level
    3 measured -13 % instructions for +1.2 MB.
- **Risk:** node harness for a DOM-bound model; texture painting fidelity; decal depth on more layers; scope creep.

### Order after P2 (Tien, 2026-12-11)

Perf round → P3 (remove 2D) → P4 (sound) → P7 (Windows, blind) → P6 (remove the JS 3D model). The 2D port and the
egui UI are dropped: 2D goes away, and the HTML menus stay (a closed menu costs next to nothing).

### Perf round (after P2, before P3)

- **Goal:** work down §10b now that 3D is at parity: `key_at` per call (about 454k instructions; a per-frame cache of
  cap rects or a coarse grid), what is left of an idle frame (`pick_scene`'s snapshot making the next frame's
  `make_mut` copy every moved mesh; the collar's ops recorded each frame for the overCollar mask; the cursor read
  through a `CGEvent` each hit-test tick), textured draws.
- **Measure** as §10b says: native against the previous native build, instructions with `scripts/bench/bench2.py`,
  awake idle and under the pointer circle at cap 60.
- **Accept:** each fix with its numbers in §10b; parity tests green (no visible change).
- **Done (2026-12-11):** idle -15 %, under the pointer -8 % (§10b, `docs/perf.md`); `key_at` measured at about 1 % and left.

### P3: remove 2D (replaces the 2D port)

- **Goal:** 3D is the only renderer. Delete the 2D engine (`src/cat2d/`, about 9,900 lines), the renderer switch, and
  every menu option and setting only 2D reads (the 98 and MacBook layouts, MacBook finish, render mode, 2D-only rows
  in `menu2dOnly.ts`, their locale keys and Rust settings fields).
- **Keep what 3D still uses from 2D:** `PeekEdge` (type), `CatNameTag2D` (the JS model's collar tag), `pushBeats`
  (`cat2dScenes.ts`, the JS keyboard push), skins, name tag config, `devices/` key mapping. Move them out of `cat2d/`
  first; they go with the JS model in P6.
- **Old settings:** `renderer: "2d"` starts in 3D; `98` / `macbook` layouts read as 65%; unknown fields keep loading
  (serde default).
- **Accept:** no menu option without an effect; the app starts from a 2D-era settings.json; `scripts/check.sh` green;
  bundle size before/after.
- **Done (2026-12-11, branch `k54-p3-remove-2d`):** `src/cat2d/`, the renderer switch, `menu2dOnly.ts` and about 16k
  lines gone. Tien's calls: headphone, tablet and gamepad removed completely, Rust included (`input/gamepad.rs`, the
  tablet detection, their settings, commands and MCP args); keyboard orientation and the idle purr removed; the 2D skin
  list, "Same as 2D" (`coat3d: ""`) and the black-blue / black-gold coats leave the menus (old values load as tuxedo
  and black-green; the model keeps all 16 coats for parity). Layouts are 65 / TKL / 108 (old 98 and macbook load as
  65). If 3D cannot start the pet shows "3D can't run on this computer." (`toast.renderer_unavailable`). `PeekEdge`
  moved to `cat3dEngine.ts`, `catNameTag2d.ts` and `catScenes.ts` (pushBeats) to `src/cat3d/`. Warning baselines
  drop to clippy 65 / 34, `--tests` 80 / 46, `--no-run` 12; `check.sh` runs every `scripts/test-*.mjs`.

### P4: sound

- **Goal:** `cat-audio` plays every `audio.ts` sound from `Effects`; webview audio off under `native`.
- **Tests:** offline render of each `SoundId` to a buffer: deterministic, peak/RMS within ranges taken from Web Audio
  renders made once in the WKWebView harness. **Accept:** by ear, side by side; volume preview works; no output device
  → silent, no panic.
- **Risk:** biquad/envelope differences; device changes (headphones in/out).
- **Done (2026-12-11, branch `k54-p4-sound`):** `crates/cat-audio` (rodio 0.20, mp3 only) plays every sound for both
  backends; `audio.ts` (1,377 lines of Web Audio) is a 30-line shim that calls the commands `play_sound` and
  `set_audio`, so the triggers (typing pan, own-keyboard click suppression, virtual keys, peek landing, agent chimes)
  stay where they were. The native runtime plays the core's boop and dizzy directly (`kuro-cat-sound` is gone). The
  synthesised effects (boop + sneeze, dizzy, landing, the three agent chimes) are rendered offline at 48 kHz with Web
  Audio's automation rules and band-pass biquad; the 21 typing samples moved to `crates/cat-audio/assets/` and decode
  once. One `cat-audio` thread owns the output: opened on the first sound, reopened when the default device changes
  (checked every 2 s while playing), closed after 30 s of silence. Tests: lengths, peaks against the graphs' gains,
  automation, slots, pan, JSON shapes. Not done: the Web Audio peak/RMS reference renders (by-ear check instead).
  Dropped: the purr and the tail-poke yowl (no callers since P3) and their mp3s.

### P5: dropped (Tien, 2026-12-11)

Tauri and the HTML menus, settings window and DOM overlays stay. Revisit only if a bench shows the webview's idle cost.

### P6: remove the JS 3D model (done 2026-12-11)

- Delete `catModel3d.js`, three.js, the `js` render backend and `cat3dEngine.ts`'s JS path, and the JS fallback when
  wgpu fails to start. vite/npm stay for the menus. **Accept:** `rg -l three` shows no code; bundle size; ABBA idle vs P4.
- **Done (2026-12-11, branch `k54-p6-remove-js`):** `catModel3d.js`, `butterfly3d.js`, `cat3dEngine.ts`,
  `catNameTag2d.ts`, `catScenes.ts` and what only they used (annoyance, shake detector, glass paws, `devices/trackpad.ts`,
  the tail rule, the JS collar painter, `resolveCustomSkin`, most of `cat3dMap.ts`) are gone, with three, `@babel/*`
  and webcrack, the node tests that ran them and the parity / fixture generators (`scripts/parity/`, `scripts/cat3d/`;
  their fixtures stay as golden tests). `main.ts` only creates `NativeCat3d`; when `native3d_available` is false the
  pet shows `toast.renderer_unavailable`. Rust: `render_backend`, `CATTYPING_RENDER_BACKEND` and `RenderBackend` are
  gone (an old `renderBackend` still loads and is not written back); the hook no longer sends trackpad contacts to the
  webview. `rg three` finds only comments naming three r124's semantics in the port. `dist/` 1028 KB to 360 KB, the
  binary 6.36 to 6.22 MB; idle ABBA against 1.1.0 unchanged (`docs/perf.md`). Not renamed: `src-tauri/` (A11).

### P7: Windows, minimal and blind (done 2026-12-11)

Windows draws with wgpu by default, so P6 can delete the JS renderer. Done without a Windows machine, checked by
`cargo clippy --target x86_64-pc-windows-msvc` here and by `.github/workflows/windows.yml` on a `windows-latest`
runner (no GPU: WARP), whose smoke test fails unless the native renderer starts and draws frames. On the runner
the cat draws transparent over the desktop, types along (`keys=9` in the stats line, chips shown) and follows the
mouse at ~50 ms a frame on WARP; the GPU goldens rendered there (artifact `windows-golden`) match the Metal ones by
eye, key-cap letters and collar included.

- **GPU:** wgpu's `dx12` backend with `Dx12SwapchainKind::DxgiFromVisual`: wgpu's own DirectComposition visual on
  the pet window's HWND, behind its child windows, so the transparent WebView2 stays on top and the window stays
  transparent. No hardware adapter: the software one (WARP). `view/windows.rs` is just the HWND.
- **Textures:** `cat_raster::skia` (tiny-skia) replays the canvas op lists as `mac.rs` does, shadows as a three-pass
  box blur; on macOS it matches WebKit's PNGs within the P2.3 bar on every canvas but the key-cap letters (6 %:
  CoreText draws its glyphs heavier than their outlines, which Windows never sees). `cat-text`'s `portable.rs` reads
  the font files with fontdb (memory-mapped) and ttf-parser, resolving families as Chromium on Windows (system-ui
  Segoe UI, sans-serif Arial, CJK and symbol fallback faces) with Blink's `middle` baseline.
- **Also:** `local_hour` from `GetLocalTime`; the JS renderer stays the fallback when the GPU or surface fails.
- **Since:** the bottom row reads ctrl, win, alt in the Windows order (`Cat3d::set_windows_keys`, 2026-12-11).
- **Left (shortcuts):** no device-lost recovery (a GPU reset leaves the cat still until restart); no kerning,
  shaping, synthetic bold or variable-font axes. First real machine 2026-12-12 (1.2.0, Windows 11, RTX 4070 Ti): no problems
  seen, but DirectComposition z-order, DPI changes and pacing on a real GPU were not checked one by one.

---

## 8. Testing and debugging

- **Unit tests, no GPU:** `cat-core` (time and randomness are arguments; scenario timelines), `cat-canvas` (recorder),
  `cat-scene3d` (geometry fixtures vs three r124, picking, determinism), `cat-scene2d` (op-list parity, hit zones),
  `cat-audio` (offline render), `cat-ui` (`egui_kittest`, no renderer). All run by `scripts/test-rust.sh`
  (`cargo test --workspace` under a throwaway HOME; never `cargo test` directly: app tests write to the real Library).
- **Parity with the JS (no GPU):** `scripts/parity/*.mjs` turn the current JS into JSON traces (behaviour call logs,
  3D node matrices, 2D op lists) from fixed clock, seeded random and scripted input. Fixtures are committed and stay
  as golden tests after P6 deletes the JS; an intended behaviour change regenerates them from Rust with a note.
  Removed 2026-12-15 (the user: the JS is gone, the cat moves on from it): the four `parity_*.rs` tests and their
  fixtures. `pixels.rs` and `geometry.rs` keep theirs. The generators went with the JS in P6: `git show 4b34bd0:scripts/parity/model3d.mjs` (and `scripts/cat3d/`).
- **GPU tests, separate:** `cat-render` feature `gpu-tests`, run by `scripts/test-gpu.sh` on macOS only:
  offscreen render of fixture DrawLists / op lists → PNG → diff against `tests/golden/*.png` with a tolerance.
- **Real app:** throwaway HOME, `screencapture -x -R` of the window, `scripts/synth.py` circle/move only (no synthetic
  typing), ABBA with `scripts/bench/appbench-warm.sh` at each renderer switch.
- **When something renders wrong, in this order:**
  1. Core: `CATTYPING_DUMP=core` writes `CatSnapshot` JSONL; compare with the parity trace for the same timeline.
  2. Scene: `CATTYPING_DUMP=scene` writes DrawList / op lists; compare with the JS trace.
  3. Render alone: `cargo run -p cat-render --example render_fixture -- <dump.json> out.png`. Right PNG → the bug is in
     surface/compositing; wrong PNG → in `cat-render`.
  4. GPU: wgpu validation in debug builds, labels on every resource, Xcode Metal frame capture
     (`METAL_CAPTURE_ENABLED=1`); RenderDoc/PIX on Windows later.

---

## 9. File size rules

- Aim for 150-400 lines and one job per file. Split only when it makes code clearer, easier to test or less coupled.
- Over 500 lines: keep coding, list it in the phase report.
- Over 800 lines, or a function over 80 lines: keep coding; add it to §10 with lines, its jobs and a proposed split;
  the split happens in that phase's `P<n>c` cleanup, not mid-phase.

## 10. Technical debt / proposed file splits

Pre-existing, out of scope unless a phase moves code out of them (listed so nobody mistakes them for port debt):

| File | Lines | Note |
|---|---|---|
| `src-tauri/src/input/hook.rs` | 4,718 | hook + event mapping + emits; P5.1 touches only the emit side |
| `src-tauri/src/agents/mcp.rs` | 3,905 | MCP server; P5.1 swaps `AppHandle` for the app context |
| `src-tauri/src/input/gamepad.rs` | 3,518 | |
| `src-tauri/src/input/privacy.rs` | 3,131 | |
| `src-tauri/src/lib.rs` | 3,009 | shrinks as wiring moves to `runtime/` and `shell/` |
| `src-tauri/src/input/game_detect.rs` | 1,631 | |
| `src-tauri/src/window/windows_zorder.rs` | 1,559 | |
| `src-tauri/src/config.rs` | 1,452 | the settings model moves to `cat-core` in P2.1 |
| `src-tauri/src/window/macos.rs` | 1,397 | |
| `src-tauri/src/cats.rs` | 1,207 | |
| `src-tauri/src/window/{drag,side_menu,hit_test}.rs`, `win_autostart.rs` | 851-886 | |

Created by the port: (each phase report adds rows here.)

| File | Lines | Jobs | Proposed split |
|---|---|---|---|
| `crates/cat-scene3d/src/model/mod.rs` (P1, P2.2, P2.3, P2.4) | 515 | the `Cat3d` state and types, the shared `Step`, draw list, picking data; `build.rs` (226) builds, `frame.rs` (146) runs a frame and its pacing (round 7) | the struct's ~150 fields into per-feature state structs if it passes 800 |
| `crates/cat-scene3d/src/model/scenes.rs` (P2.2) | 506 | scene start/end, `sceneOut`, the keyboard push, the butterfly stepper | `step_keyboard_scene` (141 lines): the beats and the slide/tip/fall into two functions; the butterfly stepper (94) into `butterfly.rs` beside its flight |
| `crates/cat-scene3d/src/geom.rs` (P1, P2.2, P2.3) | 526 | mesh data, the body profile and shape, the geometry builders after three (sphere, box, circle, ring, lathe, parametric, slab, tubes) | the builders into `geom/three.rs` if it passes 800 |
| `crates/cat-scene3d/src/model/head.rs` (P1, P2.2) | 305 | head, ears, eyes, whiskers, the acts | `animate_head` (201 lines): gaze and blink into `eyes.rs`, ear twitch stays; the acts (`step_acts`) into `acts.rs` |
| `crates/cat-scene3d/src/model/{legs,body,input,build}.rs` (P2.2) | 190-328 | | functions over 80 lines: `animate_paws` (124: the per-paw target choice into its own function), `animate_body` (105: the lean and loaf apart from the tail), `call` (106: the `SetOptions` arm into `set_option`), `with_seed` (168: the field defaults; fine as one literal) |
| `crates/cat-core/src/behaviour/mod.rs` (P2.1) | 432 | the call types (`ModelCall`, `Opt`, `Effects`), settings, `CatCore` state and dispatch | the call types into `calls.rs` when P2.2 adds the model's side of them |
| `crates/cat-scene3d/tests/parity_model.rs` (P2.2-P2.4) | 569 | the model parity: fixture reading, call mapping, the per-frame comparisons (matrices, materials, textures, uvs, probes, anchors) | the comparisons into `tests/parity_model/compare.rs` if it passes 800 |
| `crates/cat-raster/src/mac.rs` (P2.3) | 588 | the CoreGraphics `Canvas2d`: state stack, paths, fills, strokes, gradients, shadows, text | paths and gradients into `path.rs` if it passes 800 or gains a Windows twin |
| `crates/cat-scene3d/src/name_tag.rs` (P2.3) | 532 | `CatNameTag2D`'s collar half: config, the swing physics, the tag and strap drawing | the drawing (`draw_collar_tag` and its shapes) into `name_tag/draw.rs` when P2.4 adds the chip |
| `scripts/parity/behaviour.mjs` (P2.1) | 286 | build, run, eight timelines, write | the timelines into `timelines/behaviour.mjs` if P2.2's harness reuses them |

## 10b. Perf backlog

Tien's rule (2026-12-10): features and parity first; performance work only after the whole port reaches parity. Each
round runs one quick bench as a guard and reports a cost over 15 % (instructions or memory) with its cause, fixing it
only when the cause is a plain bug. Every other perf item goes here.

How to measure (Tien, 2026-12-10):
- **Judge the native backend against itself, not against the `js` backend.** Compare with the previous round's
  native build, or between caps and states of the same build. The JS renderer paces itself differently (it drops to
  30 fps under pointer-only moves) and spreads its cost over WebKit processes, so an ABBA against it says little.
- **Count instructions (`scripts/bench/bench2.py`), not CPU %.** The app runs almost entirely on efficiency cores at
  low clocks, and CPU % for the same work swings 2-3x between identical runs (cat thread at cap 60: 8 % to 27 %).
- Per-thread CPU by thread name: `tools/thrcpu.py PID SECONDS` in the K54 handoff folder. The `native3d:` stats line
  prints `wakes`, `msg_wakes` and `keys` (key presses that reached the cat) beside `frames`: wakes far above frames would mean the loop spins.

| Item | Found | Numbers | Notes |
|---|---|---|---|
| `key_at` per call | round 7 | about 454k instructions per call; perf round: 17 µs a call on a P core, about 21 calls/s under the circle, about 1 % of the process | the cursor poll asks on every emit inside the window. Left: a local-space ray (as three does) or a cap-rect grid would cut it, for about 1 % |
| **Fixed** (dd98fca): collar repainted every frame | round 9 | awake idle 4.4M instructions per frame; under the pointer circle 31M per frame (1.94 Ginstr/s at 62.5 fps, 0.93 at 28.8 fps: linear in frames, no pacing or present problem) | while the head follows the pointer the name tag swings, and the model repaints the 480x270 collar canvas each frame (as the JS `paintCollar` does). CoreGraphics rasters it on the CPU (glyphs, round strokes; `cat_render::r3d::textures::pixels`) and `write_texture` allocates a new Metal staging buffer per upload: about 46 % of the cat thread's work under the pointer. The model's animation is 27 %, draw encoding 13 %. Fixed by drawing the bell and the tag once and swinging them on the GPU (`Cat3d::set_swing_on_gpu`): 0.36 Ginstr/s under the circle at cap 60. The tag-rect repaint was dropped: no texture uploads per frame any more (a glint repaints the tag for 1.4 s); the vertex uploads went to a `StagingBelt` later (8edb3bd) |
| **Fixed** (33a40d7): `fpsCap` 60 draws 62.5 fps | round 9 | 626 frames per 10 s at cap 60 and at cap 0 | `FRAME_TICK_MS` is 16 ms, so the attempt after a frame always draws when the gap is under 20 ms; on a 60 Hz display about 2.5 frames/s are never shown, on 120 Hz the frames drift off the vsync. Fixed pacing now waits for the frame due on the grid: 600 frames per 10 s at cap 60. Frames are not phase-locked to the vsync (a timer, not a display link) |
| What is left of an idle frame at cap 60 | after 8edb3bd | 0.23 Ginstr/s for 60 frames: about 3.8M instructions per frame | cat thread: the model's animation about 35 %, wgpu encode + submit + drawable about 30 %; besides it Metal and Core Animation's queues (command buffer submit and completion, frame pacing) about a fifth of the process. Small items: `pick_scene`'s snapshot shares the mesh `Arc`s, so the next frame's `make_mut` copies every moved mesh; the collar's ops are still recorded each frame for the overCollar mask; the hit test loop reads the cursor through a `CGEvent` each tick |
| **Perf round** (5089af8, e8244cf, 04c56ce) | 2026-12-11 | idle 0.208-0.213 to 0.174 Ginstr/s, circle 0.288-0.290 to 0.265 (`docs/perf.md`, K54 perf round) | draws replayed from a render bundle, unchanged copies skipped; tube and decal trig once per ring; the hit snapshot published only while the pointer is over the window (no `make_mut` copies otherwise), core events build the pick scene lazily. Left: the collar's ops recorded each frame, the hit test's `CGEvent` cursor read, Metal and Core Animation's per-frame queues (about half the process, in step with A9a's frame rate) |
| Textured and vertex-coloured draws | round 8 | about +45k instructions per frame offscreen | the remaining cost after 8e625ea (textured items themselves) |

## 11. Decided for Tien (revisit if wrong)

1. egui instead of GPUI; menus restyled, not pixel copies of the CSS (A2). Superseded by 7.
2. Tauri replaced by winit + cargo-packager in P5.1 (A3). Superseded by 7.
3. lyon for 2D, vello as the named fallback (A4). Superseded by 7.
4. No behaviour changes during the port; 2D/3D differences kept (A9). One exception Tien asked for (2026-12-11): the
   native 3D keyboard draws TKL and 108 layouts besides the 60% (`KeyboardLayout`, menu 65% / TKL / 108 in 3D, the
   window widens and the mouse moves out as in 2D) and its base takes black, white or the coat's fur
   (`keyboardColor`, `keyboard_color_auto` on by default). The JS model (Windows until P6) ignores both and keeps its
   black or white 60%; 2D is untouched (it shows `tkl` as its 65%). The parity tests run on the 60% path only.
5. The port branch sits on K50-K52, which are not on `main`; merge order: K50-K52 to `main` first, then the port, in
   phase-sized pieces. Rebase on its base at each phase end.
6. Windows: compiled and clippy-clean all along, run only in P7.
7. After P2 (2026-12-11): no 2D port, 2D is removed (P3); no egui UI, the HTML menus stay (P5 dropped); order perf
   round → P3 → P4 → P7 (blind first) → P6.

## 12. Rules for whoever implements

- If a phase needs to break a crate boundary in §4 (a forbidden dependency, logic in render or UI, state outside the
  single writer), stop that task, write it in STATUS.md and the report, carry on with the rest.
- Repo rules from CLAUDE.md hold: CRLF files stay CRLF, no `cargo fmt`, clippy baselines never grow, `scripts/test-rust.sh`
  only, app runs with a throwaway HOME, kill only your own PIDs, commit format `K54: P<n>: <subject>` with bullets and
  the `Co-Authored-By` trailer. Local commits only until Tien says to push.

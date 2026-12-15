# Customize Tab (K71) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Customize tab in the menu where the user builds a coat from layers (marking, patches, dark parts) and colours every part of the cat, saved as a custom skin, with no MCP or hooks.

**Architecture:** A saved skin keeps its base coat plus colours (`coat3dColors`) and layers (`coat3dStyle`). One pure function, `styled_coat(base, style)`, turns those into the `Coat` the model already draws; the painter gains new shapes, whole-layer opacity and a canvas per arm. New Tauri commands patch, preview and save the skin; the menu only shows the state they return.

**Tech Stack:** Rust (Tauri v2, wgpu, CoreGraphics / tiny-skia), TypeScript (vite), `@jaames/iro` 5.5.2.

**Spec:** `docs/superpowers/specs/2026-12-15-customize-tab-design.html` (read it first). "Rule n" below is rule n in its section 2; "appendix" is the tested paint code at its end.

## Global Constraints

- Branch `k71-customize-tab`, local commits only, no push. Commit subject `K71: …`, a few bullets, then `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- A built-in coat, or a custom skin saved by an older version, must look exactly as before. Existing goldens are never rewritten (`UPDATE_GOLDEN` only for new names).
- Never `cargo test` directly: `scripts/test-rust.sh <filter>`; GPU goldens `FEATURES=cat-render/gpu-tests scripts/test-rust.sh golden`. Run the app only with a throwaway `HOME`.
- Warning baselines: clippy macOS 9 / Windows 6, `--tests` 12 / 11, `cargo test --lib --no-run` 0, none in `crates/`. No `cargo fmt`.
- CRLF files stay CRLF: `src-tauri/src/lib.rs`, `src/menu/inlineMenu.ts` (check others with `git ls-files --eol | grep w/crlf`).
- Locale keys go in all 9 `locales/*.json`. Every label has a tooltip; no English label is cut.
- Files aim for 150-400 lines. New menu code does not go into `menuMain.ts`.
- Values: markings `none tabby mackerel classic spotted rosette ticked tortie calico`; chests `none locket light tuxedo cow van`; faces `none muzzle blaze`; opacity 0.05 to 1; palette `#efe6d6 #cdb393 #b9824f #b8694a #6b4f3f #3a3735 #7f8b99 #8fa08a #c99a98 #9a8aa5`.
- `crates/cat-render/examples/promo_frames.rs` is the user's untracked file: never add, edit or delete it.

## Review Focus

- A skin an agent saved earlier with all seven old tweaks must colour the same parts as before, closed lids and key glow included (Task 2, `old_tweaks_colour_the_same_parts`).
- A hand-edited `cats.json` with a colour like `"red"`, a marking like `"zebra"` or an opacity of 7 must not crash the cat: the painter parses hex bytes and panics on anything else (Task 2, `bad_saved_values_are_ignored`).
- The showing skin was deleted from `cats.json` while the tab is open: the edit starts a new skin from the tuxedo the cat falls back to, not an error (Task 4, `edit_after_the_skin_is_gone_starts_from_tuxedo`).
- The user picks another coat, or the agent saves a skin, in the middle of a drag: the preview must give way to what was saved (Task 5, `a saved look ends the preview`).
- Putting on a collar repaints the body: the pattern, the arms and their opacity must survive it (Task 1, `collar_repaint_keeps_the_layers`).

---

### Task 1: Paint the layers

**Files:**
- Create: `crates/cat-scene3d/src/paint/markings.rs` (markings, chests, faces), `crates/cat-scene3d/src/paint/limbs.rs` (arms, tail)
- Modify: `crates/cat-canvas/src/lib.rs`, `crates/cat-raster/src/{mac,skia}.rs`, `crates/cat-scene3d/src/paint/{mod,coat}.rs`, `crates/cat-scene3d/src/model/{textures,uv,legs,body,looks}.rs`
- Test: `crates/cat-raster/tests/pixels.rs`, `crates/cat-scene3d/src/model/tests.rs`, `crates/cat-scene3d/src/paint/markings.rs`

**Interfaces:**
- Produces:
  - `Canvas2d::begin_layer(&mut self, alpha: f64)` / `end_layer(&mut self)`, recorded and replayed as `beginLayer` / `endLayer`
  - `Coat` fields, all empty by default: `marking_opacity`, `patches_opacity`, `points_opacity: Option<f64>` (None is 1), `forehead: Option<String>` (the marks' colour; None is `stripe`), `forehead_hidden: [bool; 3]`, `shut2: Option<String>` (the right lid's line; None is `shut`)
  - New words in `Coat.pattern`: `mackerel classic spotted rosette ticked tortie`, `locket light tuxedo cow van`, `muzzle blaze`, `armmarks` (the marking on the arms), `tailmarks` (the marking on the tail), `armpatch` (Cow or Van over the arms), `tailtip` (the patch colour on the tail's tip)
  - `paint_arm(ctx: &mut dyn Canvas2d, coat: &Coat, side: usize) -> bool`
  - `Looks.current: Coat`, which replaces every read of `coats[index]` outside `set_looks`

- [ ] **Step 1: Write the failing tests**

```rust
// cat-raster/tests/pixels.rs
#[test]
fn a_half_opaque_layer_does_not_darken_where_it_overlaps() {
    // White page; layer(0.5) { two overlapping black rects } -> both pixels are 50% grey on both rasters.
    // in the overlap and outside it: channel 127 or 128
}
#[test]
fn both_rasters_agree_on_three_half_transparent_layers() {
    // "mackerel tuxedo muzzle points armmarks" at 0.5 each: body, head, tail, arm canvases; share over DIFF_LEVEL <= MAX_SHARE
}
// cat-scene3d/src/model/tests.rs
#[test]
fn preset_coats_record_the_same_operations() {
    // For each of the 16 preset coats plus the rings-and-bib custom coat: FNV-1a of the body, head and tail ops
    // equals the hash taken on main before this task, and neither arm has a texture.
}
#[test]
fn collar_repaint_keeps_the_layers() {
    // A coat with "tortie cow armmarks" and patches_opacity 0.5: after Opt::Collar on, the body ops still hold
    // "beginLayer" and both arm parts keep TEX_ARM.
}
// paint/markings.rs
#[test]
fn every_layer_combination_paints() {
    // 9 markings x 6 chests x 3 faces x points on/off: no panic, and begin_layer calls equal end_layer calls.
}
```

Take the hashes on `main` first: run the test once with `assert_eq!(hash, 0)` and copy the values.

- [ ] **Step 2: Run them**: `scripts/test-rust.sh layer; scripts/test-rust.sh preset_coats_record`. Expected: the hash test passes once its values are in, the rest do not compile.
- [ ] **Step 3: Opacity layers.** CoreGraphics: save state, `set_alpha`, `begin_transparency_layer`. tiny-skia: push the pixmap and start an empty one, then `draw_pixmap` it back with `opacity`. No default body on the trait methods, so every `Canvas2d` implementor is found by the compiler.
- [ ] **Step 4: The shapes.** Move them from the appendix under the design's names (`mackerel2` → `mackerel`, `classic2` → `classic`, `shield` → `light`, `bib` → `tuxedo`, `round` → `muzzle`, `peak` → `blaze`); leave out what the appendix text calls dropped. `pattern.contains("tabby")` style checks become whole-word checks, so `points` and `armpatch` cannot match by accident.
- [ ] **Step 5: `paint_coat` order**: fur, Light chest, marking, dark parts, other patches and faces, collar. Wrap each layer in `begin_layer` only when its opacity is below 1.
- [ ] **Step 6: Arm and tail canvases.** `TEX_ARM = 8` (left) and 9 (right), `TEX_LABEL = 10`. The front-view uv `[0.5 + 0.5 cos a, row / TUBE_STEPS]` for the arm core and the tail. While an arm has its canvas its vertex colours are white and the canvas starts with the `leg_top` → `leg` gradient over `leg_fade`.
- [ ] **Step 7: Run** `scripts/test-rust.sh` and `FEATURES=cat-render/gpu-tests scripts/test-rust.sh golden`. Expected: all pass, no golden PNG changed (`git status`).
- [ ] **Step 8: Commit** `K71: Coat layers with opacity, new patterns, painted arms`

### Task 2: From saved values to a coat

**Files:**
- Create: `crates/cat-scene3d/src/model/style.rs`
- Modify: `crates/cat-core/Cargo.toml` (`serde = { workspace = true }`), `crates/cat-core/src/{looks,skins}.rs`, `crates/cat-core/src/behaviour/{mod,json}.rs`, `crates/cat-scene3d/src/{lib,model/mod,model/coats,model/looks,model/keyboard}.rs`
- Test: `model/style.rs`, `model/tests.rs`, `behaviour/json.rs`, `crates/cat-render/tests/gpu_golden.rs`

**Interfaces:**
- Consumes: Task 1's `Coat` fields and pattern words.
- Produces:
  - `cat_core::looks::CoatLayers { marking, chest, face: Option<String>, points, arm_marking: Option<bool>, marking_opacity, patches_opacity, points_opacity: Option<f64> }` (serde camelCase, empty fields left out), `CoatLayers::{MARKINGS, CHESTS, FACES}`, `CoatLayers::normalize(&mut self) -> Result<(), String>` (unknown name is an error naming the choices, opacity clamped to 0.05..=1, not finite is None)
  - `cat_core::skins::Coat3dColors` gains `body_color, marking_color, patch_a_color, patch_b_color, patches_color, points_color, upper_arm_color, tail_color, left_eye_color: Option<String>`
  - `cat_core::looks::CoatStyle { pub layers: CoatLayers, pub colors: Coat3dColors }`, `Opt::Style(Box<CoatStyle>)`, `BehaviourSettings.style3d: CoatLayers` (JSON key `style3d`)
  - `cat_scene3d::styled_coat(base: &Coat, style: &CoatStyle) -> Coat`
  - `cat_scene3d::base_coat(coat3d: &str, breed_id: &str, skin: Option<&SkinConfig>) -> Coat`
  - `cat_scene3d::look_in_effect(base: &Coat, style: &CoatStyle) -> (CoatLayers, Vec<(&'static str, String)>)`: every layer field set, and every colour by its JSON key, `accentColor` excepted

- [ ] **Step 1: Pin today's behaviour first** (passes on the old code through `Opt::Color`, then is switched to `Opt::Style`)

```rust
#[test]
fn old_tweaks_colour_the_same_parts() {
    // tuxedo and siamese, each with eye #112233, right eye #223344, ear #334455, inner #445566, arm #556677, paw #667788:
    // both irises, looks.shut, key_glow, Mat::Ear / Inner / Paw / LegTop / Lid and the first and last arm vertex
    // colours equal the literals the old code gives.
}
```

- [ ] **Step 2: Write the failing tests**

```rust
// model/style.rs, one per rule; `on(base, json)` is styled_coat on a preset with {"layers": …, "colors": …}
fn an_empty_style_is_the_base_coat()            // all 16 presets and a drawn tuxedo skin: assert_eq!(styled_coat(b, &default), *b)
fn changing_only_the_tail_changes_only_the_tail() // same bases: equal once `tail`, `ring`, `ring_wide` are put back
fn body_colour_replaces_its_repeats()           // orange + bodyColor #8fa08a: fur, inner (it repeated the fur), ear/tail fallbacks; stripe stays #c26a1f
fn body_colour_moves_the_outline()              // black-green + #f8f6ef: pale, whisker_out Some("#b5b1a2"); orange + #101010: dark
fn marking_off_takes_its_tail_along()           // calico + marking none: tail None, no patches painted
fn patches_off_takes_white_arms_along()         // gray-white + chest none, face none: leg, leg_top None, paw is the fur
fn points_off_is_a_plain_cat()                  // siamese + points false: ear, tail, leg, lid, mask None, paw is the fur
fn points_colour_every_dark_part()              // white + points true + pointsColor #3a3735: mask, ear, leg, paw, tail, lid
fn flat_parts_follow_the_opacity()              // the same at 0.5: ear is halfway between fur and #3a3735, mask stays pure
fn cow_covers_arms_paws_and_tail_tip()          // tabby + cow: "armpatch", "tailtip", paw is the patch colour; light: paw only; locket: none
fn points_win_over_patches_on_limbs()           // cow + points: no "armpatch", no "tailtip", paw is the points colour
fn the_users_own_part_colour_wins()             // cow + points + armColor, pawColor, earColor, tailColor: each is the user's; arms have no "armpatch"
fn coloured_arms_keep_the_marking()             // mackerel + armColor: "armmarks" stays; armMarking false removes it
fn upper_and_lower_arm_blend()                  // upper #111111, lower #eeeeee: leg_top, leg, leg_fade [0.38, 0.62]
fn markings_reach_the_tail_unless_points_do()   // mackerel: "tailmarks"; + points: not; tabby base untouched: no ring
fn forehead_marks_fade_and_hide()               // mackerel 0.5: forehead mixed; blaze [f,t,f]; van [t,t,t]
fn blue_keeps_its_faint_marks()                 // blue + body #cdb393: stripe is the body at 80 %; marking none: stripe is the fur
fn every_built_in_coat_opens_as_options()       // all 16: look_in_effect's layers and colours put back as a style draw the same coat
fn default_colours()                            // the table in section 2, one assert per row, a dark body for each "when dark" case
fn single_eyes_win_over_both()                  // eyeColor A + leftEyeColor B: eye B, eye2 A, shut B, shut2 A; right only leaves the left's gradient
// behaviour/json.rs
fn style_and_new_colours_are_read()             // {"colors3d": {"bodyColor": "#ABCDEF"}, "style3d": {"marking": "classic"}} reach the settings and Opt::Style
fn bad_saved_values_are_ignored()               // "bodyColor": "red", "marking": "zebra", "markingOpacity": 7, "points": "yes": None, None, 1.0, None, no panic
fn a_drawn_skin_takes_tweaks_and_accent()       // coat3d "" + accentColor #8fa08a: Opt::Color(Accent) and the chips use it; without it the skin's accent
// model/tests.rs
fn the_auto_keyboard_takes_the_body_colour()    // BoardTone::Fur + bodyColor: the board is the new fur * 0.88
```

- [ ] **Step 3: Run** `scripts/test-rust.sh style::; scripts/test-rust.sh json::`. Expected: do not compile.
- [ ] **Step 4: Implement `styled_coat`** as the rules' order. A layer's rules are skipped unless one of its fields or colours is set ("touched"). The brightness-dependent fields of `build_custom_coat` move into a shared helper in `coats.rs`. Colour mixing uses `channels` / `color_hex` there.
- [ ] **Step 5: One road for part colours.** `styled_coat` applies eyes, ears, inner ears, arms and paws too, so `ColorKey` keeps only `Accent`, `Key` and `Mouse`, and `apply_color_overrides` loses the branches for the rest. `set_looks` sets `looks.current` on `Opt::Coat`, `Opt::CustomCoat` and `Opt::Style`.
- [ ] **Step 6: Read values safely.** `settings_from_json` passes every colour through `hex6` and the layers through `normalize` (an unknown name becomes None there). `apply_settings` sends `Opt::Style` with every settings change, drawn skins included.
- [ ] **Step 7: New goldens**, looked at by eye: `custom-mackerel-tuxedo.png` (mackerel, tuxedo, muzzle), `custom-tortie-mix.png` (tortie, cow, blaze, points at 0.6 / 0.8 / 0.5), `custom-rosette-glass.png` (rosette, light, mid glass swipe). Limit 5 per mille as the others.
- [ ] **Step 8: Run** `scripts/test-rust.sh` and the goldens; all pass, old PNGs unchanged.
- [ ] **Step 9: Commit** `K71: A coat from a base, layers and colours`

### Task 3: Save the fields, and keep MCP honest

**Files:**
- Modify: `src-tauri/src/config.rs`, `src-tauri/src/cats.rs`, `src-tauri/src/agents/mcp.rs`
- Test: the test modules in the same files

**Interfaces:**
- Consumes: `cat_core::looks::CoatLayers`.
- Produces: the nine new colours in `config::Coat3dColors` and `fields_mut()` (16 entries); `CatSkinConfig.coat3d_style: Option<CoatLayers>` (JSON `coat3dStyle`); `cats::{show_skin, showing_custom}`, moved from `mcp.rs` with their signatures.

- [ ] **Step 1: Write the failing tests**

```rust
fn drawn_skins_keep_tweaks()             // cats.rs: coat3d None + bodyColor survives sanitize; the old assert "tweaks without a coat are dropped" goes
fn unknown_layers_are_refused()          // coat3dStyle {marking: "zebra"} -> Err naming the nine markings; opacity 7 saved as 1.0
fn empty_style_is_not_saved()            // coat3dStyle {} -> the key is absent in the JSON
fn an_old_cats_json_loads_unchanged()    // a file without the new keys round-trips to equal JSON
fn a_new_base_coat_clears_tweaks()       // mcp.rs: patch {coat3d: "white"} and {coat3d: null} on orange + style: both gone; with coat3dColors in the same call: only that stays; the same coat3d again clears nothing
fn null_clears_colours_and_style()       // update_settings coat3dColors {orange: null}
fn moving_coats_by_colour_drops_style()  // update_settings coat3dColors {tabby: {…}} while orange + style shows
fn drawn_colours_under_tweaks_are_refused() // drawn skin + bodyColor, patch {furColor} or {pattern}: Err naming coat3dColors and coat3dStyle; with both null in the call: saved
fn schemas_list_the_new_fields()         // upsert_cat, patch_cat: coat3dStyle enums; update_settings coat3dColors: 16 colours, coat3dStyle by coat
fn update_settings_sets_layers()         // coat3dStyle {orange: {chest: "cow"}} makes the skin and shows it; with coat3dColors for the same coat: one skin with both; {orange: null} clears both; an unknown shape or coat: Err, nothing saved
```

- [ ] **Step 2: Run** `scripts/test-rust.sh cats::; scripts/test-rust.sh mcp::`. Expected: new tests fail.
- [ ] **Step 3: Implement.** The base-change rule goes in `apply_patch` and `apply_coat_tweak`; the refusal next to the existing one in `apply_patch`. `cat_schema_guide` and the `update_settings` description name the new fields.
- [ ] **Step 4: Run again**: pass. **Step 5: Commit** `K71: Custom skins keep layers and every colour`

### Task 4: Commands

**Files:**
- Create: `src-tauri/src/customize.rs`
- Modify: `src-tauri/src/lib.rs` (module, handler list; CRLF)
- Test: `src-tauri/src/customize.rs`

**Interfaces:**
- Consumes: Tasks 2 and 3.
- Produces:

```rust
#[derive(Deserialize)] pub struct CustomizePatch { colors: BTreeMap<String, String>, style: serde_json::Map<String, Value> } // both default
#[derive(Serialize)]   pub struct CustomizeState { skin_id: Option<String>, name: String, base_coat: Option<String>, style: CoatLayers, colors: BTreeMap<String, ColorState> } // camelCase
#[derive(Serialize)]   pub struct ColorState { value: String, own: bool }
#[derive(Serialize)]   pub struct CustomizeResult { state: CustomizeState, settings: AppSettings }
fn patched(customs: &[CatSkinConfig], s: &AppSettings, patch: &CustomizePatch) -> Result<CatSkinConfig, String> // saves nothing
fn save_patch(customs: &mut Vec<CatSkinConfig>, s: &mut AppSettings, patch: &CustomizePatch) -> Result<(), String>
fn state_of(customs: &[CatSkinConfig], s: &AppSettings) -> CustomizeState
#[tauri::command] customize_state / customize_cat (async, spawn_blocking) / preview_customize (sync, like preview_opacity)
```
  Event `kuro-cat-preview` with the unsaved `CatSkinConfig`. `base_coat` is the coat id (the menu translates it), None for a drawn skin; `name` is the skin's, `""` for a built-in coat.

- [ ] **Step 1: Write the failing tests** on the pure functions

```rust
fn first_edit_copies_the_coat_then_edits_it()   // orange showing: one skin "Custom", coat3d orange, shown; the second patch keeps one skin
fn clearing_a_colour_gives_the_coats_own()      // bodyColor "" -> own false, value #e9973f; nothing left -> coat3dColors absent
fn bad_patches_change_nothing()                 // colour "red", key "noseColor", marking "zebra", style key "stripes": Err, customs and settings equal before
fn edit_after_the_skin_is_gone_starts_from_tuxedo() // coat_3d "skin" + unknown catBreed
fn one_eye_never_moves_the_other()              // with and without an old eyeColor: set left, clear left, clear right
fn choosing_a_shape_sets_its_starting_opacity() // mackerel 0.9; light 0.8; tuxedo 0.96; muzzle alone 0.8; then light -> tuxedo moves 0.8 to 0.96, but a slider value 0.5 stays
fn going_back_to_the_bases_marking_is_the_base() // orange: mackerel, then tabby: marking and its starting opacity are gone
fn state_shows_what_is_drawn()                  // siamese: points true, pointsColor #2e2521 own false; gray-white: chest cow, face blaze; tuxedo: chest none
fn drawn_skin_edits_stay_drawn()                // drawn fox + tailColor: coat3d None, furColor kept
```

- [ ] **Step 2: Run** `scripts/test-rust.sh customize::`: does not compile.
- [ ] **Step 3: Implement.** `customize_cat` holds `AppState.settings` from load to save, as `delete_custom_skin` does, then emits `kuro-cats` and `kuro-settings`. A new skin starts from `builtin_cats()[0]` with id and name cleared and goes through `save_custom`. "Moved by the user" means the stored opacity is none of 0.8, 0.9, 0.96.
- [ ] **Step 4: Run again**: pass. **Step 5: Commit** `K71: Commands to customize the cat`

### Task 5: Webview: look, preview, accent

**Files:**
- Modify: `src/cat3d/{modelCoats,cat3dMap,nativeCat3d}.ts`, `src/cat/catSkins.ts`, `src/main.ts`, `src/menu/inlineMenu.ts` (CRLF), `src/menu/menuMain.ts` (pills, title), `src/menu/style.css`
- Create: `src/cat3d/skinColors.ts`
- Test: `scripts/test-cat3d-look.mjs`

**Interfaces:**
- Produces:
  - `Coat3dStyle` type and the 9 colours in `modelCoats.ts`; `CatSkinConfig.coat3dStyle?`
  - `resolveLook(coat3d, cat, preview?: CatSkinConfig | null)` returns `{ coat3d, colors3d, style3d, skin }`; a preview wins over both other arguments
  - `skinColors.ts`: `skinAccent(skin): string` (accentColor tweak, else base coat's eye, else the skin's accent, else `#ffb03b`), `skinFur(skin): string` (bodyColor tweak, else as today), `textOn(hex): '#111214' | '#f5f6f8'`

- [ ] **Step 1: Write the failing tests**

```js
test('a drawn skin carries its tweaks and layers')   // coat3d '' + colors3d + style3d
test('a preview draws over the saved look')          // resolveLook('orange', null, skin) -> the skin's base, colours, style
test('a saved look ends the preview')                // resolveLook('orange', null, null) -> orange, {} , {}
test('accent and swatch follow the tweaks')          // skinAccent, skinFur with and without tweaks, drawn and coat-based
test('text stays readable on the accent')            // textOn('#3a3735') light, textOn('#d2f244') dark, and all ten palette colours reach 4.5:1
```

- [ ] **Step 2: Run** `node --test scripts/test-cat3d-look.mjs`: fails.
- [ ] **Step 3: Implement.** `main.ts` keeps `previewSkin`, set by `kuro-cat-preview` and cleared at the top of the `kuro-cats` and `kuro-settings` listeners. The reminder bubble's accent takes the tweak first on drawn skins too. Pills set `--pill-text` beside `--pill-accent`; the CSS uses `var(--pill-text, #111214)`.
- [ ] **Step 4: Run** the test and `npm run build`: pass. **Step 5: Commit** `K71: The pet shows layers, previews and the skin's accent`

### Task 6: The tab

**Files:**
- Create: `src/menu/customize.ts`, `src/menu/colorPicker.ts`, `src/menu/customize.css`, `src/menu/cells/*.webp`, `crates/cat-render/examples/customize_cells.rs`, `docs/backlog/K71-customize-tab.md`
- Modify: `menu.html`, `src/menu/menuMain.ts` (tab id, `?tab=customize`, calls), `src/menu/style.css` (five tabs), `locales/*.json`, `package.json`, `package-lock.json`, `scripts/notices.py`, `THIRD_PARTY_NOTICES.md`, `docs/backlog.md`
- Test: `scripts/test-customize.mjs`

**Interfaces:**
- Consumes: Task 4's commands and Task 5's types.
- Produces:
  - `colorPicker.ts`: `createColorPicker(host: HTMLElement, on: { input(hex: string): void; commit(hex: string): void }): { set(hex: string): void; flush(): void }`, `PALETTE`, `parseHex(text: string): string | null`
  - `customize.ts`: `initCustomize(onSettings: (s: AppSettings) => void): { refresh(): Promise<void>; flush(): void }`, `visibleColors(style: Coat3dStyle): string[]`, `randomLook(random: () => number): CustomizePatch` (pure, exported for the test)

- [ ] **Step 1: Write the failing tests**

```js
test('only useful colours show')   // marking none: no markingColor; tortie, calico: A and B, no markingColor; rosette: markingColor and A; chest or face on: patchesColor; points: pointsColor
test('hex field')                  // '#ABC' -> '#aabbcc', 'b9824f' -> '#b9824f', 'red', '#12345', '' -> null
test('the palette is ten colours in lower-case hex')
test('a random look uses the palette only')   // randomLook(rng): 500 looks, every colour in PALETTE or '' (the coat's own), every shape known, marking colours differ from the body
```

- [ ] **Step 2: Cell pictures.** The example renders one neutral coat per choice, crops head or chest, and writes PNGs; `magick` turns them into webp, 60 KB at most in total. Look at the sheet once.
- [ ] **Step 3: Picker.** `npm install @jaames/iro@5.5.2`; add `@jaames/iro`, `@irojs/iro-core`, `preact` to `JS_PACKAGES`; run `python3 scripts/notices.py`. `input` fires while dragging, `commit` on release, palette click, Enter or blur of the hex field. A bad hex puts the last good value back.
- [ ] **Step 4: Tab.** Layout A of the spec. `input` sends `preview_customize` at most once a frame; `commit` drops the waiting frame, then calls `customize_cat` and hands the returned settings to `menuMain` before anything else is sent (`settingsPatchSeq` moves on, so an older answer cannot win). Commits run one after another. `flush()` runs on window `blur` and before the menu closes. Cells and switches have `aria-pressed`, sliders and swatches have labels, all strings come from `menu.customize_*` keys in 9 languages. Escape in the hex field leaves the menu open, as in the rename field. Randomize sends one patch with every layer and colour; Undo sends the own colours and layers from before it, and goes away at the next change.
- [ ] **Step 5: Looks** gets the "Customize" button on the cat card; the tab bar gets `menu-tabs-5`.
- [ ] **Step 6: Run** `node --test scripts/test-*.mjs && npm run build && scripts/test-rust.sh i18n`: pass.
- [ ] **Step 7: See it.** Menu page in Chrome at 9 languages (`?tab=customize&lang=…`): no cut label, height at most 700 px. Then the release bundle with a throwaway `HOME`: drag the wheel (cat follows, menu stays open), every layer, reset, rename in Looks, collar, scarf and hat over a pattern, typing and glass swipe, quit and reopen keeps the skin. CPU of the idle app within noise of `main`.
- [ ] **Step 8: Commit** `K71: Customize tab`, with the backlog line and item.

### Task 7: Hand-off gate

- [ ] **Step 1:** `scripts/check.sh` once. Expected: every line `OK`, counts at the baselines.
- [ ] **Step 2:** One fresh reviewer reads the branch diff against the spec; fix what is real, with a test each.
- [ ] **Step 3:** Report to the user: what was checked on macOS, what was not (real Windows), files over 500 lines.

## Order

Tasks 1 → 2 → 3 → 4 are a chain (each uses the types before it). Task 5 needs only the field names, so it can run beside 3 and 4; Task 6 needs 4 and 5.

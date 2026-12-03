# Fuller 3D Skins, Model Coats, Mouse Chips and Trackpad Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** In 3D, skins look like their 2D versions (white bibs, colour points, two-tone eyes), the model's 16 coats can be picked, mouse clicks float LMB/RMB/MMB chips, a trackpad replaces the mouse when the pointer setting says so, and 2D-only menu items are greyed out.

**Architecture:** The model (`catModel3d.js`) gains coat layers, an iris gradient, a mouse-chip call and a pad source. The adapter (`cat3dEngine.ts`, `cat3dMap.ts`) maps skins and drives chips and the 2D `Trackpad` class. A new `trialCoat3d` setting (Rust + both menus) holds a model coat; a shared helper greys out 2D-only menu controls.

**Tech Stack:** three 0.124.0 (ES module), TypeScript, Vite, Tauri v2 (Rust), `node --test` on Node 26 (imports `.ts` directly).

**Spec:** `docs/superpowers/specs/2026-12-02-3d-cat-trial-design.html`, section `#addendum-skins` (2026-12-03). Read it; it is the authority.

## Global Constraints

- Branch `trial/3d-cat`. Implementers run **no git commands**; the controller commits.
- Never run `cargo test` directly; Rust tests run through `scripts/test-rust.sh <filter>`. Never run `cargo fmt`.
- Do not run project-wide `npm run build`, `tsc` or clippy; run only the test files named in your task.
- Keep line endings: `src/inlineMenu.ts`, `src-tauri/src/lib.rs` and `index.html` are CRLF; every other file touched here is LF.
- Locale keys go in all 9 files under `locales/` (de-DE, en-US, es-ES, ja-JP, ko-KR, pt-BR, ru-RU, zh-CN, zh-TW), same keys and placeholders.
- No new clippy warnings (current: macOS 114, Windows 70).
- Colours the model accepts are `#rrggbb` only; `hex6` in `cat3dMap.ts` normalises.
- Do not rename the product or anything KuroCat-branded.

## Review Focus

1. Switching 3D → 2D → 3D with a coat chosen: 2D shows the old skin, 3D shows the coat again — pinned by the engine test "applySettings uses the preset coat only while coat3d names one" and checked in the real window.
2. A disabled-by-something-else control (e.g. an input disabled for its own reason) must not be re-enabled when leaving 3D — pinned by the `syncTwoDOnly` test "only re-enables what it disabled".
3. Stroking the head with a trackpad finger must not start mouse mode (same rule as R8 for the cursor) — pinned by the engine test "trackpad contacts over the cat only wake".
4. An unknown or stale `trialCoat3d` in `settings.json` (e.g. a coat id removed later) falls back to the skin — pinned by the Rust test and the engine test with `'nope'`.
5. Holding a mouse button must not stack chips; at most two mouse chips exist at once — pinned by the engine test "a held button sends one chip" and the model's two-chip cap.

---

## Wave 1 (parallel): Task 1 ∥ Task 2

### Task 1: Model — coat layers, two-tone eyes, mouse chips, trackpad

**Files:**
- Modify: `src/cat3d/catModel3d.js`, `src/cat3d/catModel3d.d.ts`

**Interfaces:**
- Produces (in `catModel3d.d.ts`):
  - `Cat3dCustomCoat` gains `bib?: boolean; mask?: string; leg?: string; eyeLeftBottom?: string; eyeRightBottom?: string; shut?: string;`
  - `export interface Cat3dPadFrame { x: number; y: number; pressed: boolean; contacts: readonly { x: number; y: number }[]; click: { x: number; y: number; scale: number; opacity: number } | null }` — fractions 0..1 of the pad from the user's top left.
  - `Cat3dHandle.mouseChip(button: 'left' | 'right' | 'middle', bg: string, fg: string): void`
  - `Cat3dHandle.setPadSource(source: (() => Cat3dPadFrame | null) | null): void`

- [ ] **Step 1: Coat layers in `buildCustomCoat`**
  - `patch` = `pickHex(custom.white, (pattern === "bicolor" || pattern === "tabbyWhite") ? "#f8f6ef" : furHex)` — feet take `white` whenever it is given.
  - `pattern` = the base (`"tabby"` if the input starts with `tabby`, `"calico"` if `calico`, else `""`), plus `"points"` when `custom.mask` is a valid hex, plus `"bicolor"` when `custom.bib` is true, joined with spaces. `paintCoat` already tests `pattern.includes(...)`; grep every other read of `coat.pattern` / `.pattern` in the file and make sure none compares with `===` in a way the composed string breaks.
  - With a mask: `mask` and `lid` = the mask; `leg` = `pickHex(custom.leg, mask)`; `legFade = [0.38, 0.62]` (the siamese preset's values) whenever `leg` is set and differs from the fur.
  - Without a mask: `leg` = `pickHex(custom.leg, undefined)` (undefined keeps the fur).
  - `shut` = `pickHex(custom.shut, undefined)`; `eyeBottom` = `pickHex(custom.eyeLeftBottom, eye)`; `eye2Bottom` = `pickHex(custom.eyeRightBottom, pickHex(custom.eyeLeftBottom, eye2))`.

- [ ] **Step 2: Iris gradient.** Give the two iris disc geometries (`eyes[i].iris`) a per-vertex `color` attribute and set `vertexColors = true` on `materials.eye` and `materials.eye2` (after `eye2` is cloned), with the material colour kept white. Add `paintIris(index, topHex, bottomHex)`: vertex 0 (centre) gets the 50 % mix; ring `r` (1..`DISC_RINGS`), segment `s` gets `lerp(top, bottom, (1 - sin(2π·s/DISC_SEGMENTS)·r/DISC_RINGS) / 2)` (positive sine is the top of the disc in `placeDecal`). Route every place that set `materials.eye(2).color` through it: `applyCoat` paints `(coat.eye, coat.eyeBottom || coat.eye)` and `(coat.eye2 || coat.eye, coat.eye2Bottom || coat.eyeBottom || coat.eye2 || coat.eye)`; `applyColorOverrides` with an `eyeColor` paints both stops in that colour. Presets have no bottom field, so they stay flat.

- [ ] **Step 3: `mouseChip(button, bg, fg)`.** Make a `cat3d-chip` element with text `LMB` / `RMB` / `MMB`, inline `background = bg`, `color = fg`, hidden when key labels are off (same rule as `addChip`). Push it to `state.chips` with `code: "Mouse" + button` (never in `state.down`, so the existing frame code fades it ~540 ms after birth) and `k` = the world x/z of the pressed button's cover mesh (`leftButtonCover` / `rightButtonCover`; the wheel for middle) at press time. Keep at most two mouse chips: remove the oldest mouse chip's element and entry before adding a third.

- [ ] **Step 4: Trackpad.** `setPadSource(source)`:
  - Build the pad once, lazily, added to the scene (not to `mouseGroup`): a thin rounded slab with the 160 × 114.9 footprint (start at width 0.9 world units, depth `0.9 * 114.9 / 160`), centred on `mouseRest`, aluminium edge `#b2b7bc`, glass top `#e9ecee` (`#dfe3e5` while `frame.pressed`). It must not overlap the keyboard; shrink it if it does.
  - A non-null source hides every mesh child of `mouseGroup` (keep `mouseGroup.visible` true: it gates `mouseInUse`) and shows the pad; `null` restores both.
  - Each frame with a source: `frame = source()`. If non-null, set `mouseGroup.position` to the pad point instead of the wiggle position (so the paw's existing `mouseGroup.position` target follows the finger); otherwise leave it where it was. Orientation: the user's left pad edge is on the same side as the 3D keyboard's `KeyQ` column, the user's top edge on the side of its `Digit1` row (read `keyGrid` / `KEY_ROWS` to get the signs).
  - Contacts: up to 5 small flat grey dots (`#9aa0a6`, radius about 0.03) on the glass. Click mark: when `frame.click` is set, a flat ring at that point — blue `#1555bd` with white edges, base radius about 0.06 times `click.scale`, opacity `click.opacity`.
  - Dispose the pad's geometries and materials in `destroy()`.

- [ ] **Step 5: Verify the module still parses and imports**

Run: `node -e "import('./src/cat3d/catModel3d.js').then(m => console.log(typeof m.createCat3d))"`
Expected: `function`

### Task 2: Settings, coat pills and 2D-only greying in both menus

**Files:**
- Create: `src/cat3d/modelCoats.ts`, `src/menu2dOnly.ts`, `scripts/test-model-coats.mjs`, `scripts/test-menu-2d-only.mjs`
- Modify: `src-tauri/src/config.rs`, `src-tauri/src/mcp.rs`, `src-tauri/src/lib.rs` (CRLF), `src/main.ts`, `src/inlineMenu.ts` (CRLF), `src/menuMain.ts`, `src/style.css`, `locales/*.json` (9)

**Interfaces:**
- Produces:
  - `src/cat3d/modelCoats.ts`: `export const MODEL_COATS: readonly { id: string; fur: string; eye: string }[]` (the 16 rows of the spec's coat table, in that order; no `custom`), `export function isModelCoat(id: string | null | undefined): boolean`, `export function coat3dLabelKey(id: string): string` (`'menu.coat3d_' + id.replace(/-/g, '_')`). Imports nothing.
  - `src/menu2dOnly.ts`: `export const TWO_D_ONLY_SELECTOR: string`, `export function syncTwoDOnly(root: ParentNode, is3d: boolean): void`.
  - Settings key `trialCoat3d?: string` (default `''`) in the `Settings` types of `main.ts` and `menuMain.ts`; Rust `trial_coat_3d: String` (JSON `trialCoat3d`).

- [ ] **Step 1: Failing tests**
  - `scripts/test-model-coats.mjs`: "MODEL_COATS lists the 16 presets in model order" (ids equal `['tuxedo','black-green','black-blue','black-gold','orange','tabby','calico','white','blue','gray-white','orange-white','tortie','cream','silver','siamese','flame-point']`, every `fur`/`eye` matches `/^#[0-9a-f]{6}$/`); "isModelCoat" (`'tortie'` true; `'custom'`, `''`, `undefined`, `'Tortie'` false); "every coat label and the group label exist in all 9 locales" (reads `locales/*.json`, checks `menu.coat3d_group` and `coat3dLabelKey(id)` for every id are non-empty strings).
  - `scripts/test-menu-2d-only.mjs` with small fake elements (`classList`, `disabled`, `dataset`, `tagName`, `querySelectorAll`): "greys and disables matched controls in 3D and restores them in 2D"; "only re-enables what it disabled" (a button already `disabled` before 3D stays disabled after returning to 2D); "disables the buttons and inputs inside a matched row".
  - In `config.rs` tests: `trial_coat_3d_defaults_empty_round_trips_and_drops_unknown` — default `""`; serialised JSON has key `trialCoat3d`; `"tortie"` round-trips; `" TORTIE "` normalises to `"tortie"`; `"nope"` and `"custom"` become `""`.

- [ ] **Step 2: Run them, expect failures**

Run: `node --test scripts/test-model-coats.mjs scripts/test-menu-2d-only.mjs` → FAIL (modules missing). `scripts/test-rust.sh trial_coat_3d` → compile error or FAIL.

- [ ] **Step 3: Rust.** In `config.rs`: `#[serde(default)] pub trial_coat_3d: String` next to `trial_renderer`, `""` in `Default`, `MODEL_COAT_IDS: [&str; 16]` (same ids), `normalize_trial_coat_3d(raw: &str) -> String` (trim, lower-case, keep only listed ids), applied where `trial_renderer` is normalised on load and in `lib.rs`'s settings-patch path. In `mcp.rs` every write to `s.cat_breed` also clears `s.trial_coat_3d` (AI skin changes drop the 3D coat). Leave `lib.rs`'s UI patch path alone apart from normalising: the menus send `trialCoat3d` themselves.

- [ ] **Step 4: Modules.** Write `modelCoats.ts` from the spec table. `TWO_D_ONLY_SELECTOR` = `'#collar-row, #nametag-row, #nametag-mat-row, #headphone-row, #tablet-row, #gamepad-row, [data-kblayout], [data-kborient], [data-tailmode], [data-action="open-tail-picker"], [data-action="toggle-sound"], [data-action="toggle-idle-purr"]'`. `syncTwoDOnly`: each match gets class `only-2d-off` toggled; the match itself if it is a `BUTTON`/`INPUT`/`SELECT`, else its descendant buttons/inputs/selects, are disabled in 3D only if not already disabled (mark them `data-off3d="1"`), and in 2D only the marked ones are re-enabled (mark removed). CSS in `style.css`: `.only-2d-off { opacity: 0.42; pointer-events: none; }`.

- [ ] **Step 5: Menus.**
  - Both `renderBreedPills` (inline in `inlineMenu.ts`, tray in `menuMain.ts`): when `settings.trialRenderer === '3d'`, after the skin pills append a group label (`t('menu.coat3d_group')`, styled like the existing small menu labels) and one `.breed-pill` per `MODEL_COATS` entry with `data-coat3d=id`, a `.breed-swatch` in the coat's `fur`, the label `t(coat3dLabelKey(id))`, and `--pill-accent` = the coat's `eye`. In 3D with `isModelCoat(settings.trialCoat3d)`, that coat pill is `active` and no skin pill is; otherwise skin pills behave as today. Make sure the pills re-render when `trialRenderer` or `trialCoat3d` changes.
  - Header and collapsed preview (`menu-header`, `breed-active-preview`): in 3D with a coat active, show the coat's translated label.
  - Click handlers (the `[data-breed]` branches in `main.ts` and `menuMain.ts`, and their selector lists): `[data-coat3d]` → `applySettingsPatch({ trialCoat3d: id })` (inline menu closes like a skin pick); `[data-breed]` → `applySettingsPatch({ catBreed: id, trialCoat3d: '' })`.
  - Call `syncTwoDOnly(document, renderer === '3d')` at the end of each menu's sync (`syncMenuUI` in `inlineMenu.ts`, `syncUI` in `menuMain.ts`).
  - Add `trialCoat3d: ''` to both settings defaults.

- [ ] **Step 6: Locales (9 files).** Add `menu.coat3d_group` = "3D coats" and the 16 `menu.coat3d_<id>` labels (English: Tuxedo, Black, green eyes, Black, blue eyes, Black, gold eyes, Orange tabby, Brown tabby, Calico, White, Blue, Grey and white, Orange and white, Tortoiseshell, Cream tabby, Silver, Siamese, Flame point) translated per locale; change `menu.render_3d_trial_note` to "3D trial: greyed-out items only work in 2D, and the cat does not peek from screen edges." translated per locale.

- [ ] **Step 7: Run the tests, expect PASS**

Run: `node --test scripts/test-model-coats.mjs scripts/test-menu-2d-only.mjs` and `scripts/test-rust.sh trial_coat_3d` and `scripts/test-rust.sh all_shipped_locales_have_exact_key_and_placeholder_parity` → all pass.

**Checkpoint (controller):** review both diffs, `npm run build`, commit Task 1 and Task 2 separately.

---

## Wave 2: Task 3

### Task 3: Adapter — skin mapping, coat choice, chips, trackpad wiring

**Files:**
- Modify: `src/cat3d/cat3dMap.ts`, `src/cat3d/cat3dEngine.ts`, `src/main.ts`, `scripts/test-cat3d-map.mjs`, `scripts/test-cat3d-engine.mjs`

**Interfaces:**
- Consumes: Task 1's `Cat3dCustomCoat` fields, `Cat3dPadFrame`, `mouseChip`, `setPadSource`; Task 2's `isModelCoat` and the `trialCoat3d` setting; `Trackpad` and `PadPoint` from `src/trackpad.ts`.
- Produces: `Cat3dSettings.coat3d: string`; `Cat3dEngine.setTrackpad(on: boolean): void`, `onTrackpad(points: readonly PadPoint[]): void`, `onMouseDown(button: string, point?: PadPoint): void`; `cat3dMap.ts` exports `RAGDOLL_SKIN: CatSkinConfig` and `mouseChipColors(breedId: string, skin: CatSkinConfig | null): { left: string; right: string; middle: string }`.

- [ ] **Step 1: Failing map tests** (`scripts/test-cat3d-map.mjs`; replace the old siamese/ragdoll expectations, they no longer hold):
  - "every skin gets a custom coat": `skinToCoat` returns `coat: 'custom'`, `eyeColor: ''` for null, black, ragdoll, a siamese skin and a tabby skin.
  - "ragdoll: grey-brown points, a white blaze and white feet": `skinToCoat('ragdoll', null).customCoat` has `mask '#9e8e7f'`, `bib true`, `white '#fbf9f3'`, `leg '#f9f6ef'`, `ear '#8b7c6e'`, `tail '#726356'`, `eyeLeft '#2c5594'`, `eyeLeftBottom '#a3d2f2'`, `shut '#212533'`.
  - "tuxedo: bib and white feet" (pattern tuxedo, fur `#1d1f24`, bellyBib `#faf9f5`, paw `#faf9f5` → `bib true`, `white '#faf9f5'`, `pattern 'solid'`, no `mask`).
  - "orange tabby: stripes with a white bib" (pattern tabby, fur `#f2a452`, bellyBib `#fdf6e8`, paw `#fdf6e8` → `pattern 'tabby'`, `bib true`, `white '#fdf6e8'`).
  - "siamese: points in its own colours, legs pointed, no bib" (mask `#4a382c`, arm `#5a4638`, paw `#3c2c22` → `mask '#4a382c'`, `leg '#5a4638'`, `white '#3c2c22'`, no `bib`).
  - "Black Mittens: white feet without a bib" (solid, fur `#151515`, paw `#FAF5ED` → `pattern 'solid'`, `white '#faf5ed'`, no `bib`, no `mask`).
  - "eyes: both stops per eye and the closed-eye colour" (eyeColorTop/Bottom, rightEyeColorTop/Bottom, squintColor → `eyeLeft`, `eyeLeftBottom`, `eyeRight`, `eyeRightBottom`, `shut`).
  - "mouseChipColors follows the 2D rule": `('black', null)` → `{ left: '#d4f044', right: '#ff7b3b', middle: '#92ba12' }`; `('ragdoll', null)` → `{ left: '#7ac7ff', right: '#ff7b3b', middle: '#4690d8' }`; a custom skin with accent `#ffb347`, side `#cc7a16` → `{ left: '#ffb347', right: '#58c7ff', middle: '#cc7a16' }`.

- [ ] **Step 2: Failing engine tests** (`scripts/test-cat3d-engine.mjs`, using its fake handle; add `mouseChip` and `setPadSource` to the fake):
  - "applySettings uses the preset coat only while coat3d names one": `coat3d: 'tortie'` → a `setOptions` with `{ coat: 'tortie', eyeColor: '' }`; `coat3d: ''` and `coat3d: 'nope'` → the `skinToCoat` options.
  - "a left click floats one LMB chip in the skin's colours" → `mouseChip('left', '#d4f044', '#14161a')` for the black breed; a right click on a non-warm accent → `mouseChip('right', '#ff7b3b', '#ffffff')`.
  - "a held button sends one chip" (two `onMouseDown('left')` without `onMouseUp` → one call); "no chip with key labels off"; "no chip in trackpad mode".
  - "setTrackpad installs a pad source that follows contacts and clicks": after `setTrackpad(true)` and `onTrackpad([{ id: 1, x: 0.25, y: 0.75 }])`, the installed source returns a frame with `x 0.25`, `y 0.75`, one contact; after `onMouseDown('left', { id: 1, x: 0.25, y: 0.75 })` its `pressed` is true and `click` is non-null; `setTrackpad(false)` calls `setPadSource(null)`; repeated `setTrackpad(true)` installs once.
  - "trackpad contacts over the cat only wake": with `overCat` true from `onWindowCursor`, `onTrackpad` with a contact calls `wake` and not `mouseMoved`.

- [ ] **Step 3: Run them, expect failures**

Run: `node --test scripts/test-cat3d-map.mjs scripts/test-cat3d-engine.mjs` → FAIL on the new tests.

- [ ] **Step 4: `cat3dMap.ts`**
  - `RAGDOLL_SKIN`: id `ragdoll`, name `布偶猫`, builtin, pattern `bicolor`, fur `#fbf9f3`, mask `#9e8e7f`, earOuter `#8b7c6e`, earInner `#dec4be`, tail `#726356`, eyes `#2c5594` → `#a3d2f2`, arm `#f9f6ef`, paw `#fcfaf4`, bellyBib `#fbf9f3`, squint `#212533`, pupil `#101624`, accent `#7ac7ff` / `#4690d8`.
  - `skinToCoat`: breed rule unchanged except the ragdoll breed uses `RAGDOLL_SKIN`. Then, from `r = resolveCustomSkin(raw)`: `pattern` = `tabby` / `calico` for those, else `solid`; `pointed` = pattern is `siamese` or `bicolor`; `bib` = pattern is `tuxedo` or `bicolor`, or (not siamese and `hex6(r.bellyBibColor)` exists and differs from `hex6(r.furColor)`); `white` = `hex6(bib ? (r.bellyBibColor ?? r.pawColor) : r.pawColor)`; `mask` and `leg` (= `hex6(r.armColor)`) only when pointed; `bib: true` only when true; `eyeLeftBottom` = `eyeColorBottom`, `eyeRightBottom` = `rightEyeColorBottom`, `shut` = `squintColor`; the other fields as today. Always return `{ coat: 'custom', customCoat, eyeColor: '' }`. Drop the old solid→bicolor and siamese-preset branches.
  - `mouseChipColors`: copy of `KuroCatEngine.getMouseButtonColors` (comment says so): built-in breed (black/ragdoll with no or a built-in skin) → breed colours; a skin → `resolveCustomSkin(skin).accentColor` / `.accentSideColor`; no skin → black's colours. The RMB rule and warm-accent regex are copied verbatim.

- [ ] **Step 5: `cat3dEngine.ts`**
  - `applySettings`: `isModelCoat(s.coat3d)` → `setOptions({ coat: s.coat3d, eyeColor: '' })`, else `skinToCoat`; remember `keyLabels` and `mouseChipColors(s.breedId, s.skin)`.
  - A private `Trackpad` instance. `setTrackpad(on)`: no-op if unchanged; `pad.setEnabled(on)`; `handle.setPadSource(on ? () => this.padFrame() : null)`. `padFrame()`: `null` when `pad.getTarget()` is undefined, else `{ x, y, pressed: pad.pressed, contacts: pad.points (x, y only), click: pad.clickMark() ? { x, y, scale, opacity } : null }`.
  - `onTrackpad(points)`: `pad.setContacts(points)`; with contacts, `touch()` and then the same over-the-cat rule as `onGlobalMouseMove` (over the cat → `wake()`, else `mouseMoved()`).
  - `onGlobalMouseMove` also calls `pad.onPointerMove(nx, ny)`; `onMouseWheel` also `pad.onScroll(delta)`.
  - `onMouseDown(button, point?)`: when the button is newly pressed: trackpad on → `pad.press(point)`; else, key labels on → `mouseChip(button, bg, fg)` with bg from the colours and fg `'#ffffff'` only for RMB on `#ff7b3b`, else `'#14161a'`.

- [ ] **Step 6: `main.ts` wiring.** `syncCat3dState` passes `coat3d: settings.trialCoat3d ?? ''` and calls `cat3d.setTrackpad(effectiveTrackpad())` then `cat3d.onTrackpad(lastPadPoints)`. Everywhere `engine.setTrackpad` / `engine.onTrackpad` run (pointer change, the `'trackpad'` input case), mirror them on `cat3d`. The `'mouseDown'` case calls `cat3d?.onMouseDown(p.button, p.point)`.

- [ ] **Step 7: Run the tests, expect PASS**

Run: `node --test scripts/test-cat3d-map.mjs scripts/test-cat3d-engine.mjs` → all pass.

**Final checkpoint (controller):** review, then the handoff gate: `npm run build`, every `scripts/test-*.mjs`, `cargo build`, `cargo clippy` (macOS and Windows), `scripts/test-rust.sh`; real-window check per the spec's "How we know it works"; commit Task 3; build the DMG.

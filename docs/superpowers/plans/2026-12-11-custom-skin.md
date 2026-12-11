# Custom Skins Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** MCP colour edits save themselves as custom skins (built-in coats read-only), custom skins show after the 14 coats with rename and delete, and the cat has one name tag.

**Architecture:** Custom skins stay in `cats.json` (`CatSkinConfig` gains optional `coat3d` + `coat3dColors`). Settings `coat3d: "skin"` means "draw the custom skin `catBreed` names"; a pure TS `resolveLook` turns that into what `cat3d.applySettings` already takes, so `cat-core` and the renderer do not change. A one-time startup migration turns old built-in overrides and old `coat3dColors` into custom skins.

**Tech Stack:** Rust (Tauri v2, serde), TypeScript (vite), node `--test`.

**Spec:** `docs/superpowers/specs/2026-12-11-custom-skin-design.html` (read it first; it holds every rule this plan points at).

## Global Constraints

- Branch `k54-p3-remove-2d`. Implementers run no git commands; the session commits after Wave 1 review.
- Never run `cargo test` directly: `scripts/test-rust.sh` (whole workspace, throwaway HOME). Narrow runs: `scripts/test-rust.sh <name filter>` (arguments go to every test binary). Tests that write `cats.json` / settings share one HOME and run on parallel threads: reuse whatever lock or isolation the existing file-writing tests in `cats.rs` / `mcp.rs` use.
- CRLF files stay CRLF: `src-tauri/src/lib.rs`, `src/menu/inlineMenu.ts`, `index.html` (check others with `git ls-files --eol | grep w/crlf`). No `cargo fmt`.
- Clippy baselines must not grow: macOS 65 / Windows 34, `--tests` 80 / 46, `cargo test --lib --no-run` 12.
- Locale keys go in all 9 `locales/*.json` (2-space JSON, `ensure_ascii=False`, trailing newline).
- Name rules: names unique among custom skins (case-insensitive, trimmed) by suffix `" (1)"`, `" (2)"`…; ids from `sanitize_cat_id(name)` plus `-2`, `-3`… on a clash with a built-in id, a `MODEL_COAT_IDS` id, `"skin"`, or another custom id. Ids never change after creation. Name length 1–24 after trim.
- New skins from MCP are named "Custom" unless the agent sends `cat.name`.
- `NAME_TAG_KEY = "cat"` in both TS and Rust.

## Review Focus

- A user whose settings already have `coat3d: "skin"` and a `catBreed` that was deleted by hand from `cats.json`: the cat shows tuxedo, menus do not crash (covered: `resolveLook` case 4, Task 2).
- Two MCP edits in quick succession while a built-in coat shows: the second must edit the skin the first created (the first sets `coat3d: "skin"` + `catBreed`), not make "Custom (1)" (covered: Task 1 test `coat_colors_twice_from_coat_edits_one_skin`).
- Renaming a skin to its own name with different case ("custom" → "Custom") must not suffix it (covered: Task 1 test `rename_to_own_name_keeps_it`).
- A `cats.json` written by an older build (no new fields, built-in override ids) loads and migrates once, and a second launch changes nothing (covered: Task 1 migration tests).
- A user with a custom name tag on the old per-cat map keeps that text after the update (covered: Task 2 test in `test-name-tag.mjs`).

---

## Wave 1 (three tasks in parallel, disjoint files)

### Task 1: Rust: custom skin store, MCP rules, commands, migration

**Files:**
- Modify: `src-tauri/src/cats.rs`, `src-tauri/src/config.rs`, `src-tauri/src/agents/mcp.rs`, `src-tauri/src/lib.rs` (CRLF)
- Tests: `#[cfg(test)]` modules in those files

**Interfaces:**
- Produces (JSON the TS side reads): `CatSkinConfig` gains `coat3d?: string` and `coat3dColors?: Coat3dColors` (camelCase, omitted when unset). Settings `coat3d` may be `"skin"`.
- Produces Tauri commands (registered in `lib.rs` `invoke_handler`):
  - `rename_custom_skin(id: String, name: String) -> Result<CatSkinConfig, String>`; emits `kuro-cats` with `all_cats()`.
  - `delete_custom_skin(id: String) -> Result<(), String>`; emits `kuro-cats` and `kuro-settings`.
- Produces in `cats.rs`:
  - `pub fn unique_name(base: &str, customs: &[CatSkinConfig], except_id: Option<&str>) -> String`
  - `pub fn unique_id(name: &str, customs: &[CatSkinConfig]) -> String`
  - `pub fn save_custom(cat: CatSkinConfig, existing_id: Option<&str>) -> Result<CatSkinConfig, String>` (in place when `existing_id` is a custom id, else append with unique name and id)
  - `pub fn rename_custom(id: &str, name: &str) -> Result<CatSkinConfig, String>`
  - `pub fn is_custom(id: &str) -> bool` (present in `load_custom_cats()`)
  - `pub fn migrate_custom_skins(settings: &mut AppSettings) -> bool` (true when anything changed; caller saves settings)
- Produces in `config.rs`: `pub const NAME_TAG_KEY: &str = "cat"`, `pub const COAT_SKIN: &str = "skin"`, `pub fn coat_3d_english_name(id: &str) -> &'static str` (14 names, e.g. `"black-green"` → `"Black"`; match the en-US `menu.coat3d_*` strings).

- [ ] **Step 1: Write failing tests** (names and assertions; build fixtures with `builtin_cats()` / small `CatSkinConfig` values; tests that touch files run under `scripts/test-rust.sh`'s throwaway HOME):
  - `unique_name_suffixes`: customs named `["Custom", "custom (1)"]` → `unique_name("Custom", …, None) == "Custom (2)"`; `unique_name("Tiger", …) == "Tiger"`.
  - `rename_to_own_name_keeps_it`: skin `{id:"custom", name:"custom"}` → `rename_custom("custom", "Custom")` gives name `"Custom"`, id `"custom"`.
  - `unique_id_avoids_builtins_and_coats`: `unique_id("Black", &[])` != `"black"`; `unique_id("Tuxedo", &[])` == `"tuxedo-2"`; `unique_id("Skin", &[])` == `"skin-2"`.
  - `patch_cat_on_builtin_creates_custom_then_custom_1`: two `execute_tool("patch_cat", {id:"black", patch:{furColor:"#123456"}})` calls with `activate:false` → customs named `"Custom"` and `"Custom (1)"`, built-in `black` unchanged in `all_cats()`.
  - `patch_cat_on_custom_saves_over_it`: custom count unchanged, its `furColor` changed.
  - `coat_colors_twice_from_coat_edits_one_skin`: settings `coat3d:"orange"`; `update_settings {coat3dColors:{orange:{earColor:"#111111"}}}` then `{orange:{eyeColor:"#222222"}}` → exactly one custom skin, `coat3d == Some("orange")`, both colours set; settings `coat3d == "skin"`, `catBreed` == its id.
  - `coat_colors_two_coats_rejected`: `{orange:{…}, tabby:{…}}` → error text, nothing written.
  - `coat_colors_null_clears_showing_custom_tweaks`.
  - `drawn_colour_patch_on_coat_skin_rejected`: patch `{furColor}` on a coat-based custom → error mentioning the coat id.
  - `switch_cat_rejects_builtin` and `delete_showing_custom_falls_back_to_tuxedo` (`coat3d == "tuxedo"`, `catBreed == "black"`).
  - `migration_renames_builtin_override`: `cats.json` with `{id:"black", builtin:false,…}` and settings `catBreed:"black"` → entry id `"black-custom"`, name kept, `catBreed == "black-custom"`; second run returns false.
  - `migration_turns_coat_tweaks_into_skins`: settings `coat3d:"orange"`, `coat3dColors:{orange:{earColor:"#111111"}, tabby:{eyeColor:"#222222"}}` → two customs `"Orange (custom)"`, `"Tabby (custom)"`; `coat3d == "skin"`, `catBreed` = the orange one; `coat3dColors` empty; second run false.
  - `old_cats_json_without_new_fields_loads`.
  - `name_tag_text_writes_cat_key`: `update_settings {nameTagText:"Mochi"}` → `cat_name_tags["cat"].name == "Mochi"`.
- [ ] **Step 2: Run** `scripts/test-rust.sh` → the new tests fail (compile errors count as failing).
- [ ] **Step 3: Implement**
  - `cats.rs`: the two fields (`#[serde(default, skip_serializing_if = "Option::is_none")]`, `coat3d_colors` with `#[serde(rename = "coat3dColors")]` since camelCase of `coat3d_colors` is `coat3dColors` — check the serialised key in a test), the helpers above; validation of the new fields inside `sanitize_and_validate_cat`; `all_cats()` stops replacing built-ins (customs only append).
  - `config.rs`: `"skin"` accepted by `known_coat_3d` / `normalize_coat_3d`; constants; English name table.
  - `mcp.rs`: every rule in the spec's "MCP" section; `list_cats` returns customs plus `coat3d` and `MODEL_COAT_IDS`; tool descriptions updated (no "built-in skin" wording for patch/switch); `nameTagText` / `nameTagMaterial` use `NAME_TAG_KEY`.
  - `lib.rs`: the two commands; `update_settings` keeps `coat3d: "skin"` only when `cat_breed` is custom, else normalises to tuxedo; `migrate_custom_skins` called once in `.setup` before the first settings emit, saving settings when it returns true.
- [ ] **Step 4: Run** `scripts/test-rust.sh` → all pass; `cd src-tauri && cargo clippy 2>&1 | grep -c ^warning` ≤ 65 and the Windows clippy ≤ 34 (command in CLAUDE.md).

### Task 2: Pet window: resolveLook, one name tag

**Files:**
- Modify: `src/cat3d/cat3dMap.ts`, `src/main.ts`, `src/cat/catNameTag.ts`, `src/cat/catSkins.ts` (type only: add `coat3d?: string; coat3dColors?: Coat3dColors` to `CatSkinConfig`)
- Create: `scripts/test-cat3d-look.mjs`
- Modify test: `scripts/test-name-tag.mjs`

**Interfaces:**
- Consumes: JSON shapes from Task 1 (`coat3d: "skin"`, the two skin fields).
- Produces: `export const NAME_TAG_KEY = 'cat'` in `src/cat/catNameTag.ts`; `export function resolveLook(coat3d: string, cat: CatSkinConfig | null): { coat3d: string; colors3d: Coat3dColors; skin: CatSkinConfig | null }` in `src/cat3d/cat3dMap.ts`.

- [ ] **Step 1: Write failing tests**
  - `scripts/test-cat3d-look.mjs` (same import style as `scripts/test-cat3d-map.mjs`): the four cases from the spec's `resolveLook` block, e.g. `resolveLook('skin', {id:'c', builtin:false, coat3d:'orange', coat3dColors:{earColor:'#111111'}, …})` deep-equals `{coat3d:'orange', colors3d:{earColor:'#111111'}, skin:<same>}`; `resolveLook('skin', null).coat3d === 'tuxedo'`; `resolveLook('', x).coat3d === 'tuxedo'`; drawn custom → `coat3d === ''`.
  - `scripts/test-name-tag.mjs`: `migrateNameTags({black:{name:'Mochi', material:'gold'}}, 'black')` returns `{cat:{name:'Mochi', material:'gold'}}`; with `{cat:{…}}` already present it returns the input unchanged.
- [ ] **Step 2: Run** `node --test scripts/test-cat3d-look.mjs scripts/test-name-tag.mjs` → FAIL.
- [ ] **Step 3: Implement**
  - `resolveLook` as specified; `syncCat3dState` uses it for `coat3d`, `colors3d`, `skin`, `breedId`. Remove `activeCoat3dId()` if nothing else imports it (`inlineMenu.ts` does: Task 3 replaces that import with its own check, so keep the export until assembly, then delete if unused).
  - `catNameTag.ts`: `NAME_TAG_KEY`; `export function migrateNameTags(tags: CatNameTagMap | undefined, catBreed: string, cat?: CatSkinConfig): CatNameTagMap` (resolves the old entry with `resolveCatNameTagEntry` so a built-in's default name is kept).
  - `main.ts`: `activeNameTagConfig` and the name tag handlers (`catNameTags` writes around the name tag switch / text / material handlers) use `NAME_TAG_KEY`; at startup after settings load, if `catNameTags[NAME_TAG_KEY]` is missing, save `migrateNameTags(...)` via `update_settings`.
- [ ] **Step 4: Run** `node --test scripts/test-cat3d-look.mjs scripts/test-name-tag.mjs` → PASS; `npx tsc --noEmit -p .` → clean.

### Task 3: Menus and locales

**Files:**
- Modify: `src/menu/menuMain.ts`, `src/menu/inlineMenu.ts` (CRLF), `menu.html`, `src/menu/style.css`, `locales/*.json` (9)

**Interfaces:**
- Consumes: Task 1 commands `rename_custom_skin(id, name)`, `delete_custom_skin(id)`, settings `coat3d: "skin"`; Task 2 `NAME_TAG_KEY` from `../cat/catNameTag` (write the import; the constant lands in parallel).
- Produces: pill markup `button.breed-pill[data-skin="<id>"]` with child buttons `[data-skin-rename]`, `[data-skin-delete]`.

- [ ] **Step 1: Implement** the spec's "Menus" section:
  - `renderBreedPills` (menuMain.ts): coats, divider (`.breed-divider`), custom pills; swatch colour = `MODEL_COATS.find(c => c.id === skin.coat3d)?.fur ?? skin.furColor`; active rule; count = coats + customs; header preview name.
  - Click handling joins the existing delegated selector list (it already lists `[data-coat3d]`): pill click → `update_settings` patch `{ catBreed: id, coat3d: 'skin' }`; coat click keeps sending `{ coat3d }` only.
  - Rename: inline `<input id="skin-rename-input" maxlength="24">` + OK / Cancel replacing the pill; Enter / Escape; `invoke('rename_custom_skin', { id, name })`; show the returned error under the field.
  - Delete: first click turns × into `menu.skin_delete_confirm` for 3000 ms, second click `invoke('delete_custom_skin', { id })`.
  - Re-render on `kuro-cats` (listener already exists near the end of `menuMain.ts`).
  - Name tag handlers in `menuMain.ts` and `inlineMenu.ts` use `NAME_TAG_KEY` instead of `settings.catBreed`.
  - `inlineMenu.ts`: custom pills for picking only.
  - Locale keys (all 9 files): `menu.skin_rename` ("Rename"), `menu.skin_rename_ok` ("OK"), `menu.skin_cancel` ("Cancel"), `menu.skin_name_invalid` ("Use 1 to 24 characters."), `menu.skin_delete` ("Delete"), `menu.skin_delete_confirm` ("Delete?"). Translate the other 8.
  - CSS: pill action buttons small and visible on hover/focus and always on the active pill; visible focus state; the inline field fits the pill row.
- [ ] **Step 2: Verify** `npx tsc --noEmit -p .` clean (once Task 2's constant exists; before that only the `NAME_TAG_KEY` import may fail) and `node --test scripts/test-cat3d-*.mjs scripts/test-model-coats.mjs` pass.

## Checkpoint: assemble, review, commit (session)

- [ ] Read all three diffs; drop `activeCoat3dId` if unused; `npx tsc --noEmit -p .`.
- [ ] `sh scripts/check.sh` → all OK at the baselines.
- [ ] Release app with a throwaway HOME seeded with an old `cats.json` (a `black` override) and `coat3dColors`; drive MCP over 127.0.0.1:27420 (enable MCP in the seeded settings) for the spec's by-hand list; screenshot the menu card.
- [ ] Docs: backlog row for the feature, `docs/wgpu-port.md` not needed.
- [ ] Commit `K54: custom skins from MCP save themselves; rename and delete in the menu` with bullets and the trailer. Signed DMG for Tien.

# Raccoon Skins (K41) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Two new looks, a grey raccoon (`raccoon`) and an orange raccoon (`raccoon-orange`), as built-in 2D skins and as 3D model coats.

**Architecture:** 2D gets a new skin pattern `raccoon` (face mask drawn in the head-space pattern chain, wide tail bands) and two `builtin_cats` entries. 3D gets a `raccoon` paint layer on the head texture, a ringed tail texture, two model coats, and a `skinToCoat` mapping so "Same as 2D" gives the same look. No new skin field; settings format unchanged.

**Tech Stack:** TypeScript + 2D canvas (`src/`), Three.js r124 model (`src/cat3d/catModel3d.js`), Rust (`src-tauri/src/`), node:test scripts.

**Spec:** `docs/superpowers/specs/2026-12-04-raccoon-skin-design.html`

## Global Constraints

- Paint card (both renderers). Grey `raccoon`: fur `#9a9ca1`, white `#f5f4f0`, mask `#4b4d53`, ear outer `#1f1f23`, ear inner `#f5f4f0`, arms + paws `#2a2a2e`, tail `#c8c9cc`, rings `#4b4d53`, tip `#2a2a2e`, eyes `#3b2a20` / `#6a4a34`, nose `#18181a`, accent `#9fb3c6` / `#6e8294`, no forehead stripe. Orange `raccoon-orange`: fur `#ef9d36`, white `#fbf3e6`, mask `#5b2f22`, forehead stripe `#5b2f22`, ear outer `#fbf3e6`, ear inner `#6e3a2b`, arms + paws `#5b2f22`, tail `#ef9d36`, rings `#5b2f22`, tip `#5b2f22`, eyes `#3b2a20` / `#6a4a34`, nose `#18181a`, accent `#f0a640` / `#c47a24`.
- Tail bands along the tail, t from base 0 to tip 1: `[0.18,0.28] [0.40,0.50] [0.62,0.72] [0.84,0.94]`, tip in the tip colour.
- Several files are CRLF (`src/catEngine.ts`, `src-tauri/src/lib.rs` and the modules split from it). Keep each file's line endings.
- Don't `cargo fmt` or reformat touched files. Clippy warning counts stay at the `CLAUDE.md` baselines.
- Never run `cargo test` directly; use `scripts/test-rust.sh`.
- Implementers run no git commands.

## Review Focus

1. A custom skin that only says `{pattern:"raccoon", furColor}` must still get a mask, white face, rings: pinned by Task 1's `resolveCustomSkin` test.
2. A raccoon skin with contour tweaks (`eyeSpacing`, `eyeOffsetY`) must keep the mask on the eyes: Task 1 uses the same eye x/y as `drawCustomEyes`; Task 3 checks a tweaked skin on screen.
3. Switching a 3D coat from raccoon to any other coat must give back a one-colour tail: Task 2's model test checks the map is cleared; Task 3 checks on screen.
4. "Same as 2D" with siamese/ragdoll must be unchanged (points, no ring): Task 2's map test asserts it.
5. Rust pattern check takes `" Raccoon "` → `"raccoon"`: Task 1's Rust test.

---

Wave 1: Tasks 1 and 2 run in parallel (disjoint files). Task 3 (main session) assembles.

### Task 1: 2D raccoon pattern and built-in skins

**Files:**
- Modify: `src/catSkins.ts` (`CatPattern`, `resolveCustomSkin`)
- Modify: `src/catDrawCustom.ts` (head-space pattern chain, the `else if (s.pattern === 'siamese' …)` neighbours)
- Modify: `src/catDrawCat.ts` (custom tail, around the `tailGrad` stroke and the `tailStripes` ring loop)
- Modify: `src-tauri/src/cats.rs` (pattern field comment, `sanitize_and_validate_cat` list + error, `cat_schema_guide` patterns, `builtin_cats`, tests module)
- Test: `scripts/test-cat2d-math.mjs`, `src-tauri/src/cats.rs` tests

**Interfaces:**
- Produces: `CatPattern` includes `'raccoon'`; built-in skin ids `raccoon`, `raccoon-orange` (pattern `raccoon`). Task 2 compares `r.pattern === 'raccoon'`.

- [ ] **Step 1: Failing tests**

In `scripts/test-cat2d-math.mjs` (import `resolveCustomSkin` from `../src/catSkins.ts`):

```js
test('raccoon pattern fills in mask, white face and wide rings', () => {
  const r = resolveCustomSkin({ id: 'x', name: 'x', pattern: 'raccoon', furColor: '#9a9ca1' });
  assert.equal(r.pattern, 'raccoon');
  assert.equal(r.maskColor, '#4b4d53');
  assert.equal(r.bellyBibColor, '#f5f4f0');
  assert.equal(r.tailStripes, true);
  assert.equal(r.stripeColor, '#4b4d53');
});
```

In the `cats.rs` tests module:

```rust
#[test]
fn raccoon_pattern_validates_and_builtins_exist() {
    let all = builtin_cats();
    for id in ["raccoon", "raccoon-orange"] {
        let c = all.iter().find(|c| c.id == id).expect(id);
        assert_eq!(c.pattern.as_deref(), Some("raccoon"));
        assert_eq!(c.tail_stripes, Some(true));
        assert_eq!(c.tail_fluffy, Some(true));
    }
    let mut cat = builtin_cats().remove(0);
    cat.id = "my-raccoon".to_string();
    cat.pattern = Some(" Raccoon ".to_string());
    sanitize_and_validate_cat(&mut cat).expect("raccoon is a valid pattern");
    assert_eq!(cat.pattern.as_deref(), Some("raccoon"));
}
```

- [ ] **Step 2: Run, expect FAIL**

`node --test scripts/test-cat2d-math.mjs` → the raccoon test fails. `scripts/test-rust.sh raccoon` (pass a filter if the script forwards args; else run it whole) → the Rust test fails.

- [ ] **Step 3: Pattern value and defaults**

`CatPattern` gains `'raccoon'`. In `resolveCustomSkin`, when `pattern === 'raccoon'` and the field is empty: `maskColor` `#4b4d53`, `bellyBibColor` `#f5f4f0`, `stripeColor` = the resolved mask colour, `tailStripes` true. Rust: add `"raccoon"` to the accepted match arm and its error message, the `// Pattern preset:` comment, and `cat_schema_guide().patterns` with `"raccoon": "Raccoon bandit mask: two dark patches around the eyes inside a white face band, white chest, wide tail bands (uses furColor + maskColor + bellyBibColor + foreheadBridgeColor (optional forehead stripe) + stripeColor + tailStripes: true)"`.

- [ ] **Step 4: Face drawing** (`catDrawCustom.ts`, new `else if (s.pattern === 'raccoon')` in the head-space chain)

Head space, same `maskShift` use as siamese. Eye centres must match `drawCustomEyes`: x = `maskShift ± 23 * contour.eyeSpacing` (use the same `contour` the eye call uses; if it is not in scope here, read it the same way the eye call site does), y = the `eyeY` that call passes (`-1 + contour.eyeOffsetY * 11.0`, check whether that call is in the same translated space; convert if not). Draw, in order, first-pass sizes (Task 3 tunes on screen):
1. White face band, `bellyBibColor`: one closed path from about ±66 at the eye line, top edge about 22 above the eyes, curving down to the muzzle about 42 below the eyes, narrowing to about ±30 there.
2. Two mask ellipses, `maskColor`: centre (eye x ± 2 outward, eye y + 2), rx 22, ry 13, rotation −0.32 on the screen-left eye and +0.32 on the right (outer ends lower).
3. If `s.foreheadBridgeColor`: tapered vertical stripe from about 58 above the eyes to about 18 above, max half-width 5.

No shadows (`shadowBlur = 0`, as the neighbours). The eyes are drawn later, so they land on the mask.

- [ ] **Step 5: Tail bands** (`catDrawCat.ts`, custom tail)

When `s.pattern === 'raccoon'`: stroke the base with flat `s.tailColor` instead of `tailGrad`; then, for each band in the Global Constraints list, stroke the same cubic Bézier between t0 and t1 (sample about 8 points, `lineTo` through them) in `s.stripeColor` at `lineWidth = tailW`, `lineCap = 'butt'`; then the existing tip code. Skip the thin-ring loop for raccoon. Other patterns are unchanged. Restore `lineCap` to `'round'` after.

- [ ] **Step 6: Built-in skins** (`builtin_cats`, after `black-mittens`, same style with `..Default::default()`)

`raccoon`: name `浣熊`, emoji `🦝`, pattern `raccoon`, `tail_fluffy: Some(true)`, `tail_stripes: Some(true)`, `eye_catchlight: Some(true)`, and the grey paint card mapped to fields: `fur_color`, `belly_bib_color`, `mask_color`, `ear_outer_color`, `ear_inner_color`, `arm_color`, `paw_color`, `tail_color`, `stripe_color`, `tail_tip_color`, `eye_color_top`, `eye_color_bottom`, `pupil_color` `#0b0b0b`, `squint_color` `#2a2a2e`, `nose_color`, `accent_color`, `accent_side_color`, `whisker_color` `rgba(240, 240, 236, 0.7)`.
`raccoon-orange`: name `橘浣熊`, emoji `🦝`, same fields from the orange paint card plus `forehead_bridge_color`; `squint_color` `#3b2a20`.

- [ ] **Step 7: Run, expect PASS**

`node --test scripts/test-cat2d-math.mjs` and `scripts/test-rust.sh` → all pass. `npx tsc --noEmit -p .` is the main session's job; don't run it.

### Task 2: 3D raccoon layer, ringed tail, coats and mapping

**Files:**
- Modify: `src/cat3d/catModel3d.d.ts` (`Cat3dCustomCoat`)
- Modify: `src/cat3d/catModel3d.js` (`paintCoat`, `makeTubeMesh` / tail, the `const coats = [` list, `buildCustomCoat`)
- Modify: `src/cat3d/modelCoats.ts` (`MODEL_COATS`)
- Modify: `src-tauri/src/config.rs` (`MODEL_COAT_IDS`)
- Modify: `src/cat3d/cat3dMap.ts` (`skinToCoat`)
- Test: `scripts/test-model-coats.mjs`, `scripts/test-cat3d-map.mjs`, `scripts/test-cat3d-model.mjs`

**Interfaces:**
- Consumes: `CatPattern` value `'raccoon'` from Task 1 (in `catSkins.ts`, being edited in parallel; compare the string, the type lands with Task 1).
- Produces: `Cat3dCustomCoat.pattern` adds `'raccoon'`; new `ring?: string` (tail rings), `brow?: string` (forehead stripe). Model coat ids `raccoon`, `raccoon-orange` after `flame-point`.

- [ ] **Step 1: Failing tests**

`test-model-coats.mjs`: the first test becomes "MODEL_COATS lists the 18 presets in model order" with `'raccoon', 'raccoon-orange'` appended. (Its locale test will fail until Task 3 adds the keys; that is expected.)

`test-cat3d-map.mjs`:

```js
test('raccoon: mask patches, white face and chest, ringed tail, no points', () => {
  const skin = { id: 'raccoon-orange', name: 'x', builtin: true, pattern: 'raccoon', furColor: '#ef9d36',
    maskColor: '#5b2f22', bellyBibColor: '#fbf3e6', foreheadBridgeColor: '#5b2f22', stripeColor: '#5b2f22',
    tailColor: '#ef9d36', tailStripes: true, armColor: '#5b2f22', pawColor: '#5b2f22' };
  const c = skinToCoat('raccoon-orange', skin).customCoat;
  assert.equal(c.pattern, 'raccoon');
  assert.equal(c.mask, '#5b2f22'); assert.equal(c.white, '#fbf3e6');
  assert.equal(c.brow, '#5b2f22'); assert.equal(c.ring, '#5b2f22'); assert.equal(c.tail, '#ef9d36');
  assert.equal(c.bib, true); assert.equal(c.blaze, 0);
  const grey = skinToCoat('raccoon', { ...skin, id: 'raccoon', foreheadBridgeColor: undefined }).customCoat;
  assert.equal(grey.brow, undefined);
});
```

Also add to the existing siamese test: `assert.equal(c.ring, undefined)`.

`test-cat3d-model.mjs` (static, in that file's style): `'the tail takes a ring texture and drops it without a ring'`: the source of `paintCoat` assigns `materials.tail.map` both to a texture and to `null`, and `"raccoon"` appears as a coat `pattern` substring in the coats list.

- [ ] **Step 2: Run, expect FAIL**

`node --test scripts/test-model-coats.mjs scripts/test-cat3d-map.mjs scripts/test-cat3d-model.mjs`.

- [ ] **Step 3: Coat type and `buildCustomCoat`**

d.ts: `pattern?: 'solid' | 'bicolor' | 'tabby' | 'calico' | 'raccoon'`, `ring?: string`, `brow?: string`. `buildCustomCoat`: when `pattern === "raccoon"`, the first layer is `"raccoon"` and the `points` layer is skipped even with a mask; pass `ring` and `brow` through `pickHex` (undefined when absent). `stripe` stays as today (fur for non-tabby).

- [ ] **Step 4: `paintCoat` raccoon layer** (head texture, after the `points` block, before `bicolor`)

Eye texture position: the head is `SphereGeometry` scaled by `HEAD_RADII` (u 0.25 = front, canvas y = (1 − v) · size). For an eye at head-local (x, y) with x = `SHAPE.eyeSpread * 0.37`, y = `SHAPE.eyeY`: unit direction (x/0.86, y/0.66, z′ = √(1 − x′² − y′²)), u = atan2(z′, −x′)/(2π), v = 1 − acos(y′)/π. Check against `placeOnHeadSurface` that `eyeX`/`eyeY` are head-local and not unit-sphere; if unit-sphere, skip the divide. Expected roughly u 0.178 / 0.322, canvas y ≈ 0.344 · size. Paint with the wrap loop `[-1, 0, 1]` as the other layers:
1. White band `coat.patch`: an ellipse centred on u 0.25 at the eye line, half-width about 0.13 in u, from about 0.07 above the eyes to about 0.2 below (canvas units ÷ size).
2. Two mask ellipses `coat.mask`, centred on the eyes, radii about 0.055 (u) × 0.06 (v), rotated so the outer ends sit lower.
3. If `coat.brow`: a tapered stripe on u 0.25 from about 0.2 above the eyes to 0.05 above.
These are first-pass sizes; Task 3 tunes them on screen. Lids keep `lid: mask`.

- [ ] **Step 5: Ringed tail**

`makeTubeMesh` gets a static `uv` attribute (`Float32Array(TUBE_ROWS * TUBE_SIDES * 2)`, u 0.5, v = row ÷ (TUBE_ROWS − 1)); check which end is row 0 and flip so v 0 is the tail base. One module-level canvas (4 × 128) + `CanvasTexture` for the tail. At the end of `paintCoat`: if `coat.ring`, paint the canvas (base `coat.tail || coat.fur`, the four bands, the rows from 0.94 to 1 and the cap rows in `coat.ring`), set `materials.tail.map` to the texture, `color` `#ffffff`, `needsUpdate = true` on texture and material; else `materials.tail.map = null`, colour as today, `material.needsUpdate = true`.

- [ ] **Step 6: Coats, list, Rust ids**

Model `const coats = [`: append after `flame-point`:
`raccoon`: `pattern: "raccoon bicolor"`, `blaze: 0`, `fur #9a9ca1`, `patch #f5f4f0`, `mask #4b4d53`, `lid #4b4d53`, `shut #2a2a2e`, `leg #2a2a2e`, `legFade [0.38, 0.62]`, `paw #2a2a2e`, `ear #1f1f23`, `inner #f5f4f0`, `tail #c8c9cc`, `ring #4b4d53`, `stripe #9a9ca1`, `line #3c3e44`, `eye #3b2a20`, `whisker #f4f4ee`.
`raccoon-orange`: same shape with the orange card, `brow #5b2f22`, `stripe #ef9d36`, `line #7a4312`, `whisker #fffaf0`.
Check the `bicolor` layer with `blaze: 0` paints only the chest; check how built-in coats get `eyeBottom` and copy a neighbour's handling.
`MODEL_COATS`: `{ id: 'raccoon', fur: '#9a9ca1', eye: '#3b2a20' }`, `{ id: 'raccoon-orange', fur: '#ef9d36', eye: '#3b2a20' }`. `config.rs`: `MODEL_COAT_IDS: [&str; 18]` with both ids appended.

- [ ] **Step 7: `skinToCoat`**

When `r.pattern === 'raccoon'`: `pattern: 'raccoon'`, `mask` ← `maskColor`, `white` ← `bellyBibColor`, `brow` ← `foreheadBridgeColor`, `ring` ← `stripeColor`, `bib: true`, `blaze: 0`; `spotA` must not carry the mask. Other patterns unchanged (the `pointed` path stays siamese/bicolor only).

- [ ] **Step 8: Run, expect PASS** (except the locale test in `test-model-coats.mjs`, which needs Task 3)

`node --test scripts/test-model-coats.mjs scripts/test-cat3d-map.mjs scripts/test-cat3d-model.mjs scripts/test-cat3d-engine.mjs`.

### Task 3: Assemble, names, checks, tune on screen (main session)

**Files:**
- Modify: `locales/*.json` (9 files), `docs/backlog.md` (K41 row)

- [ ] **Step 1: Review both diffs**, fix in place or resume the agent.
- [ ] **Step 2: Locale keys** in all 9 files: `breeds.raccoon`, `breeds.raccoon-orange` after `black-mittens`; `menu.coat3d_raccoon`, `menu.coat3d_raccoon_orange` after `coat3d_flame_point`. en-US: "Raccoon", "Orange Raccoon", "Raccoon", "Orange raccoon".
- [ ] **Step 3: Checks:** `npm run build`; every `scripts/test-*.mjs` with `node --test`; `scripts/test-rust.sh`; `cargo clippy` (macOS + Windows target) at baseline.
- [ ] **Step 4: On screen:** release build with throwaway HOME; screenshots (`screencapture -x -R`) of both skins in 2D, both coats in 3D, "Same as 2D" with each skin, a blink, the tail pressing a key, a raccoon skin with `eyeSpacing` 1.2 over MCP `patch_cat`, a 3D switch raccoon → tuxedo (one-colour tail). Tune sizes.
- [ ] **Step 5: Backlog row K41**, then ask the user before committing (`K41: Raccoon skins`).

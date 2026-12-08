# Black Mittens skin (reference-clip motion) — implementation plan

Spec: removed before the repo went public (it held frames of the reference clip).

Goal: a new built-in skin `black-mittens` that looks and moves like the AI reference clip. It is **not** the default. Existing skins must render and move exactly as before.

## Decisions

- **Gate the motion changes on the skin.** The spec's T2–T4 change engine code shared by every skin. A new skin field `motionStyle: "lively"` turns them on; every other skin keeps `classic` behaviour. Custom skins made through MCP can opt in with the same field.
- **Mouse lean ×1.65.** Measured from the clip (10 fps): while the left paw is on the mouse the head sits about 76 logical px left of centre (the engine gives `0.96 × 46 = 44` on the 87 layout) and about 48 px while the other paw also types (engine `0.52 × 46 = 24`). The head also drops about 10 px (engine 6). Lively mode scales `leanAmp` 46/62/76 → 76/102/125 and the lean drop 6 → 10.
- The skin routes to the custom renderer (`id !== 'black'`), so the eye and arm drawing changes go only in `catDrawCustom.ts`, not in `drawEyes` and `drawBentCurledArm`.
- **Skipped:** the typing S-sway seen in the clip (head swings first, chest follows ~0.4 s later) — not asked for; the key-press sparkle (the key glow already uses the amber accent) and a localized name-tag default for the new id (it falls back to the generic name).

## Task 1: skin data and gate field

Files:
- `src-tauri/src/cats.rs`: add `motion_style: Option<String>` (serde default, skip if none). Normalize it in the sanitize step to `lively` / `classic`, or drop it. Append a `black-mittens` entry to `builtin_cats()`, after `siamese`, using the colours from spec T1.
- `src/catSkins.ts`: add `motionStyle?: 'classic' | 'lively'` to `CatSkinConfig`, and `motionStyle` to `ResolvedSkin` / `resolveCustomSkin`.
- `locales/*.json` (9 files): add `breeds.black-mittens`.

Interface: `ResolvedSkin.motionStyle: 'classic' | 'lively'`. In the engine, a public getter `KuroCatEngine.liveMotion` returns `customSkin?.motionStyle === 'lively'`.

## Task 2: engine motion (`src/catEngine.ts`), gated by `liveMotion`

- `spinePoint`:
  - Typing crouch becomes `typingHunch * 22 * u` (linear).
  - Mouse lean amplitude ×1.65 and lean drop 6 → 10.
- `hunchSpring`:
  - Lively target is `0.85 + energy * 0.15`.
  - The spring retunes to 3.2 Hz / 0.8 while lively.
- `getLiveCurledPawPos`: spine 0.78, x offset ±36, bob `0.6 + energy * 0.8`.
- Key-down:
  - No smear push.
  - Blink when a key arrives after more than 2 s of quiet.
  - Bubble spawns at the key point.
- Bubbles: cap 3, lifetime 700 ms, start at key y − 34, rise 10. `layoutBubbles` only nudges a bubble sideways when it overlaps another.
- Gaze: key bias 0.32 → 0.6.
- New eyes-shut typing state `focusCloseAmount`:
  - Steady typing for 4 s, then a 35% chance, at most once per 20 s.
  - Ramps over 250 ms, holds 1.8 s, then ramps out over 200 ms.
  - Cancelled by pointer movement or a typing gap of more than 900 ms.

## Task 3: drawing, gated by `liveMotion`

- `src/catDrawCustom.ts`:
  - `drawCustomEyes`:
    - No typing tilt.
    - No tail-glance lid while crouched.
    - Almond lens between 0.35 and 0.9 closedness.
    - Relaxed closed arc when `focusCloseAmount > 0.6`.
  - `drawCustomBentArm`: flat mitten 13 × 8.5.
- `src/catDrawPaws.ts`: `drawKeyBubbles` uses the light style (21 px, cream, no depth slab, fades after 30%).
- `src/catDrawCat.ts`:
  - Hearts are soft gold with a glow and no outline.
  - Sparkles have no outline.
  - Tail is 12 px wide and rests higher.

## Checks

```sh
npm run build
node --test scripts/test-cat2d-math.mjs
cd src-tauri && cargo clippy && PATH="$PWD/../scripts/check-windows:$PATH" cargo clippy --target x86_64-pc-windows-msvc
../scripts/test-rust.sh
```

- Warning counts must stay at the baselines.
- Run the release build with a throwaway HOME and pick the skin.
- Capture a typing run, mouse use and petting, and compare them side by side with the reference frames.
- Switch back to `black` and confirm it is unchanged.

# K42: Banded tail through MCP

Status: done (local, 2026-12-07)

Effort: small

## Problem

A custom cat's tail could only take thin 2D rings (`tailStripes`, 3.2 px lines) and the 3D tail was one colour; the wide bands lived only in the dropped raccoon skins (K41, PR #1, closed)

## Work

New skin field `tailBands` (Rust `CatSkinConfig`, the MCP `upsert_cat` / `patch_cat` schema, `CatSkinConfig` in `catSkins.ts`): four wide bands in `stripeColor` (else `tailTipColor`) at t 0.18, 0.40, 0.62, 0.84, 0.1 long each, drawn instead of the thin rings. 3D (Same as 2D): `skinToCoat` sends `ring` (the 2D ring colour) for `tailBands` or `tailStripes`, with `ringWide` for bands; the model paints them on a tail texture (static uv on the tubes, v = curve t), so a tabby's thin rings now show in 3D too. The model coats keep a one-colour tail. Also (2026-12-07): a custom 2D cat's ears were filled with the body's 2 px drop shadow still on (light coats), so each ear's straight base cast a dark line across the head; `drawCustomEar` now turns the shadow off before the fill, as the black and ragdoll drawings do. `mouthColor` (2D mouth line) already worked through MCP, built-in cats included (a patch makes them custom). Not checked: Windows

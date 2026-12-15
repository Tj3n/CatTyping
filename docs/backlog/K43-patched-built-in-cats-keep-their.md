# K43: Patched built-in cats keep their English name

Status: done (local, 2026-12-07)

Effort: small

## Problem

An MCP `patch_cat` on a built-in cat (say a new `mouthColor` for `black`) saves it as a custom cat (`builtin: false`) under its Chinese name from `cats.rs`; the menus translated only `builtin` cats, so the header read "CatTyping · 小黑猫" (in 3D only with Same as 2D, which `patch_cat` switches to; model coats show the coat's name)

## Work

`BUILTIN_CAT_NAMES` and `hasBuiltinName` in `catSkins.ts`: `localizeBreedName` translates a cat that is built-in or still carries its built-in's own name, so a patch that renames the cat keeps the new name. `scripts/test-cat-names.mjs` checks the table against `cats.rs`. The default name tag already went by id. Checked in the release app: patched `black`, Same as 2D, header "CatTyping · Black Cat"

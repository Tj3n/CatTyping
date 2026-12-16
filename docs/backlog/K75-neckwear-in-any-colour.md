# K75: Neckwear in any colour

Status: done (2026-12-16)

Effort: small

## Problem

The collar and the scarf came in six fixed colours, while the Customize tab (K71) has ten muted ones, a wheel and a hex field. The user wanted those for the neckwear too, and asked whether its colour should move to that tab

## Decision

It stays in the Looks tab. The neckwear is one setting for every cat, like the hat and the name tag, and the Customize tab edits one skin: a colour there would make a new skin, or be the one part that does not. Not done: a neckwear colour per skin

## Work

- `collarColor` is a name as before or `#rrggbb` (`normalizeCollarColor`, `normalize_collar_color`, the MCP tool `update_settings`), so old settings are untouched
- The last swatch of the colour row wears the user's own colour and opens the Customize tab's picker under the row (`src/menu/side/collarPicker.ts`, `createColorPicker`). Another swatch closes it; the own colour is remembered until the menu window is made again
- A drag on the wheel shows on the cat without saving (`preview_collar_color`, event `kuro-collar-preview`)
- `NameTagConfig::strap_colors` makes the darker edge (the collar's rim, the scarf's folds): the colour times 0.66, about what the named ones have
- The pet's own inline menu keeps the six names

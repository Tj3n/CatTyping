# K62: A knitted scarf as the cat's neckwear

Status: done (2026-12-15)

Effort: small

## Problem

The user wanted a scarf (from their reference picture: two soft rolls round the neck, one end down the chest with a white fringe; since 2026-12-14 the user's own Blender model of it) as a choice next to the collar, in the collar's colours, with the collar and name tag off while it is worn, and black and a Siamese grey added to the shared palette

## Work

Setting `neckwear` (`collar` or `scarf`, missing: collar; `normalize_neckwear`), a Neckwear row (Collar Bell / Scarf) above the colour row in both menus; the colour row is now labelled Color and gains `black` and `grey` (`#7d8592`, a blue-point Siamese grey; `normalizeCollarColor`, `COLLAR_COLORS`, `normalize_collar_color`, the strap tables, the MCP enum). With the scarf, `buildNameTagConfigForCat` sends `scarf: true` and the collar and tag off; the tag rows hide. The scarf is the user's own Blender model (2026-12-14), baked like the K61 hats by `scripts/hats/bake.py` with `shade` (12k triangles; the light alone on the model made white in red, the model's own whiteness in green) into `crates/cat-scene3d/assets/accessories/scarf/model.hat` (since K63; its shape as the user made it, 30k triangles, only a darker crease down the end's right edge added first by `scripts/hats/scarf-crease.py` as a vertex colour the shade bake multiplies in), fitted under the head (about as wide as the head, level, its middle on the collar strap's line, tipped 8 degrees forward), turned 26 degrees about the neck by its manifest's fit so the end hangs left of the middle as in the user's picture, and kept in the body group. `scarf.rs` paints the picture on the CPU when the strap changes: each texel the strap's dark colour to its colour by the baked light, the fringe white. The end, from its top edge over the wrap down to the fringe (the user's selection on the model), is skinned to a chain of five bones on K63's shared `SwayRig` (the wrap rigid): a kick and shiver at each landing paw, the head's turn and the lean swing it, and it tips forward over the arms. Asleep the wrap flattens onto the neck under the head and the end draws up into it. 5 locale keys

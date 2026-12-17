# K90: Bat mask

Status: done (2026-12-17, shipped in 1.5.3)

Effort: small

## Problem

K61 dropped the bat cowl because its model kept a logo. The user made a new one without it.

## Work

- Hat `bat` ("Bat mask"), a module like the other modelled hats: 50,000 triangles cut to 16,000, 0.6 MB
- The cat looks through the eye holes; the brow covers the top of its eyes. Both of the cat's ears are hidden
- Baked with `scripts/hats/bake.py` and `{"s":[2.1,1.85,2.3],"anchor":[0.003,-0.36,0.32],"target":[0,0.365,0.60],"tris":16000,"squash":[[0.5,0.79,0.6]],"gloss":0.35,"ambient":0.07,"sun":1.1}`: the forehead pressed lower
- `bake.py` has a new option `gloss`: it bakes the sheen too, as the app's camera sees it. Without it the mask came out flat and grey, unlike the user's picture
- `docs/hats.md`: how a hat is made, start to end. `scripts/hats/paint.py`: the user paints a hat's moving parts in Blender, and they go in its manifest. Checked on the frog: opening and saving gives its two eyes back, a few stray vertices aside
- The manifest's fit widens it by 5.5 %, or the cheeks come through beside the mouth

## Decisions

- No moving parts (the user's choice): the manifest has no bones, and the sway tests leave it out

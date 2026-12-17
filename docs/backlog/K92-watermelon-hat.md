# K92: Watermelon hat

Status: done (2026-12-17, shipped in 1.5.3)

Effort: small

## Problem

The user made a slice of watermelon with a hole in it, for the cat's face to look out of.

## Work

- Hat `watermelon` ("Watermelon hat"), a module like the other modelled hats: 50,000 triangles cut to 16,000, 1.3 MB. Both of the cat's ears are hidden
- Baked with `scripts/hats/bake.py` and `{"s":[2.6,2.9,2.6],"anchor":[0,0,0.345],"target":[0,0.165,0.03],"tris":16000,"ambient":0.65,"sun":2.2,"rich":1.35}`: the hole's middle a little below the eyes, its size from the user's picture
- The manifest's `fit` tips it 6° back and 0.06 down, so more of the rind shows. At 8° a gap opens over the forehead when the head turns

## Decisions

- Matte and a little redder than the picture (the user's choice): `gloss` gave a big white shine and a grey rind
- No moving parts (the user's choice): the manifest has no bones, and the sway tests leave it out

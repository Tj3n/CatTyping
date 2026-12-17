# K93: Bow

Status: done (2026-12-17, shipped in 1.5.3)

Effort: medium

## Problem

The user made a pink ribbon bow to wear over the right ear, with all of it but the knot moving.

## Work

- Hat `bow` ("Bow"), a module like the other modelled hats: 50,000 triangles cut to 16,000, 1.9 MB. The cat's ears are not hidden; the bow lies over most of the right one and part of the left
- Baked with `scripts/hats/bake.py` and `{"s":[1,1,1],"cut":[[[-0.26,0,0],[-0.08,0,0.285],[0.333,0,-0.943]],[[0.26,0,0],[0.08,0,0.285],[-0.333,0,-0.943]]],"anchor":[0,0,0.4],"target":[0.16,0.83,0.34],"tris":16000,"ambient":0.65,"sun":2,"rich":2.2,"cage":0.015,"ray":0.05}`
- The manifest's `fit` makes it 1.84 times as big, puts the knot at the right ear and turns it 23° clockwise as seen from the front
- Two firm bones, one per side, from the knot; the knot is still. `damping` 1.5, so it settles sooner than the other hats
- `bake.py`: a rolled-up ribbon's walls lay over each other in the texture, and one took the other's shadow. `split_overlaps` gives each its own place. New option `cut`, for the tails
- `paint.py open <id> all` starts with the whole hat painted

## Decisions

- No tails (the user's choice): at this size they hung beside the eye. They are cut where they join the loops, out of sight from the front. A higher cut closes the back loops from below
- Tried and dropped: flat on top of the head, tipped 38°, and upright behind both ears
- Not further back or lower: there the stripes on the forehead come through the bow's edge
- Both bones lean up, so a key rocks the bow round its knot. With the right one leaning down the two sides flap at each other

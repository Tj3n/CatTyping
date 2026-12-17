# K94: Bunny hat

Status: done (2026-12-17, shipped in 1.5.4)

Effort: small

## Problem

The user made a white bunny hood with long ears, to be worn with the cat's own ears hidden and with moving parts.

## Work

- Hat `bunny` ("Bunny hat"), a module like the other modelled hats: 50,000 triangles cut to 16,000, 1.3 MB. Both of the cat's ears are hidden
- Baked with `scripts/hats/bake.py` and `{"s":[2.6,2.45,2.45],"anchor":[0,-0.31,0.3],"target":[0,0.05,0.78],"tris":16000,"ambient":0.75,"sun":2.2,"flare":[0.05,0.3,0,0.07]}`. `flare` brings the chin band forward: without it the band sinks into the chest when the head dips
- The manifest's `fit` makes it a little smaller (0.97, 0.96, 0.9), 0.08 lower and 0.08 further back, and tips it 7° back. Larger and higher, a gap opened between the forehead and the brim when the cat looked up
- `scripts/hats/sway-preview.sh` also writes `poses-<id>.png`: the head straight and turned as far as it goes left, right, up and down
- The moving parts are the user's painting: both ears, one firm bone each from the root to the tip. Feel `ears` at sway 0.6

## Decisions

- The ears tilt whole. With two soft bones each, so that they bend, the tips broke off at the fold

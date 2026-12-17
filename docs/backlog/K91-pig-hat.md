# K91: Pig hat

Status: done (2026-12-17, shipped in 1.5.3)

Effort: small

## Problem

The user made a pig hat with ear flaps and pompoms on strings, and wants its parts to move.

## Work

- Hat `pig` ("Pig hat"), a module like the other modelled hats: 49,992 triangles cut to 16,000, 1.5 MB
- Baked with `scripts/hats/bake.py` and `{"s":[2.4,1.95,2.2],"anchor":[0.001,-0.35,0.66],"target":[0,0.69,0.60],"tris":16000,"squash":[[0.14,0.3,0.6]],"flare":[0.1,0.55,0.05,0.2],"balls":[[-0.2248,-0.1497,0.074,0.088],[0.2232,-0.1497,0.074,0.088]],"cage":0.03,"ray":0.1,"ambient":0.78,"sun":1.9,"rich":[1,1.45,1.6]}`
- `bake.py` has a new option `flare`: the flaps, strings and pompoms move out and forward, or they sink into the head and chest. The strings are shorter than the model's, so the pompoms hang at the neck
- Another new option, `balls`, keeps the pompoms round: the uneven fit had made them egg-shaped
- A third, `rich`, deepens the colours: the bake had the pink paler than the user's picture and its shadows grey
- Worn low and tipped back by the manifest's `fit`: 16° back, 0.22 down, 0.03 forward (without that the forehead comes through the brim)
- The moving parts are the user's painting: both ears, both strings with their pompoms. The unpainted inner side of the strings was added by hand in the manifest, so a new `paint.py save` needs that again
- Ears: one firm bone each, leaning outward and rooted near the ear's middle. Upright and further back, the front of the ear sank into the hat as the head dipped
- Strings: one soft bone each, fading in down the string, so it bends and the pompom moves whole and stays round. Two bones added up to twice the swing, too much for the user
- Feel `ears` at sway 0.6; `knit` swung the ears into the hat

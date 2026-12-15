# K45: 3D grey-and-white coat; pink tuxedo ears

Status: done (local, 2026-12-07)

Effort: small

## Problem

The model's grey-and-white was a slate-grey cat with white feet; the user wanted it like keycap #1 of a keycap set (lighter grey, three stripes on the forehead, white from the middle down) and a silver tabby and white photo

## Work

The bicolour layer (white chest and the face blaze at width 0.7, so the cheeks keep the coat colour), tabby body stripes (`tabby bicolor`), white front legs (`legTop`, `leg`), fur `#bdb4a9` (warm light grey, also the menu swatch), stripes `#7f7366`, darker whiskers, line `#4c443c`, pink inner ears, and a new coat field `brow` that draws the three forehead marks as long stripes up over the crown (`placeForeheadStripes`, also run on every coat change). The other coats keep the short marks. The tuxedo was reworked several ways (bicolour blaze and chest, white legs, a white neck, an inverted siamese) and left as it was, except for pink inner ears (`#e6aca0`, was black). Checked: headless renders and the release app; not checked: Windows

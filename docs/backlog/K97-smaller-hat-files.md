# K97: Smaller hat files

Status: done (2026-12-17, shipped in 1.5.4)

Effort: small

## Problem

The app had grown from 5 MB to 24.4 MB, and 16.9 MB of that was the 11 modelled hats and the scarf. The user asked whether hats should be downloaded when they are picked, and agreed to pack them better instead, if it cost no speed or only once.

## Work

- `model.hat` format 2 (`HAT2`, described in `scripts/hats/bake.py`): the mesh packed with zlib, nothing lost, and the picture a WebP at quality 90 instead of a PNG. The 12 files went from 16.9 to 4.8 MB, the app from 24.4 to 12.4 MB, a disk image of it to about 10 MB (1.5.3's is 19 MB, without the bunny). A new hat adds about 0.35 MB instead of 1.4
- The scarf keeps its PNG: every step of a colour drag reads it again, and a PNG takes 3 ms where WebP took 7 to 11
- New dependency: `image-webp` (pure Rust, MIT or Apache-2.0)

## Cost

Measured on an M6, each of them once: 12 to 17 ms instead of about 5 when a hat is put on, and 9 ms for all the meshes when the app starts. Nothing changes while the cat is drawn: it is the same mesh and the same size of texture.

## Why not a download

It would save about 4 MB more, and need a place to host the files, a signature check, a cache, an error to show without a network, and a Random Hat Daily that copes with a hat that is not there.

**Checked.** All 12 rendered from five directions before and after: the scarf is the same to the pixel; in the hats single pixels along hard colour edges differ, which cannot be seen at 12 times the size. Witch and bunny worn in the macOS app. `bake.py` and `paint.py save` run on the bunny. Not checked: the time on a slow Windows computer.

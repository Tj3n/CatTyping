# K77: Blurred markings on the arms

Status: done (2026-12-16)

Effort: small

## Problem

With "Pattern on arms" on, the marking on the arms looked faint and smeared next to the same marking on the body. It was worst at 1x: rosettes ran into each other and ticked hairs were gone

## Cause

Colour and opacity are the same as on the body. The arm's 256 x 256 texture covers the whole arm, which is only about 40 pixels wide at 1x but much longer. Plain trilinear filtering picks one mip level for both directions, from the more squeezed one, so the level that suits the width also blurred the marking along the arm and thinned its colour. The tail had the same blur, less of it

## Work

- `anisotropy_clamp: 8` on the 3D renderer's texture sampler (`crates/cat-render/src/r3d/mod.rs`): the GPU takes several samples along the less squeezed direction instead of a smaller mip. The tail's rings are sharper too
- GPU test `arm_markings_stay_crisp_at_the_pets_size`: before, 78 of 1729 marked pixels on the arms had the marking's full colour
- The four `custom-*.png` goldens were rendered again; only `custom-mackerel-tuxedo.png` was past the limit

A bigger or a narrower arm texture was not needed, and the shapes stay as drawn

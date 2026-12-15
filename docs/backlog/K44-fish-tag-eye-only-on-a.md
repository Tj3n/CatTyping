# K44: Fish tag: eye only on a blank tag

Status: done (local, 2026-12-07)

Effort: small

## Problem

The fish tag drew its eye, a dot just left of the name, on every tag (2D and 3D); a cleared name hid the fish (`enabled` needed a name) and the drawing fell back to "Kuro"

## Work

`drawCollarTag` draws the name, or for a blank name only the fish's eye; `buildNameTagConfigForCat` no longer needs a name, so a cleared name leaves a plain fish and only the tag switch hides it. `scripts/test-name-tag.mjs` records the drawing calls. Checked in the release app: "Momo" without the dot and a blank fish with its eye, 2D and 3D

# K38: 3D edge peek

Status: done (local, 2026-12-04), user review pending

Effort: small–medium

## Problem

Dragging the 3D cat to a screen edge did nothing: `peek_allowed` in `drag.rs` blocked the snap and a switch to 3D dropped a peek

## Work

The Rust gate is gone, so both cats share the 2D detection, 200 ms preview and flush snap. `Cat3dEngine.setPeekEdge` / `setPeekPreview` turn `#pet-3d` 1.28 rad about the model's projected head (`PEEK_HEAD`) and move the head to 16 % from the edge, half way down (the Rust peek hit ellipse); preview goes 90 % of the way, the head pops 14 px further in under the cursor; keyboard, mouse, tail (new model option `showTail`) and key chips hide; the 2D gripping paws are DOM SVGs (`.cat3d-peek-paw`, colours from the new model getter `peekColors`); no yawn, sleep, scenes or small acts while peeking; entering ends a cross mood; leaving plays the soft landing sound (from `main.ts`). Cursor and taps are mapped back through the turn, so gaze and petting work on the docked head. Checked in the release app: left and right edges, preview, hover pop, tap → pet, pull off the edge brings the desk back

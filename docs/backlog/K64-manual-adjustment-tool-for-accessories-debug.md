# K64: Manual adjustment tool for accessories (debug builds only)

Status: planned (2026-12-14)

Effort: medium

## Problem

The user wants to fit a Blender-made accessory by hand instead of repeated try-and-fix rounds

## Work

A toggle, in debug builds only. While it is on, the Blender-made accessories become clickable; a click puts a red outline on the picked one and opens a small floating window with buttons: zoom in, zoom out, rotate horizontally, rotate vertically, move in 6 directions (up, down, left, right, forward, back), Save, Close. Save writes a changes file (per accessory id, the fit deltas) that Claude reads and applies to that accessory's manifest. Builds on K63's manifest fit (offset, rotation, scale applied at load, so no re-bake). Check whether `crates/cat-render/src/outline.wgsl` can draw the outline (today it is one full-screen pass over the resolved scene that rims whatever a neighbour covers, switched by `on`; outlining one picked part may need a mask)

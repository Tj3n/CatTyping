# K39: 3D dizzy, boop, hearts and key clicks; double-click peek

Status: done (local, 2026-12-04)

Effort: small–medium

## Problem

Shaking the 3D cat no longer made it dizzy (`main.ts` never passed the drag to `Cat3dEngine`); a click on the 3D face did not boop; clicking a key in 3D did nothing; docking the cat needed a drag to the edge

## Work

`main.ts` feeds the drag to `cat3d.setDragging` / `updateDragVelocity`. The 3D engine plays the boop and dizzy sounds through a new `env.sound` (dizzy at most every 2.4 s); a click on the head boops; 2 s of petting the face brings hearts (the chin mood), again each time they end. A click on a 3D key presses it: model `keyAt` raycasts to the key (or the key cell, in the gaps between keys) and `codeToVk` maps it. A double-click on the torso (3D: model `overBody`; 2D: the `body` zone off the keys) docks the cat at the nearest left or right edge (Rust `peek_nearest_edge`); a double-click on the docked cat brings it back. Paws, arms, legs, head, tail and keys never peek, so fast key clicks stay key clicks. The leg and tail tubes reset their bounding sphere before each raycast, else the ray passed through them. Checked in the release app, 2D and 3D

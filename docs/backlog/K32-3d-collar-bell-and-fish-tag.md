# K32: 3D collar, bell and fish tag

Status: done (local, 2026-12-05)

Effort: medium

## Problem

2D: `catNameTag2d.ts` (strap or chain, gold bell, fish tag, springs kicked by typing); 3D had none and the menu disabled `#collar-row`, `#nametag-row`, `#nametag-mat-row`

## Work

Plan `docs/superpowers/plans/2026-12-05-k32-3d-collar.md`. The strap is painted round the neck on the body texture (`collarBand` option: the strap's colour and edge colour, at heightT 0.72), so it wraps the neck, leans with the body and the head covers it when the cat looks down or sleeps. The bell and tag: the adapter's `CatNameTag2D` draws them (without its strap) into a 160 × 90 canvas that the model shows on a plane at the strap's front (`collarPaint` option), in `catGroup` and moved by the body shear without its skew (so a lean toward the mouse doesn't stretch the tag), depth-tested so the chin and paws cover it. (The first version put the whole 2D drawing on a plane under the chin in `headShearGroup`: it slid off the neck when the body leant and sat below the neck line; changed 2026-12-07 at the user's ask.) The texture uploads only while the springs or the glint move (`isAnimating`). Same per-cat settings as 2D; keys swing it (right half +1, left −1); a tap on a drawn pixel of the collar (`overCollar`: alpha check, nothing shown in front) wakes the cat, twitches an ear, glints and kicks the tag. The plane is out of the general raycasts, so the torso double-click still peeks. The three menu rows work in 3D. Not checked: Windows, the privacy paws over the collar, the typing swing in the release app

# K31: 3D angry typing

Status: done (local, 2026-12-03)

Effort: small–medium

## Problem

The model's `excitement` was hard-coded to 0; 3D anger was only an ear twitch plus a tail flick

## Work

`Annoyance` in `src/annoyance.ts` holds the 2D rules (`MASH_*`, `ANNOY_TYPING_CPS`, cool-down, cross/calm thresholds); the 2D engine keeps its field names as accessors over it (same results on 1.2M random frames). `Cat3dEngine` steps it on each key and every 100 ms while there is anything to cool, suppressed while paused, private or asleep, and sends `setMood('cross')` / `setMood(null)`; the demos, a remote pet and a remote boop tap end it as in 2D. The model eases `crossAmt` into the old `excitement` hooks plus airplane ears, a lower head and a lashing tail, at full frame rate while cross. Checked in the app: mash → cross, calm again about 8 s later

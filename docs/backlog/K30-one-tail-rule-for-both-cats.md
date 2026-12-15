# K30: One tail rule for both cats; the 3D tail presses keys

Status: done (local, 2026-12-03)

Effort: medium

## Problem

2D: the tail was a third hand with modes smart/custom/edge/off, `tailKeyIds` and a key picker; 3D: the tail was posed only up/down and `pressKey` always sent a paw

## Work

`tailTakesKey` in `src/tailKeyTypes.ts` is the one rule: when both paws hold a key, or one paw is on the mouse and the screen-right paw is busy, a new key on the screen-right half goes to the tail; Space goes to the tail at 6+ keys in the last second. Modes are smart and off only; custom, edge, the picker, `tailKeyIds`, the Enter flourish and nine locale keys are gone (old settings load as smart). 3D: `RIGHT_PAW_CODES` in `cat3dMap.ts` is the tail's half; the adapter sends the tail's keys as `setInput`'s third set; the model's `pressTail` reaches the tube around the +x flank onto the key and lands it like a paw. The tail rows work in 3D. Checked: node tests, `scripts/test-rust.sh`, clippy at baseline, 2D and 3D screenshots (Q, 5, B with two keys held; Space at 8–9 keys/s), menu Smart/Off in both renderers

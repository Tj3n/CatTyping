# K50: Glass paws when scrolling

Status: 3D approved (local, 2026-12-09); 2D built (K51, local), user review pending

Effort: medium

## Problem

Every scroll played the same desk-mouse animation

## Work

On a nearly vertical scroll the paw away from the mouse presses an imaginary glass in front of the face and swipes in the scroll direction (sole and pink pads to the viewer). With the pointer still 1 s the cat lets go of the mouse and sits upright; while it moves the mouse pose stays. The hook decides (`input/scroll_glass.rs`: stillness and scroll angle) and sends `glass` and `still` with `mouseWheel`; `src/cat/glassPaws.ts` drives and draws the paw. The first build's window-behind-the-cat check was dropped after review. Spec `docs/superpowers/specs/2026-12-09-scroll-glass-paws-design.html`, plan `docs/superpowers/plans/2026-12-09-scroll-glass-paws.md`. Windows horizontal wheel not tracked (`shortcut:`), Windows not run on a real machine

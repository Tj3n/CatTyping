# K88: The cat can leave the mouse alone

Status: done (2026-12-16, shipped in 1.5.1)

Effort: small

## Problem

The user wanted a switch for whether the cat uses the mouse. Off, it only follows the pointer with its eyes and head; the mouse or trackpad stays on the desk.

## Work

- Setting `catUsesMouse` (on by default), the switch **Cat Uses the Mouse** in the Devices & Tail card; `update_settings` takes it too
- Off, pointer moves and clicks only wake the cat, as it already did with the pointer over the cat (`behaviour/pointer.rs`): no paw on the mouse or trackpad, no moving mouse, no click label, no finger dots on the trackpad. Swiping on the glass while scrolling stays (the user's choice), always as with the pointer at rest, so no paw goes back to the mouse. The gaze, petting, clicks on the cat and the click sound stay
- The tail no longer counts the mouse as keeping a paw busy while it is off

## Open

- None

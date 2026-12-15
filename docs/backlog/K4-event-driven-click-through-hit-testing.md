# K4: Event-driven click-through hit testing

Status: done on macOS (2026-12-11): the loop waits for the hook's moves, clicks and Alt (at most 500 ms with the pointer still) and polls again when no moves arrive; idle wakeups 166–173 to 149–151/s (`docs/perf.md`). Windows still polls (its z-order guard, drift self-heal and drag arming run on the same loop)

Effort: medium–large

## Problem in KuroCat

Measured after K1: the loop costs about 40 of ~460 idle wakeups/s and 0.3 % CPU (`docs/perf.md`), so this is mostly clean-up. `start_hit_test_loop` (`src-tauri/src/lib.rs:5555-6337`, about 780 lines) polls the cursor every 25 ms (120 ms idle) against hand-made ellipses (`is_over_interactive_silhouette`, `lib.rs:5413`). The app process wakes about 430–490 times a second while idle

## What to bring from cat-typing

Hit-test on the mouse-move events the hook already sends. cat-typing did it in 5 lines on each `move` event: `want = !document.elementFromPoint(p.x, p.y)?.closest("[data-hit]")`, and only when `want` changed, `win.setIgnoreCursorEvents(want)`. For canvas use `isPointInPath` or an alpha sample

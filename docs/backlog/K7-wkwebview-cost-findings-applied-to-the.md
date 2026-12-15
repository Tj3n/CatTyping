# K7: WKWebView cost findings applied to the 2D engine

Status: missing

Effort: ongoing

## Problem in KuroCat

Not measured per technique

## What to bring from cat-typing

"WKWebView frame cost" in `docs/perf.md`: a full canvas redraw costs ~6 ms CPU; give overlays their own compositing layer; no per-element `will-change` for short-lived elements; keep high-frequency small changes cheap

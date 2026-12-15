# K5: Mouse-move coalescing with a trailing edge

Status: done (local)

Effort: small

## Problem in KuroCat

Fixed 33/50 ms throttle with ≤1 px jitter drop, and no trailing edge: the point where the pointer stopped was dropped

## What to bring from cat-typing

`MoveCoalescer` in `src-tauri/src/input_hook.rs` with two unit tests: first move at once, newest held back and delivered when the gap ends (the dispatcher's `recv_timeout` waits until then), same gaps and jitter filter. Measured: pointer and post-move idle cost unchanged within noise

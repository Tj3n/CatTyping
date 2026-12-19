# K102: Lighter with the menu closed

Status: done (2026-12-19), measured on macOS; Windows builds and passes clippy, not run

Effort: large

## Problem

Tien asked for 100x less CPU and GPU at the same frame rate and look, for the states with the menu closed: first the cat typing, under the mouse and acting, then idle, then asleep; CPU before GPU before RAM. Before (`eebeb86`, `docs/perf.md` K102), typing cost 28 % of a core across the app and WebKit's helpers, because every pressed key's tag was a DOM element the webview laid out and composited. Asleep cost more than idle: the Zzz's CSS keyframes made WindowServer composite at the display's 120 Hz, and the Zzz's clock sent the anchors to the webview every frame. Idle presented all 60 frames a second, most of them identical to the one before.

100x at the same frame rate is out of reach: WindowServer composites any window presenting 60 frames a second for about 11.5 % of a core here, and a bare Metal app doing nothing else costs about 3.5 % (4.2 % with wgpu's four command buffers per frame).

## Work

- Occlusion (macOS): `PetView::watch_occlusion` sends `Msg::Occluded`; while no part of the window can be seen, the cat thread draws nothing, as when hidden
- Present gate (`cat-scene3d/src/present_gate.rs`): the cat thread still computes every frame at the cap, but presents one only when it would look different: a vertex moving at least 0.25 device px, a colour changing by half an 8-bit step, any change of draws, textures, rim, outline or target. A mesh whose data is unchanged and only its matrix moved is cleared from its bounding box's corners, without a scan of its vertices (3 to 5 µs a frame). A frame where only the key chips or the Zzz changed draws them over the scene the renderer kept from the frame before: no scene pass, no uploads (`Change::Overlays`)
- Key chips drawn by the renderer (`cat-render/src/r3d/chips.rs`, `chips.wgsl`) in the outline pass, from the draw list's `chips`; their tags painted with cat-raster as pet.css drew `.cat3d-chip`; `ui-monospace` is the system's monospaced font in cat-text; at most 32 drawn, the 64 tags last used kept painted
- Zzz out of the webview, on every platform: the draw list's `zzz` (the head's point, the seconds asleep, the stage's turn) bobs on the cat's clock as pet.css's keyframes did. The renderer draws the letters in the chips pass (`cat-render/src/r3d/zzz.rs`), painted as pet.css drew `.cat3d-zzz` and sampled linearly, so they bob and turn between pixels; during a peek they turn with the stage. On macOS 12+ outside a peek they are Core Animation layers over the pet view instead (`src-tauri/src/view/zzz.rs`, the same letter), bobbed by WindowServer at the asleep frame rate (`preferredFrameRateRange`) with no frames from the app. The DOM letters, `zzzBob.ts` and their CSS are gone
- Windows frame pacing: Unlimited is a 120 fps cap there, 60 asleep (Tien, 2026-12-19; a cap above 60 sleeps at half, macOS's Unlimited still sleeps at 30). A wait on the cat thread's channel ends on Windows' 15.6 ms clock tick, which held Unlimited near 64 fps and made 60 alternate 15.6 and 31.2 ms frames: the last 17 ms of a wait are now slept on std's high-resolution timer (Windows 10 1803+), and messages that came meanwhile are read after it (`src-tauri/src/runtime/wait.rs`; its test times five 20 ms waits, which CI's Windows run checks)
- Memoryless MSAA: the 4x colour and depth targets are transient attachments, tile memory only on Apple GPUs (about 6 MB less at 1x)
- `scripts/bench/bench3.py`: bench2 plus each process's GPU time and WindowServer's CPU and GPU

## Not done

- Windows: no occlusion pause; nothing measured there, the drawn Zzz, the 120 fps Unlimited and the precise waits included (CI's WARP draws about 20 fps, too slow to show pacing)
- The pointer over or near the pet costs what it did: the eyes follow it, so every frame is presented, and what is left is the per-present cost of wgpu, Metal and Core Animation, and AppKit's and WebKit's handling of the pointer
- wgpu makes four Metal command buffers a frame (about 0.7 % of a core at 60 fps over one); fewer needs a patched wgpu
- The opacity slider fades only the webview's overlays, not the native cat (since P6); the native Zzz follows the cat, so it no longer fades either
- The Core Animation Zzz (macOS 12+) reads the reduced-motion setting when it appears; a change while the cat sleeps applies on its next sleep
- `r3d::tests::skipped_frames_do_not_pile_up_staging_chunks` and `chunks_of_a_burst_are_freed_by_the_belt_swap` (gpu-tests) fail on macOS with 9 staging chunks over their limit of 8, at `eebeb86` too

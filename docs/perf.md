# Performance measurements

The tools come from the cat-typing spike (K6). They are macOS only.

- `scripts/bench.py PID [SECONDS] [LABEL]`: CPU %, wakeups per second and physical footprint (what Activity Monitor calls Memory) of the app plus the WebKit GPU, WebContent and Networking processes that serve it. Prints one Markdown row per process and a TOTAL row.
- `scripts/synth.py`: posts real HID events (pointer circles, clicks, drags, scrolls, typing). Typing only goes to the app you name with `--front` and stops if another app comes to the front. The app that runs it needs Accessibility permission.
- `scripts/windows.swift`: lists an app's on-screen windows (layer and bounds) without any permission prompt.

## How to run

```sh
npx tauri build --bundles app
# Isolated HOME: settings, lock file and launch-at-login stay out of your real Library.
HOME=/tmp/kurocat-run-home target/release/bundle/macos/KuroCat.app/Contents/MacOS/KuroCat &
P=$(pgrep -f 'KuroCat.app/Contents/MacOS/KuroCat$')

python3 scripts/bench.py $P 20 idle                       # no input
python3 scripts/synth.py circle 960 540 200 22 60 &       # pointer at 60 Hz
python3 scripts/bench.py $P 20 pointer60hz
# Open an empty TextEdit document and bring it to the front first.
python3 scripts/synth.py type "the quick brown fox " --front TextEdit --cps 10 --seconds 22 &
python3 scripts/bench.py $P 20 typing10cps
```

Launched from a terminal, the app borrows the terminal's Input Monitoring and Accessibility grants, so no permission prompt appears.

## Results, 2026-12-01

Machine: Mac mini (Mac18,5), macOS 27.2, one 1920×1080 display, Screen Sharing session open. Release build of commit `aa0e9ed` (after KP1–KP6), 2D engine, default settings, 20 s samples.

| Scenario | CPU % (total) | app / GPU / WebContent | Wakeups/s (app) | Memory MB |
|---|---|---|---|---|
| Idle, cat asleep | 7.7 (7.4 on a 30 s rerun) | 3.5 / 2.2 / 1.9 | 488 (433) | 94–109 |
| Pointer moving, 60 Hz circle | 21.9 | 6.3 / 8.2 / 7.3 | 522 (489) | 96 |
| Typing, 10 keys/s requested (about 8/s delivered) | 21.1 | 4.6 / 9.7 / 6.8 | 526 (493) | 102 |

Binary 3.3 MB, `KuroCat.app` 4.2 MB, frontend `dist/` 0.66 MB.

For comparison, the cat-typing spike measured on the same Mac: idle 2.4 %, pointer 21.3 %, typing 25.6 %, memory 111–148 MB.

## What the numbers say

- Active use costs about the same as cat-typing. Idle costs three times as much: the 2D render loop keeps drawing at a reduced frame rate even while the cat sleeps (K2).
- The app process wakes up about 430–490 times per second even when idle. Likely causes are the cursor-polling hit-test loop (25 ms, 120 ms when idle; K4) and other polling threads. Worth a closer look with Instruments before K2/K4.
- Measured 2026-12-01 after K1 (`033dd9d`), same Mac, idle, two runs each with a temporary switch that skipped `start_hit_test_loop`: with the loop app 2.2–2.3 % CPU and 453–463 wakeups/s, without it 1.9 % and 418–423. The hit-test loop is only about 40 of the ~460 idle wakeups and 0.3 % CPU, so K4 is mainly a code clean-up; the rest comes from elsewhere. The app process has a `CVDisplayLink` thread: WebKit drives the page's `requestAnimationFrame` from the app process, so the render loop that never stops (K2) costs app wakeups too.
- After K3, 20 s right after a 60 Hz pointer circle stops (cat awake): 9.9 % total CPU, app 543 wakeups/s. Awake idle costs more than asleep idle (7.0 %), another target for K2.
- K2 floor, measured after K5 with a temporary `DEEP_SLEEP_FRAME_MS = 1000` (cat asleep, one frame a second): 5.0 % total (app 1.7 / GPU 1.8 / WebContent 1.5), app 207 wakeups/s, against 7.0 % and ~460 at the normal 10 fps. So drawing while asleep costs about 2 points; about 5 % stays with almost nothing drawn, and no JS interval, infinite CSS animation or fast Rust polling loop explains it.
- A 15 s Time Profiler trace of the same idle state (`xcrun xctrace record --template "Time Profiler" --all-processes`) shows WindowServer at ~1.3 s of CPU (~9 % of a core), which `bench.py` does not count; the Screen Sharing session has to encode every redraw. In WebContent most time is in run-loop timer callbacks. App frames stayed unsymbolicated: with `lto = true` the object files dsymutil needs are gone, so a symbolicated profile needs a release build without LTO.
- After K2 (still while calm), same recipe: asleep idle 3.6 % total (app 1.6 / GPU 1.0 / WebContent 0.9), app 253 wakeups/s, 78 MB; awake idle 3–23 s after a pointer move 9.2 %. Screen captures of the sleeping cat every 0.5 s: about 3 s of identical frames, then a 2.4 s Zzz puff, repeating.
- The unmodified fork (3D by default, OBS and updater on) has not been measured. Build `00255eb` from `git archive` into a temp folder to get that baseline.

## K36 idle scenes, 2026-12-04

Release builds of the K36 branch on the Mac mini, throwaway HOME, 65 layout. Method: one synthetic pointer nudge (`scripts/synth.py move`), then `bench.py` in back-to-back 5 s slices for 100 s with a screen capture per slice to tell scene from gap (total CPU %). Scenes start 10 s after the input and draw at 30 fps.

| Renderer | Scene | Gap between scenes | Budget (K23 typing, same Mac) |
|---|---|---|---|
| 3D | butterfly 15.5–18.3, keyboard push 17.1–17.7 | 10.3–11.2 (8.8–9.5 once the keyboard is gone) | 30.0 |
| 2D | butterfly 12.1–15.1 (two scenes) | 1.2–10.1 (still-frame pacing between fidgets) | 23.1 |

- Both renderers stay well under the cost of typing, so the scenes keep 30 fps; the 20 fps (3D) and ambient-tier (2D) fallbacks were not needed.
- The 2D keyboard push was not sampled (both 2D scenes in the run were butterflies); it draws the same layers at the same frame rate.
- The 3D run used the build before the butterfly mesh was scaled to 1.8x; the scale does not change the draw work.

## K37 3D frame rate, 2026-12-04

Release builds on the Mac mini, throwaway HOME, 3D renderer, black cat with the keyboard away. Method: `scripts/synth.py circle 960 540 200 14 60` with a 10 s `bench.py` sample starting 2 s in, then 165 s with no input and a 15 s sample of the sleeping cat (a screen capture confirms the Zzz). Total CPU %, then WebContent / GPU.

| Build | Pointer moving, 60 Hz circle | Asleep |
|---|---|---|
| Before (`a0a6870`): 60 fps on any input, 8 fps asleep | 25.6 (11.9 / 7.6) | 9.7 (4.7 / 1.8) |
| After: 30 fps for pointer travel alone, 4 fps once asleep 3 s | 19.2 (9.0 / 4.3) | 5.7 (2.5 / 1.0) |

- Pointer moves reach the page at ~30 Hz (`input/hook.rs` coalescing), so 60 fps only drew the same pointer twice. Keys, clicks, the wheel, waking, a pounce, petting and moods keep the full rate for 2.2 s, as in 2D.
- The `tauri://localhost` process in Activity Monitor is WebKit's WebContent process: the page's JS, i.e. the whole cat and its Three.js frames. A 3 s `sample` of it while calm: about 9 % of the main thread busy, mostly the `requestAnimationFrame` callback and WebGL `prepareForDisplay`; the input hook lives in the app process.

## K52 3D draw calls, 2026-12-09

Release builds on the Mac mini (one 1080p display, 1x), throwaway HOME, 3D renderer, tuxedo coat, scale 1.5, keyboard shown. Method: launch, wait 8 s, `scripts/synth.py circle 960 540 200 40 60`, then a 10 s sample starting 25 s into the circle: instructions per second (`proc_pid_rusage` flavor 6, `ri_instructions`) of the app plus its WebKit GPU and WebContent processes, and `bench.py`'s total CPU % and memory. Two runs per build in alternating order.

| Build | Instructions, G/s (WebContent / GPU) | CPU % | Memory MB |
|---|---|---|---|
| Before (`545f23a`) | 0.406 (0.197 / 0.088) | 21.0 | 227 |
| Canvas MSAA off only | 0.383 (0.177 / 0.084) | 22.3 | 212 |
| K52: MSAA off + instanced keycaps | 0.366 (0.177 / 0.067) | 19.2 | 200 |

- Instructions per second is the number to compare: WebKit runs on the efficiency cores, so CPU % swings with the core mix (the same build read 9.7 % and 21.8 % in two runs). Energy readings swing too.
- Measure after a warm-up. Sampled 10 s after launch, the K52 build read 10 % more WebContent work than the old one (JIT compiling); 25 s in, the order flips.
- The app process (~0.12 G/s: input hook, IPC) is the same in every build.
- A transparent native Metal window, 420×440, 4x MSAA, 30 fps costs 0.031 G/s with 1 draw call and 0.035 with 106; a WKWebView with an empty WebGL canvas at 30 fps costs 0.137 (harness on the same machine). Most of the 3D cat's cost is WebKit's per-frame path, not draw calls.

## K53 native 3D spike, 2026-12-09

Same machine and method as K52 (Mac mini M6, one 1080p display at 1x, scale 1.5, tuxedo coat, pointer circling, 10 s sample 25 s in). A is the K52 build (`bedfd77`). B is branch `k53-wgpu-spike` built with `--features native3d`: the cat ported to Rust and drawn with wgpu 31 (Metal) into an `NSView` under the transparent webview; the webview runs neither three.js nor the 2D engine. One sitting, order A1 B1 B2 A2 (`appbench-warm.sh` from the K53 handoff folder). This first table is the first native build (`e8bb30e`); the profile below found its extra cost, and the fixed build's numbers follow it.

| Run | Instructions G/s (app / WebContent / GPU) | Cycles G/s | CPU % | Wakeups/s | Memory MB | Energy mW |
|---|---|---|---|---|---|---|
| A1 | 0.363 (0.120 / 0.176 / 0.068) | 0.307 | 19.1 | 591 | 197 | 44.4 |
| B1 | 0.358 (0.349 / 0.010 / 0.000) | 0.220 | 12.5 | 346 | 113 | 36.6 |
| B2 | 0.362 (0.352 / 0.010 / 0.000) | 0.220 | 11.9 | 348 | 113 | 39.5 |
| A2 | 0.347 (0.119 / 0.160 / 0.067) | 0.297 | 18.3 | 586 | 194 | 46.5 |

- Total instructions stay the same; they move from WebContent and the WebKit GPU process into the app. Cycles drop 27 %, CPU 19 % to 12 %, wakeups 41 %, memory 42 % (about 83 MB: no three.js heap, no WebGL context, the GPU process idles). Energy drops about 15 %, within its usual noise.
- The render thread logs 1.10-1.15 ms CPU a frame (p95 about 1.8 ms) at 28.7 fps while the pointer moves (the 33 ms pointer-only gap of `frameGap3dMs`). `sample` shows it idle 97 % of the time.
- A native Metal floor (`metalfloor`, 420x440, 4x MSAA, 30 fps) costs 0.031 G/s with 1 draw and 0.033 with 54.
- Size: binary 3.60 MB to 5.15 MB (+1.55 MB, wgpu + naga), bundle 4.2 MB to 5.7 MB. The default build (feature off) is 3,602,912 bytes, 16 bytes from K52's.
- Look: same place, size, colours and outline as three.js (`runs/side-A.png`, `runs/side-B.png` in the handoff folder). Differences come from what is not ported (idle acts such as the squint and raised paw).

### Where the first build's extra cost went

`sample` of the app process (1 ms interval, 10 s, 20 s into the pointer circle) on an unstripped build (release profile with `CARGO_PROFILE_RELEASE_STRIP=none`; LTO kept, function names come from the symbol table), on-CPU samples with waits removed, two runs each:

| Bucket | First build | After the fix | A (K52) |
|---|---|---|---|
| JavaScriptCore libpas scavenger (WebKit's malloc, in the app process) | 502-522 | 462 | 260-263 |
| `key_at` raycast (cursor poll thread) | 64-68 | 0 | - |
| wgpu encode, submit, present | 24 | 42 | - |
| Model `animate` + draw list + uploads | 41-50 | 31 | - |
| Metal driver calls on the render thread | 31 | 17 | - |
| Leg tube rewrite (`update_tube`) | 7 | 4 | - |
| Metal and Core Animation queues (`com.Metal.*`, FramePacing, `CA::Context`) | ~76-84 | ~67 | - |
| Input hook, hit-test loop, main thread | ~140 | ~125 | ~290 (stripped: mostly in "other") |
| All on-CPU samples | 902 | 746 | 552-567 |

- `key_at` was the top cost of our own code. The cursor poll calls it on each emit with the pointer inside the window: 90-100 calls per 10 s during the bench circle. Each call tested every triangle of every shown mesh (and transformed each vertex once per triangle corner) in f64: about 0.7 ms a call, cheap in cycles but heavy in instructions (the fix took 0.155 G instructions/s off the app and only about 0.036 G cycles/s). Fix: a bounding sphere per mesh, tested in the mesh's own space (exact under the body's shear), skipping meshes the ray misses or reaches only beyond the nearest hit so far; vertices transformed once per mesh. The test `key_at_early_out_changes_nothing` compares both paths on a coarse grid and a fine grid round a key under a pressing paw, after the paw and eyes moved: same keys.
- The model, tube rewrite and wgpu encode are 0.1-0.15 ms a frame each. The 1.1 ms a frame the stats line reports is mostly waiting (drawable, submit), not CPU.
- The libpas scavenger runs about twice as much in B as in A, in both runs. It walks and suspends threads with WebKit allocator caches (`pas_thread_local_cache_for_all`, `thread_suspend`); B has 44 threads against A's 33, the extra ones from Metal's and Core Animation's dispatch queues. Not changed: it is WebKit's, and the likely cause (the queues Metal and the layer use) is the design, not a local fix. (K54 corrected this: the samples count wall time; its CPU time is the same as A's, and webview traffic drives it, see K54.)

After the fix (`apps/B-native3d-r3.app` in the handoff folder), one sitting, A1 B1 B2 A2:

| Run | Instructions G/s (app / WebContent / GPU) | Cycles G/s | CPU % | Wakeups/s | Memory MB | Energy mW | ms per frame (avg / p95) |
|---|---|---|---|---|---|---|---|
| A1 | 0.363 (0.120 / 0.176 / 0.067) | 0.301 | 18.6 | 584 | 194 | 44.6 | - |
| B1 | 0.204 (0.195 / 0.010 / 0.000) | 0.184 | 10.4 | 342 | 113 | 22.1 | 1.12-1.17 / 1.78-1.82 |
| B2 | 0.205 (0.195 / 0.010 / 0.000) | 0.183 | 10.4 | 340 | 113 | 23.3 | 1.11-1.18 / 1.81-1.91 |
| A2 | 0.368 (0.120 / 0.181 / 0.068) | 0.323 | 19.5 | 599 | 194 | 42.4 | - |

- Native draws the same scene for 44 % fewer instructions, 41 % fewer cycles, about half the CPU % and energy, and 42 % less memory. The app process is 0.195 G/s against A's 0.120 for the same input hook, hit test and IPC; the native renderer adds about 0.075 G/s, about twice the bare Metal floor (0.033), the rest being the scavenger above and the Metal and Core Animation queues.

### Porting assessment

- Mapped cleanly: three r124's geometry generators (each pinned by a fixture test against three itself: sphere, box, lathe, parametric, rounded slab, tubes, Catmull-Rom and Bezier curves), the scene graph, `MeshBasicMaterial` as one flat-colour pipeline per side, `polygonOffset` as a depth bias (one unit of `Depth32Float` near z = 1 is 2^-24, like GL's 24-bit depth), the outline shader (one WGSL function), the instanced keycaps, `frameGap3dMs`, and `keyAt` (matches three's raycast on fixture points).
- Needed care: three's conventions (Euler XYZ order, row-major `Matrix4.set`, `Geometry` vs `BufferGeometry` differences, `clamp` with low > high), glam 0.34 moving its camera helpers, wgpu 31's API changes, and state that lives in the JS adapter (key set, hold timer, button set) now duplicated in Rust.
- Ported so far: about 2,100 lines of Rust (`geom`, `math`, `pick`, `cat`) for the default cat at its keyboard, awake: typing, mouse, wheel, pointer gaze, blinks, ear twitch, breathing, tail sway. `catModel3d.js` is 3,266 lines; the adapter `cat3dEngine.ts` 826.
- Left out: idle scenes, acts and moods, sleep and loaf, petting and boop, glass paws, the trackpad, key chips, collar and name tag, tongue and mouth, tail key presses, privacy mode, the other coats (their canvas-painted textures), key labels (text), the window's bubble headroom (the view fills the window, not the stage), the webview's pause states (game, GPU eco, hidden pet), and Windows.
- Rough estimate for the rest: the behaviours are most of `animateFrame`'s branches, about 2,500-3,500 more lines of Rust and 2-3 weeks with fixture and screenshot checks; painted coats need a texture path (paint in Rust, or paint in the webview and upload: about a week); key labels need a glyph atlas (3-5 days); Windows needs a DX12 surface in a child HWND under WebView2, whose alpha compositing with a child window is unproven (a week plus that risk). Hover on a 3D key in native mode is only covered by the `key_at` unit test (synthetic moves do not refresh the CSS cursor in either build). Clicking a 3D key is not ported: the webview's virtual key press does not reach the Rust model, and the click reaches it as a desk-mouse click, so the paw goes to the mouse instead of the key.

## K54 P1 runtime, 2026-12-10

Same machine and method as K53. A is the K53 round 3 build (`apps/B-native3d-r3.app` in the handoff folder), B is the P1 build (`68691ae`): the spike split into `cat-scene3d` / `cat-render` and the app's `runtime/`, one cat thread that owns the model and the renderer, `key_at` read from a per-frame `HitSnapshot` through arc-swap, `renderBackend: "native"` in the settings. One sitting, A1 B1 B2 A2 (`scripts/bench/appbench-warm.sh`, handoff `tools/bench-p1.sh`):

| Run | Instructions G/s (app / WebContent / GPU) | Cycles G/s | CPU % | Wakeups/s | Memory MB | Energy mW | ms per frame (avg / p95) |
|---|---|---|---|---|---|---|---|
| A1 | 0.205 (0.195 / 0.010 / 0.000) | 0.183 | 10.5 | 347 | 112.9 | 22.9 | 1.12-1.16 / 1.82-1.89 |
| B1 | 0.210 (0.200 / 0.010 / 0.000) | 0.188 | 10.4 | 348 | 113.3 | 23.4 | 1.15-1.19 / 1.83-1.88 |
| B2 | 0.211 (0.202 / 0.010 / 0.000) | 0.192 | 10.5 | 345 | 113.3 | 22.2 | 1.13-1.17 / 1.81-1.91 |
| A2 | 0.205 (0.195 / 0.010 / 0.000) | 0.186 | 10.5 | 347 | 112.9 | 21.8 | 1.14-1.16 / 1.80-1.87 |

- B is within the P1 bound (±5 % of 0.205 G/s, 10.4 %, 113 MB): +2.7 % instructions, same CPU and memory. Binary +16.6 KB (5,152,976 → 5,169,552 bytes).
- Where the +2.7 % came from (round 5): the `PickScene` the cat thread publishes after every frame. Sharing the indices (`MeshData.indices: Arc<[u32]>`, so `Arc::make_mut` copies only positions) left +1.9 % (ABBA 0.206 / 0.206 vs 0.210 / 0.210). Counting instructions over 20,000 frames of the settled typing pose with and without publishing (`/usr/bin/time -l`, a scratch example) gave 261k instructions a frame for `pick_scene`, most of it `bounds()` over the ~3,800 vertices of the 8 meshes that move every frame. `pick_scene` now leaves the spheres of meshes moved since the last publish to `key_at`, which measures them only when asked: 51k a frame, same `key_at` results. ABBA then: A 0.205 / 0.205, B 0.205 / 0.206 G/s, CPU 10.1-10.6 %, memory 112.5-113.5 MB, binary 5,169,600 bytes (handoff `runs/bench-p1b.txt`).
- Screenshot at the K53 pose (`synth.py move 1160 540`) is the same as K53's `side-B.png`; the GPU golden test renders the settled pose offscreen.

### P2.2 model, round 6

- The full model (acts, moods, sleep, glass paws, tail keys) with the JavaScript's frame pacing first cost +7 % instructions (0.209-0.210 vs 0.195 G/s for CatTyping) and +57 wakeups/s: pointer-only pacing cuts every other display frame short, and the runtime woke for each cut-short attempt and drew the next frame 2 ms early (31.6 frames/s instead of 28.8). Now the model runs that attempt when it is next touched (the next drawn frame, call or event) and the runtime sleeps to the end of the gap. ABBA after, with the review's late-wake fix (handoff `runs/bench-r6d.txt`): A 0.195 / 0.197, B 0.197 / 0.197 G/s, 287-289 frames per 10 s in both, CPU 10.1-10.5 %, wakeups 339-354/s, memory 112.4-114.0 MB, binary 5,186,176 bytes (+16.6 KB over P1). Typing (`CATTYPING_NATIVE3D_DEMO_KEYS=1`) draws 62.6 frames/s; before that fix a wake a little after the frame time dropped every other typing frame (28/s).
- `key_at` with the pointer inside the window: 454k instructions a call (typing cat, moving meshes' spheres measured per call; handoff `tools/key_at_cost.rs`), about 21 calls/s circling over the window (9.5 M instructions/s, under 5 % of the app) and about 10/s in the bench circle, which is mostly outside the window. The ABBA does not show it, so it stays.

### P2.2 model, round 7

- The rest of the model (options, privacy, reduced motion, autoActs, collar plane, trackpad, idle scenes) against round 6 (handoff `runs/bench-r7.txt`, ABBA A = round 6, B = round 7): app 0.206 / 0.207 vs 0.208 / 0.206 G/s (+0.2 %; CatTyping alone 0.1965 vs 0.198, +0.8 %), wakeups 345 / 353 vs 353 / 347 per s, CPU 10.3-10.5 vs 10.1-10.2 %, memory 113.2-113.6 MB, 287-289 frames per 10 s in both. Binary 5,202,768 bytes (+16.6 KB). The bench circles the pointer, so no scene runs in it; a running scene draws at most 30 frames/s (the scene tier, as in the JS).

### What drives the libpas scavenger

K53 counted the scavenger thread at twice A's `sample` samples. `sample` records each thread's stack every millisecond whether it runs or waits for a core, so it counts wall time. Thread CPU time (libproc `PROC_PIDTHREADID64INFO`, handoff `tools/threads.py`, 15 s, pointer circling unless noted):

| Build, condition | Scavenger CPU ms/s | Threads |
|---|---|---|
| P1 native, circling | 7.2 | 34 |
| K53 r3 native, circling | 6.9 | 33 |
| P1 with `CATTYPING_RENDER_BACKEND=js` (three.js), circling | 8.0 | 33 |
| P1 native, pointer still | 0 (the thread exits) | 34 |
| P1 native, pointer still, cat animating at 53 fps (`CATTYPING_NATIVE3D_DEMO_KEYS=1`) | 0 | 36 |

- The native renderer does not drive it: drawing 53 frames a second with no events to the webview leaves the scavenger asleep, and with the pointer moving it costs the same in the native and three.js builds (7-8 ms/s, under 1 % of a core). No threads are created or die during a run, in any build.
- What drives it is WebKit's own allocations in the app process: the libpas frames outside the scavenger sit under `IPC::Connection::sendOutgoingMessage` / `enqueueIncomingMessage` and the main thread's WebKit calls, that is the `kuro-input` and `kuro-cursor` emits (evaluateJavaScript to the webview) on every pointer move. While they keep coming, freed memory stays eligible and the scavenger keeps ticking, each tick walking every thread's allocator cache (`pas_thread_local_cache_for_all`).
- The extra wall time in K53's samples is most likely the same work waiting for a core (same CPU time, twice the samples): the scavenger runs at low priority and B keeps more threads busy (the cat thread, Metal's queues). That costs latency for the scavenger, not CPU or energy.
- Not fixed here: the local fix is to stop emitting what the webview no longer needs in native mode (mouse moves to a webview that draws no 3D cat), which belongs to P5, when the menus leave the webview, or earlier if the 2D engine's needs are checked.

## K54 perf round, 2026-12-11

Same machine, release builds, renderer 3d, 65% layout, cap 60, scale 1.5, tuxedo coat, throwaway HOME. Each build against the one before it (native against native, §10b of `docs/wgpu-port.md`), process instructions with `scripts/bench/bench2.py`: 10 s awake idle 8 s after launch, then 10 s under `synth.py circle 1447 640 180 22 60` (the circle stays inside the pet window). Runs in A B B A order.

| Build | Idle (Ginstr/s) | Circle (Ginstr/s) |
|---|---|---|
| Before the round (`7bacb63`) | 0.208-0.213 | 0.288-0.290 |
| Draws replayed from a render bundle, unchanged uniform and instance copies skipped (`5089af8`) | 0.198 | 0.279 |
| `update_tube` and the face decals take their cos/sin once per ring (`e8244cf`) | 0.183 | 0.265 |
| Hit snapshot published only while the pointer is over the window (`04c56ce`) | 0.180 to 0.174, pointer away | unchanged (pointer over the window) |

- In total about -15 % idle and -8 % under the pointer. All bit-identical: parity tests and GPU goldens unchanged.
- After the render bundle, most of the encode cost left is Metal's driver (command encoder creation, resource lists), not wgpu.
- About half of the process's instructions run on Metal's and Core Animation's dispatch queues and scale with the frame count, which stays at the cap (A9a, Tien's call).
- `key_at` is now about 17 µs a call (P core, grid over the window, sphere early-out); the cursor poll asks about 21 times a second under the circle: about 1 % of the process. Left as is.
- The idle rows of the first three builds had the pointer left over the window by the previous run's circle; the last row parks it at (400, 400) first.

## K54 P6 (JS 3D model removed), 2026-12-11

Same machine, release builds, default settings in a fresh throwaway HOME, 10 s awake idle 8 s after launch, pointer
wherever it was (not over the pet), A B B A. A is the signed 1.1.0 release (`4b34bd0`), B is P6.

| Build | Ginstr/s | CPU % (TOTAL) | Wakeups/s | Memory (MB) |
|---|---|---|---|---|
| A 1.1.0 | 0.173, 0.169 | 9.8, 9.7 | 172, 172 | 104.0, 104.8 |
| B P6 | 0.171, 0.168 | 9.3, 9.6 | 165, 170 | 104.3, 105.3 |

- No change, as expected: macOS already drew natively, and the three.js chunk was only loaded on the JS path.
- Size: `dist/` 1028 KB to 360 KB (the 635 KB three.js chunk and the 23 KB engine chunk gone, `main` 91.4 to 85.4 KB);
  the app binary, which embeds `dist/` compressed, 6.36 MB to 6.22 MB.

## K4 event-driven hit testing (macOS), 2026-12-11

Same recipe as P6: release builds, fresh throwaway HOME, 10 s awake idle 8 s after launch, pointer still wherever it
was, A B B A. A is `main` (P6, `4f3069c`), B waits for the hook's moves instead of polling the cursor every 50 ms.

| Build | Ginstr/s | CPU % (TOTAL) | Wakeups/s | Memory (MB) |
|---|---|---|---|---|
| A main | 0.170, 0.169 | 9.6, 9.6 | 166, 173 | 104.7, 103.8 |
| B K4 | 0.169, 0.168 | 9.8, 9.6 | 149, 151 | 103.8, 104.6 |

- About 20 wakeups/s fewer: with the pointer still, the loop wakes twice a second instead of every 50 ms (every 25 ms
  when the pointer rests near the pet, so 40 fewer there). CPU and instructions don't move; the loop's pass was already cheap.
- While the pointer moves, the loop runs on the hook's moves (at most one per 33 ms) with the old gaps between passes
  (25 ms near the pet, 50 ms elsewhere), so moving costs what it did.

## K58 reminder bubble without SVG filters (macOS), 2026-12-12

This Mac (Apple silicon, 1x external display), release builds, throwaway HOME, cat idle, no input. A is 1.2.0 (the
signed DMG), B is K58. Reminder set 20 s after launch; `bench2.py` for 15 s while the name bubble shows (23 to 38 s),
then 10 s after it has gone (51 to 61 s). A B B A.

| Build | Name shown: Ginstr/s | mW | Hidden: Ginstr/s | mW |
|---|---|---|---|---|
| A 1.2.0 | 0.800, 0.813 | 61.9, 62.2 | 0.338, 0.345 | 29.5, 29.3 |
| B K58 | 0.436, 0.446 | 37.7, 36.1 | 0.333, 0.343 | 29.2, 30.1 |

- The bubble's own cost (shown minus hidden) falls from about 0.47 to 0.10 Ginstr/s and from about 33 to 7 mW: the
  three feTurbulence + feDisplacementMap filters were recomputed in software eight times a second over the whole
  bubble; now three vector takes swap by `visibility`. B's name bubble is also a fifth bigger.
- Hidden, nothing changes: the loop only checks the reminder rect's mutex per drawn frame.
- Not measured: the dots phase, and typing or the mouse while it shows (the head anchor then goes out on most frames).

## K102 lighter with the menu closed (macOS), 2026-12-19

This Mac mini (Apple M6), one 1x 1920x1080 display at 120 Hz, no Screen Sharing client, release builds, default
settings in a fresh throwaway HOME, menu closed. A is `eebeb86` (K101), B is K102. `scripts/bench/bench3.py` (bench2
plus each process's GPU time and WindowServer's CPU and GPU) over 30 s of awake idle 20 s after launch; 15 s while
`synth.py type` types into TextEdit at 10 keys/s; 15 s under `synth.py circle 1682 788 150 24 60` (over the pet); 15 s
under the same circle at (500, 500), away from it; 30 s asleep, 165 s after the last input. One run each, A then B.
CPU, GPU and mW are the app plus its WebKit helpers.

| State | CPU % | WindowServer CPU % | GPU % | WindowServer GPU % | mW |
|---|---|---|---|---|---|
| Typing | 28.4 → 10.3 | 23.4 → 15.2 | 7.02 → 4.04 | 6.08 → 3.46 | 39.8 → 14.0 |
| Pointer over the pet | 15.5 → 15.4 | 17.3 → 17.3 | 4.23 → 4.11 | 3.12 → 3.14 | 13.6 → 13.8 |
| Pointer away | 11.5 → 11.5 | 17.1 → 16.1 | 4.22 → 4.11 | 3.04 → 3.13 | 10.2 → 10.0 |
| Awake idle | 8.8 → 5.7 | 11.6 → 6.7 | 4.06 → 2.18 | 3.15 → 1.68 | 7.8 → 4.9 |
| Asleep | 12.8 → 1.5 | 24.6 → 6.9 | 1.93 → 0.20 | 6.29 → 1.78 | 10.1 → 1.3 |

- Frames are unchanged: 60 a second awake, 30 asleep (the FPS readout counts the frames presented or held as
  identical). B presents 22 to 39 of the 60 when idle, about 3 of the 30 asleep, all of them while typing or under the
  pointer.
- Typing: the key chips left the DOM for the renderer, so WebKit's GPU process (6.8 %) and WebContent (7.6 %) drop to
  0.3 % together, and WindowServer composites no changing webview layers.
- Asleep: WindowServer bobs the Zzz as Core Animation layers at 30 Hz; before, the CSS keyframes made it composite at
  the display's 120 Hz, and the Zzz's clock sent the anchors to the webview every frame (WebContent 3 %).
- Where Core Animation can't bob them (Windows, macOS 10.15 and 11, a peek), the renderer draws the letters over the
  scene it kept from the frame before. With Core Animation turned off in a scratch build, asleep, in a second run of
  all three builds in a row (the K102 build above, this one with Core Animation, this one without): CPU 1.4 / 1.3 /
  3.7 %, WindowServer CPU 7.1 / 6.5 / 5.8 %, GPU 0.22 / 0.22 / 1.94 %, WindowServer GPU 1.91 / 1.83 / 1.58 %, mW
  1.2 / 1.1 / 3.1. The letters fade a little every frame, so all 30 frames a second are presented. Awake, the three
  run the same instructions a second (typing 0.21, pointer over 0.26, pointer away 0.19 billion); idle varies with
  what the cat does.
- Idle: the present gate holds frames that look like the one on screen; checking a frame costs 3 to 5 µs.
- Pointer: unchanged. The eyes follow the pointer, so every frame differs. Left is the per-present cost of wgpu, Metal
  and Core Animation (about 1 ms of CPU across their threads per present) and AppKit's and WebKit's handling of a
  pointer over the window (about 3 %).
- Floors, measured with a bare Metal test app in the same conditions: WindowServer composites any window presenting
  60 frames a second for about 11.5 % of a core, and the app itself costs about 3.5 % (4.2 % with the four command
  buffers per frame that wgpu makes). 100x less at the same frame rate is not reachable.
- Memory (physical footprint, MB, the app and, after the slash, the app plus its WebKit helpers): idle 89.1 / 121.7 →
  85.7 / 118.7, typing 82.9 / 144.9 → 85.0 / 118.1, asleep 84.5 / 128.2 → 82.3 / 115.4. The 4x MSAA colour and depth
  targets are memoryless now (about 6 MB at 1x); the gate's last frame and the chip tags take some of it back, and
  the webview no longer grows its GPU process and WebContent for the chips.

## WKWebView frame cost (cat-typing spike, 2026-12-01)

Copied from the cat-typing spike before it was deleted (input for K7). Mac mini, release build, one continuous 60 fps animation in an otherwise idle transparent window, no input. CPU is the app plus WebKit's GPU, WebContent and Networking processes.

| Approach | CPU | Memory |
|---|---|---|
| Nothing (WebKit floor) | 0.0 % | 46 MB |
| CSS transform animation (Core Animation compositor) | 0.0 %* | 46 MB |
| SVG attribute changed every frame (rAF) | 9.9 % | 68 MB |
| Rive, canvas runtime: 56 px badge / full window | 20.2 % / 19.6 % | 122–124 MB |
| Rive, WebGL2 runtime: 56 px badge / full window | 23.8 % / 22.4 % | 139–146 MB |

\* The compositor runs in WindowServer, which these numbers don't include.

- An idle transparent panel costs nothing, and input reaches the webview in about 2 ms (key events; pointer moves are coalesced to ~30 Hz, p95 about 20 ms).
- Every rendered frame costs about 3 ms of CPU across processes, whatever the canvas size or renderer, and a full redraw of the Rive cat about 6 ms. A cat animating non-stop at 60 fps sits near 20 % CPU.
- So: animate in response to input and stop rendering when idle; cap the frame rate of anything that must keep drawing; run ambient loops (breathing, tail) as CSS/compositor animations where possible.
- Benchmarks on the headless Mac mini are only valid while a Screen Sharing client is viewing it; one run without a viewer read about 3x too low.

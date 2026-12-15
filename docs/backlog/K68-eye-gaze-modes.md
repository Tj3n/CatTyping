# K68. Eye Gaze: Centered and Direct as in 2D

Status: done (2026-12-15), user review pending.

The user: the two Eye Gaze modes are mixed up; put them right, and see in the old 2D code how Centered works.

**What was wrong.** The 3D cat never had the centered gaze. `screen` (Centered) looked straight at the pointer from the cat, which is Direct; `window` (Direct) did that only with the pointer inside the pet window and looked ahead otherwise. The menu and the settings were right.

**The 2D cat** (`catEngine.ts` at `a4a5058^`):

- Direct: from the cat's eyes to the pointer, wherever it is.
- Centered: the pointer's place on the screen, measured from the middle of the screen, so a cat in a corner does not roll its eyes toward the opposite one. Near the cat it blends into the direct look.

**Now.** The cursor poll (`window/hit_test.rs`) sends `CoreEvent::ScreenCursor`, the pointer on the pet's monitor, -1..1 from its middle (the monitor is asked for at most every 2 s; a pointer on another monitor counts as the near edge). `CatCore` passes it on as `ModelCall::ScreenLook` in Centered only, and `animate_head` mixes it with the direct look, with the 2D gains and distances. A docked cat (edge peek) looks straight at the pointer in both modes. Centered stays the default, so cats on the default setting look different from 1.2.0.

The behaviour traces in `crates/cat-core/tests/fixtures/behaviour` came from the JS adapter that had the fault; their `everywhere` calls are gone and Direct's `lookAt` outside the window is in. The model keeps its `everywhere` option for the model traces; the app no longer sends it.

**Checked** in the release app on macOS, the cat in the bottom right corner: pointer in the middle of the screen, far left, right of the middle, on the face, in both modes. Not checked: a second monitor, Windows.

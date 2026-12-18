# K101: No jump when bubbles grow the window

Status: done (2026-12-18), macOS only; Windows not looked at

Effort: small

## Problem

When the first agent bubble or reminder appeared over an idle cat, the cat jumped for one frame, as if it reloaded or resized. The bubbles give the window headroom (`window/bubble_headroom.rs`): the window grows upward with its bottom edge fixed. The CAMetalLayer that wgpu adds to the pet's view follows the view's bounds at once, but the cat thread draws at the new size a moment later. Meanwhile the layer showed the last frame stretched to the new bounds (the default contents gravity, resize), so the cat looked bigger and higher for a frame. A 120 fps screen recording showed it.

## Work

- `PetView::pin_contents_to_bottom` (`view/macos.rs`) sets the layer's contents gravity to bottom right after the surface is made (`runtime::spawn`): the last frame stays unscaled on the bottom edge, where the cat is, until the new one comes
- Checked with a 120 fps recording over 12 window resizes (idle to one bubble and back three times, bubbles stacking up): no stretched frame

## Not done

- Windows grows its window with `SetWindowPos` and may stretch the same way; not tried
- When the window grows sideways on one side only (near a screen edge), the last frame sits centred, so the cat can still shift by up to half the apron for that frame

# K1: Non-activating NSPanel on macOS

Status: done (local)

Effort: medium

## Problem in KuroCat

Tapping the cat made KuroCat the active app, taking focus from the app being typed in; a CoreGraphics first-click fallback in the hit-test loop worked around the swallowed first click

## What to bring from cat-typing

`make_pet_panel` in `src-tauri/src/macos_window.rs` (tauri-nspanel 2.1: can't become key or main, `nonactivating_panel`, `hides_on_deactivate(false)` because the menu window activates the app), `acceptFirstMouse`, `activate_ignoring_other_apps(false)`; the macOS fallback is deleted. `run_macos_native_drag` stays: JS starts the drag after its 6 px / 320 ms tap-vs-drag wait, too late for `performWindowDragWithEvent:`, and the loop drives the live edge-peek preview. Level and collection behaviour stay KuroCat's own

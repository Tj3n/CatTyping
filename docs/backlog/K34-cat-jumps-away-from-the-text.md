# K34: Cat jumps away from the text it covers

Status: idea (low priority, 2026-12-03)

Effort: medium

## Problem

Typing into a field the cat window covers means dragging the cat away by hand

## Work

While the user types, read the caret rectangle (macOS: Accessibility `AXSelectedTextRange` + `AXBoundsForRange`, needs the opt-in grant; Windows: `GetGUIThreadInfo` caret, UI Automation `TextPattern2`). Both are already used by the password guard in `src-tauri/src/privacy.rs`. If it overlaps the cat, move the cat to the bottom corner on the other side of that monitor (`reset_window_position` already does bottom-right); with K15 Auto the mouse flips too. Good in native apps, Safari and Chrome; some Electron apps and terminals report no caret, so fall back to the focused field's frame and skip fields that fill most of the screen. Open: stay in the new corner or come back, cooldown against ping-pong

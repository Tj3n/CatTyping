# K16: Drag starts ~7 pt behind the cursor

Status: done on macOS (local)

Effort: small

## Problem

`run_macos_native_drag` took the cursor position when JS called `start_pet_drag`, after its 6 px tap-vs-drag wait, so a 100 pt drag moved the window 93 pt

## Work

JS passes the mouse-down `screenX`/`screenY` as `anchorX`/`anchorY`; macOS uses it as the drag start (ignored if over 64 pt from the cursor). Checked: 100 pt drags left and up move the window exactly 100 pt. Windows still starts from the cursor: `run_windows_native_drag` works in physical pixels and needs a Windows machine to check

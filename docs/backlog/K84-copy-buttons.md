# K84: The copy buttons no longer go through the webview

Status: done (2026-12-16), not tried on an old macOS

Effort: small

## Problem

A user on macOS (perhaps an old version) reported that "Copy MCP Config" and "AI Setup Prompt" do nothing: not even "Copied" shows

- The menu asked Rust for the text first, then called the webview's `navigator.clipboard.writeText`. WebKit allows that only while it still counts the click; on macOS 27 an answer after 1.5 s was still fine and one after 6 s was refused. Older WebKit is probably stricter. Not reproduced: both buttons work on macOS 27, in 1.4.0 too
- A refusal only went to the console, so the button looked dead

## Work

- `src-tauri/src/clipboard.rs`, command `copy_text`: the app writes the system clipboard itself (NSPasteboard, Win32), so no click or focus is needed. No new dependency, only features of crates already used
- A button whose copy fails says "Copy failed" for a moment
- One helper, `copyAndTell` in `src/menu/side/controls.ts`, for these two buttons, the remote agents' copy buttons and the pet window's fallback menu

## Open

- Ask the user who reported it to try the next release

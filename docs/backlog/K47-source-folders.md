# K47: Source folders

Status: done (local, 2026-12-08)

Effort: small

## Problem

`src/` (40+ files) and `src-tauri/src/` (27 modules) were flat, which made the code hard to find one's way around before going public

## Work

Moves and path rewrites only: Rust `input/` (hook, trackpad, gamepad, privacy, game_detect, mac_keycodes), `window/` (geometry, drag, hit_test, side_menu, bubble_headroom, macos, windows_display, windows_zorder) and `agents/` (mcp, companion_hooks, remote); TypeScript `cat/`, `cat2d/`, `devices/`, `menu/` and `agents/`. `input_hook`, `macos_window` and `remote_agents` became `input/hook.rs`, `window/macos.rs` and `agents/remote.rs`. Checked: every check in CLAUDE.md

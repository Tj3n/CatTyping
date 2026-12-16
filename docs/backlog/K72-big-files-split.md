# K72: Big files split

Status: done (2026-12-16)

Effort: medium

## Problem

K71 added to four files that were already over 800 lines (`src/menu/menuMain.ts`, `src/menu/style.css`, `src-tauri/src/cats.rs`, `src-tauri/src/agents/mcp.rs`), and its own `initCustomize` was one function of about 220 lines

## Work

The code moved as it was; only imports, visibility and the cuts between functions changed

- `src-tauri/src/cats/`: built-in cats, store, migration, checks, patches, the schema guide, tests
- `src-tauri/src/agents/mcp/`: hook payloads, the dsh and OpenCode plugins, tools and their schema, JSON-RPC, the HTTP server, tests
- `src/menu/style/`: one file per part of the menu; `style.css` only imports them
- `src/menu/side/`: one file per part of the side menu. `menuMain.ts` wires them, `load.ts` loads the state, `state.ts` holds what they share, `save.ts` the saves
- `src/menu/customize*.ts`: markup, look (previews, saves, undo) and controls on their own; `createColorPicker` in smaller functions

**Checked.** The built CSS is byte for byte the same. The Rust tests and the Clippy counts did not change. For the menu, a script worked every control in 7 set-ups (macOS, 12-hour clock, Windows with and without admin rights, browser preview, stored settings) on the old and the new build and compared the calls and the page after each of 1816 steps: the only difference is the order of two class names on a skin waiting for its delete to be confirmed

**Left.** `agents/mcp/hook_payload.rs` is about 650 lines, nearly all one function, and `http_conn.rs` is one function of about 330 lines; `execute_tool` has about 250 and `sanitize_and_validate_cat` about 220. Cutting those changes how the code works, not only where it is. Not touched: the other files over 800 lines (`input/hook.rs`, `lib.rs`, `input/privacy.rs`, `config.rs`, `main.ts`, parts of `window/`)

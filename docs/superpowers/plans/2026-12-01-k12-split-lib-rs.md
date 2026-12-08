# K12a: Split `src-tauri/src/lib.rs` Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Cut `src-tauri/src/lib.rs` (8,430 lines) down to about 2,900 by moving seven self-contained blocks into their own modules, with no behaviour change.

**Architecture:** Each block moves verbatim into a new file under `src-tauri/src/`. The new file starts with `use super::*;`, and `lib.rs` declares `mod <name>;` plus `use <name>::*;`. Code on both sides, including the existing `#[cfg(test)]` modules that call `super::<fn>`, keeps resolving every name unchanged. The only edits besides the cut are visibility prefixes (`pub(crate)`) and module paths for moved Tauri commands in `generate_handler!`.

**Tech Stack:** Rust 2021, Tauri 2, macOS and Windows targets (Windows is compile-checked only, with `scripts/check-windows`).

**Spec:** `docs/backlog.md`, row K12 ("`src-tauri/src/lib.rs` (8.5k lines, 41 commands, 215 platform `#[cfg]` lines) into per-feature and per-platform modules"). `src/catEngine.ts` and `src/main.ts` are separate follow-up plans (K12b, K12c).

## Global Constraints

- No behaviour change: no logic, signature, constant or comment edits inside moved code. Allowed edits: the cut itself, `pub(crate)` / `pub` prefixes, `use` lines, module paths in `generate_handler!`.
- Moved text keeps CRLF line endings (`lib.rs` is CRLF; new files are CRLF too). Do not run `cargo fmt` (the crate is not fmt-clean, K0.2).
- Identify blocks by item names, not line numbers (lines drift after each move). A block runs from the doc comments and attributes above its first item to the closing brace of its last item.
- Warning baselines at `117c4d0` (count lines starting with `warning`), none may rise: `cargo clippy` macOS **117**, `cargo clippy --tests` macOS **130**, Windows `cargo clippy --target x86_64-pc-windows-msvc` **73**, Windows `cargo clippy --tests --target x86_64-pc-windows-msvc` **84**, `cargo test --lib --no-run` **14**.
- Rust tests run only through `scripts/test-rust.sh` (never `cargo test`): **107 passed** at `117c4d0`.
- Windows clippy needs `PATH="$PWD/../scripts/check-windows:$PATH"` (run from `src-tauri/`).
- Commit messages: `K12: <subject>`, a few bullets, then the `Co-Authored-By` trailer. One commit per new module.

### The move recipe (every module)

1. Cut the block from `lib.rs`; paste into `src-tauri/src/<name>.rs` under a first line `use super::*;` and a blank line.
2. Run the move check now, before any other edit (later `lib.rs` edits would show up as extra removed lines).
3. Prefix `pub(crate) ` to each moved top-level `fn`, `struct`, `enum`, `static`, `const` and `type` that has no visibility yet (`impl` blocks and items inside them unchanged). Moved `#[tauri::command]` functions become `pub fn` / `pub async fn`.
4. In `lib.rs`, next to the existing `mod` lines: `mod <name>;` and `use <name>::*;` (copy the block's `#[cfg(...)]` onto both lines when the whole module is platform-only).
5. In `generate_handler![...]` in `run()`, write each moved command as `<name>::<command>`.
6. Run the checks below.

**Move check** (proves the cut is verbatim): save as `/tmp/k12_move_check.py`, run `python3 /tmp/k12_move_check.py <name>` from the repo root.

```python
import re, subprocess, sys
name = sys.argv[1]
diff = subprocess.run(["git", "diff", "-U0", "--", "src-tauri/src/lib.rs"],
                      capture_output=True, text=True).stdout.splitlines()
removed = [l[1:].rstrip("\r") for l in diff if l.startswith("-") and not l.startswith("---")]
new = [l.rstrip("\r") for l in open(f"src-tauri/src/{name}.rs", encoding="utf-8", newline="")
       .read().split("\n")][2:]                      # skip "use super::*;" and the blank line
print("removed", len(removed), "moved", len(new))
# Blank lines between cut blocks may differ; everything else must match line for line.
assert [l for l in removed if l] == [l for l in new if l], "moved text differs"
assert "\r\n" in open(f"src-tauri/src/{name}.rs", encoding="utf-8", newline="").read(), "not CRLF"
print("verbatim move OK")
```

(With two modules in one commit, `git add` the first module's files before cutting the second, so the check only sees the new cut.)

### The checks (every module)

```sh
cd src-tauri
cargo build
cargo clippy 2>&1 | grep -c '^warning'                                   # <= 117
cargo clippy --tests 2>&1 | grep -c '^warning'                           # <= 130
PATH="$PWD/../scripts/check-windows:$PATH" cargo clippy --target x86_64-pc-windows-msvc 2>&1 | grep -c '^warning'          # <= 73
PATH="$PWD/../scripts/check-windows:$PATH" cargo clippy --tests --target x86_64-pc-windows-msvc 2>&1 | grep -c '^warning'  # <= 84
../scripts/test-rust.sh 2>&1 | grep 'test result'                        # 107 passed
```

All five counts at or below baseline, no `error`, 107 passed.

## Review Focus

- **A static copied instead of moved** (e.g. `MACOS_NATIVE_DRAG_ACTIVE` in two files): drag state would split silently. The move check fails if the lines are not removed from `lib.rs`; also `rg -c '<STATIC_NAME>: ' src-tauri/src` must print one file per moved static.
- **A Windows-only item that only breaks on Windows**: covered by both Windows clippy runs (lib and `--tests`) in every module's checks; never skip them for a "macOS" module.
- **A Tauri command dropped from `generate_handler!`**: the frontend's `invoke` would reject at runtime with no compile error. Task 3 Step 8 checks the handler list still has the same number of entries as at `117c4d0` (42) and runs the app through drag, tap, menu and typing.
- **Glob-import shadowing**: a moved item named like a `lib.rs` import becomes ambiguous; the compiler reports it. Fix by fully qualifying the use site, never by renaming.
- **`use super::name` in test modules not seeing a glob import**: if Task 1's checks fail on this, change `use <name>::*;` to `pub(crate) use <name>::*;` in `lib.rs` for every module, and record that in this plan.

---

### Task 1: Window geometry and dragging (`geometry.rs`, `drag.rs`)

**Files:**
- Create: `src-tauri/src/geometry.rs`, `src-tauri/src/drag.rs`
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: nothing new.
- Produces: `geometry` and `drag` modules, glob-imported into `lib.rs`. Commands now registered as `drag::set_dragging`, `drag::set_peek_edge`, `drag::sync_peek_edge_after_drag`, `drag::start_pet_drag`.

- [ ] **Step 1: Move `geometry.rs`.** Block: from `const BASE_WIDTH` through `fn update_macos_window_visible_cache` (base sizes, `base_dimensions`, `window_dimensions`, `clamp_pet_drag_position`, all `macos_*` frame helpers, `compute_edge_peek_snap_pos`, `compute_anchored_resize_pos`, `resize_window_anchored_bottom_right`, `MacWindowGeomSnapshot`, `MacWindowGeomCache`, `macos_window_geom_cache`, `invalidate_macos_window_geom_cache`, `update_macos_window_visible_cache`). Apply the recipe.
- [ ] **Step 2: Move check + checks** for `geometry`. Expected: "verbatim move OK", counts at baseline, 107 passed. This step also proves the glob-import pattern works for the test modules (see Review Focus).
- [ ] **Step 3: Commit** `K12: Move window geometry out of lib.rs`.
- [ ] **Step 4: Move `drag.rs`.** Block: from `static WIN_NATIVE_DRAG_ACTIVE` through `async fn start_pet_drag` (both native drag loops and guards, `win_native_drag_handled_when_buttons_up`, `set_dragging`, `clear_peek_state`, `set_peek_edge`, `detect_corner_safe_peek_edge`, `finalize_peek_edge_for_app`, `sync_peek_edge_after_drag`, `start_pet_drag`). Apply the recipe, including the four `generate_handler!` paths.
- [ ] **Step 5: Move check + checks** for `drag`; also `rg -c 'MACOS_NATIVE_DRAG_ACTIVE: |WIN_NATIVE_DRAG_ACTIVE: ' src-tauri/src` lists only `drag.rs`.
- [ ] **Step 6: Commit** `K12: Move the native drag loops and peek-edge commands out of lib.rs`.

### Task 2: Hit testing and the side menu (`hit_test.rs`, `side_menu.rs`)

**Files:**
- Create: `src-tauri/src/hit_test.rs`, `src-tauri/src/side_menu.rs`
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: Task 1's modules through `use super::*;`.
- Produces: `hit_test` (with `start_hit_test_loop`, `is_over_interactive_silhouette`, `tail_picker_captures_cursor`, `banner_hit_ry_limit`, `macos_is_remote_desktop_app`, and the `tail_picker_hit_tests` test module moved with them) and `side_menu` modules. Commands registered as `side_menu::<name>` for every command in the block.

- [ ] **Step 1: Move `hit_test.rs`.** Block: from `fn is_over_interactive_silhouette` through `fn start_hit_test_loop` (includes `mod tail_picker_hit_tests`; its `use super::{...}` keeps working because the items sit beside it). Apply the recipe.
- [ ] **Step 2: Move check + checks** for `hit_test`.
- [ ] **Step 3: Commit** `K12: Move the click-through hit-test loop out of lib.rs`.
- [ ] **Step 4: Move `side_menu.rs`** in two cuts, pasted in order into one file: (a) from `const WEBVIEW_BROWSER_ARGS` through `fn schedule_side_menu_idle_destroy`; (b) from `const SIDE_MENU_LOGICAL_W` through `fn save_tail_picker_selection` (menu geometry, tray menu frame, context menu open/close, `PetRuntimeStatus`, `DisplayOption`, `DisplaySelectorState` and the menu commands). Apply the recipe; every `#[tauri::command]` in both cuts gets a `side_menu::` path.
- [ ] **Step 5: Move check + checks** for `side_menu` (the check script compares both cuts as one list, so paste (a) then (b) with nothing between them).
- [ ] **Step 6: Commit** `K12: Move the side menu and its commands out of lib.rs`.

### Task 3: Windows shell helpers, admin restart, startup; final run

**Files:**
- Create: `src-tauri/src/windows_zorder.rs` (`#[cfg(windows)]` module except the `any(windows, test)` items, see Step 1), `src-tauri/src/windows_admin.rs` (`#[cfg(windows)]`), `src-tauri/src/startup.rs`
- Modify: `src-tauri/src/lib.rs`, `docs/backlog.md`, `CLAUDE.md`

**Interfaces:**
- Consumes: Tasks 1–2 modules.
- Produces: `windows_zorder` (z-order guard, shell/flyout/screenshot classifiers, `win_*` window helpers, plus `mod windows_zorder_tests`), `windows_admin` (elevation, admin restart, startup handoff), `startup` (WebView2 runtime folder, job object, single-instance lock for Windows and Unix).

- [ ] **Step 1: Move `windows_zorder.rs`.** Block: from `fn win_get_window_long_ptr_w` through `fn win_gentle_reassert_topmost`, then the separate `mod windows_zorder_tests` block at the end of `lib.rs` appended after it. Several items are `#[cfg(any(windows, test))]` and run in macOS tests (`is_screenshot_overlay_window`, `should_issue_demote`, `WinZOrderGuardState`, ...): declare the module without a cfg in `lib.rs` (`mod windows_zorder; use windows_zorder::*;`) and keep every item's own cfg as it is.
- [ ] **Step 2: Move check + checks** for `windows_zorder` (the 107 tests include the `any(windows, test)` classifiers, so a missing glob import shows up here).
- [ ] **Step 3: Commit** `K12: Move the Windows z-order guard and shell helpers out of lib.rs`.
- [ ] **Step 4: Move `windows_admin.rs`.** Block: from `fn win_is_elevated` through `fn win_wait_for_previous_pid_if_requested`. All items are `#[cfg(windows)]`: module declared as `#[cfg(windows)] mod windows_admin; #[cfg(windows)] use windows_admin::*;`.
- [ ] **Step 5: Move `startup.rs`.** Block: from `fn win_elevated_webview2_user_data_folder` through `fn release_single_instance_lock` (mixed `windows` / `unix` cfgs; module declared without a cfg).
- [ ] **Step 6: Move check + checks** for each of `windows_admin` and `startup` (stage the first before cutting the second).
- [ ] **Step 7: Commit** `K12: Move admin restart and single-instance startup out of lib.rs`.
- [ ] **Step 8: Command count.** Count the entries in `generate_handler![...]` now and at `117c4d0`; they match:
  `for r in 117c4d0 HEAD; do git show ${r}:src-tauri/src/lib.rs | python3 -c "import sys,re; b=sys.stdin.read().split('generate_handler![')[1].split(']')[0]; print(len([x for x in re.split(r'[,\s]+', b) if re.match(r'^[a-z_:]+$', x)]))"; done`
  (commit first, or compare against the working file). `wc -l src-tauri/src/lib.rs` is about 2,900.
- [ ] **Step 9: Release smoke run.** `npx tauri build --bundles app`, launch with `HOME=/tmp/kurocat-run-home` (see `CLAUDE.md`), TextEdit frontmost. With `scripts/synth.py`: a 100 pt drag moves the window exactly 100 pt (`swift scripts/windows.swift KuroCat`), a tap leaves TextEdit frontmost, a right click opens the menu (a layer-8 window appears), `type "hello" --front TextEdit` shows key bubbles in a `screencapture`.
- [ ] **Step 10: Docs.** `docs/backlog.md` K12 row: lib.rs part done, list the new modules, K12b/K12c (catEngine.ts, main.ts) still to plan. `CLAUDE.md` warning baselines: replace the `a08d239` numbers with the five counts from the final checks and the commit they were taken at.
- [ ] **Step 11: Commit** `K12: Record the lib.rs split in the backlog and baselines`.

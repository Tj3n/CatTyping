# Handoff: finish the 3D parity work (K33 polish, final checks)

You take over the last part of the 3D parity work in `/Users/vutien/Documents/kurocat-fork`, branch `3d-parity`. The features are built and committed; what is left is K33 polish, the final checks, a whole-branch review and a build for the user to try.

Report to the user in Vietnamese, tersely. Code, commits and files stay in English. The user's own CLAUDE.md rules apply (no worktree without asking, commit locally only, never push, no outward posts).

## Read first

1. `CLAUDE.md` (project): build, checks, running the app, CRLF files, commit format.
2. `docs/backlog.md`: rows K30, K31, K32 (deferred), K33, K35.
3. The spec: `docs/superpowers/specs/2026-12-03-3d-parity-design.html` (approved; `innerEarColor` was added later at the user's request).
4. The plan: `docs/superpowers/plans/2026-12-03-3d-parity.md`.
5. The ledger and task reports (git-ignored): `.superpowers/sdd/2026-12-03-3d-parity/progress.md`, `task-<n>-report.md`. `task-7-report.md` has every K33 number worth tuning.

## Where things stand

| Commit | What |
|---|---|
| `b2fd00a` | Spec and plan |
| `2b461e3` | K30: one tail rule for both cats (`tailTakesKey` in `src/tailKeyTypes.ts`), smart and off only, the tail picker removed |
| `d535ea8` | K30: the 3D tail presses keys (`RIGHT_PAW_CODES`, `pressTail`, reach pose) |
| `6900b38` | K31: shared `Annoyance` (`src/annoyance.ts`); the 3D cat gets cross (ears out, head down, tail lash) |
| `4d4336b` | K35: MCP `renderer`, `coat3d`, `coat3dColors` (7 colour fields per model coat) |
| `bd13d74` | K35: tweaks and the skin's arm, paw and accent reach the 3D cat |
| `8383327` | K33: 3D faces for cross, boop, dizzy and chin |

Checked so far: `npm run build`; all node tests (111 pass); `scripts/test-rust.sh` (138 pass); clippy at the baseline after every Rust change (macOS 110 / Windows 66, `--tests` 124 / 77, `cargo test --lib --no-run` 14). App checks with screenshots in `/tmp/k30shots`, `/tmp/k31shots`, `/tmp/k35shots`, `/tmp/k33shots` (may be gone after a reboot).

## What is left

1. **K33 polish**, in `src/cat3d/catModel3d.js` and `src/cat3d/cat3dEngine.ts`:
   - A boop (and dizzy, chin) does not interrupt an idle act that is already playing: during a lick the eyes stay shut and the boop face is hidden. In 2D a boop ends the idle act. Clear the running act when one of these moods starts. Add a test where the adapter's demos can show it, else a static check.
   - The cross vein lands on the left ear when the ears go out. Move it to the upper side of the head like the 2D vein (`drawCatAliveFx` in `src/catDrawCat.ts`); the offset is in `placeOverlay(veinEl, …)`.
   - The menu's emotion buttons (Interact tab: Angry, Boop, Hearts, Dizzy) did not fire when clicked with `agent-desktop`, while MCP `trigger_action` works. Find out whether the buttons work for a real click and with the ⌥⇧1–6 hotkeys in 3D (ask the user to click if no tool can). Fix only if it is a real bug.
   - Show the user screenshots of each mood and tune with them (numbers in `task-7-report.md`).
2. **Handoff gate**, once, after the polish: `npm run build`; `node --test` on every `scripts/test-*.mjs`; `scripts/test-rust.sh`; in `src-tauri`, `cargo build && cargo clippy`, the Windows clippy (see CLAUDE.md), `cargo clippy --tests` for both targets and `cargo test --lib --no-run`, each against the baselines above.
3. **Whole-branch review** of `2f21e50..HEAD`: read the diff yourself and rule on it (the user prefers in-session review; a reviewer subagent only for a narrow risky question).
4. **A build for the user**: offer a signed DMG (`APPLE_SIGNING_IDENTITY="<personal-team Apple Development identity>" npx tauri build --bundles dmg`, identity from `security find-identity -v -p codesigning`, not the VSee Lab one).
5. Update the K33 row in `docs/backlog.md` when done.

## How to test in the app

- Build and launch with the throwaway HOME (never the real one):
  ```sh
  npx tauri build --bundles app
  HOME=/tmp/kurocat-run-home src-tauri/target/release/bundle/macos/CatTyping.app/Contents/MacOS/CatTyping &
  ```
  Its settings file: `/tmp/kurocat-run-home/Library/Application Support/com.tienvu.cat/settings.json` (now `renderer: "3d"`, `coat3d: "orange"`, MCP on). The built-in black skin there was patched (`armColor #c84a4a`, `pawColor #f4d24a`) while testing `patch_cat`; reset it if it confuses a screenshot.
- MCP on `http://127.0.0.1:27420/mcp` (JSON-RPC, no auth):
  ```sh
  curl -s -X POST http://127.0.0.1:27420/mcp -H 'Content-Type: application/json' \
    -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"trigger_action","arguments":{"action":"boop"}}}'
  ```
  `trigger_action` takes happy, pet, angry, boop, chin, dizzy, curious, sleep, wake, tail_pat. `update_settings` takes `renderer`, `coat3d`, `coat3dColors`.
- Window bounds: `swift scripts/windows.swift CatTyping` (it was `x=1466 y=391 w=420 h=440`). Screenshots: `screencapture -x -R 1466,391,420,440 out.png` (`agent-desktop screenshot` comes out white). `montage` (ImageMagick) makes grids.
- Synthetic input: `python3 scripts/synth.py hold j 4 --front TextEdit`, `type "..." --front TextEdit --cps 8 --seconds 5`, `click X Y right` (right-click the cat opens the side menu; `agent-desktop snapshot --app CatTyping -i --compact` lists its controls).

## Rules that bit before

- Never run `cargo test` directly; use `scripts/test-rust.sh`.
- CRLF files stay CRLF (list in CLAUDE.md); check with `file`.
- Do not `cargo fmt`; do not add warnings.
- Commit subjects `K33: …`, a few bullets, then `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- K32 (3D collar) is deferred by the user; do not start it.

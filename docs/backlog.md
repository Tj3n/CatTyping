# Fork backlog

This repo is a fork of [qianyiai/KuroCat](https://github.com/qianyiai/KuroCat) (MIT, reviewed at commit `00255eb`, Tauri v2, procedural cat). Decided 2026-12-01: instead of growing our own spike `/Users/vutien/Documents/cat-typing`, we build on this fork, bring cat-typing's stronger parts into it and clean it up. Reasons: KuroCat already has almost every feature on our list plus skins, sounds, settings and the AI-agent companion; what it lacks is engineering quality, macOS window behaviour, efficiency and security, which is where cat-typing is ahead.

Paths without a prefix are relative to this repo. Paths under `/Users/vutien/Documents/cat-typing/` point at the cat-typing code to port. The feature list from the promo clip (#1–#17) stays in `/Users/vutien/Documents/cat-typing/docs/backlog.md`; KuroCat already has #1–10 and #12–17, and #11 (left-handed) is missing in both (K15).

Licensing rules for the fork: keep KuroCat's MIT notice (`Copyright (c) 2026 KuroCat Contributors`) in `THIRD_PARTY_NOTICES.md` and the About screen; do not use the KuroCat name, logo or icons; verify or replace assets without a stated source (`src/assets/audio/*.mp3`). The unsourced Handover art (KP5) and the third-party BigFish sprites (KP4) are already gone, so no other notice is needed.

Scope decided 2026-12-01: **macOS + Windows 10/11, 2D engine only.** Kept: MCP AI Studio, AI-agent companion, petting/grooming, gamepad + game detection, typing sounds, key bubbles, password privacy, keyboard layouts, 2D skins, tray/menu, settings. Removed: KP1–KP6.

## Current state (2026-12-01)

- Branch `main`, local commits only. Remotes: `upstream` = qianyiai/KuroCat, no `origin`. Product name and GitHub account are still undecided, so nothing is renamed yet (K0.1).
- Done: KP1–KP6 (removals), K6 (measuring tools, first numbers in `docs/perf.md`), K1 (non-activating panel), K3 (listen-only event tap), K5 (move coalescing), K2 (still while calm), and launch-at-login and the MCP server made opt-in (`2110380`, a first step towards K8–K9).
- The release build runs on the Mac mini: 2D cat, key bubbles, tray icon opens the webview menu. Checked by hand with `scripts/synth.py` on macOS: dragging, tapping and the right-click menu, all with another app frontmost. Not yet checked: several displays, full-screen Spaces, Windows.
- Measured (release, 20 s samples): idle 7.7 % CPU with about 490 wakeups/s, pointer 21.9 %, typing 21.1 %, about 100 MB. cat-typing idles at 2.4 %, so K2 and K4 are the clear wins.
- Known breakage: `npm run build:web` (the `website/` imports the removed 3D engine); left for K0.1.
- How to build, test, run and measure: `CLAUDE.md`.
- `/Users/vutien/Documents/cat-typing` now holds source only (build folders deleted 2026-12-01; `pnpm install` and a Tauri build bring them back). It has no commits and no remote. Keep it until K1–K5 and K7 are ported and #1–17 are no longer needed, then the user plans to delete it.

## Order of work

Updated 2026-12-01: the user moved K0 and K8–K9 to the end.

1. ~~**KP**~~ — remove what we don't keep. Done.
2. **K1, K4, K3, K5** — the ports that delete KuroCat code (drag/first-click workarounds, the 780-line hit-test loop) go *before* splitting files, so we don't refactor code that is about to be deleted.
3. **K12–K14** — split the monoliths, panic safety, one source of truth for skins.
4. **K2 + K7** — render-sleep and WKWebView tuning, measured before/after with the K6 tools (`docs/perf.md`).
5. **K15** — left-handed mode, whenever the UI work allows.
6. **K11** — Developer ID signing + notarization, at release time.
7. **Last: K0 + K8–K9** — rename, CI and notices, the unmodified-fork baseline, then secure the MCP/hook server and make agent hooks opt-in. Until K0.2 exists, run the checks listed in `CLAUDE.md` by hand.

## K0 — Fork setup (deferred to the end)

| # | Item | Status | Notes |
|---|---|---|---|
| K0.1 | Fork, rename (name, bundle id, icons, tray, links), record the upstream commit | missing | Decide how often to pull upstream; the history is one squashed commit, so diffs are the only provenance. `website/` (marketing site with tracking; its `build:web` no longer builds) and the KuroCat-branded media in `docs/` (~20 MB) go or get replaced |
| K0.2 | PR CI: `cargo test`, `cargo clippy -D warnings`, `cargo fmt --check`, `tsc`, plus `scripts/test-cat2d-math.mjs` | missing | Upstream only runs tests in the tag-triggered `.github/workflows/release.yml`. CI targets: macOS + Windows only. The crate is not `cargo fmt` clean (320 diffs), so the fmt gate needs one formatting-only commit first. The Rust tests must run with an isolated `HOME` (see `CLAUDE.md`) |
| K0.3 | `THIRD_PARTY_NOTICES.md` + About screen credits | missing | See the licensing rules above |
| K0.4 | Baseline numbers for the unmodified fork | missing | Build `00255eb` from `git archive` into a temp folder (no worktree) and run the `docs/perf.md` recipe. It still has the updater, so it calls the network |

## KP — Remove (decided 2026-12-01)

| # | Remove | Status | What went |
|---|---|---|---|
| KP1 | Android, Linux (incl. Kylin, LoongArch), Windows 7 | done (local, 6329f2c) | `android/`, `src-kylin/`, their vite configs and scripts; every Linux `#[cfg]` path (X11/XRecord, Wayland/evdev, AT-SPI2, cairo input region, GTK); `gtk`/`webkit2gtk`; the Win7 UpdateLayeredWindow presenter, the `win7`/`kylin-v10` features and the bundled WebView2 lookup; the Linux/Kylin/LoongArch `release.yml` jobs |
| KP2 | OBS overlay | done (local, d6d9a20) | `obs.rs` (server on 127.0.0.1:27421), `obs.html`, `src/obsMain.ts`, the OBS settings and menu card, the whale `.glb` loader |
| KP3 | Auto-updater | done (local, e0cb81e) | `updater.rs`, the update toast and menu items, `Win32_Networking_WinHttp`. Updates are manual downloads until a signed Tauri updater is added (replaces K10) |
| KP4 | BigFish (whale-girl) skin | done (local, 5490447) | `src/dafeiyuRenderer.ts`, `src/assets/dafeiyu/`, every `dafeiyu` branch |
| KP5 | 3D engine, incl. the "Lao Wu Shift Change" (Handover) animation | done (local, 12c8a3b) | `catEngine3d.ts`, `furShader3d.ts`, `keyboard3d.ts`, `catNameTag3d.ts`, `siameseHandover.ts`, `handoverStage.ts`, `handoverLite/`, `handover_stage.rs`, the `renderMode`/`laoWuHandover` settings, `three` and `@types/three` |
| KP6 | Cat treats (feeding) | done (local, a5ce93d) | `treatTypes.ts`, the 2D treat engine and `'treat'` paw mode, the treat HUD, menu card and sounds, `treatFlavor`/`treatFedCount` and the three treat commands |

Decisions taken while removing (2026-12-01):

- KP1 also removed the native tray menu (only Win7 and Linux used it; macOS and Windows 10/11 always open the webview menu) and four macOS permission helpers that only that menu reached.
- KP2 also removed the "KuroCat Live" chroma-key capture window: it rendered `obs.html?live=1`.
- KP4 kept the DeepSeek Harness (`dsh`) bridge plugin in `src-tauri/src/mcp.rs`: it is the generic agent-companion integration, not part of the skin.
- KP5 found no 3D-only skin fields: the 2D engine uses every `CatSkinConfig` field.
- `website/src/main.ts` still imports `src/catEngine3d.ts`, so `npm run build:web` no longer builds; `website/` is left for K0.1.

## K1–K7 — Bring over from cat-typing

| # | Item | Status | Problem in KuroCat | What to bring from cat-typing | Effort |
|---|---|---|---|---|---|
| K1 | Non-activating NSPanel on macOS | done (local) | Tapping the cat made KuroCat the active app, taking focus from the app being typed in; a CoreGraphics first-click fallback in the hit-test loop worked around the swallowed first click | `make_pet_panel` in `src-tauri/src/macos_window.rs` (tauri-nspanel 2.1: can't become key or main, `nonactivating_panel`, `hides_on_deactivate(false)` because the menu window activates the app), `acceptFirstMouse`, `activate_ignoring_other_apps(false)`; the macOS fallback is deleted. `run_macos_native_drag` stays: JS starts the drag after its 6 px / 320 ms tap-vs-drag wait, too late for `performWindowDragWithEvent:`, and the loop drives the live edge-peek preview. Level and collection behaviour stay KuroCat's own | medium |
| K2 | Render nothing while idle | done (local) | The loop never stopped while visible: about 15 fps awake-idle and 10 fps asleep, for continuous breathing, tail sway and floating Zzz | Decided 2026-12-01: a calm cat is still between short bursts. In the idle and sleep tiers (no Zzz on screen) `renderFrame` draws one frame and waits for `msUntilScheduledChange` (next blink, fidget, yawn, doze, falling asleep or Zzz puff; 10 s cap); `elapsed` follows real time so blinks keep their schedule; one Zzz every 6 s instead of 1.35 s. Breathing, tail sway and the headset glow freeze between bursts. Measured asleep idle 7.0 → 3.6 % total CPU, memory 97 → 78 MB; awake idle right after input 9.9 → 9.2 % (fidgets still animate). The ~3–5 % that remains with nothing drawn is not explained yet (`docs/perf.md`) | medium |
| K3 | Listen-only CGEventTap | done (local) | Preferred an active HID-level tap when Accessibility was granted; a stalled active tap can freeze system input | The tap is always listen-only (HID, then session). With Accessibility but no Input Monitoring a listen-only tap gets no keys, so `TAP_HAS_KEYBOARD` now follows the Input Monitoring grant and keys come from the AppKit monitor; otherwise the stall watchdog would rebuild the tap every 30 s. Checked with `CGGetEventTapList`: one listen-only HID tap, same tap ID through 35 s of typing. The Accessibility-only case was not run (needs changing TCC grants) | small |
| K4 | Event-driven click-through hit testing | missing | Measured after K1: the loop costs about 40 of ~460 idle wakeups/s and 0.3 % CPU (`docs/perf.md`), so this is mostly clean-up. `start_hit_test_loop` (`src-tauri/src/lib.rs:5555-6337`, about 780 lines) polls the cursor every 25 ms (120 ms idle) against hand-made ellipses (`is_over_interactive_silhouette`, `lib.rs:5413`). The app process wakes about 430–490 times a second while idle | Hit-test on the mouse-move events the hook already sends (`updatePassThrough` in `/Users/vutien/Documents/cat-typing/src/main.ts`); for canvas use `isPointInPath` or an alpha sample | medium–large |
| K5 | Mouse-move coalescing with a trailing edge | done (local) | Fixed 33/50 ms throttle with ≤1 px jitter drop, and no trailing edge: the point where the pointer stopped was dropped | `MoveCoalescer` in `src-tauri/src/input_hook.rs` with two unit tests: first move at once, newest held back and delivered when the gap ends (the dispatcher's `recv_timeout` waits until then), same gaps and jitter filter. Measured: pointer and post-move idle cost unchanged within noise | small |
| K6 | Benchmark and device-test tooling | done (local, 3a55bf5) | — | `scripts/bench.py`, `scripts/synth.py`, `scripts/windows.swift`; recipe and first numbers in `docs/perf.md`. The unmodified-fork baseline moved to K0.4 | small |
| K7 | WKWebView cost findings applied to the 2D engine | missing | Not measured per technique | "Findings" in `/Users/vutien/Documents/cat-typing/README.md`: a full canvas redraw costs ~6 ms CPU; give overlays their own compositing layer; no per-element `will-change` for short-lived elements; keep high-frequency small changes cheap | ongoing |

## K8+ — Clean-up and hardening before any release

| # | Item | Status | Notes |
|---|---|---|---|
| K8 | Replace the localhost MCP/hook server with CLI + local socket (deferred to the end) | missing | `start_http_mcp_server` (`src-tauri/src/mcp.rs:2472`) always binds 127.0.0.1:27420 with no token; header checks at `mcp.rs:51-135`. Since `2110380` it refuses every request until `mcpEnabled` is turned on (off by default), which also gates the agent companion. Target: hooks call `<app> notify --status …`, MCP clients spawn `<app> --mcp`; both forward to the running app over a Unix socket / single-instance channel. Minimum fallback: a per-session token like the one in the deleted OBS server (`git show 00255eb:src-tauri/src/obs.rs`, lines 54-110) |
| K9 | AI-agent hooks only on explicit opt-in (deferred to the end) | missing | Hooks are installed by the user's own AI agent from instructions the menu copies (`copy-hooks`). But every launch runs `repair_legacy_companion_hooks_on_startup` (`src-tauri/src/companion_hooks.rs:706`, spawned in `lib.rs`), which rewrites KuroCat entries it finds in `~/.gemini`, `~/.cursor` and `~/.copilot` hook files. Make that opt-in and show what is written |
| K10 | Signed updates | dropped | The updater is removed (KP3). It trusted a SHA-256 from the same JSON with no signature and swapped the .app via `/bin/sh`; if updates come back, use Tauri's signed updater |
| K11 | Developer ID signing + notarization on macOS | missing | `scripts/macos-codesign.sh:166-173` signs with a self-signed identity or ad hoc |
| K12 | Split the monoliths | done (local) | `src-tauri/src/lib.rs` was 8.4k lines with 41 commands | Plan `docs/superpowers/plans/2026-12-01-k12-split-lib-rs.md`: seven blocks moved verbatim into `geometry.rs`, `drag.rs`, `hit_test.rs`, `side_menu.rs`, `windows_zorder.rs`, `windows_admin.rs` and `startup.rs`, glob-imported back into `lib.rs` (now 2.9k lines, about 1.25k of them tests). K12b (plan `docs/superpowers/plans/2026-12-01-k12b-split-catengine.md`): the 33 drawing methods moved into `catDrawCat.ts`, `catDrawDesk.ts`, `catDrawPaws.ts` and `catDrawCustom.ts` as functions with `this: KuroCatEngine`, declared in the class and attached with `Object.assign`; shared types and color helpers in `catEngineShared.ts`; `catEngine.ts` 8,972 → 4,258 lines. K12c (plan `docs/superpowers/plans/2026-12-01-k12c-split-main-ts.md`): `updateToast.ts`, `agentBubbleLayout.ts`, `tailPicker.ts` and `inlineMenu.ts` moved out with the state only they write; other `main.ts` state is read through live ES imports and written through `setSettings` / `setLastPadPoints`; `main.ts` 2,769 → 1,869 lines. Left: `bootstrap` in `main.ts` (about 1,380 lines of closures) needs its closures turned into functions before it can be split | large |
| K13 | Panic safety | done (local) | The raw counts (162 `unwrap()`, 61 `expect(`, 61 `lock().unwrap()`) overstated it: almost all are in tests, and with `panic = "abort"` a mutex can never be poisoned, so `lock().unwrap()` cannot fail. A read-only audit of production code found no panic reachable from HID reports, the MCP server, hook files, settings.json or FFI lengths. Fixed: `Instant::now() - Duration::from_secs(n)` (16 sites) panics on Windows within n s of boot, now `instant_ago`. Added `panic_log.rs`: a hook that appends version, thread, location and message to `crash.log` in the app data folder before the abort (64 KB cap). Kept `panic = "abort"`. Not proven: `gamepad.rs` holds `RAW_STATE.borrow_mut()` across `RegisterRawInputDevices`, safe only if Windows posts (not sends) `WM_INPUT_DEVICE_CHANGE`; `unsafe` blocks not audited for memory safety |
| K14 | One source of truth for skins | done (local) | Looked like three copies | Already one in the app: `builtin_cats` (`src-tauri/src/cats.rs`) holds the six full skins and the menu and pet get them through `get_cats`. `DEFAULT_BUILTIN_CATS` (`src/catSkins.ts`) is a two-entry placeholder for the moment before `get_cats` answers and for the browser preview of the menu; its preview list read a third entry that does not exist, now removed. `website/src/builtinCats.ts` goes with K0.1 | small |
| K15 | Left-handed mode | missing | Missing in both apps (#11 in `/Users/vutien/Documents/cat-typing/docs/backlog.md`) |
| K16 | Drag starts ~7 pt behind the cursor | done on macOS (local) | `run_macos_native_drag` took the cursor position when JS called `start_pet_drag`, after its 6 px tap-vs-drag wait, so a 100 pt drag moved the window 93 pt | JS passes the mouse-down `screenX`/`screenY` as `anchorX`/`anchorY`; macOS uses it as the drag start (ignored if over 64 pt from the cursor). Checked: 100 pt drags left and up move the window exactly 100 pt. Windows still starts from the cursor: `run_windows_native_drag` works in physical pixels and needs a Windows machine to check | small |

Line numbers are as of commit `3a55bf5` and drift as code changes.

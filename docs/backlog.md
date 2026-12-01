# Fork backlog

This repo is a fork of [qianyiai/KuroCat](https://github.com/qianyiai/KuroCat) (MIT, reviewed at commit `00255eb`, Tauri v2 + three.js, procedural 2D/3D cat). Decided 2026-12-01: instead of growing our own spike `/Users/vutien/Documents/cat-typing`, we build on this fork, bring cat-typing's stronger parts into it and clean it up. Reasons: KuroCat already has almost every feature on our list plus Windows/Linux/Android, skins, sounds, settings and the AI-agent companion; what it lacks is engineering quality, macOS window behaviour, efficiency and security, which is where cat-typing is ahead.

Paths without a prefix are relative to this repo. Paths under `/Users/vutien/Documents/cat-typing/` point at the cat-typing code to port. The feature list from the promo clip (#1–#17) stays in `/Users/vutien/Documents/cat-typing/docs/backlog.md`; KuroCat already has #1–10 and #12–17, and #11 (left-handed) is missing in both (K15).

Licensing rules for the fork: keep KuroCat's MIT notice (`Copyright (c) 2026 KuroCat Contributors`) in `THIRD_PARTY_NOTICES.md` and the About screen; do not use the KuroCat name, logo or icons; verify or replace assets without a stated source (`src/assets/audio/*.mp3`; the unsourced Handover art goes with KP5). The BigFish sprites (third-party MIT, PC2005-cloud/dsh-pet) are removed (KP4), so no other notice is needed.

Scope decided 2026-12-01: **macOS + Windows 10/11, 2D engine only.** Kept: MCP AI Studio, AI-agent companion, petting/grooming, gamepad + game detection. Removed: see KP1–KP6.

## Order of work

1. **K0 + K6** — fork, CI, bring the measuring tools over, record baseline CPU and a feature checklist of the unmodified fork. The safety net comes first.
2. **KP** — remove what we don't keep (code, assets, config, Tauri commands, CI jobs). Everything later gets smaller; never refactor or harden code that is about to go.
3. **K8–K9** — secure what stays network/config-facing (MCP server → CLI + local socket, opt-in agent hooks).
4. **K1, K4, K3, K5** — the ports that delete KuroCat code (drag/first-click workarounds, the 1041-line hit-test loop) go *before* splitting files, so we don't refactor code that is about to be deleted.
5. **K12–K14** — split the monoliths, panic safety, one source of truth for skins.
6. **K2 + K7** — render-sleep and WKWebView tuning, measured before/after with K6.
7. **K11** — Developer ID signing + notarization, at release time.

## K0 — Fork setup

| # | Item | Status | Notes |
|---|---|---|---|
| K0.1 | Fork, rename (name, bundle id, icons, tray, links), record the upstream commit | missing | Decide how often to pull upstream; the history is one squashed commit, so diffs are the only provenance. `website/` (marketing site with tracking) and the KuroCat-branded media in `docs/` (~20 MB) go or get replaced |
| K0.2 | PR CI: `cargo test`, `cargo clippy -D warnings`, `cargo fmt --check`, `tsc`, plus the node test | missing | Upstream only runs tests in the tag-triggered `.github/workflows/release.yml`; `scripts/test-cat2d-math.mjs` is not wired in (`test-handover-compat.mjs` went with KP5). CI targets: macOS + Windows only. Upstream is not `cargo fmt` clean (~390 diffs), so the fmt gate needs one formatting commit first |
| K0.3 | `THIRD_PARTY_NOTICES.md` + About screen credits | missing | See the licensing rules above |

## KP — Remove (decided 2026-12-01)

| # | Remove | Status | What goes |
|---|---|---|---|
| KP1 | Android, Linux (incl. Kylin, LoongArch), Windows 7 | done (local, 6329f2c) | `android/`, `src/androidEntry.ts`, `android-web.html`, `vite.android.config.ts`; `src-kylin/`, `vite.linux.config.ts`, Linux `#[cfg]` code (X11/XRecord, Wayland/evdev in `src-tauri/src/input_hook.rs:4257-6204`, cairo input region, AT-SPI2 in `src-tauri/src/privacy.rs`), `gtk`/`webkit2gtk` deps; Win7 portable/WebView2-109 packaging; the matching `.github/workflows/release.yml` jobs |
| KP2 | OBS overlay | done (local, d6d9a20) | `src-tauri/src/obs.rs` (server on 127.0.0.1:27421), `obs.html`, `src/obsMain.ts`, menu items, the OBS-only mode and the whale `.glb` loader |
| KP3 | Auto-updater | done (local, e0cb81e) | `src-tauri/src/updater.rs`, update UI/menu, WinHTTP/curl update paths. Updates are manual downloads until a signed Tauri updater is added (replaces K10) |
| KP4 | BigFish (whale-girl) skin | done (local, 5490447) | `src/dafeiyuRenderer.ts`, `src/assets/dafeiyu/`, its skin entries, the `dsh` plugin pieces that exist only for it (`src-tauri/src/mcp.rs:1001`; check coupling with the agent companion first) |
| KP5 | 3D engine, incl. the "Lao Wu Shift Change" (Handover) animation | done (local, 12c8a3b) | `src/catEngine3d.ts`, `src/furShader3d.ts`, `src/keyboard3d.ts`, `src/catNameTag3d.ts`, the 2D/3D switch and its settings, `three`/`three-webgl1`/`@types/three` deps. Handover is 3D-only (75 references in `src/catEngine3d.ts`, none in `src/catEngine.ts`): `src/siameseHandover.ts`, `src/handoverStage.ts`, `src/handoverLite/` incl. `art/` (59 files, 1.3 MB, no stated source), the `laoWuHandover` setting / `sw-switch-animation` toggle, `begin_handover_stage`/`end_handover_stage` commands, `scripts/test-handover-compat.mjs`. Skin data stays (it drives the 2D engine too); drop 3D-only skin fields |
| KP6 | Cat treats (feeding) | done (local, a5ce93d) | `src/treatTypes.ts`; treat state, flavours, pointer squeeze, auto-demo, hearts and the `'treat'` paw mode in `src/catEngine.ts` (~280 mentions); `src/main.ts` (~160), `src/menuMain.ts`, `menu.html`, `index.html`, `src/audio.ts`, CSS; Rust `src-tauri/src/config.rs`, `lib.rs`, `tray.rs`, `input_hook.rs`; strings in all 9 `locales/*.json`. The treat references in `src/handoverLite/` go with KP5, so do KP5 first. Some grep hits may be the word "treated" |

Decisions taken while removing (2026-12-01):

- KP1 also removed the native tray menu (only Win7 and Linux used it; macOS and Windows 10/11 always open the webview menu) and four macOS permission helpers that only that menu reached.
- KP2 also removed the "KuroCat Live" chroma-key capture window: it rendered `obs.html?live=1`.
- KP4 kept the DeepSeek Harness (`dsh`) bridge plugin in `src-tauri/src/mcp.rs`: it is the generic agent-companion integration, not part of the skin.
- KP5 found no 3D-only skin fields: the 2D engine uses every `CatSkinConfig` field.
- `website/src/main.ts` still imports `src/catEngine3d.ts`, so `npm run build:web` no longer builds; `website/` is left for K0.1.

## K1–K7 — Bring over from cat-typing

| # | Item | Status | Problem in KuroCat | What to bring from cat-typing | Effort |
|---|---|---|---|---|---|
| K1 | Non-activating NSPanel on macOS | missing | `set_focusable(false)` plus CoreGraphics polling to work around the swallowed first click and to re-implement dragging (`src-tauri/src/lib.rs:7567+`, `run_macos_native_drag` at `src-tauri/src/lib.rs:3192`) | `panel` module in `/Users/vutien/Documents/cat-typing/src-tauri/src/lib.rs` (tauri-nspanel 2.1, `nonactivating_panel`, collection behaviour); then delete the workarounds | medium |
| K2 | Render nothing while idle | missing | The loop never stops while visible: 10–18 fps when idle, ~10 fps in deep sleep (`src/catEngine.ts:224-232`, `2433-2456`; `src/catEngine3d.ts:3053-3166`) | The `riveWake(ms)` pattern in `/Users/vutien/Documents/cat-typing/src/main.ts`: render only for the length of the change being shown, then stop; schedule blinks/idle vignettes as short wakes | medium (their "busy" test is a ~25-term OR) |
| K3 | Listen-only CGEventTap | missing | Active (default) HID-level tap when Accessibility is granted; a stalled tap can freeze system input (`src-tauri/src/input_hook.rs:4048-4062`) | `/Users/vutien/Documents/cat-typing/src-tauri/src/input.rs` (listen-only taps on a CFRunLoop thread, separate mouse/key taps). First re-check their macOS 15/26 note at `src-tauri/src/input_hook.rs:4043` | small |
| K4 | Event-driven click-through hit testing | missing | `start_hit_test_loop` is a 1041-line function polling the cursor every 25 ms (120 ms idle) against hand-made ellipses (`src-tauri/src/lib.rs:6647`, `6466-6510`) | Hit-test on the mouse-move events the hook already sends (`updatePassThrough` in `/Users/vutien/Documents/cat-typing/src/main.ts`); for canvas use `isPointInPath` or an alpha sample | medium–large |
| K5 | Mouse-move coalescing with a trailing edge | missing | Fixed 33/50 ms throttle with ≤1 px jitter drop (`src-tauri/src/input_hook.rs:1125-1145`) | `coalesce()` + its tests in `/Users/vutien/Documents/cat-typing/src-tauri/src/input.rs`: first move at once, newest per frame, final position always delivered, no wakeups while still | small |
| K6 | Benchmark and device-test tooling | done (local): tools in `scripts/`, first numbers in `docs/perf.md`; unmodified-fork baseline not measured | No way to measure the "eco"/30 fps claims | `/Users/vutien/Documents/cat-typing/scripts/bench.py` (CPU, wakeups, footprint incl. WebKit helpers), `/Users/vutien/Documents/cat-typing/scripts/synth.py` (guarded synthetic input), `/Users/vutien/Documents/cat-typing/scripts/windows.swift`, the device-test brief format | small |
| K7 | WKWebView cost findings applied to their engines | missing | Not measured | "Findings" in `/Users/vutien/Documents/cat-typing/README.md`: a full canvas redraw costs ~6 ms CPU; give overlays their own compositing layer; no per-element `will-change` for short-lived elements; keep high-frequency small changes cheap | ongoing |

## K8+ — Clean-up and hardening before any release

| # | Item | Status | Notes |
|---|---|---|---|
| K8 | Replace the localhost MCP/hook server with CLI + local socket | missing | Today `127.0.0.1:27420` is on by default with no token (`src-tauri/src/mcp.rs:2551`, `107-135`). Hooks call `<app> notify --status …`, MCP clients spawn `<app> --mcp`; both forward to the running app over a Unix socket / single-instance channel. Minimum fallback: a token like `src-tauri/src/obs.rs:54-110` |
| K9 | AI-agent hooks only on explicit opt-in | missing | `src-tauri/src/companion_hooks.rs` writes into `~/.claude`, `~/.codex`, `~/.gemini`, Cursor, Copilot, Windsurf configs; ask first and show what is written |
| K10 | Signed updates | dropped | The updater is removed (KP3). It trusted a SHA-256 from the same JSON with no signature and swapped the .app via `/bin/sh` (`src-tauri/src/updater.rs:668-728`, `1060`); if updates come back, use Tauri's signed updater |
| K11 | Developer ID signing + notarization on macOS | missing | `scripts/macos-codesign.sh:168-173` signs ad hoc / self-signed |
| K12 | Split the monoliths | missing | `src-tauri/src/lib.rs` (10.8k lines, 57 commands, 264 platform `#[cfg]` blocks) into per-feature and per-platform (`macos/`, `windows/`) modules; `src/catEngine.ts` (9.8k-line class) into parts. `src/catEngine3d.ts` goes with KP5 |
| K13 | Panic safety | missing | `panic = "abort"` with ~240 `unwrap()`, 77 `expect(`, 122 `lock().unwrap()`, 265 `unsafe` blocks in `src-tauri/src` |
| K14 | One source of truth for skins | missing | Built-in skins exist three times: `src-tauri/src/cats.rs:247-505`, `src/catSkins.ts:361`, `website/src/builtinCats.ts` |
| K15 | Left-handed mode | missing | Missing in both apps (#11 in `/Users/vutien/Documents/cat-typing/docs/backlog.md`) |

Line numbers are from the review at `00255eb` and drift as code is removed.

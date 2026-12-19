# Fork backlog

The tracker: one line per item (number, title, status). Each item's whole text (the problem, what was done, its
decisions and what is left) is its own file in `docs/backlog/`, `<number>-<title words>.md`, linked from its line; a
new item gets both (K0.5).

This repo is a fork of [qianyiai/KuroCat](https://github.com/qianyiai/KuroCat) (MIT, reviewed at commit `00255eb`, Tauri v2, procedural cat). Decided 2026-12-01: instead of growing our own spike `cat-typing` (a local prototype), we build on this fork, bring cat-typing's stronger parts into it and clean it up. Reasons: KuroCat already has almost every feature on our list plus skins, sounds, settings and the AI-agent companion; what it lacks is engineering quality, macOS window behaviour, efficiency and security, which is where cat-typing is ahead.

Paths without a prefix are relative to this repo. The cat-typing spike was deleted on 2026-12-04; what was left to port is written out in the K4 and K7 rows and in `docs/perf.md`. Of its feature list from a promo clip (#1–#17), KuroCat already had #1–10 and #12–17; #11 (left-handed) is K15.

Licensing rules for the fork: CatTyping is GPL-3.0-or-later since 2026-12-11 (K0.3; MIT before), so every dependency must be GPL-3 compatible and `python3 scripts/notices.py` reruns after a dependency change; keep KuroCat's MIT notice (`Copyright (c) 2026 KuroCat Contributors`) in `THIRD_PARTY_NOTICES.md` and the About screen; do not use the KuroCat name, logo or icons; verify or replace assets without a stated source (`crates/cat-audio/assets/*.mp3`). The unsourced Handover art (KP5) and the third-party BigFish sprites (KP4) are already gone, so no other notice is needed.

Scope decided 2026-12-01: **macOS + Windows 10/11, 2D engine only.** Kept: MCP AI Studio, AI-agent companion, petting/grooming, gamepad + game detection, typing sounds, key bubbles, password privacy, keyboard layouts, 2D skins, tray/menu, settings. Removed: KP1–KP6.

## Current state (2026-12-01)

- Branch `main`, local commits only. Remotes: `upstream` = qianyiai/KuroCat, no `origin`. Named CatTyping with bundle id `com.tienvu.cat` on 2026-12-03 (part of K0.1); the GitHub account is still undecided.
- Done: KP1–KP6 (removals), K6 (measuring tools, first numbers in `docs/perf.md`), K1 (non-activating panel), K3 (listen-only event tap), K5 (move coalescing), K2 (still while calm), and launch-at-login and the MCP server made opt-in (`aa0e9ed`, a first step towards K8–K9).
- The release build runs on the Mac mini: 2D cat, key bubbles, tray icon opens the webview menu. Checked by hand with `scripts/synth.py` on macOS: dragging, tapping and the right-click menu, all with another app frontmost. Not yet checked: several displays, full-screen Spaces, Windows.
- Measured (release, 20 s samples): idle 7.7 % CPU with about 490 wakeups/s, pointer 21.9 %, typing 21.1 %, about 100 MB. cat-typing idles at 2.4 %, so K2 and K4 are the clear wins.
- Known breakage: `npm run build:web` (the `website/` imports the removed 3D engine); gone with `website/` on 2026-12-08.
- How to build, test, run and measure: `CLAUDE.md`.
- The cat-typing spike (never committed) was deleted on 2026-12-04, after its remaining notes for K4 and K7 were copied here.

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

| # | Item | Status |
|---|---|---|
| K0.1 | [Fork, rename (name, bundle id, icons, tray, links), record the upstream commit](backlog/K0.1-fork-rename-name-bundle-id-icons.md) | partly done |
| K0.2 | [PR CI: `cargo test`, `cargo clippy -D warnings`, `cargo fmt --check`, `tsc`, plus `scripts/test-cat2d-math.mjs`](backlog/K0.2-pr-ci-cargo-test-cargo-clippy.md) | missing |
| K0.3 | [`THIRD_PARTY_NOTICES.md` + About screen credits](backlog/K0.3-third-party-notices-md-about-screen.md) | done (2026-12-11), with the switch from MIT to GPL-3.0-or-later |
| K0.4 | [Baseline numbers for the unmodified fork](backlog/K0.4-baseline-numbers-for-the-unmodified-fork.md) | missing |
| K0.5 | [Backlog split: a tracker and one file per item](backlog/K0.5-backlog-split-a-tracker-and-one.md) | done (2026-12-15) |

## KP — Remove (decided 2026-12-01)

| # | Remove | Status |
|---|---|---|
| KP1 | [Android, Linux (incl. Kylin, LoongArch), Windows 7](backlog/KP1-android-linux-incl-kylin-loongarch-windows.md) | done (local, 72c140e) |
| KP2 | [OBS overlay](backlog/KP2-obs-overlay.md) | done (local, 5d4df2d) |
| KP3 | [Auto-updater](backlog/KP3-auto-updater.md) | done (local, 959a5da) |
| KP4 | [BigFish (whale-girl) skin](backlog/KP4-bigfish-whale-girl-skin.md) | done (local, 233ea4c) |
| KP5 | [3D engine, incl. the "Lao Wu Shift Change" (Handover) animation](backlog/KP5-3d-engine-incl-the-lao-wu.md) | done (local, 0c2dad0) |
| KP6 | [Cat treats (feeding)](backlog/KP6-cat-treats-feeding.md) | done (local, a565736) |

Decisions taken while removing (2026-12-01):

- KP1 also removed the native tray menu (only Win7 and Linux used it; macOS and Windows 10/11 always open the webview menu) and four macOS permission helpers that only that menu reached.
- KP2 also removed the "KuroCat Live" chroma-key capture window: it rendered `obs.html?live=1`.
- KP4 kept the DeepSeek Harness (`dsh`) bridge plugin in `src-tauri/src/mcp.rs`: it is the generic agent-companion integration, not part of the skin.
- KP5 found no 3D-only skin fields: the 2D engine uses every `CatSkinConfig` field.
- `website/src/main.ts` still imports `src/catEngine3d.ts`, so `npm run build:web` no longer builds; `website/` and `build:web` were removed on 2026-12-08.

## K1–K7 — Bring over from cat-typing

| # | Item | Status |
|---|---|---|
| K1 | [Non-activating NSPanel on macOS](backlog/K1-non-activating-nspanel-on-macos.md) | done (local) |
| K2 | [Render nothing while idle](backlog/K2-render-nothing-while-idle.md) | done (local) |
| K3 | [Listen-only CGEventTap](backlog/K3-listen-only-cgeventtap.md) | done (local) |
| K4 | [Event-driven click-through hit testing](backlog/K4-event-driven-click-through-hit-testing.md) | done on macOS (2026-12-11) |
| K5 | [Mouse-move coalescing with a trailing edge](backlog/K5-mouse-move-coalescing-with-a-trailing.md) | done (local) |
| K6 | [Benchmark and device-test tooling](backlog/K6-benchmark-and-device-test-tooling.md) | done (local, a08d239) |
| K7 | [WKWebView cost findings applied to the 2D engine](backlog/K7-wkwebview-cost-findings-applied-to-the.md) | missing |

## K8+ — Clean-up and hardening before any release

| # | Item | Status |
|---|---|---|
| K8 | [Replace the localhost MCP/hook server with CLI + local socket (deferred to the end)](backlog/K8-replace-the-localhost-mcp-hook-server.md) | missing |
| K9 | [AI-agent hooks only on explicit opt-in (deferred to the end)](backlog/K9-ai-agent-hooks-only-on-explicit.md) | missing |
| K10 | [Signed updates](backlog/K10-signed-updates.md) | dropped |
| K11 | [Developer ID signing + notarization on macOS](backlog/K11-developer-id-signing-notarization-on-macos.md) | missing |
| K12 | [Split the monoliths](backlog/K12-split-the-monoliths.md) | done (local) |
| K13 | [Panic safety](backlog/K13-panic-safety.md) | done (local) |
| K14 | [One source of truth for skins](backlog/K14-one-source-of-truth-for-skins.md) | done (local) |
| K15 | [Left-handed mode](backlog/K15-left-handed-mode.md) | done for 3D (local, 2026-12-06); 2D open |
| K16 | [Drag starts ~7 pt behind the cursor](backlog/K16-drag-starts-7-pt-behind-the.md) | done on macOS (local) |
| K17 | [Reference-clip look (Black Mittens)](backlog/K17-reference-clip-look-black-mittens.md) | done (local) |
| K18 | [Accessibility only on opt-in (macOS)](backlog/K18-accessibility-only-on-opt-in-macos.md) | done (local) |
| K19 | [Auto mouse/trackpad (macOS)](backlog/K19-auto-mouse-trackpad-macos.md) | done (local) |
| K20 | [Agent bubbles in the UI language](backlog/K20-agent-bubbles-in-the-ui-language.md) | done (local) |
| K21 | [Remote agents over SSH tunnels](backlog/K21-remote-agents-over-ssh-tunnels.md) | done (local) |
| K22 | [Agent bubbles named by project and machine](backlog/K22-agent-bubbles-named-by-project-and.md) | done (local) |
| K23 | [3D cat (cat.js model)](backlog/K23-3d-cat-cat-js-model.md) | done (local, merged to `main` 2026-12-03) |
| K27 | [Two-column menu](backlog/K27-two-column-menu.md) | done (local; commit f96d142 says K24 by mistake) |
| K28 | [English by default](backlog/K28-english-by-default.md) | done (local; commit 56e83bf says K25 by mistake) |
| K29 | [Slightly easier to annoy (2D)](backlog/K29-slightly-easier-to-annoy-2d.md) | done (local) |
| K30 | [One tail rule for both cats; the 3D tail presses keys](backlog/K30-one-tail-rule-for-both-cats.md) | done (local, 2026-12-03) |
| K31 | [3D angry typing](backlog/K31-3d-angry-typing.md) | done (local, 2026-12-03) |
| K32 | [3D collar, bell and fish tag](backlog/K32-3d-collar-bell-and-fish-tag.md) | done (local, 2026-12-05) |
| K33 | [3D expressions](backlog/K33-3d-expressions.md) | done (local, 2026-12-03) |
| K34 | [Cat jumps away from the text it covers](backlog/K34-cat-jumps-away-from-the-text.md) | idea (low priority, 2026-12-03) |
| K35 | [MCP control of the 3D cat](backlog/K35-mcp-control-of-the-3d-cat.md) | done (local, 2026-12-03) |
| K36 | [Idle scenes: butterfly and keyboard push; sleep after 2.5 min](backlog/K36-idle-scenes-butterfly-and-keyboard-push.md) | done (local, 2026-12-04), user review pending |
| K37 | [3D frame rate: pointer alone and sleep](backlog/K37-3d-frame-rate-pointer-alone-and.md) | done (local, 2026-12-04) |
| K38 | [3D edge peek](backlog/K38-3d-edge-peek.md) | done (local, 2026-12-04), user review pending |
| K39 | [3D dizzy, boop, hearts and key clicks; double-click peek](backlog/K39-3d-dizzy-boop-hearts-and-key.md) | done (local, 2026-12-04) |
| K40 | [Menu opens in English](backlog/K40-menu-opens-in-english.md) | done (local, 2026-12-04) |
| K42 | [Banded tail through MCP](backlog/K42-banded-tail-through-mcp.md) | done (local, 2026-12-07) |
| K43 | [Patched built-in cats keep their English name](backlog/K43-patched-built-in-cats-keep-their.md) | done (local, 2026-12-07) |
| K44 | [Fish tag: eye only on a blank tag](backlog/K44-fish-tag-eye-only-on-a.md) | done (local, 2026-12-07) |
| K45 | [3D grey-and-white coat; pink tuxedo ears](backlog/K45-3d-grey-and-white-coat-pink.md) | done (local, 2026-12-07) |
| K46 | [Remote tunnels come back after a network drop](backlog/K46-remote-tunnels-come-back-after-a.md) | done (local, 2026-12-08) |
| K47 | [Source folders](backlog/K47-source-folders.md) | done (local, 2026-12-08) |
| K48 | [Dead code](backlog/K48-dead-code.md) | done (local, 2026-12-08) |
| K49 | [Comments in English](backlog/K49-comments-in-english.md) | done (local, 2026-12-08) |
| K50 | [Glass paws when scrolling](backlog/K50-glass-paws-when-scrolling.md) | 3D approved (local, 2026-12-09) |
| K52 | [3D draw calls](backlog/K52-3d-draw-calls.md) | done (local, 2026-12-09) |
| K54 | [Native front end (wgpu port), P0 + P1 + P2](backlog/K54-native-front-end-wgpu-port-p0.md) | P2-P4, P6 and a minimal P7 done; P5 dropped |
| K53 | [Native 3D spike (wgpu)](backlog/K53-native-3d-spike-wgpu.md) | closed (2026-12-12) |
| K55 | [Custom skins](backlog/K55-custom-skins.md) | done (2026-12-11, PR #8; built-in names in English, PR #10) |
| K56 | [Windows bottom key row](backlog/K56-windows-bottom-key-row.md) | done (2026-12-11) |
| K57 | [Reminders](backlog/K57-reminders.md) | done (2026-12-12, PR #16, shipped in 1.2.0) |
| K58 | [Reminder bubble: sharp, points at the head, dots 10 s early](backlog/K58-reminder-bubble-sharp-points-at-the.md) | done (2026-12-12, PR #17, shipped in 1.2.1) |
| K59 | [Reminder meow](backlog/K59-reminder-meow.md) | done (2026-12-13, PR #18, shipped in 1.2.2) |
| K60 | [Reminder bubble tilted and bigger; Pixabay meows](backlog/K60-reminder-bubble-tilted-and-bigger-pixabay.md) | done (2026-12-13, PR #19, shipped in 1.2.3) |
| K61 | [Hats](backlog/K61-hats.md) | done (2026-12-15, shipped in 1.3.0) |
| K62 | [A knitted scarf as the cat's neckwear](backlog/K62-a-knitted-scarf-as-the-cat.md) | done (2026-12-15, shipped in 1.3.0) |
| K63 | [Swaying accessories](backlog/K63-swaying-accessories.md) | done (2026-12-15, shipped in 1.3.0) |
| K64 | [Manual adjustment tool for accessories (debug builds only)](backlog/K64-manual-adjustment-tool-for-accessories-debug.md) | planned (2026-12-14) |
| K65 | [Accessory DLC](backlog/K65-accessory-dlc.md) | planned (2026-12-14) |
| K66 | [New version link and in-app update](backlog/K66-new-version-button.md) | done (2026-12-15, shipped in 1.3.0), Windows update untested |
| K67 | [Random hat daily](backlog/K67-random-hat-daily.md) | done (2026-12-15, shipped in 1.3.0) |
| K68 | [Eye Gaze: Centered and Direct as in 2D](backlog/K68-eye-gaze-modes.md) | done (2026-12-15, shipped in 1.3.0) |
| K69 | [Orange tabby's pale green eyes](backlog/K69-orange-tabby-eyes.md) | done (2026-12-15, shipped in 1.3.0) |
| K70 | [Old Clippy warnings](backlog/K70-old-clippy-warnings.md) | done (2026-12-15, shipped in 1.3.1) |
| K71 | [Customize tab](backlog/K71-customize-tab.md) | done (2026-12-16, shipped in 1.4.0) |
| K72 | [Big files split](backlog/K72-big-files-split.md) | done (2026-12-16, shipped in 1.4.0) |
| K73 | [Check for updates button](backlog/K73-check-for-updates-button.md) | done (2026-12-16, shipped in 1.4.0) |
| K74 | [Low fps after launch at login](backlog/K74-low-fps-after-login.md) | done (2026-12-16, shipped in 1.4.0) |
| K75 | [Neckwear in any colour](backlog/K75-neckwear-in-any-colour.md) | done (2026-12-16, shipped in 1.4.0) |
| K76 | [Rename a skin in the Customize tab](backlog/K76-rename-in-customize.md) | done (2026-12-16, shipped in 1.4.0) |
| K77 | [Blurred markings on the arms](backlog/K77-blurred-arm-markings.md) | done (2026-12-16, shipped in 1.4.0) |
| K78 | [The colour picker follows the chosen layer](backlog/K78-picker-follows-layer.md) | done (2026-12-16, shipped in 1.4.0) |
| K79 | [Late reminders still show](backlog/K79-late-reminders.md) | done (2026-12-16, shipped in 1.4.0) |
| K80 | [Vietnamese](backlog/K80-vietnamese.md) | done (2026-12-16, shipped in 1.4.0) |
| K81 | [The MCP server covers the new features](backlog/K81-mcp-covers-new-features.md) | done (2026-12-16, shipped in 1.4.0) |
| K82 | [Lifetime totals](backlog/K82-lifetime-totals.md) | done (2026-12-16, shipped in 1.5.0) |
| K83 | [An icon for each kind of agent work](backlog/K83-agent-work-icons.md) | done (2026-12-16, shipped in 1.5.0) |
| K84 | [The copy buttons no longer go through the webview](backlog/K84-copy-buttons.md) | done (2026-12-16, shipped in 1.5.0) |
| K85 | [Meow when a task is done](backlog/K85-meow-when-a-task-is-done.md) | done (2026-12-16, shipped in 1.5.0) |
| K86 | [Lighter hats, scarf and Customize tab](backlog/K86-lighter-hats-scarf-customize.md) | done (2026-12-16, shipped in 1.5.0) |
| K87 | [Detailed agent status](backlog/K87-detailed-agent-status.md) | done (2026-12-16, shipped in 1.5.1) |
| K88 | [The cat can leave the mouse alone](backlog/K88-cat-leaves-the-mouse-alone.md) | done (2026-12-16, shipped in 1.5.1) |
| K89 | [Share a look as a short code](backlog/K89-share-a-look-as-a-code.md) | done (2026-12-16, shipped in 1.5.2) |
| K90 | [Bat mask](backlog/K90-bat-mask.md) | done (2026-12-17, shipped in 1.5.3) |
| K91 | [Pig hat](backlog/K91-pig-hat.md) | done (2026-12-17, shipped in 1.5.3) |
| K92 | [Watermelon hat](backlog/K92-watermelon-hat.md) | done (2026-12-17, shipped in 1.5.3) |
| K93 | [Bow](backlog/K93-bow.md) | done (2026-12-17, shipped in 1.5.3) |
| K94 | [Bunny hat](backlog/K94-bunny-hat.md) | done (2026-12-17, shipped in 1.5.4) |
| K95 | ["Running" before the command's name](backlog/K95-running-command-name.md) | done (2026-12-17, shipped in 1.5.4) |
| K96 | [Background update check and tray dot](backlog/K96-update-dot-on-tray-icon.md) | done (2026-12-17, shipped in 1.5.4), the dot on Windows not looked at |
| K97 | [Smaller hat files](backlog/K97-smaller-hat-files.md) | done (2026-12-17, shipped in 1.5.4) |
| K98 | [Reminder start date](backlog/K98-reminder-start-date.md) | done (2026-12-18, shipped in 1.5.5) |
| K99 | [Neckwear matches the hat](backlog/K99-neckwear-matches-hat.md) | done (2026-12-18, shipped in 1.5.5) |
| K100 | [Step aside during calls](backlog/K100-step-aside-during-calls.md) | done (2026-12-18, shipped in 1.5.5), Windows not tried yet |
| K101 | [No jump when bubbles grow the window](backlog/K101-no-jump-when-bubbles-grow-the-window.md) | done (2026-12-18), macOS only |
| K102 | [Lighter with the menu closed](backlog/K102-lighter-with-the-menu-closed.md) | done (2026-12-19), measured on macOS only |

Line numbers are as of commit `a08d239` and drift as code changes.

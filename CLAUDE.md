# CatTyping (KuroCat fork)

Desktop typing cat (Tauri v2: Rust in `src-tauri/`, TypeScript in `src/`). Fork of qianyiai/KuroCat at `00255eb`, cut down to **macOS + Windows 10/11**, drawn in 3D only since K54 P3, by the native wgpu renderer alone since P6 (the JS model and three.js are gone; `src/cat3d/` is the webview's bridge and DOM overlays).

- Cargo workspace (since K54, `plus/docs/wgpu-port.md`): root `Cargo.toml` with the app in `src-tauri/` (package `kuro-cat-pet`) and the wgpu port's crates in `crates/` (`cat-core`, ...); builds go to `./target`.
- Layout (since K47): Rust `src-tauri/src/` keeps the app core at the top (`lib.rs`, `startup.rs`, `config.rs`, `tray.rs`, …) with `input/` (hook, trackpad, privacy, game detection), `window/` (geometry, drag, hit test, side menu, per-OS window code) and `agents/` (MCP server in `agents/mcp/`, agent hook configs, remote tunnels) and `cats/` (custom skins: store, checks, migration). TypeScript `src/` keeps `main.ts`, `i18n.ts`, `audio.ts` at the top with `cat/` (skins, petting, name tag), `cat3d/` (native bridge, overlays, coats), `devices/` (keyboards, mouse), `menu/` (side menu: `menuMain.ts` wires the parts in `side/`, styles in `style/`, the Customize tab in `customize*.ts`) and `agents/`.
- CatTyping+ (K112), the paid part, is the private submodule `plus/` (`Tj3n/CatTyping-plus`, not GPL), compiled in by the `plus` Cargo feature through `#[path]` modules; `src-tauri/src/plus.rs` has the locks. Without the feature `plus/` may be empty, and that is what CI builds. Test both: `scripts/test-rust.sh <filter>`, and again with `CARGO_TARGET_DIR=$PWD/target/plus FEATURES="kuro-cat-pet/plus cat-render/plus"`. The idle scenes are one module there (`plus/scene3d/scenes/`), with `model/scenes_stub.rs` for the free build. The steps to 1.0.0 are in `plus/docs/launch-1.0.0.md`. Commit and push in `plus/` first, then the pointer here. Never copy its files into this repo. Design specs and plans are in `plus/docs/superpowers/`; new ones go there too.
- Plan, status and order of work: `plus/docs/backlog.md`, the tracker (one line per item), with each item's whole text in `plus/docs/backlog/<number>-<title words>.md` (both private). Read the tracker first, then the items you work on.
- All docs are private, in `plus/docs/`; `docs/` here has only the README's picture. Performance method and numbers: `plus/docs/perf.md`.
- Adding a hat (model to bake to moving parts): `plus/docs/hats.md`.
- Named CatTyping, bundle id `com.tienvu.cat`, settings in `~/Library/Application Support/com.tienvu.cat` (`%APPDATA%\com.tienvu.cat` on Windows) since 2026-12-03. The AI integration ids dropped "kuro" (MCP server `cat`, `cat-companion`, `cat.json` / `cat.js`, `dsh-cat`, `CAT_PORT`). Internal names still say kurocat: the crate `kuro-cat-pet`, `KuroCatEngine`, `KUROCAT_PRIVACY_DEBUG`, event and storage keys, log prefixes. Icons since 2026-12-08: `src-tauri/icons/icon.icns` is the master; `scripts/make-icons.sh` makes the other formats from it. `origin` is `Tj3n/CatTyping` on GitHub (default branch `main`); push only when the user asks. License GPL-3.0-or-later since 2026-12-11 (MIT before); `THIRD_PARTY_NOTICES.md` comes from `python3 scripts/notices.py`, rerun it after a dependency change.

## Checks (the full tests are CI's; here only the part you changed)

Before a commit, a pull request or a release, don't run everything here: CI (`.github/workflows/ci.yml`, one job on every branch push, an Intel macOS runner) runs the front end's type check, clippy on both targets against the baselines (`scripts/check.sh --lint`) and all the Rust and node tests, and has to be green before a merge and before a release is published. On a branch it skips the Rust part when only files apart from Rust differ from `main` (the list is in its step `rust`; a file not on it counts as Rust). On `main` it does not run again when the pull request had the same content; once a week it does, to renew the build cache. It builds no app, has no CatTyping+ (its tests run here, also in `scripts/release.sh`) and runs nothing on Windows: try a Windows change by hand with an installer from `scripts/build-windows.sh --test`. Run the tests of what you changed (`scripts/test-rust.sh <filter>`, `node --test scripts/test-<area>.mjs`).

`scripts/check.sh` is for when the user asks for a full run: all the checks, plus the port's `scripts/check-deps.sh` and `scripts/size-report.sh`, with the warning counts compared to the baselines below. By hand:

```sh
npm ci --ignore-scripts                    # once
npm run build                              # tsc + vite
node --test scripts/test-*.mjs
cd src-tauri
cargo build && cargo clippy                # macOS
PATH="$PWD/../scripts/check-windows:$PATH" cargo clippy --target x86_64-pc-windows-msvc
../scripts/test-rust.sh                    # Rust tests of the whole workspace with a throwaway HOME
```

- Windows target: `rustup target add x86_64-pc-windows-msvc` once. `scripts/check-windows/llvm-rc` is a check-only stub (writes an empty .res); it cannot produce a working Windows binary.
- Never run `cargo test` directly: some tests write into the real `~/Library/Application Support/com.tienvu.cat`. Use `scripts/test-rust.sh`.
- Warning baselines since K70 (lines starting with `warning`): `cargo clippy` macOS 9 and Windows 6, `cargo clippy --tests` macOS 12 and Windows 11, `cargo test --lib --no-run` 0 (counted from `src-tauri`). Don't add new ones. The crates in `crates/` have none, on either target. What is left is `type_complexity` and `too_many_arguments` in the window code. Windows-only code that tests also use gets `#[cfg(any(windows, test))]`, so macOS does not call it dead.
- `tsconfig` has `noUnusedLocals` and `noUnusedParameters` on (K48). Exports nobody imports are not flagged; check those by hand.
- The crate is not `cargo fmt` clean (320 diffs). Don't reformat files you touch; formatting comes as one separate commit (K0.2).

## Running the app

Build the release bundle and launch it from the terminal with a throwaway HOME, so settings, the lock file and any launch-at-login entry stay out of the real Library:

```sh
npx tauri build --bundles app
HOME=/tmp/kurocat-run-home target/release/bundle/macos/CatTyping.app/Contents/MacOS/CatTyping &
```

- A DMG to install is signed so macOS keeps its Input Monitoring / Accessibility grants across builds: `APPLE_SIGNING_IDENTITY="<identity>" npx tauri build --bundles dmg`. An unsigned build is ad hoc, and every rebuild loses the grants.

- Launched this way the app uses the terminal's Input Monitoring / Accessibility grants, so no permission prompt.
- A debug `cargo build` binary loads the dev server at `localhost:1420` and needs `npm run dev`.
- Launch at login and the MCP server on 127.0.0.1:27420 are off by default (the port is bound only while "AI & MCP Server" is on). With remote agents configured it also binds the hook-only 127.0.0.1:27421 and runs `ssh` tunnels that open 127.0.0.1:27422 on each remote machine (`agents/remote.rs`); test them against a private `sshd` on a high port, never by killing `sshd-session` processes by name.
- Screenshots: `agent-desktop screenshot --app CatTyping` comes out white for this transparent window; use `screencapture -x -R x,y,w,h`. `swift scripts/windows.swift CatTyping` gives the window bounds.
- Synthetic input for tests and benchmarks: `scripts/synth.py` (see `plus/docs/perf.md`). Typing only goes to the app named with `--front`.

## Releasing

Maintainer only: `scripts/release.sh X.Y.Z <whats-new.md>`. `main` takes only pull requests with `test` green (ruleset "Main", for everyone; the job in `ci.yml` must keep this name), so the script sends its version commit through one too. Read `plus/docs/maintainer.md` first, also before building a signed DMG: it has the steps, the signing and the update key's rules.

- `tauri-plugin` is held at 2.7.4 in `Cargo.lock`: 2.8 needs Tauri 2.13, whose npm packages must move with it.
- Both platforms' releases are built on this Mac, by `scripts/release.sh` only; GitHub builds nothing. `scripts/build-windows.sh` needs `--release` or `--test`: the compiler refuses a release with the test or sandbox variables set, the kind is in the binary (`cattyping-build=release;`), and `scripts/check-build-kind.sh` checks it before anything is signed or uploaded.
- Windows draws with wgpu on DX12. When wgpu cannot start, the pet shows "3D can't run on this computer."

## Editing conventions

- File size, code and docs alike (as `plus/docs/wgpu-port.md` section 9): aim for 150-400 lines and one job per file, and split only when that makes it clearer, easier to test or less coupled. Over 500 lines: say so in the report. Over 800 lines, or a function over 80 lines: propose a split (lines, its jobs, where each goes) and do it in the feature's cleanup, not mid-feature. Test files are exempt. The backlog follows it: a new item is a line in `plus/docs/backlog.md` and its own file in `plus/docs/backlog/`; the item's text goes in its file, never in the tracker.

- Several files use CRLF line endings (`lib.rs`, `startup.rs`, `input/hook.rs`, most of `window/`, `src/menu/inlineMenu.ts`, `index.html`, …; `git ls-files --eol | grep w/crlf` lists them). Keep them when editing with scripts.
- New animation, behaviour or accessory: wrap the numbers the maintainer will judge by eye in `cat_core::tune::tune("<feature>.<knob>", default)` and write the keys with their current values into `tune.json` in the app's data folder; a debug build (`npx tauri dev`) reloads that file on every save (`src-tauri/src/tune_file.rs`), a release build always uses the defaults. Offer 2-3 quick untested variants (a `"<feature>.variant"` knob) and let the maintainer pick. Read the value every frame, not once at build, or the knob does nothing. Once it is settled: commit with the knobs, then bake the final values in as literals and drop the `tune` calls in a second commit. Existing code gets no knobs.
- Locale strings live in `locales/*.json` (10 files, same keys; the Rust test `all_shipped_locales_have_exact_key_and_placeholder_parity` checks it). Add or remove a key in all of them.
- Commit messages: `K<n>: <subject>` or `KP<n>: <subject>`, a few bullets of what changed, then the `Co-Authored-By` trailer.

# CatTyping (KuroCat fork)

Desktop typing cat (Tauri v2: Rust in `src-tauri/`, TypeScript in `src/`). Fork of qianyiai/KuroCat at `00255eb`, cut down to **macOS + Windows 10/11**, drawn in 3D only since K54 P3, by the native wgpu renderer alone since P6 (the JS model and three.js are gone; `src/cat3d/` is the webview's bridge and DOM overlays).

- Cargo workspace (since K54, `docs/wgpu-port.md`): root `Cargo.toml` with the app in `src-tauri/` (package `kuro-cat-pet`) and the wgpu port's crates in `crates/` (`cat-core`, ...); builds go to `./target`.
- Layout (since K47): Rust `src-tauri/src/` keeps the app core at the top (`lib.rs`, `startup.rs`, `config.rs`, `tray.rs`, …) with `input/` (hook, trackpad, privacy, game detection), `window/` (geometry, drag, hit test, side menu, per-OS window code) and `agents/` (MCP server in `agents/mcp/`, agent hook configs, remote tunnels) and `cats/` (custom skins: store, checks, migration). TypeScript `src/` keeps `main.ts`, `i18n.ts`, `audio.ts` at the top with `cat/` (skins, petting, name tag), `cat3d/` (native bridge, overlays, coats), `devices/` (keyboards, mouse), `menu/` (side menu: `menuMain.ts` wires the parts in `side/`, styles in `style/`, the Customize tab in `customize*.ts`) and `agents/`.
- Plan, status and order of work: `docs/backlog.md`, the tracker (one line per item), with each item's whole text in `docs/backlog/<number>-<title words>.md`. Read the tracker first, then the items you work on.
- Performance method and numbers: `docs/perf.md`.
- Adding a hat (model to bake to moving parts): `docs/hats.md`.
- Named CatTyping, bundle id `com.tienvu.cat`, settings in `~/Library/Application Support/com.tienvu.cat` (`%APPDATA%\com.tienvu.cat` on Windows) since 2026-12-03. The AI integration ids dropped "kuro" (MCP server `cat`, `cat-companion`, `cat.json` / `cat.js`, `dsh-cat`, `CAT_PORT`). Internal names still say kurocat: the crate `kuro-cat-pet`, `KuroCatEngine`, `KUROCAT_PRIVACY_DEBUG`, event and storage keys, log prefixes. Icons since 2026-12-08: `src-tauri/icons/icon.icns` (the user's) is the master; `scripts/make-icons.sh` makes the other formats from it. `origin` is `Tj3n/CatTyping` on GitHub (since 2026-12-04, default branch `main`; history rewritten 2026-12-08 to the noreply email; public since 2026-12-08, with private vulnerability reporting on); push only when the user asks. License GPL-3.0-or-later since 2026-12-11 (MIT before); `THIRD_PARTY_NOTICES.md` comes from `python3 scripts/notices.py`, rerun it after a dependency change.

## Checks (the full tests are CI's; here only the part you changed)

Before a commit, a pull request or a release, don't run everything here: CI (`.github/workflows/windows.yml`, every branch push) runs all the Rust and node tests, the web build and the Windows smoke, and has to be green before a merge and before a release is published. Run the tests of what you changed (`scripts/test-rust.sh <filter>`, `node --test scripts/test-<area>.mjs`) and, after a Rust change, clippy on that crate for both targets: CI runs no clippy and nothing on macOS.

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

- A build for the user to install (DMG) is signed so macOS keeps its Input Monitoring / Accessibility grants across builds: `APPLE_SIGNING_IDENTITY="<identity>" npx tauri build --bundles dmg`, with the personal-team "Apple Development" identity from `security find-identity -v -p codesigning` (team `3WU962LK4A`; "Apple Development: Tien Vu" is the VSee Lab one). An unsigned build is ad hoc, and every rebuild loses the grants.

- Launched this way the app uses the terminal's Input Monitoring / Accessibility grants, so no permission prompt.
- A debug `cargo build` binary loads the dev server at `localhost:1420` and needs `npm run dev`.
- Launch at login and the MCP server on 127.0.0.1:27420 are off by default (the port is bound only while "AI & MCP Server" is on). With remote agents configured it also binds the hook-only 127.0.0.1:27421 and runs `ssh` tunnels that open 127.0.0.1:27422 on each remote machine (`agents/remote.rs`); test them against a private `sshd` on a high port, never by killing `sshd-session` processes by name (the user works over SSH on this Mac).
- Screenshots: `agent-desktop screenshot --app CatTyping` comes out white for this transparent window; use `screencapture -x -R x,y,w,h`. `swift scripts/windows.swift CatTyping` gives the window bounds.
- Synthetic input for tests and benchmarks: `scripts/synth.py` (see `docs/perf.md`). Typing only goes to the app named with `--front`.

## Releasing

GitHub releases on `Tj3n/CatTyping` (1.0.0 on 2026-12-04): a macOS DMG built and signed here, a Windows installer built by `.github/workflows/release.yml`.

1. Version in `package.json` (`npm version X.Y.Z --no-git-tag-version`), `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`; `Cargo.lock` follows on the next build. Commit; CI runs the tests.
2. Signed DMG as in "Running the app" (personal-team identity). Check the mounted app with `codesign --verify --deep --strict` and its `CFBundleShortVersionString`, then copy `CatTyping_X.Y.Z_aarch64.dmg` to `CatTyping-X.Y.Z-macos-arm64.dmg`.
3. `git push origin main`, `git tag -a vX.Y.Z -m "CatTyping X.Y.Z"`, `git push origin vX.Y.Z`. The tag runs the workflow: it puts `CatTyping-X.Y.Z-x64-setup.exe` (NSIS, unsigned) in a draft release. Its macOS job (universal, ad hoc signed) runs only on manual dispatch.
4. `gh run watch <run id> -R Tj3n/CatTyping`, the same for the `windows.yml` run of that commit on `main`, then the update package (K66): `gh release download vX.Y.Z -R Tj3n/CatTyping -p '*setup.exe' -D <dir>` and `scripts/update-package.sh X.Y.Z <dmg> <dir>/CatTyping-X.Y.Z-x64-setup.exe`. Then `gh release upload vX.Y.Z <dmg> target/update/* -R Tj3n/CatTyping` (before publishing: the app's Update button reads `latest.json` from the latest release) and `gh release edit vX.Y.Z -R Tj3n/CatTyping --title "CatTyping X.Y.Z" --notes-file <notes> --draft=false --latest`.
5. Homebrew tap `Tj3n/homebrew-tap` (local clone `~/Documents/homebrew-tap`): set `version` and `sha256` (of the renamed DMG) in `Casks/cattyping.rb`, `brew style Casks/cattyping.rb`, commit `Update CatTyping to X.Y.Z`, push. Check with `brew fetch --cask --force tj3n/tap/cattyping` and `brew audit --cask --online tj3n/tap/cattyping`.

- In-app updates (K66) are signed with `~/.tauri/cattyping.key`, its password in the login Keychain (`cattyping-updater-key`); the public key is in `tauri.conf.json`. Never commit the private key or put it on GitHub: the Windows installer CI builds is signed locally by `scripts/update-package.sh`. If the key is lost, installed apps refuse every later update. The cask gets `auto_updates true` with the first release that has the updater.
- `tauri-plugin` is held at 2.7.4 in `Cargo.lock`: 2.8 needs Tauri 2.13, whose npm packages must move with it.
- Upstream's tags (KuroCat v1.0.0 to v5.1.8) are still in the local repo and clash with ours: delete the local copy of the tag first (`git tag -d vX.Y.Z`; upstream keeps it). `remote.upstream.tagOpt` is `--no-tags`, so fetches don't bring them back.
- First run on a real machine 2026-12-12: the user ran 1.2.0 on Windows 11 (RTX 4070 Ti, Ryzen 5 7600X) and saw no problems; nothing was checked feature by feature there. Since 2026-12-11 `.github/workflows/windows.yml` runs on every branch push: the Rust and node tests on `windows-latest`, and the release build launched on the runner's desktop by `scripts/ci/smoke-windows.ps1` (screenshots, memory, typing and mouse input; artifact `windows-smoke`, `gh run download <id> -n windows-smoke`), and the GPU goldens rendered on WARP (artifact `windows-golden`, for a look). Windows draws with wgpu on DX12 since P7 (WARP on the runner; the smoke fails unless it draws). When wgpu cannot start, the pet shows "3D can't run on this computer." (no JS fallback since P6).

## Editing conventions

- File size, code and docs alike (as `docs/wgpu-port.md` section 9): aim for 150-400 lines and one job per file, and split only when that makes it clearer, easier to test or less coupled. Over 500 lines: say so in the report. Over 800 lines, or a function over 80 lines: propose a split (lines, its jobs, where each goes) and do it in the feature's cleanup, not mid-feature. Test files are exempt. The backlog follows it: a new item is a line in `docs/backlog.md` and its own file in `docs/backlog/`; the item's text goes in its file, never in the tracker.

- Several files use CRLF line endings (`lib.rs`, `startup.rs`, `input/hook.rs`, most of `window/`, `src/menu/inlineMenu.ts`, `index.html`, …; `git ls-files --eol | grep w/crlf` lists them). Keep them when editing with scripts.
- Locale strings live in `locales/*.json` (10 files, same keys; the Rust test `all_shipped_locales_have_exact_key_and_placeholder_parity` checks it). Add or remove a key in all of them.
- Commit messages: `K<n>: <subject>` or `KP<n>: <subject>`, a few bullets of what changed, then the `Co-Authored-By` trailer.

# K66: New version link and in-app update

Status: done (2026-12-15), the update on Windows untested

Effort: medium

## Problem

Nothing tells the user that a new release is out since the updater went (KP3). The user wanted a daily check of the GitHub releases shown left of Quit in the menu: the text a link to the release page, and one Update button that installs it

## Work

- Check: `src/menu/updateCheck.ts` asks `api.github.com/repos/Tj3n/CatTyping/releases/latest` when the menu opens and the last answer is a day old; the answer and its time are in the menu's localStorage (`kurocat_update_check`). No timer: it is only seen in the menu. A failed check is tried again at the next opening. Since K73 the user can also check by hand
- Footer: "New version X.Y.Z" (a link; `open_latest_release` opens a fixed address, the webview passes no URL) and Update, shown while that version is newer than the app's
- Update: `install_update` in `src-tauri/src/updates.rs`, with `tauri-plugin-updater` (called from Rust only, so no capability). It reads `latest.json` from the latest release, downloads the package, checks its signature and the version it was signed for (`requireSignedVersion`), installs and restarts. A failure leaves the app as it was and the button says so
- Packages: `scripts/update-package.sh`, run at release time. Both packages are signed on the Mac, so the private key is not in CI
- The system's TLS (`native-tls`), so that the Windows clippy check still works from macOS. Binary +0.4 MB

## Checked

On macOS with signed builds and a local server: 1.2.2 updated itself to 1.2.3 and restarted; a package changed by one byte was refused. Left: the update on Windows, and the first real release (versions up to 1.2.3 have no updater, so their users download it once more by hand)

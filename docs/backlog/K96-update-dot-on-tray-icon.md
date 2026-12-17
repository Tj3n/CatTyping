# K96: Background update check and tray dot

Status: done (2026-12-17, shipped in 1.5.4), the dot on Windows not looked at

Effort: small

## Problem

GitHub was asked for a newer release only when the menu opened (K66), so a user who never opened it never heard of one.

## Work

- The pet's window asks instead (`checkForNewVersion` in `src/main.ts`): at launch and every hour, through the same stored answer, so GitHub still gets one question a day at most and a failed one is tried again within the hour
- The menu no longer asks by itself. It reads the stored answer (`storedRelease`); "Check for updates" (K73) still asks right away
- While a newer release is out the tray icon has a red dot (`set_update_badge` in `src-tauri/src/tray.rs`), drawn over `tray-icon.png` at run time. Opening the menu does not take it away; the update does
- The footer's link says "New version X.Y.Z · Changes log", so it is clear that it opens the release page

**Checked.** An app built as 1.5.0 on macOS got the dot without its menu being opened, and the menu then showed 1.5.3. The footer fits in all ten languages. Not checked: the dot on Windows, and a check that comes an hour or a day after launch.

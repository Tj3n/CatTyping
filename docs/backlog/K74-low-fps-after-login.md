# K74: Low fps after launch at login (macOS)

Status: done (2026-12-16)

Effort: small

## Problem

After a restart, 1.3.0 drew the cat at 10-19 fps with short spells at 60, on a Mac with nothing heavy running

The LaunchAgent plist of launch at login had no `ProcessType`. launchd then limits the job and delays its timers, and the cat thread paces its frames with one (`recv_timeout`). Opened from Finder the app is not limited. A loop with the same wait at 60 fps, run on the Mac mini:

| Started by | fps | Late by (median) |
|---|---|---|
| Terminal | 60.0 | 3.3 ms |
| launchd, no `ProcessType` | 16.8-18.2 | 42-51 ms |
| launchd, `ProcessType` `Interactive` | 60.0 | 3.3 ms |

## Work

- `config.rs`: the plist has `ProcessType` `Interactive`
- `refresh_launch_agent`, called at startup: writes an existing plist without `ProcessType` again. Before, macOS wrote it only when the setting was switched on. It creates nothing while launch at login is off, and leaves a plist that has the key alone
- launchd reads the plist at login, so after the update the fix starts with the next login (or when the app is opened from Finder)

**Checked.** On the Mac that showed it, quitting the app and opening it again brought back a steady 60 fps (the user, 2026-12-16), which fits the cause: that copy was not started by launchd. With `ProcessType` `Interactive` added to its plist by hand, the fps no longer dropped after a restart

**Left.** The startup rewrite of an old plist is covered by a unit test only; it has not run in an installed build yet. Windows was not looked at; its "run as administrator" login task has priority 7 (below normal)

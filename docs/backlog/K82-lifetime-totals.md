# K82: Lifetime totals

Status: done (2026-12-16, shipped in 1.5.0)

Effort: small

## Problem

Nothing counts what the cat, the user and the agents do, so a later page of fun numbers would start from zero

## Decided

- Totals only, no per-day split and no event log (user, 2026-12-16). Days cannot be recovered later
- On this computer only: the README promises no telemetry. No key codes, texts, projects, sessions or machine names
- No page, no MCP tool and no switch yet; the page comes later

## Work

`src-tauri/src/stats.rs` keeps the counters and writes `stats.json` (next to `settings.json`) every minute when something changed, and on quit. To start over, quit the app and delete the file.

- `user.`: `keys.total`, `keys.hour.00` to `.23`, `clicks.total` / `.left` / `.right` / `.middle`, `scrolls` (a swipe is one), `active_minutes`. A held key counts once; password fields and expression hotkeys do not count
- `cat.`: `keys.total`, split in `keys.user` (typing along), `keys.agent` (typing while an agent works) and `keys.click` (clicks on its keyboard); `pets`, `taps`, `naps`, `mood.*`, `act.*`, `scene.*`. Menu and agent actions count too. A hidden or frozen cat presses no keys
- `agent.`: `total`, `hook.*` (the agent's hook name in lower case; `direct` for a plain status or action), `status.*`, `action.*`, `bubble`, `source.*` (`remote` for every remote agent), `tool.*` (edit, command, read, search, web, todo, skill, mcp, helper, other; each call once, whether the agent reports it before and after or only after). Reports the app ignores (an approval request in auto mode, an unknown hook) are not counted
- `mcp.`: `total`, `tool.*`. A `--mcp` process reports its calls to the app; with the app closed they are not counted
- `reminder.`: `total`, `clicked`, `missed`, `kind.water` / `.eyes` / `.own`. Counted when the bubble closes; one closed by an edit or by sleep is not
- `app.launches`

## Open

- DeepSeek's plugin names a tool again when another one running beside it ends, so `tool.*` counts a few too many there
- A crash or a forced quit loses up to a minute

# K81: The MCP server and its texts cover the new features

Status: done (2026-12-16)

Effort: medium

## Problem

Agents could not set, and were not told about, what came later: hats, the scarf, Random Hat Daily, the reminders, the keyboard's own colour, the automatic pointer. Claude Code never had the tools at all: the setup prompt put `mcpServers` in `~/.claude/settings.json`, which Claude Code does not read (checked with 2.1.348)

## Work

- `update_settings` (now in `src-tauri/src/agents/mcp/settings_tool.rs`) takes `hat`, `neckwear`, `randomHatDaily`, `keyboardColorAuto`, `pointerAuto`, `reverseGlassSwipe`, `showFps`, `reminderBubbleStyle`, `reminderMeow` and `reminderGraceMinutes`. An unknown hat, neckwear or bubble style is an error that names the choices
- `whiteKeyboard` and `trackpadEnabled` turn their Auto off, as the menu does; before, Auto hid the change
- New tools `set_reminder` and `delete_reminder` (`reminder_tool.rs`), one reminder per call so that the others cannot be lost. The time comes with its UTC offset
- `accessibilityAccess` and `remoteAgents` are refused like the other security settings, instead of ignored
- The server's instructions, the tool descriptions, the AI setup prompt (English and Chinese) and the README say what the tools can do
- Setup prompt: Claude Code gets the server with `claude mcp add --scope user`; Codex asks the user to trust the hooks (`/hooks`) and no longer gets `PostToolUseFailure`, which it does not have
- A test fails when a new setting is neither offered to agents nor listed as the user's own (`every_setting_is_offered_or_kept_back_on_purpose`)

## Open

The clients' docs, read on 2026-12-16:

- Windsurf is now Devin: hooks in `~/.config/devin/config.json` with Claude-style events, MCP in `~/.config/devin/mcp_config.json`. The prompt still has the old `~/.codeium/windsurf/hooks.json`
- CodeBuddy may read MCP servers from `~/.codebuddy/.mcp.json`, not `settings.json` (not confirmed)
- OpenCode has a new plugin API; not checked whether it still loads a plugin written for the old one
- Cursor's hook docs could not be read

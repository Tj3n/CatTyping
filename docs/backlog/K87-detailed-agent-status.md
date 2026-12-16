# K87: Detailed agent status

Status: done (2026-12-16, shipped in 1.5.1)

Effort: medium

## Problem

The agent bubbles say "Writing code…" and "Done!", not which file, how the tests went, how much changed or how long it took. The user wanted all of that in one short line, with nothing sensitive in it, as one option; with the option off the reports stay exactly as they are.

## Work

- Setting `agentDetails` (off by default), the switch **Detailed Agent Status** in the AI & MCP card. It decides what shows on the screen, so it is the user's alone: `update_settings` does not offer it
- It costs the agent no tokens: everything is read from the hooks it already sends. No new hook is needed
- While working: the name of the task in progress, then the tasks done and the minutes: `✏️ Write the test · 2/5 · 3m`. With no task in progress, the code file's name instead of "Writing code…", and the command's name instead of "Running a command…": `💻 git commit`, `🧪 cargo test`, `🔨 npm run build`. A test or build without a name to show says "Running tests…" or "Building…"
- Tests: `🧪 128 ✓`, or `❌ 🧪 126 ✓ 2 ✗` when the command failed. Read from the output of cargo, nextest, `node --test`, jest, vitest and pytest. Output without a full summary (cut by `tail` or `grep`) shows no count, and takes older counts away, so an old pass is never shown as the result
- Done: `✅ Done! · 📄 3 +42 −7 · 🧪 128 ✓ · 12m`, for 15 s instead of 6.5 s. It covers everything since the user's last prompt; each runner counts with its last run; a part with nothing to say is left out
- A long build or a stuck agent: a bubble used to go away after 3 minutes without a report. Now it stays for up to 12 more with its minutes, and the cat stops typing and looks up once
- Rust (`agents/mcp/hook_details.rs`) turns a tool call into counts and fixed words, so no path, description or command argument gets to the webview. A command's name (`hook_command.rs`) is put together from a fixed list of programs and subcommands, so `curl` with a token or `./deploy-abc.sh` cannot leak: the first shows `curl`, the second only "Running a command…". A file's name is shown only when it is a code file without a word such as `secret`, `token`, `key` or `auth` in it; at most 28 characters. A task's name is the agent's own words, which no filter can fully judge; the user wanted it all the same, because it says the most. One with a path, an address, a `NAME=value` or something like a key in it is left out, and it is cut at 36 characters. `agents/agentDetails.ts` adds up the turn and writes the line; with the option off it keeps nothing

## Open

- Lines changed by a command (`sed`, a formatter, `git`) are not counted, only the edit tools. Runners other than the ones above show "Running tests…" without a count
- The field names are Claude Code's. Other clients show what they share with it; nobody has looked at each one
- Context left and cost are not in the hooks, only in Claude Code's status line

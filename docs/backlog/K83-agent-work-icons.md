# K83: An icon for each kind of agent work

Status: done (local, 2026-12-16), user review pending

Effort: small

## Problem

The agent bubble showed 💻 for everything an agent does: a command, an edit and a read looked the same

## Work

- `src/agents/agentText.ts` picks the icon from what the bubble says: ✏️ writing code, 💻 a command, 📖 reading, 🌐 looking things up, 🔍 searching the project, 🤝 helpers, 📤 subtasks, 🔧 another tool, 📝 planning, 📦 wrapping up, 🙋 a question, 🔐 a permission, 👋 connected, ▶️ continuing, 🔁 retrying
- A text of the agent's own (DeepSeek shows its task) takes the icon of the tool it runs: Rust adds `toolGroup`, the same groups as K82's `agent.tool.*`
- Anything else keeps its status icon: 🧠 ⏳ ✅ ❌ 🐾, and ⚙️ for plain work
- Claude Code's tools are told apart further: 📋 the to-do list (`TodoWrite`, `Task*`, Codex's `update_plan`), ✨ a skill, 🧩 an MCP tool (`mcp__*`), and `Grep` / `Glob` are 🔍 instead of 📖
- The Claude Code hooks, in the AI Setup Prompt and for a remote agent (one list now, `companion_hooks::claude_hooks`), gain `SessionStart` 👋, `SubagentStart` / `SubagentStop` 🧑‍🤝‍🧑, `PreCompact` 🧹, `StopFailure` ⚠️ (API error, rate limit) and `Interrupt` (the bubble goes away). Who has the old hooks copies them again; the old ones keep working
- `SubagentStop` no longer says "Done!": the turn goes on. Compacting runs a helper with an empty `agent_type`, which is ignored, and ends with `SessionStart` (`source: compact`), which clears the bubble
- The text table moved there from `agentCompanion.ts`, which was over 800 lines

# K20: Agent bubbles in the UI language

Status: done (local)

Effort: small

## Problem

The backend's built-in agent bubble texts (`mcp.rs`, the DeepSeek bridge) are hard-coded Simplified Chinese, so an English UI showed "运行命令中…"

## Work

`localizeAgentText` (`src/agentCompanion.ts`) maps the 30 built-in texts to 23 `agent.*` keys in all nine locales at display time; texts the agent writes itself pass through. Checked with Claude and Codex hooks. The reported bubble clipping was a screenshot artefact: the window grows upward for the stack (cap 4, long texts end in "…"), also next to the top of the screen. Not checked: the non-English, non-Chinese translations by a native speaker

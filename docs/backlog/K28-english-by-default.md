# K28: English by default

Status: done (local; commit 56e83bf says K25 by mistake)

Effort: small

## Problem

The language setting defaulted to Auto, the backend's built-in agent bubble texts and the opencode/DeepSeek plugins it writes were Simplified Chinese, and the AI setup JSON (Doubao memory rule, install notes) and MCP tool examples were Chinese even in the English prompt

## Work

`default_language` is `en-US` (Auto is still an option; saved settings keep their value). Built-in bubble texts in `mcp.rs` are the `agent.*` en-US strings; `localizeAgentText` maps both those and the old Chinese texts (plugins installed by older builds) to the keys in every locale, so a Chinese UI still shows Chinese. The setup JSON and MCP tool descriptions are English; the Chinese setup prompt is still used when the UI language is Chinese

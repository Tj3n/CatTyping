# K9: AI-agent hooks only on explicit opt-in (deferred to the end)

Status: missing

## Notes

Hooks are installed by the user's own AI agent from instructions the menu copies (`copy-hooks`). But every launch runs `repair_legacy_companion_hooks_on_startup` (`src-tauri/src/companion_hooks.rs:706`, spawned in `lib.rs`), which rewrites KuroCat entries it finds in `~/.gemini`, `~/.cursor` and `~/.copilot` hook files. Make that opt-in and show what is written

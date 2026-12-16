# K80: Vietnamese

Status: done (2026-12-16)

Effort: small

## Work

- `locales/vi-VN.json`, picked by Auto on a Vietnamese system and in System > Language (Tiếng Việt)
- The list of languages is in `src/i18n.ts`, `src-tauri/src/i18n.rs`, `menu.html`, `index.html` and the MCP schema (`tool_schema.rs`); a new language goes in all of them
- The Windows message boxes of a failed start or a failed switch to administrator moved to `src-tauri/src/admin_alert_text.rs`, which also builds in tests on macOS. They were in Chinese for Spanish, Portuguese, Russian and German; now English, and Vietnamese has its own
- The AI setup prompt stays English for every language but Chinese: an agent reads it

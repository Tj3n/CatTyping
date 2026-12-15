# K18: Accessibility only on opt-in (macOS)

Status: done (local)

Effort: small

## Problem

Startup asked for Accessibility and Input Monitoring; Accessibility is the broader grant but only adds AX password-field detection (web/Electron logins) and the AppKit key fallback

## Work

Startup asks for Input Monitoring only. The "Password Privacy Guard +" toggle (`accessibilityAccess`, off by default, info button explains why) requests Accessibility when switched on; with it off `ax_granted()` is false even if macOS trusts the app. The Input Monitoring diagnostics dialog is in English. A Mac with only Accessibility granted now gets no mouse or keys until Input Monitoring is granted. Not checked: the system prompt on a fresh install (the test app inherited the terminal's grants); MCP `update_settings` cannot set the toggle

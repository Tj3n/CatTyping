# K10: Signed updates

Status: done as K66 (2026-12-15), with Tauri's signed updater

## Notes

The updater is removed (KP3). It trusted a SHA-256 from the same JSON with no signature and swapped the .app via `/bin/sh`; if updates come back, use Tauri's signed updater

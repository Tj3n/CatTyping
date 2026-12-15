# K10: Signed updates

Status: dropped

## Notes

The updater is removed (KP3). It trusted a SHA-256 from the same JSON with no signature and swapped the .app via `/bin/sh`; if updates come back, use Tauri's signed updater

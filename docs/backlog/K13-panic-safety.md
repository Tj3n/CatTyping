# K13: Panic safety

Status: done (local)

## Notes

The raw counts (162 `unwrap()`, 61 `expect(`, 61 `lock().unwrap()`) overstated it: almost all are in tests, and with `panic = "abort"` a mutex can never be poisoned, so `lock().unwrap()` cannot fail. A read-only audit of production code found no panic reachable from HID reports, the MCP server, hook files, settings.json or FFI lengths. Fixed: `Instant::now() - Duration::from_secs(n)` (16 sites) panics on Windows within n s of boot, now `instant_ago`. Added `panic_log.rs`: a hook that appends version, thread, location and message to `crash.log` in the app data folder before the abort (64 KB cap). Kept `panic = "abort"`. Not proven: `gamepad.rs` holds `RAW_STATE.borrow_mut()` across `RegisterRawInputDevices`, safe only if Windows posts (not sends) `WM_INPUT_DEVICE_CHANGE`; `unsafe` blocks not audited for memory safety

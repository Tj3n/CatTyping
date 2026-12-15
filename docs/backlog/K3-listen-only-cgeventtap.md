# K3: Listen-only CGEventTap

Status: done (local)

Effort: small

## Problem in KuroCat

Preferred an active HID-level tap when Accessibility was granted; a stalled active tap can freeze system input

## What to bring from cat-typing

The tap is always listen-only (HID, then session). With Accessibility but no Input Monitoring a listen-only tap gets no keys, so `TAP_HAS_KEYBOARD` now follows the Input Monitoring grant and keys come from the AppKit monitor; otherwise the stall watchdog would rebuild the tap every 30 s. Checked with `CGGetEventTapList`: one listen-only HID tap, same tap ID through 35 s of typing. The Accessibility-only case was not run (needs changing TCC grants)

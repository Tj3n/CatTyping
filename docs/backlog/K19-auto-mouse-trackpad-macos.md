# K19: Auto mouse/trackpad (macOS)

Status: done (local)

Effort: small

## Problem

The pet showed the mouse or the trackpad only as the user picked it in the menu

## Work

Pointer option Auto (`pointerAuto`, default on). The MultitouchSupport shim records the last finger contact (`kc_pad_ms_since_contact`); a cursor move with a finger down in the last 150 ms counts as the trackpad, and the shown device flips after 3 agreeing moves (`next_verdict`, unit-tested). Finger points stream only while the trackpad is shown; without a trackpad the shim retries every 10 s. Checked on the Mac mini: Magic Mouse is not taken for a trackpad, the mouse still drives the paw. Not checked: a real trackpad switch (needs the MacBook), a palm resting on the trackpad while mousing; the "Trackpad" button label is cut to "Track…" in the three-button row

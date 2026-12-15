# K56: Windows bottom key row

Status: done (2026-12-11)

Effort: small

## Problem

The native board kept the Mac order and ⌃ ⌥ ⌘ on Windows; the JS model drew ctrl / win / alt

## Work

`Cat3d::set_windows_keys` (on under `cfg(windows)`) trades the Alt and Meta codes, both 1.25 wide, and labels them ctrl, win, alt; tests and goldens keep the Mac row

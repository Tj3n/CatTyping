# K70: Old Clippy warnings

Status: done (2026-12-15)

Effort: small

## Problem

The app crate had 65 Clippy warnings on macOS and 34 on Windows, so a new one was easy to miss. About half of the macOS ones were Windows code that macOS also compiled

## Work

Windows-only code that the tests also use is now `#[cfg(any(windows, test))]`; the style warnings are fixed with no change in behaviour. Left: 9 on macOS and 6 on Windows, all `type_complexity` and `too_many_arguments` in the window and privacy code, which need a change of structure. Baselines in `scripts/check.sh` and CLAUDE.md are lowered to match

Not done: Clippy on CI (it runs only in `scripts/check.sh`), cargo-deny, and `undocumented_unsafe_blocks` (about 240 uses of `unsafe`, 32 with a SAFETY comment)

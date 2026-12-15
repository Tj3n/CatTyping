# K58: Reminder bubble: sharp, points at the head, dots 10 s early

Status: done (2026-12-12, PR #17, shipped in 1.2.1)

Effort: small

## Problem

The user's feedback on 1.2.0: the dots came too early (a minute), the bubble looked off when the cat leaned to hold the mouse, and it was blurry next to the cat

## Work

Dots 10 s before (`PRE_ALERT_MS`, `reminders_hint` in the 9 locales). The bubble stays where it was; the speech tail (`skewX`) and the cloud trail (each blob moved across) point at the head: while `set_reminder_bubble_rect` holds a rect the native loop adds `head` to `kuro-cat-anchors` (`Cat3d::head_anchor`, whole stage pixels), `NativeCat3d` hands it to `ReminderBubble.pointAt`, which sets `--rb-slope` and `--rb-skew` (straight down while peeking). Blur: the boil's `feDisplacementMap` filters resampled the drawn pixels, text included, and the bubble's CSS `rotate` and sub-pixel float went through a composited layer; now three nudged vector takes of each line swap by `visibility` eight times a second, the tilt is inside the SVG, the float moves whole pixels, the text is never filtered. Raised a little: `REMINDER_HEAD_FRAC` 0.25 to 0.23. The name bubble a fifth bigger (text 19 to 23 px, its padding and widths with it)

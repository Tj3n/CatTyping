# K57: Reminders

Status: done (2026-12-12, PR #16, shipped in 1.2.0)

Effort: medium

## Problem

The user wanted the cat to remind a developer of small recurring things: a new menu tab, ready-made reminders (drink water, rest eyes) and custom ones, once or repeating; a cute animated bubble above the head (dots a minute early, then the name), a click makes the cat happy. Pomodoro dropped (2026-12-11)

## Work

Spec `docs/superpowers/specs/2026-12-12-reminders-design.html`. Settings `reminders` (missing: two ready-made rows, off); every row has name, time, Repeat (every x minutes / hours / days, 5 minutes at least), switch, delete. The cat window keeps time (`src/reminders/reminderBubble.ts`, one timer, at most 60 s): dots from 1 min before, the name for 30 s, a click (`#reminder-bubble`) plays the happy demo; no click marks the row missed (red) through `mark_reminder`; one-time reminders switch themselves off; no catching up after the app was closed. Look (picked 2026-12-12 from the user's reference video): a hand-drawn doodle that boils (three SVG turbulence filters in `index.html`, `pet.css`), a cloud with three dots, then a speech bubble with the name, pops in and out, a burst of lines on a click. Setting `reminderBubbleStyle` (ink, paper, clear, auto = the cat's accent colour), a segmented control under the list. The bubble sits a fixed 25% below the stage top (`REMINDER_HEAD_FRAC` in `agentBubbleLayout.ts`) and lifts the agent stack above it while on screen, popping away included; `set_reminder_bubble_rect` lets the hit test take clicks inside it, not while locked unless Alt is held. Happy shuts the eyes as arches (^ ^, `happy_eyes` in `cat-scene3d`); the model parity test skips the eyes then, the JS traces have the old curve. Checked 2026-12-12 in the macOS release app: dots, then the name, a click (burst, happy arched eyes, one-time switched off), 30 s without one (row red); the four styles, Auto switched live from the menu; three agent sessions stacked above the bubble on the 65% board; menu add, rename, Repeat, re-enable. Not checked: Windows (click on an unfocused window, the look on WebView2), locked + Alt, the bubble's CPU cost on its own

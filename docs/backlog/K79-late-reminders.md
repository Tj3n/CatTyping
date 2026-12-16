# K79: Late reminders still show

Status: done (2026-12-16)

Effort: small

## Problem

The reminder bubble closed too soon, and a reminder that came due while the app was closed was lost. One that came due while the computer slept was only kept in some cases, however late it was (K60)

## Work

- The bubble stays 3 minutes (`SHOW_MS` in `src/reminders/reminders.ts`)
- Reminders tab: "Show late reminders, up to [15] minutes" (`reminderGraceMinutes`, 0 to 1440, 0 is off), with an info button that says what it does
- When the app starts or the computer wakes, a reminder missed within that time shows right away; only the latest time of a repeat (`catchUpFrom`). Later than that it does not show, and a one-time reminder is switched off. This replaces K60's rule for sleep, where a daily or one-time reminder showed however late it was
- Each reminder keeps `doneAt`, up to when it was shown or skipped, so a restart does not show it again
- The reminders start at the end of the cat window's startup: a late one needs the cat and the language

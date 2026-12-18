# K98: Reminder start date

Status: done (2026-12-18, shipped in 1.5.5)

Effort: small

## Problem

A reminder row showed only the time of day. Its `at` already held a date, but the menu had no way to set it: a one-time reminder was always today or tomorrow, and a repeat always started today. Changing the time or switching repeat on also moved the date back to today.

## Work

- A date field before the time on every row (`<input type="date">`: WebKit's own calendar on macOS, Chromium's on Windows). It shows the date in `at`, so a new row starts on today
- Changing the date keeps the time. A repeat starts on that date; a one-time reminder fires on it, or, when that has passed, the next time the clock reads its time (as the time field already did)
- Changing the time and switching repeat on keep the date (`anchorFor` takes the day)
- `menu.reminder_date` ("Start date") in all ten languages
- Agents already set the date through MCP: `set_reminder`'s `at` is a full date and time (K57)

**Checked.** `node --test scripts/test-reminders.mjs` with new cases for the start date and the date round trip; the Rust locale parity test. In the macOS app: the rows fit with the date, the calendar opens, a picked date is saved with the time kept. Not checked: Windows, and a past date picked for a one-time reminder in the app.

# K60: Reminder bubble tilted and bigger; Pixabay meows

Status: done (2026-12-13, PR #19, shipped in 1.2.3)

Effort: small

## Problem

The user's feedback on 1.2.2: tilt the bubble and its text a little, make it bigger again, the meows were dull; they picked five Pixabay sounds to replace all four

## Work

Tilt: `--rb-tilt` (-4deg) turns the bubble's body SVG, the text and the dots with CSS `rotate` (painted turned, so still sharp); the tail and trail stay upright and still aim at the head; the old -2 degree turn inside the SVG is gone. About 18% bigger: text 23 to 27 px, the cloud 124x80 to 146x94, the dots, tail, trail and click burst with them. Meows: five Pixabay sound effects under the Pixabay Content License (not the GPL; `SOURCES.md`, notices), trimmed, mono, levelled to about -20 dB, 96 kbps. cat-core now picks the meow (`Sound::Meow { n }`) and keeps the mood open for its length (`MEOW_MS`, 0.73 to 1.84 s); a cat-audio test checks the lengths against the clips

## Follow-up (2026-12-15): the time field on macOS

The user saw no AM/PM in the Reminders tab, and a time typed the 24-hour way gave no reminder. WebKit's `<input type="time">` on macOS (checked on 27.2) always shows 24-hour time, ignores ":" and does not move on to the minutes, so "14:30" became 23:00; hiding the menu with the field focused dropped the edit. On macOS the field is now a text field: it shows the time as the Mac's clock does (`clock_uses_12h`, read each time the menu opens) and takes "14:30", "1430" or "2:30 PM" (`parseHhmm`); without AM/PM a typed time is 24-hour, and a bad one goes back to the saved time. Losing the menu's focus leaves the field, which saves it. Windows keeps the native field. Checked in the macOS release app, on a 24-hour clock and with `-AppleICUForce12HourTime '<true/>'`: typed times saved and the bubble came on time

# K60: Reminder bubble tilted and bigger; Pixabay meows

Status: done (2026-12-13, PR #19, shipped in 1.2.3)

Effort: small

## Problem

The user's feedback on 1.2.2: tilt the bubble and its text a little, make it bigger again, the meows were dull; they picked five Pixabay sounds to replace all four

## Work

Tilt: `--rb-tilt` (-4deg) turns the bubble's body SVG, the text and the dots with CSS `rotate` (painted turned, so still sharp); the tail and trail stay upright and still aim at the head; the old -2 degree turn inside the SVG is gone. About 18% bigger: text 23 to 27 px, the cloud 124x80 to 146x94, the dots, tail, trail and click burst with them. Meows: five Pixabay sound effects under the Pixabay Content License (not the GPL; `SOURCES.md`, notices), trimmed, mono, levelled to about -20 dB, 96 kbps. cat-core now picks the meow (`Sound::Meow { n }`) and keeps the mood open for its length (`MEOW_MS`, 0.73 to 1.84 s); a cat-audio test checks the lengths against the clips

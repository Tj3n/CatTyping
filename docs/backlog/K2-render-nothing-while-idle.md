# K2: Render nothing while idle

Status: done (local)

Effort: medium

## Problem in KuroCat

The loop never stopped while visible: about 15 fps awake-idle and 10 fps asleep, for continuous breathing, tail sway and floating Zzz

## What to bring from cat-typing

Decided 2026-12-01: a calm cat is still between short bursts. In the idle and sleep tiers (no Zzz on screen) `renderFrame` draws one frame and waits for `msUntilScheduledChange` (next blink, fidget, yawn, doze, falling asleep or Zzz puff; 10 s cap); `elapsed` follows real time so blinks keep their schedule; one Zzz every 6 s instead of 1.35 s. Breathing, tail sway and the headset glow freeze between bursts. Measured asleep idle 7.0 → 3.6 % total CPU, memory 97 → 78 MB; awake idle right after input 9.9 → 9.2 % (fidgets still animate). The ~3–5 % that remains with nothing drawn is not explained yet (`docs/perf.md`)

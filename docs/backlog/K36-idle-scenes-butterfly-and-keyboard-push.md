# K36: Idle scenes: butterfly and keyboard push; sleep after 2.5 min

Status: done (local, 2026-12-04), user review pending. Checked in the release app: both 3D scenes and the 3D loaf, the 2D push and 2D butterfly flight, gaze and swats, sleep at ~150 s; not seen: the 2D perch, pounce and stretch (need real pointer and wake input). CPU in `docs/perf.md`

Effort: medium–large

## Problem

Both cats sleep 28 s after the last input and their idle fidgets are too small to notice, so the cat looks still, then asleep

## Work

Spec `docs/superpowers/specs/2026-12-03-idle-scenes-design.html`. After 10 s idle the cat plays a 15–30 s scene at random: it hunts a butterfly, or nudges the keyboard away from the mouse until it falls out of the window (it reappears in place on the next input). Gaps of 20–40 s between scenes; yawn at 120 s, sleep at 150 s (95 / 120 s at night). Each idle stretch follows one rhythm: 2 small acts → scene → 2 small acts → scene → 2 small acts → yawn → sleep (at most two scenes; the small acts come in a fixed rotation, not at random). The 3D stare after 9 s idle lasts about 3.5 s instead of until the next input. Also switches on four 3D animations the model had but never ran: pounce at a nearby cursor, stretch after waking and in the idle pool, loaf while asleep, tail flick in the idle pool. Step 1: 3D; step 2: 2D (same rules; scenes run inside `KuroCatEngine.update()`, the butterfly reuses the 3D flight maths). Plans `docs/superpowers/plans/2026-12-03-idle-scenes-3d.md` and `docs/superpowers/plans/2026-12-04-idle-scenes-2d.md`

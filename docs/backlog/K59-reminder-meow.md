# K59: Reminder meow

Status: done (2026-12-13, PR #18, shipped in 1.2.2)

Effort: small

## Problem

The user wanted the cat to meow when a reminder is due: a new mood with a random free meow, once per reminder, never during a game, not again when the bubble is left alone, a switch in the Sound card, at the app's one volume

## Work

Four meows cut from public-domain / CC0 Wikimedia Commons recordings (`crates/cat-audio/assets/meow0..3.mp3`, `SOURCES.md`), 64 kbps mono, levelled to about -20 dB. `Sound::Meow` picks one at random; it skips the purr switch but keeps mute and volume. `Mood::Meow` (1 s, the interaction emotion "meow"; not in the MCP tool's list) wakes the cat and plays the sound; blocked in privacy. The model opens the yawn's mouth at 60% and lifts the head a little (`meow_open` in `cat-scene3d`). `ReminderBubble` calls `onDue` once as a reminder's name shows (its dots phase ending, or a missed one after a sleep); `main.ts` meows unless `reminderMeow` is false, a game is on or privacy hides the bubble. Setting `reminderMeow` (missing: on), switch `sw-reminder-meow` under Typing & Click Sounds. The user's follow-up (2026-12-13): no sound at all while a game runs, the typing and click sounds and agent notices included (`play_sound` and `CatThread::apply` skip them while `is_game_active`)

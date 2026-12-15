# K67: Random hat daily

Status: done (2026-12-15)

Effort: small

## Problem

The user wanted a switch under the Hat row that puts another hat on the cat each day, when the computer becomes active again or the app starts; and the fish tag's rows (name, finish) right under the colours, in a card called Accessory instead of Style & Engine

## Work

Settings `randomHatDaily` (off), `randomHatDay`, the local date of the last change, and `randomHatLast`, the hat it picked. The cat window asks (`checkDailyHat` in `main.ts`) at launch, on a settings change and every hour while it is on (the user's choice; a minute was more than needed); timers stop in sleep, so the hat changes within an hour of waking on a new day, or of midnight on a computer left running. Rust decides (`wear_daily_hat`, `apply_daily_hat`): one change per date, never the hat already on or the one picked last (the user may have swapped it by hand), never "none". Switching it on changes the hat at once unless it already changed today; a hat picked by hand stays until the next day. `update_settings` keeps Rust's `randomHatDay` and `randomHatLast`, so a window's older copy cannot bring back yesterday. The card keeps its locale key `section_style`

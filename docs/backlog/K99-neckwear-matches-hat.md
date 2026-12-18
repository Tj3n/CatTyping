# K99: Neckwear matches the hat

Status: done (2026-12-18, shipped in 1.5.5)

Effort: small

## Problem

The collar or scarf kept one colour whatever hat the cat wore, so after a hat change by hand or by Random Hat Daily (K67) the user had to pick a matching neckwear colour again.

## Work

- `HAT_COLORS` next to `HAT_IDS` (`model/hats.rs`): one colour per hat. Measured once from each baked picture (the most common hue by triangle area, sampled at each triangle's centre, greys apart), then made lighter by eye, since the picture carries its baked shade. The bunny is nearly all white, so it takes its ears' pink; the watermelon takes its red flesh (54% of it), not the rind; the bat is the palette's black. The Christmas and party hats are built in code: their own red, and the party hat's yellow cone. The bow was measured from the screen, since the scarf shows about a tenth darker than its colour
- Setting `neckwearFollowHat`, off by default. `config::follow_hat` compares the settings before and after a change: with it on, a new hat (or the switch just turned on) gives the neckwear the hat's colour; a neckwear colour that changed is the user's own and turns the switch off. No hat, or no neckwear (`collarColor` "none"), keeps the colour
- Called from all three ways a hat changes: `update_settings` (the menu), `apply_daily_hat` (K67) and MCP's `update_settings` (`neckwearFollowHat` offered there too). The colour wheel's preview (K75) saves nothing, so a drag turns it off only when it commits
- The "Neckwear Matches Hat" switch under Random Hat Daily in the Looks tab; `menu.toggle_follow_hat` in all ten languages

Known: typing a name tag with no neckwear puts on a red collar (as before), which counts as a colour of the user's own and turns the switch off.

**Checked.** `config::tests::k99_neckwear_follows_the_hat_until_the_user_picks_a_colour`, the MCP `hat_and_neckwear_are_set_or_refused` case, the daily hat and locale parity tests, `node --test scripts/test-neckwear.mjs`, `npm run build`, clippy on both targets at the baselines.

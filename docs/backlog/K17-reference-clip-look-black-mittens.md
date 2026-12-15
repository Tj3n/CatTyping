# K17: Reference-clip look (Black Mittens)

Status: done (local)

Effort: medium

## Problem

The user's AI-made reference clip (its spec, with frames of the clip, was removed before the repo went public) uses KuroCat's drawing style but a different palette, posture and motion

## Work

Plan `docs/superpowers/plans/2026-12-02-black-mittens-skin.md`. New built-in skin `black-mittens` (not the default) with `motionStyle: "lively"`; the engine applies the clip's tuning only for such skins (`liveMotion`): deeper typing crouch, raised waiting paws, 1.65x mouse lean, almond blink, eyes-shut moments while typing, paw-side key bubbles, gold hearts, thinner tail, flat oval puck mouse fitted to the clip. For every skin: the puck mouse, longer whiskers that bow up like the clip (chord 7/21/30 deg), and key-mash annoyance needs 8 keys in 200 ms or over 15 keys/s (fast typing made the cat cross within a second). Not done: the clip's typing S-sway, a localized name-tag default for the new skin. Not checked: Windows, the 98/108 layouts

# K35: MCP control of the 3D cat

Status: done (local, 2026-12-03)

Effort: medium

## Problem

MCP could not switch to the 3D cat, pick its coat or change its colours; the 3D cat ignored the 2D skin's arm, paw and accent colours

## Work

`update_settings` takes `renderer` ('2d'/'3d'), `coat3d` ('' = Same as 2D, or one of the 16 model coats) and `coat3dColors`, tweaks per model coat: armColor, pawColor, eyeColor, rightEyeColor (odd eyes), earColor, innerEarColor, accentColor; merged per coat and field, '' clears a field, null clears a coat, bad input is an error and saves nothing; an MCP switch to 3D drops a peek. Same as 2D now carries the skin's arm, paw and accent colours (the default black cat's 3D accent turns lime). Checked in the app over MCP: the spec's example, arm/ear/inner-ear tweaks, a bad colour, menu saves keep the tweaks, null restores the coat, patch_cat arm/paw colours

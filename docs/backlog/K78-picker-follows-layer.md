# K78: The colour picker follows the chosen layer

Status: done (2026-12-16)

Effort: small

## Problem

After choosing a marking or a patch in the Customize tab, the colour picker stayed on the part edited before, so colouring the new layer took another click

## Work

- Choosing a marking turns the picker to Markings, a chest or face to Patches, and switching on "Dark face, legs and tail" to Dark parts (`LAYER_COLOR` in `src/menu/customizeModel.ts`, `choose` in `src/menu/customize.ts`)
- A layer with no such colour goes to Body: "None", the switch turned off, and Tortie and Calico, which have Colour A and B instead of Markings
- "Pattern on arms", the opacity sliders, Randomize and a failed save leave the picker where it is, unless its part no longer shows
- The accent's label is "Keyboard/Mouse", in all 9 languages. The colour still marks the selected skin in the menu too

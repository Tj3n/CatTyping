# K76: Rename a skin in the Customize tab

Status: done (2026-12-16)

Effort: small

## Problem

"Editing Custom (1) from Brown tabby" showed the name, but changing it meant going back to the list in the Looks tab

## Work

- The name is a button that turns into a field (`src/menu/customizeName.ts`). Enter, leaving the field or closing the menu saves; Escape or an empty name keeps the old one. A name another skin has gets a number, as in the Looks tab
- `Look.rename` calls `rename_custom_skin` in the menu's save queue, so it cannot cross a colour edit being saved
- A built-in coat has no name to change: its first edit makes the skin

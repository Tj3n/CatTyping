# K14: One source of truth for skins

Status: done (local)

Effort: small

## Problem

Looked like three copies

## Work

Already one in the app: `builtin_cats` (`src-tauri/src/cats.rs`) holds the six full skins and the menu and pet get them through `get_cats`. `DEFAULT_BUILTIN_CATS` (`src/catSkins.ts`) is a two-entry placeholder for the moment before `get_cats` answers and for the browser preview of the menu; its preview list read a third entry that does not exist, now removed. `website/src/builtinCats.ts` goes with K0.1

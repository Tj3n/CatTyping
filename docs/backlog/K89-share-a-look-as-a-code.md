# K89: Share a look as a short code

Status: done (2026-12-16, shipped in 1.5.2)

Effort: small

## Problem

The user wanted the look made in the Customize tab as a short code, in a field to copy from and paste into, so people can share their cats. The code should be as short as possible.

## Work

- The row **Cat code** at the bottom of the colour picker's card (`src/menu/customizeCode.ts`). It shows the code of the look on screen, built-in coats too, and follows every saved change
- A pasted code applies at once; a typed one waits for Enter, since a half-typed code can be another cat's. Text that is no code does nothing, and leaving the field or Escape brings the look's own code back
- A button beside it goes back one change at a time, pasted codes, Randomize and every other edit alike, until the user leaves the tab or closes the menu (`back` in `customizeLook.ts`). It takes the place of the Undo that showed after Randomize
- `src-tauri/src/customize/look_code.rs` makes and reads the codes, the command `use_look_code` adds one, `drop_added_look` takes a change back that made a new skin
- All fields make one large number, written in base 62 (`0-9A-Za-z`, so a chat does not take it for formatting). Unset fields at its end cost nothing. One character is a checksum
- Lengths: a built-in coat 1-2 characters, one ready-made colour 3, Randomize 8 to 16 (half of them 13 or less), each colour from the wheel about 3 more

## Decisions

- A pasted code always becomes a new skin, so it never overwrites a cat. Going back removes that skin again, unless the user has named it since
- Shorter over exact: a colour from the wheel is off by at most 4 of 255 a channel, an opacity goes to the nearest 5 %. Ready-made colours stay exact
- Colours and layers that change nothing on the cat are left out
- Not in the code: the skin's name, hat, scarf, collar and tag
- A drawn skin (made by an agent without a base coat) has no code: it has dozens of fields of its own. Pasting works there too
- The lists the code counts in (coats, shapes, ready-made colours) are part of the format. A new coat needs a second format beside the old one, with another checksum seed; the test `shared_codes_keep_their_look` fails until then

## Checked

In the release app on macOS: pasting with Cmd+V (a code broken over two lines), a wrong code, a colour edit giving a new code, going back over both to the coat from before, and no way back after leaving the tab or closing the menu. Copy in an earlier layout of the row. 600 made-up looks give the same cat back in the tests. Not checked: Windows by hand, the other nine languages on screen

## Open

- The MCP tools do not take or give codes

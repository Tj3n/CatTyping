# K73: Check for updates button

Status: done (2026-12-16)

Effort: small

## Problem

A 1.3.0 on another machine did not offer 1.3.1. The menu asks GitHub once a day and keeps the answer (K66), and 1.3.1 came out 23 minutes after 1.3.0: a menu opened in between kept "1.3.0 is the latest" for 24 hours, and nothing let the user ask again

## Work

- "Check for updates" in the menu's footer, at its left end, with Quit at the right end (`checkForUpdate` in `src/menu/side/footer.ts`). It asks GitHub whatever the stored answer's age (`askLatestRelease` in `src/menu/updateCheck.ts`) and stores the new one
- A newer release: the "New version" link and Update take the button's place. None: the button says so. A failed check: it says so and can be clicked again. The label is back to "Check for updates" when the menu opens again
- The daily check is as it was

**Checked.** On macOS an app built as 1.3.0 with an old stored answer showed the button, and one click brought "New version 1.3.1" and Update. In headless Chrome the four labels, the new version and the keyboard focus in all 9 languages. Not checked: the button on Windows by hand, and the update itself from 1.3.0 to 1.3.1

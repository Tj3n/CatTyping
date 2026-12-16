# K27: Two-column menu

Status: done (local; commit f96d142 says K24 by mistake)

Effort: small

## Problem

The menu window was 298 × 608 pt and scrolled; the Renderer row sat inside the Looks tab; the accent was lime

## Work

The menu window is 590 pt wide (`SIDE_MENU_LOGICAL_W`) and each tab lays its cards out in two `menu-col` columns. Its height follows the open tab: `side/tabs.ts` (in `menuMain.ts` before K72) measures the tab (ResizeObserver: tab switch, a card opening, the status banner) and calls `set_context_menu_height`; an open menu keeps its top edge so the tab bar stays under the pointer (a tray menu above a bottom taskbar keeps its bottom edge instead), the next open is placed with the remembered height (480 pt before the first report), and only a tab taller than the screen scrolls. Measured in 3D on a 1080p screen: Looks 480, Interact (all cards open) 542, System 507 pt. The Renderer row is a card above the tabs, its 3D note a hover tooltip on an info icon. The character list shows the 2D skins in 2D and the model's coats in 3D (plus "Same as 2D", which draws the 2D skin on the model); picking a 2D skin no longer clears the 3D coat, so each mode keeps its own pick. Accent is yellow-orange `#ffb03b` in `style.css` and `pet.css`; the skins' own accents are unchanged, and the working agent bubble stays lime so it does not look like the amber waiting bubble. The inline fallback menu (`index.html`) keeps one column and the Renderer row in its old place

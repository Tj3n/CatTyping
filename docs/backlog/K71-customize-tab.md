# K71. Customize tab

Status: done (2026-12-16), user review pending.

The user: change the cat much more deeply from the menu, with no MCP and no hooks: ears, each eye, body, the common cat patterns with a colour for every part, tail, arms, paws, keys and mouse. About ten ready-made muted colours, and a wheel for the rest. Later additions: the MCP tools take all of it, every built-in coat can be the start without changing how it looks, and a Randomize button that keeps to the ready-made colours.

Design: `docs/superpowers/specs/2026-12-15-customize-tab-design.html`. Plan: `docs/superpowers/plans/2026-12-15-customize-tab.md`.

**How it works.** A custom skin keeps its base coat and, over it, layers (`coat3dStyle`) and colours (`coat3dColors`); both hold only what the user set.

- Layers: Markings (none, tabby, mackerel, classic, spotted, rosette, ticked, tortie, calico), Patches on the chest (none, locket, light, tuxedo, cow, van) and the face (none, muzzle, blaze), dark face, legs and tail. Each has an opacity; markings can stay off the arms.
- `cat-scene3d` `model/style.rs`: `styled_coat` puts the layers and colours on a coat, `look_in_effect` reads any coat as options, which is why the tab opens right on every built-in coat and drawn skin.
- `src-tauri/src/customize.rs`: `customize_state`, `customize_cat` (saves; the first edit of a built-in coat makes a new skin), `preview_customize` (shows an edit without saving).
- `src/menu/customize.ts` is the tab, `customizePage.ts` its markup, `customizeLook.ts` the previews, saves and undo, `customizeControls.ts` the opacity sliders and the list of parts, `customizeModel.ts` its choices without the page, `colorPicker.ts` the palette, wheel and hex field, `palette.ts` the ten colours.
- The wheel is iro.js (`@jaames/iro`, MPL-2.0, with `preact`).
- The cells' pictures come from the renderer: `scripts/customize-cells.sh` bakes `src/menu/customize-cells.webp`. Run it again when a pattern or the model changes.
- The accent colours the keys, the mouse and the skin's cell in Looks.
- MCP: `upsert_cat`, `patch_cat` and `update_settings` take the same layers and colours. `patch_cat` replaces a skin's whole `coat3dStyle` or `coat3dColors`, `update_settings` adds to them.
- A `cats.json` that can't be read shows no custom skins and is never saved over (`save_custom_cats`).

**Decisions.** Not every mix has to look good. New patches and markings start slightly see-through, so they blend into the fur. The menu's saves run one after another (`inOrder` in `src/menu/side/save.ts`): `update_settings` sends every setting, so one that overtook an edit would bring the old look back.

**Checked** in the release app on macOS: layers, dragging the wheel (the cat follows), one eye, upper arms, accent, Randomize and Undo, a start from Siamese, scarf and witch hat over a pattern, the raised paw while scrolling, quit and reopen, closing the menu in mid-drag, and the three MCP tools over HTTP (a refused value changes nothing). The menu's clicks, keyboard use and failed saves in headless Chrome, 9 languages. Idle CPU with a custom skin 10.3 %, with the plain coat 10.7 %. Dragging the colour wheel takes about 80 % of one core (menu open and still: 9.5 %) and drops back on release; memory goes from 154 to 191 MB during a drag, then 164, and a second drag adds nothing. The heaviest coat takes 54 % at 60 frames a second. Every control has a name and a state in the accessibility tree. Not checked: Windows by hand, a run with VoiceOver.

**Left for later.** A skin with a hand-written bad value refuses other edits until that value is replaced. An agent's save and a menu edit in the same milliseconds can lose one of the two. A settings file that can't be written after a first edit is not reported. The Accent dot is empty on a drawn skin whose accent is not a hex colour. A screen reader reads the ten ready-made colours as hex codes, and the wheel has no keyboard control (the hex field and the ready-made colours do).

# K71. Customize tab

Status: done (2026-12-16), user review pending.

The user: change the cat much more deeply from the menu, with no MCP and no hooks: ears, each eye, body, the common cat patterns with a colour for every part, tail, arms, paws, keys and mouse. About ten ready-made muted colours, and a wheel for the rest. Later additions: the MCP tools take all of it, every built-in coat can be the start without changing how it looks, and a Randomize button that keeps to the ready-made colours.

Design: `docs/superpowers/specs/2026-12-15-customize-tab-design.html`. Plan: `docs/superpowers/plans/2026-12-15-customize-tab.md`.

**How it works.** A custom skin keeps its base coat and, over it, layers (`coat3dStyle`) and colours (`coat3dColors`); both hold only what the user set.

- Layers: Markings (none, tabby, mackerel, classic, spotted, rosette, ticked, tortie, calico), Patches on the chest (none, locket, light, tuxedo, cow, van) and the face (none, muzzle, blaze), dark face, legs and tail. Each has an opacity; markings can stay off the arms.
- `cat-scene3d` `model/style.rs`: `styled_coat` puts the layers and colours on a coat, `look_in_effect` reads any coat as options, which is why the tab opens right on every built-in coat and drawn skin.
- `src-tauri/src/customize.rs`: `customize_state`, `customize_cat` (saves; the first edit of a built-in coat makes a new skin), `preview_customize` (shows an edit without saving).
- `src/menu/customize.ts` is the tab, `customizeModel.ts` its choices without the page, `colorPicker.ts` the palette, wheel and hex field, `palette.ts` the ten colours.
- The wheel is iro.js (`@jaames/iro`, MPL-2.0, with `preact`).
- The cells' pictures come from the renderer: `scripts/customize-cells.sh` bakes `src/menu/customize-cells.webp`. Run it again when a pattern or the model changes.
- The accent colours the keys, the mouse and the skin's cell in Looks.
- MCP: `create_custom_cat`, `update_custom_cat` and `customize_3d_cat` take the same layers and colours.

**Decisions.** Not every mix has to look good. New patches and markings start slightly see-through, so they blend into the fur. The menu's saves run one after another (`inOrder` in `menuMain.ts`): `update_settings` sends every setting, so one that overtook an edit would bring the old look back.

**Checked** in the release app on macOS: layers, dragging the wheel (the cat follows), one eye, upper arms, accent, Randomize and Undo, a start from Siamese, scarf and witch hat over a pattern, the raised paw while scrolling, quit and reopen. Idle CPU with a custom skin 10.3 %, with the plain coat 10.7 %. Not checked: Windows by hand.

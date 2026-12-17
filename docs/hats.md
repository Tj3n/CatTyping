# Adding a hat

How a generated 3D model (`.glb`) becomes a hat in the app. Background: `docs/backlog/K61-hats.md`, sway in `K63-swaying-accessories.md`; the last one made this way is `K90-bat-mask.md`.

Needs Blender and oxipng (`brew install oxipng`).

## 1. Look at the model

Render it from the front, side, back, top and below. Check for logos or text (K61's first bat cowl was dropped for one), and note in Blender units where the cat's eyes or face must come: that point is the `anchor`.

## 2. Register it

- `crates/cat-scene3d/assets/accessories/<id>/manifest.json`: copy another hat's. `hides_ears`, `"bones": []` for now
- `HAT_IDS` in `model/hats.rs` and `MODULES` in `model/accessory.rs` (both have a length)
- `menu.html`: an `<option>` in `#hat-select`; `locales/*.json`: `hat_<id>` in all ten
- README (the count and the list), the header comment in `hats.rs`, a backlog item

Settings, Random Hat Daily and the MCP tool read `HAT_IDS` and need nothing.

## 3. Bake: cut down, fitted, lit

```sh
blender -b --factory-startup -P scripts/hats/bake.py -- <model.glb> crates/cat-scene3d/assets/accessories/<id>/model.hat '<json>'
```

The options are in the script's header. What worked:

- `"tris": 16000`, as every hat
- The head is an ellipsoid with radii 0.86, 0.66, 0.70 (x, y up, z front) round the origin; the eyes are at x ±0.33, y 0.31, z 0.56, 0.49 wide and 0.36 high
- `squash` for a crown that stands too high, `taper` for one that is too wide, `flare` for flaps and strings that sink into the head or chest
- Pompoms: `balls`, or an uneven `s` makes them egg-shaped
- Paler than the picture, or grey in the shadows: less `sun` and a `rich` over 1 (the pig: [1, 1.45, 1.6]). A bake that changes only light and colour keeps the mesh, so the painting too
- Dark patches where parts lie close together (folded ears): a smaller `cage` and `ray` (the pig: 0.03 and 0.1)
- Something that hangs where it should not (the bow's tails): `cut` takes it off at a plane and closes the hole. Put the plane where the cut is out of sight, and look at the model from below after it
- Light: the default suits coloured felt and fur. A dark or smooth hat needs `gloss` (the bat: `"gloss":0.35,"ambient":0.07,"sun":1.1`), or it comes out flat and grey

Render it (`scripts/hats/sway-preview.sh <id>`) and compare with the user's picture. Look at `poses-<id>.png`: the head straight and turned as far as it goes left, right, up and down. In all five the head must not come through, no gap may open under the brim (looking up shows it) and the eyes must stay clear. Small corrections go in the manifest's `fit`, with no new bake.

Keep the json in the backlog item: it is the only record of how the hat was made.

## 4. Moving parts (only when the user wants them)

A hat without them keeps `"bones": []`; add its id to the exception in `swaying_hats` (`model/tests.rs`) and in `every_built_in_module_loads` (`accessory.rs`).

With them, the user paints what moves, on the baked mesh. A bake after that keeps the painting (it is carried over to the new mesh), but run `save` again: the manifest's vertices are the old mesh's.

1. `blender -P scripts/hats/paint.py -- open <id>` opens the hat with a round brush. Drag over what moves: it turns orange; Ctrl takes it back. The brush takes only what is in sight, so turn the view to reach the back. It saves by itself; quit when done
   - When nearly all of it moves: `open <id> all` starts with everything orange, and Ctrl takes off what stays still. Alt+Z lets the brush through to the back
   - Something must stay still, or nothing holds the hat to the head
2. `blender -b -P scripts/hats/paint.py -- save <id>` writes it to the manifest. Pieces that do not touch become parts of their own, each new one with one firm bone (it tilts whole). For a part that bends (a fin, a string, a long cone) put more `points` in and take `"firm"` out
   - A key swings a bone by how upright it is, so a level one (as `save` makes for a drooping ear) hardly moves: lean it up by hand
3. Pick the `feel` (`model/sway/feel.rs`) and `sway` (0.6 for most hats), then look at `sway-preview.sh`'s clip

## 5. Before the commit

- Optimized: at most 16,000 triangles, and the picture packed by oxipng, which `bake.py` runs itself. If a trial bake skipped it to save time, bake once more with it. To check, take the PNG out of `model.hat` (the file's header is in `bake.py`) and run `oxipng -o max -Z --strip all`: it must not get smaller. A hat is 0.6 to 1.9 MB
- The affected tests through `scripts/test-rust.sh`, and a look in the app

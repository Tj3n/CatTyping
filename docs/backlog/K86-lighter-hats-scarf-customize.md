# K86: Lighter hats, scarf and Customize tab

Status: done (2026-12-16), looked at by tests only, not by eye in the app

Effort: medium

## Problem

A review of the hats, the scarf and the Customize tab found memory that was never given back, slow spots and two bugs. The cat had to look exactly the same after

## Work

- A hat or scarf taken off frees its GPU texture (about 5.6 MB each); before, every one ever worn stayed
- The scarf's collision grid goes through the wrap's vertices, not every cell over every vertex. It was built at every launch, worn or not
- The scarf's colour comes from two small tables, and the PNG crates are built for speed
- The hat and scarf pictures are packed with oxipng, every pixel kept. `scripts/hats/bake.py` now needs it (`brew install oxipng`)
- A repaint that gives the same drawing no longer draws and uploads the texture again, so an eye colour does not repaint the fur
- Bug: the first edit of a built-in coat showed the old coat for one frame on release
- Bug: renaming or deleting a skin read the skins file before taking the lock, so it could undo an edit saved at that moment. Found by reading, not reproduced

| | Before | After |
|---|---|---|
| Building the model at launch | 27.8 ms | 13.0 ms |
| Putting a hat on | 7.6-9.3 ms | 4.9-6.2 ms |
| A new scarf colour | 9.7 ms | 5.8 ms |
| Memory after trying every hat and the scarf | 195 MB | 157 MB |
| Hat and scarf files | 11.70 MB | 10.16 MB |
| Textures painted for an eye colour (plain to ticked fur) | 0.46-4.4 ms | 0-0.06 ms |
| Working out the skin for one preview | 82 µs | 33-37 µs |

## Left

- Dragging the colour wheel still takes about 60 % of a core while it lasts, a third of it WebKit drawing the wheel; the user is fine with it
- WebP instead of PNG would save 1.7 MB more, but a hat takes longer to put on and it needs another crate
- The new `bake.py` was not run from start to end

# tiles: the cut tileset art

Stage: 1. Feature
Status: not yet QA'd. Mostly for reference; the maps themselves are QA'd in `mapgen`.

Run: `cargo run`, then pick the `tiles` scene in the debug window.

Every piece the game cuts from the downloaded tilesets, after recoloring.
Left and right turn the pages:
- dungeon, forest, town and store **tiles** (the atlas, with slot numbers)
- dungeon, forest, town and store **props** (every variant)
- the **walker** (walk and idle sheets; walking and standing in four directions)

The debug window lists every prop's source rect. Sources and licenses are in
CREDITS.md, and the exact rules are in `docs/spec/world.md` (Cut art).

## Check
- [ ] Anything cut badly: a sliver of a neighbouring tile, a missing edge, a seam
- [ ] Anything that should be swapped for a different piece of the pack
- [ ] The walker in all four directions, walking and standing

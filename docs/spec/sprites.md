# Enemy sprites (stand-ins)

Enemies are figures cut out of old paintings and prints. The cut-out PNGs
are full color, one PNG pixel per screen pixel. The game pixelates them at
run time and draws its own flattened shadow (sprite_fx.md). The sources are
in `assets/source/enemy_art/`; the credits and their open questions are in
CREDITS.md.

## Cutting out

Run `python3 -I tools/cutout_sprites.py [NAME ...]`. It needs Pillow, NumPy and SciPy, and writes `assets/enemies/NAME.png`. The script is the exact record: the crops, key functions, polygons and numbers for every sprite are in its `SPRITES` table.

Steps for each sprite:
1. **Crop.** Join the `pieces` crops edge to edge. For the triptych this closes the gutter between panels.
2. **Key.**
   - The mask is the color `key` OR the `include` polygons, AND the `limit` polygons when a sprite has any.
   - Binary opening with `open` iterations (drops thin lines and speckle), then closing with `close` iterations.
   - Fill enclosed background holes smaller than `fill` px.
   - Remove the `exclude` polygons and the pixels matching `never`.
   - Drop components smaller than `speck` px.
3. **Resize.**
   - Trim to the mask's bounds and resize to `height` with a box filter.
   - RGB is premultiplied by the mask and then divided by the resized mask.
   - Alpha is 255 where the resized mask is ≥ 0.5, otherwise 0. Transparent pixels are all-zero.
   - Empty bottom rows are dropped, so the feet are on the bottom row.

| Sprite | Source | Key | Outline | Height |
|---|---|---|---|---|
| ogre | blue oni painting | blue skin (`b−r > 30`, `b−g > 10`) | include polygons: horns, hair, ear, bracelets, loincloth, anklets, claws | 180 |
| tiger | black tiger painting | dark ink (mean < 120) or saturation > 0.35 | exclude: the cloud symbol | 200 |
| leonard | Dictionnaire Infernal engraving | not paper (mean < 185 or saturation > 0.3) | limit: hand-traced figure and sword | 205 |
| death | manuscript miniature | not sky, grass or gilt; never sky or grass | limit: hand-traced figure | 210 |
| dragon | Chinese print | not yellow paper and not pink cloud; never yellow paper | limit: rough outline | 200 |
| gashadokuro | Kuniyoshi triptych, middle and right panels | light and unsaturated (bone); never saturation > 0.33 | exclude: people, cartouches, straw | 200 |

The test `stand_ins_are_clean_cutouts` checks that alpha is only 0 or 255, that every sprite is ≤ 320 px tall (the battle layout needs ≤ 210), and that the bottom row has opaque pixels.

## In the game (`src/game/enemies.rs`)

`STAND_INS` holds each sprite's name and PNG bytes, in this order: Ogre, Tiger, Leonard, Death, Dragon, Gashadokuro.

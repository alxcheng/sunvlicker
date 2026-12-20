# Credits

Everything SUNVLICKER uses that we didn't make. Add an entry the moment an
asset arrives, here and in `src/game/credits.rs` (a test checks they match).
The in-game credits screen reads `src/game/credits.rs`.

## Music

### "ambient" by Treethletress999
- Source: https://freesound.org/s/683404/ (Freesound; uploaded 2023-04-10; "An ambient piano", 1:24)
- Author: Treethletress999, https://freesound.org/people/Treethletress999/
- License: Creative Commons Attribution 4.0 (CC BY 4.0), https://creativecommons.org/licenses/by/4.0/
- Changes: converted from MP3 to 16-bit WAV (16 kHz mono) for playback; looped on the title screen.
- Files: `assets/music/ambient_piano_by_treethletress999.mp3` (original), `assets/music/ambient_piano_by_treethletress999.wav` (played)
- Used on: the title screen (main menu)

### "136 BPM Industrial Ambient Loop #13985 (WAV)" by looplicator
- Source: https://freesound.org/s/808988/ (Freesound; uploaded 2025-05-28; 0:14.117 loop, 44.1 kHz stereo WAV)
- Author: looplicator, https://freesound.org/people/looplicator/
- License: Creative Commons Attribution 4.0 (CC BY 4.0), https://creativecommons.org/licenses/by/4.0/
- Changes: renamed; converted from 32-bit to 16-bit WAV (same rate and channels) for playback; looped in battle.
- Files: `assets/source/music/industrial_ambient_loop_136bpm_by_looplicator_original.wav` (original), `assets/music/industrial_ambient_loop_136bpm_by_looplicator.wav` (played)
- Used in: battles

## Ambience

### "ambient01_office.wav" by AniCator
- Source: https://freesound.org/s/25450/ (Freesound; uploaded 2006-11-10; "Seamless Office Ambient", 0:11.49, 44.1 kHz stereo WAV)
- Author: AniCator, https://freesound.org/people/AniCator/
- License: Creative Commons Attribution 4.0 (CC BY 4.0), https://creativecommons.org/licenses/by/4.0/
- Changes: renamed; played at half speed (an octave lower, 23 s loop); looped under the title theme.
- File: `assets/music/office_room_tone_loop_by_anicator.wav`
- Used on: the title screen (main menu), under the title theme

## Effects

### "Free Effect Bullet Impact Explosion 32x32" (V1) by bdragon1727
- Source: https://bdragon1727.itch.io/free-effect-bullet-impact-explosion-32x32 (itch.io; "name your own price"; 45 animations in 5 colors)
- Author: bdragon1727, https://bdragon1727.itch.io/
- License (from the page):
  - free to use in non-commercial games
  - **for a commercial game, contribute (any amount) on the page before release**
  - may be modified
  - may not be resold or redistributed as an asset
- Changes: only the yellow sheet is used. `tools/cut_fx.py` cuts it into 47 strips (4 frames each), keeps only the shape (hard alpha, flat white), and the game draws each as one opaque color.
- Files:
  - `assets/source/fx/free_effect_bullet_impact_explosion_32x32_v1_by_bdragon1727.rar` (the original download)
  - `assets/fx/impact/00.png` … `46.png` (played)
- Used in: battle hits; the `impact_fx` browser

## Enemy art

Stand-in enemies, cut out of paintings and prints by `tools/cutout_sprites.py`
(background removed, resized). The originals are in `assets/source/enemy_art/`.
**Four sources are unconfirmed:** find the artist, source and license for
each before release, or replace the art.

### "Takiyasha the Witch and the Skeleton Spectre" (c. 1844) by Utagawa Kuniyoshi
- Source: woodblock triptych; copy supplied by the developer (`takiyasha_and_the_skeleton_spectre_by_kuniyoshi.png`)
- Author: Utagawa Kuniyoshi (1797–1861)
- License: Public domain (the artist died more than 150 years ago)
- Changes: the gashadokuro (the giant skeleton) is cut out of the middle and right panels, with the gutter between them closed
- File: `assets/enemies/gashadokuro.png`

### "Leonard", Dictionnaire Infernal (1863), drawn by Louis Le Breton, engraved by Jarrault
- Source: Collin de Plancy, Dictionnaire Infernal (1863); copy supplied by the developer (a photo of a canvas print, `leonard_dictionnaire_infernal.png`)
- Author: Louis Le Breton (drawing), Jarrault (engraving)
- License: Public domain
- Changes: the figure and sword are cut out of the landscape
- File: `assets/enemies/leonard.png`

### Death, illuminated manuscript miniature (artist unknown)
- Source: to be confirmed; copy supplied by the developer (`death_manuscript_miniature.png`)
- Author: Unknown illuminator
- License: Unconfirmed (likely public domain: a late-medieval manuscript; check the holding library's terms for the photo)
- Changes: Death cut out of the scene
- File: `assets/enemies/death.png`

### Blue oni painting (artist unknown)
- Source: to be confirmed; copy supplied by the developer (`blue_oni_ogre_painting.png`)
- Author: Unknown artist
- License: Unconfirmed
- File: `assets/enemies/ogre.png`

### Black tiger painting (artist unknown)
- Source: to be confirmed; copy supplied by the developer (`black_tiger_painting.png`)
- Author: Unknown artist
- License: Unconfirmed (it may be a recent, copyrighted work)
- File: `assets/enemies/tiger.png`

### Chinese dragon print (artist unknown)
- Source: to be confirmed; copy supplied by the developer (`chinese_dragon_print.png`). It was a watermarked stock-site preview, so get a clean copy from the original source.
- Author: Unknown artist
- License: Unconfirmed
- File: `assets/enemies/dragon.png`

## Map art

Tilesets for the map demo. The original downloads are kept in
`assets/source/tiles/`, and the sheets the game reads are in `assets/tiles/`.

**Changes (all packs used):** pieces are cut from the sheets at run time by
`src/ui/cut_tiles.rs` and recolored. Each pixel's brightness is mapped onto
the area's 5-color palette ramp (`src/ui/tile_art.rs`). Several pieces are
recombined into wall autotiles, and text on signs is blanked. **These are
modified versions of the originals.**

### Horror House Tileset by Asset Bakery
- Source: https://assetbakery.itch.io/horror-house-tileset (itch.io, free)
- Author: Asset Bakery, https://assetbakery.itch.io/
- License (from the page): free for commercial and non-commercial use. Don't share or resell the pack itself. Modified versions must be marked as modified.
- Changes:
  - recolored
  - dungeon walls rebuilt from its wall border colors
  - the HELL/LOVE sign's lettering blanked
  - only the last pentagram frame used
- Files: `assets/source/tiles/horror_house_tileset_by_asset_bakery.zip` (original), `assets/tiles/horror_house.png`, `assets/tiles/horror_house_pentagram.png`
- Used in: dungeon floors and walls, room furniture, hung pictures and signs, town signs and windows

### Character Templates Pack 4.1 by Eris Esra
- Source: https://erisesra.itch.io/character-templates-pack (itch.io)
- Author: Eris Esra, https://erisesra.itch.io/
- License (from the pack): may be used in games; credit appreciated; the templates may not be resold as templates.
- Credit line: "Original character template created by Eris Esra: https://erisesra.itch.io/character-templates-pack"
- Changes: the 16x32 walk and idle sheets only, recolored toward off-white; left is the right-facing row mirrored.
- Files: `assets/source/tiles/character_templates_4.1_by_eris_esra.zip` (original), `assets/tiles/walker_walk.png`, `assets/tiles/walker_idle.png`
- Used for: the map walker

### GameBoy Assets and Sprites v1.2 by MaterialFuture
- Source: https://materialfuture.itch.io/gameboy-assets (itch.io)
- Author: MaterialFuture, https://materialfuture.itch.io/
- License (from the page): "Free to use GameBoy assets for GB Studio, Tiled, Aesprite, or whatever you want".
- Changes: recolored to the forest ramp; tree mass cut into a canopy autotile.
- Files: `assets/source/tiles/gameboy_assets_v1.2_by_materialfuture.zip` (original), `assets/tiles/gb_outdoor.png`, `assets/tiles/gb_*.png`
- Used in: forest grass, canopy, trunks, dead trees, bushes, boulders, pebbles, signpost, the clown

### 16x16 Outdoors Tileset by Alex's Assets
- Source: https://alexs-assets.itch.io/16x16-outdoors-tileset (itch.io)
- Author: Alex's Assets, https://alexs-assets.itch.io/
- License: CC0 (public domain dedication)
- Changes: sand and water blobs recolored and cut into autotiles.
- Files: `assets/source/tiles/16x16_outdoors_tileset_by_alexs_assets.zip` (original), `assets/tiles/outdoors.png`
- Used in: forest paths and ponds

### Azul by Adam Saltsman
- Source: https://adamatomic.itch.io/azul (itch.io)
- Author: Adam Saltsman, https://adamatomic.itch.io/
- License: public domain
- Changes: recolored to the town ramp; roofs and faces rebuilt from its ledge colors.
- Files: `assets/source/tiles/azul_by_adam_saltsman.zip` (original), `assets/source/tiles/azul_reference.png`, `assets/tiles/azul_tiles.png`
- Used in: town streets, plazas, steps, walls, doors, windows, fences, poles

### GB Studio 7-11 Tileset by Reakain
- Source: https://reakain.itch.io/gb-studio-7-11-tileset (itch.io)
- Author: Reakain, https://reakain.itch.io/
- License (from the page):
  - free for free and commercial use, and may be modified
  - don't redistribute or resell it
  - no hate speech, NFTs or AI training
  - credit appreciated
- Changes:
  - recolored
  - only the floor, cold cases, shelves, counter and cat are used
  - **no logo, storefront or lettering** ("SLUSH"/"SLURP" left out)
- Files: `assets/source/tiles/gb_studio_7-11_tileset_by_reakain.zip` (original), `assets/tiles/store.png`
- Used in: the town's store rooms

### Downloaded, not used yet

These are kept in `assets/source/tiles/` and nothing from them ships.

- **Monochrome Caves** by Adam Saltsman, https://adamatomic.itch.io/mc-caves. Public domain. Side-view platformer tiles. File: `monochrome_caves_by_adam_saltsman.zip`.
- **Dracula's Manor** by Adam Saltsman, https://adamatomic.itch.io/dracula. Public domain. Side-view platformer tiles. File: `draculas_manor_by_adam_saltsman.zip`.
- **Bountiful Bits v3.2** by VEXED, https://v3x3d.itch.io/bountiful-bits. CC0. 10 px 1-bit tiles. File: `bountiful_bits_v3.2_by_vexed.zip`.
- **Expression Study Sheets** by Eris Esra, https://erisesra.itch.io/character-templates-pack. Same terms as the template. Blank faces, possibly for later dialogue portraits. File: `expression_study_sheets_by_eris_esra.zip`.

## Fonts

### ProggyClean by Tristan Grimmer
- Source: https://github.com/bluescan/proggyfonts (also bundled with macroquad 0.4 as its default font)
- License: MIT
- File: `assets/fonts/ProggyClean.ttf`
- Used for: all text (the glyph writing)

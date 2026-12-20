# SUNVLICKER

(The repository folder and crate are still named `turn-based`.)

A turn-based game in Rust with [macroquad](https://macroquad.rs) 0.4. It renders
at a fixed 800×600, letterboxed to any window. It's early: dialogue, menus, battle
mock-ups and generated top-down maps are in QA as feature scenes; the game
screen is a placeholder title.

## Start here (people and LLM agents)

Read in this order:

1. **This file**: what the project is and how work flows.
2. **[docs/QA.md](docs/QA.md)**: the working process: stages, the one command,
   debug window, tickets, Claude's checks. Required before changing anything.
3. **[docs/spec/](docs/spec/README.md)**: exact behavior of every system,
   precise enough to port to another language. Read the parts you'll touch.
   **`docs/design/`** holds design decisions and open questions:
   [battle.md](docs/design/battle.md) (battle mechanics) and
   [traversal.md](docs/design/traversal.md) (moving around the world).
4. **`qa/`**: per-scene QA checklists, and **`qa/tickets/`**: the tester's open
   feedback tickets.

`CLAUDE.md` is the short version of this for Claude Code.

## Assets (partly included)

Assets whose license allows sharing the files are in this repository: the music
and ambience (CC BY 4.0), the font (MIT), the Kuniyoshi and Dictionnaire Infernal
enemies (public domain), and the Outdoors (CC0) and Azul (public domain) tiles.

The rest are free to use, but their terms forbid or don't clearly allow
redistribution, so they are **not included**. The code embeds them at compile
time, so **a fresh clone doesn't build until you add them**:

| Missing files | Get them from |
|---|---|
| `assets/fx/impact/00.png` … `46.png` | [Free Effect Bullet Impact Explosion 32x32](https://bdragon1727.itch.io/free-effect-bullet-impact-explosion-32x32) by bdragon1727, cut with `tools/cut_fx.py` |
| `assets/tiles/horror_house.png`, `horror_house_pentagram.png` | [Horror House Tileset](https://assetbakery.itch.io/horror-house-tileset) by Asset Bakery |
| `assets/tiles/walker_walk.png`, `walker_idle.png` | [Character Templates Pack](https://erisesra.itch.io/character-templates-pack) by Eris Esra |
| `assets/tiles/gb_*.png` | [GameBoy Assets and Sprites](https://materialfuture.itch.io/gameboy-assets) by MaterialFuture |
| `assets/tiles/store.png` | [GB Studio 7-11 Tileset](https://reakain.itch.io/gb-studio-7-11-tileset) by Reakain |
| `assets/enemies/death.png`, `ogre.png`, `tiger.png`, `dragon.png` | No link: source and license not confirmed yet. Use any PNG cut-out with a transparent background |

The original downloads (`assets/source/`) aren't included either.
[CREDITS.md](CREDITS.md) has the author, source, license and changes for every asset.

On Linux the build also needs the ALSA development library
(Fedora: `sudo dnf install alsa-lib-devel`; Debian/Ubuntu: `libasound2-dev`).

## Quick start

```sh
cargo run                      # opens the scene under QA (debug build, with the debug window)
cargo run -- <scene>           # open a specific scene, e.g. textbox, dialogue, game
cargo run -- --probe all       # Claude's automated scene check (see docs/QA.md)
cargo test                     # unit tests
cargo run --release            # the real game start, no debug tools
```

In debug builds:

| Key | Action |
|---|---|
| Space / Enter | "next": finish typing, next page, next box |
| F1 | Show/hide the debug window |
| F2 | Layout guides |
| F11 | Write a feedback ticket (pauses the game) |
| F12 | Capture a screenshot (+ state and log) |
| Esc | Quit (or cancel a ticket being written) |

## How work flows (summary of docs/QA.md)

- **Roles.** The user is the *experience* QA tester and only ever runs
  `cargo run`. Claude builds features and is the *technical* QA: tests, probe,
  edge cases.
- **Scenes.** Every feature runs in its own small **scene**: test scenes in `src/dev/scenes/`, real screens in `src/game/`.
  `FOCUS` in `src/scene.rs` decides what `cargo run` opens. Claude changes
  it to whatever is being worked on.
- **Stages.** Each feature passes QA three times: **Feature** scene (with test
  content) → the **Screen** it belongs on → the full **Game** start.
- **Feedback.** The tester writes tickets with F11 (`qa/tickets/T001.md` + a
  screenshot). A ticket stays `status: open` until Claude fixes it and closes it.

## Repository map

```
src/
  main.rs             frame loop: scene update → draw → letterbox → debug window
  scene.rs            Scene contract, registry, FOCUS (what `cargo run` opens)
  engine/             platform layer                                  [ships]
    screen.rs           fixed 800×600 render target + letterboxing
    input.rs            keyboard → game actions
    logbook.rs          in-memory event log (dlog! macro)
    synth.rs            retro sound synthesizer (no sample files)
    audio.rs            playback + mute, WAV/OGG loading, looping Music
  ui/                 reusable game UI                                [ships]
    glyphs.rs           text drawing with flipped / mirrored letters
    text_box.rs         wrapped text in a box: font fitting, pages, typewriter
    dialogue.rs         chain of text boxes, typing timer, "next" button
    voice.rs            typing blips: which letters sound, at what pitch
    transition.rs       retro screen transitions (fade, iris, bars, mosaic, melt…)
    colors.rs           shared colors (OFF_WHITE e2eef8 = the game's white)
    menu.rs             menu trees + navigation; menu_view.rs draws them
    choice.rs           inline dialogue answers; conversation.rs branches
    menu_sounds.rs      move/confirm/back/error blips
    turn_strip.rs       battle turn strip (NOW, forecast, ghost, charge markers)
    battle_hud.rs       party cards and enemy HP labels
    battle_sounds.rs    placeholder battle sounds (hit punch, dust)
    effect.rs           frame-strip animations drawn in one opaque color
    damage_numbers.rs   damage numbers, digits popping up in turn
    map_tiles.rs        map tiles drawn by code (atlas per look, blob autotiles)
    tile_art.rs         bundled tileset sheets, recolored onto palette ramps
    cut_tiles.rs        which pieces of the tilesets become tiles, props, the walker
    map_visual.rs       generation data → what to draw: ground layers, autotiles, trees, row order
    map_render.rs       draws what map_visual says in 3/4 view, plus objects, walker, overview
    sprite.rs           battle sprites: pixelation, shadow, hit shake, warps, dissolving death
    backdrop.rs         warped battle backgrounds (EarthBound-style scanline distortion)
  game/               real game screens                               [ships]
    title.rs            the `game` scene (placeholder title)
    enemies.rs          stand-in enemies (cut out of paintings)
    battle/             battle rules: turn order (action value), success checks, music tempo
    world/              top-down maps: model, portals/sub-maps, dungeon, forest and town generators, rules
    credits.rs          every credit (matches CREDITS.md; the credits screen reads it)
    music.rs            bundled music (title theme + office ambience)
  dev/                debug builds only, compiled out of release
    debug_window.rs     the tester's debug window (F1/F2/F11/F12)
    tickets.rs          feedback tickets
    probe.rs            Claude's scripted scene runner
    scenes/             test scenes (stage 1) + test content wiring
assets/fonts/         the game font (ProggyClean), read for glyph metrics   [ships]
assets/enemies/       stand-in enemy cut-outs (tools/cutout_sprites.py) [ships]
assets/source/        original art kept for re-cutting (tiles/: the 10 downloaded tileset zips)
assets/tiles/         tileset sheets cut at run time (CREDITS.md, Map art)   [ships]
tools/                offline tools (sprite cutout)
assets/music/         music: original download + the WAV the game plays     [ships]
CREDITS.md            every outside asset: author, source, license, changes
assets/test/          test-only content (Cummings poems), used only by src/dev/
docs/QA.md        working process
docs/spec/        porting-grade specification
qa/<scene>.md     QA checklists
qa/tickets/       feedback tickets (tracked in git)
qa/screenshots/   F12 captures (not tracked)
qa/crashes/       crash reports (not tracked)
```

## Status

| Scene | What | Stage | QA |
|---|---|---|---|
| `menus` | main menu (centered) + battle menu (dialogue rect) + inline dialogue choices | Feature | in QA |
| `title` | title screen: sunvlicker + main menu over an illusion background | Screen | in QA |
| `impact_fx` | impact effects (bdragon1727 pack) as flat one-color shapes; pick the battle hit | Feature | in QA |
| `enemy_fx` | stand-in enemies (pixelated cut-outs), shadows, hit shake, warps, dissolving death | Feature | in QA |
| `mapgen` | generated top-down maps: forest, dungeon floors, rooms behind doors, stairwells, elevator, town and stores; art from the downloaded tilesets | Feature | in QA (current FOCUS) |
| `tiles` | the cut tileset art: atlases and props per style, the walker | Feature | not yet |
| `turn_order` | action-value turns: turn strip with preview ghost, charges, party cards, enemy HP, targeting | Feature | in QA |
| `battle_bg` | warped battle backgrounds (EarthBound/Giygas style), live levers | Feature | in QA |
| `transitions` | retro screen transitions between two demo screens | Feature | in QA (T010 fixed, recheck) |
| `sounds` | retro sound presets + typing voices, live levers | Feature | in QA |
| `dialogue` | 3-poem dialogue chain | Feature | in QA (T001 fixed, recheck) |
| `textbox` | single text box with layout sliders | Feature | not yet |
| `glyphs` | flipped/mirrored letter table | Feature | not yet |
| `textbox_edges` | text box edge cases | Feature | probe passes; not yet user QA |
| `game` | real game start (title placeholder) | Game | n/a |

`vendor/quad-snd/`: macroquad's audio backend with a fix for looping (see docs/spec/synth.md).

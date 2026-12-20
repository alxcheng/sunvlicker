# Specification

These documents describe the game precisely enough to rebuild it in another
language or engine. The Rust source is one implementation of this spec. When
they disagree, fix whichever one is wrong, and keep the two in step.

| Doc | Covers | Rust source |
|---|---|---|
| [screen.md](screen.md) | Fixed 800×600 game screen, letterboxing, screenshots | `src/engine/screen.rs` |
| [glyphs.md](glyphs.md) | Flipped and mirrored letters, font measurement | `src/ui/glyphs.rs` |
| [text_box.md](text_box.md) | Wrapping, font fitting, pages, typewriter, rules | `src/ui/text_box.rs` |
| [dialogue.md](dialogue.md) | Chains of text boxes, timing, the "next" button, typing voices | `src/ui/dialogue.rs`, `src/ui/voice.rs`, `src/engine/input.rs` |
| [synth.md](synth.md) | Retro sound synthesis: waves, envelope, pitch, filters, lo-fi, WAV, playback | `src/engine/synth.rs`, `src/engine/audio.rs` |
| [turn_order.md](turn_order.md) | Action-value turn order, charge markers, turn strip, party cards and enemy HP, battle layout | `src/game/battle/`, `src/ui/turn_strip.rs`, `src/ui/battle_hud.rs` |
| [sprites.md](sprites.md) | Stand-in enemies cut out of paintings: cutout tool, keys, outlines, sizes | `tools/`, `src/game/enemies.rs` |
| [effects.md](effects.md) | Impact effects: cutting the pack, playing a strip once in one opaque color, the battle hit | `src/game/effects.rs`, `src/ui/effect.rs`, `tools/cut_fx.py` |
| [sprite_fx.md](sprite_fx.md) | Pixelation, sprites on the floor, flattened shadow, hit shake, warps, dissolving death | `src/ui/sprite.rs` |
| [world.md](world.md) | Top-down maps: map model, ids and seeds, portals and sub-maps, dungeon/room/stairwell/elevator/forest generators, rules, code-drawn tiles, drawing | `src/game/world/`, `src/ui/map_tiles.rs`, `src/ui/map_render.rs` |
| [credits.md](credits.md) | Credits record, in-game credits lines and panel, title theme | `CREDITS.md`, `src/game/credits.rs`, `src/game/music.rs` |
| [colors.md](colors.md) | Shared colors: OFF_WHITE (e2eef8) is the game's white | `src/ui/colors.rs` |
| [menu.md](menu.md) | Menu trees, navigation, fit-to-content layout, inline dialogue choices, conversations, input actions | `src/ui/menu*.rs`, `choice.rs`, `conversation.rs` |
| [backdrop.md](backdrop.md) | Warped battle backgrounds: patterns, palette cycling, per-line sine distortion, layers | `src/ui/backdrop.rs` |
| [transition.md](transition.md) | Retro screen transitions: threshold maps, fade, mosaic, melt, push | `src/ui/transition.rs` |
| [scenes-and-tools.md](scenes-and-tools.md) | Scenes, startup, debug window, tickets, screenshots, log, probe | `src/scene.rs`, `src/main.rs`, `src/game/`, `src/dev/`, `src/engine/logbook.rs` |
| [content.md](content.md) | Test poems: source and transcription rules | `assets/test/poems/`, `src/dev/scenes/poems.rs` |

## Conventions used in every doc

- **Game text.** All player-facing text in the game is drawn with the glyph
  writing (`ui::glyphs::draw_flipped_text`, glyphs.md), never plain text.
  Debug overlays and dev scenes are exempt.
- **Coordinates.** Game space is 800 × 600 units, origin top-left, x right,
  y **down**. All game drawing uses game space. The window is in physical
  pixels and only `screen.md` deals with it.
- **Units.** Lengths are `f32` game units (= pixels at 1× scale). Font sizes are
  integer pixel heights (`u16`). Time is seconds (`f32`).
- **Characters.** A "character" is one Unicode scalar value (Rust `char`), not a
  byte and not a grapheme cluster. `"é"` written as one code point is 1
  character. Text counts, slicing and typewriter steps all use characters.
- **Colors.** RGBA floats in 0..1. Named colors are macroquad's:

  | Name | RGBA |
  |---|---|
  | BLACK | 0, 0, 0, 1 |
  | WHITE | 1, 1, 1, 1 |
  | DARKBLUE | 0.00, 0.32, 0.67, 1 |
  | YELLOW | 0.99, 0.98, 0.00, 1 |

- **Rounding.** `floor`, `round`, and casts are stated where they matter.
  "`as usize`" on a negative float gives 0 (saturates).

## Architecture

Each layer depends only on the layers below it:

```
dev/   (debug builds only)  debug window, tickets, probe, test scenes
  │
game/  (ships)              real game screens
  │
scene  (ships)              Scene contract + registry (game scenes + dev scenes in debug)
  │
ui/    (ships)              dialogue ─► text_box ─► glyphs;  dialogue ─► voice
  │
engine/ (ships)             screen, input, logbook, synth, audio
```

`game/` must not use `dev/`. In release builds `dev/` doesn't exist, which
enforces the rule. The scene registry is `game::SCENES`, preceded by
`dev::scenes::SCENES` in debug builds.

## Frame loop (`main`)

Once per frame, in this order (there is no quit key; closing the window quits):

1. `scene.update(dt, input)`: `dt` is the real frame time; `input` is read from
   the keyboard (`dialogue.md`).
2. Start drawing into the game screen (`screen.begin`), clear it to **DARKBLUE**,
   then `scene.draw()`. In debug builds, if guides are on, `scene.draw_guides()`.
3. `screen.present()` letterboxes the game screen into the window.
4. Debug builds only: the debug window handles its keys, draws itself, and may
   ask for a different scene (`scenes-and-tools.md`).
5. Wait for the next frame (vsync).

## Engine features a port needs

The engine has to provide each of these, or the port has to build its own:

1. **Off-screen render target** of 800×600 with nearest-neighbor sampling,
   which can be drawn scaled into the window and read back as an image.
2. **Text drawing** with an integer pixel size, a rotation about the text
   origin, and a horizontal scale that may be **negative** (to mirror).
3. **Text measuring** with the exact meaning given in `glyphs.md` (width = sum of
   advances, ascent, height).
4. **The font**: macroquad's built-in *ProggyClean* (a monospaced bitmap-style
   TTF). Metrics for reference are in `glyphs.md`.
5. **Filled and outlined rectangles, and lines.** Note the outline quirk in
   `text_box.md`.
6. **Immediate-mode UI** for the debug window: labels, buttons, checkbox,
   slider, combo box, and a movable window.
7. **PNG export** of an image.

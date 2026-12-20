# transitions: retro screen transitions

Stage: 1. Feature
Status: in QA (T010 fixed, recheck presets 1–3)

Run: `cargo run`

## Controls
- Space: play (overworld → battle, then back)
- Up / Down: pick a preset
- O: overview sheet, with every preset at 25% / 50% / 75%
- Debug window:
  - preset, Play, Reset levers, **Log as code**
  - auto-play all presets
  - **freeze + scrub** to stop at any moment
  - levers: out/in style, times, cell size, steps, flashes, white/black, seed
- F11: write a feedback ticket (includes all lever values) · F12: screenshot

## Check
- [ ] Every preset covers the whole screen before the new screen shows (no flash of the wrong screen)
- [ ] NES fade visibly steps (4 levels); Smooth fade doesn't
- [ ] Iris closes on the center and opens from it
- [ ] Doom melt and Zelda push go straight from one screen to the other, with no black in between
- [ ] Changing cell size and steps changes how chunky and choppy it looks
- [ ] Which presets fit the game, and where (battle start, room change, menu)? Tell me with F11 or "Log as code"

## Feedback log
- 2026-11-18: T013, added preset 2 "Dissolve (direct)" (new Crossdither style: dithers straight from one screen into the other, no black) and preset 3 "Cut to black" (hard cut, 0.5 s black, hard cut back). Closed.
- 2026-11-18: T010, favourites are Dissolve, SNES mosaic, Doom melt → moved to presets 1–3, Dissolve is the default; mosaic now blends the two screens while pixelated instead of fading to black. Closed.

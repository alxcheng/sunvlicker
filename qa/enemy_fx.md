# enemy_fx: enemy sprites and effects

Stage: 1. Feature
Status: in QA

Run: `cargo run`

Stand-in enemies cut out of the paintings you sent: Ogre, Tiger, Leonard,
Death, Dragon and Gashadokuro. Each is pixelated, stands on the floor with
an opaque flattened shadow, and appears in a battle mock-up: a battle
background behind and the battle text box below.

## Controls
- Left / Right: pick the target (the ▼ marker)
- Up / Down: put the next / previous enemy in the target's place
- H: hit. A very fast side-to-side shake plus a short warp burst.
- K: kill. A horizontal warp that grows while the sprite dissolves in your dither.
- R: revive everyone · Tab: next line-up · 1 / 2 / 3: number of enemies
- Debug window:
  - enemy 1 / 2 / 3: pick any enemy for each place
  - pixel art: pixel size (1 = the cut-out as is), color levels (0 = all colors), silhouette (solid black, on by default)
  - battle background (default Giygas), show background
  - Hit / Kill / Revive buttons, Log as code
  - hit: shake px, shake hz (30 = flips every frame), duration
  - burst, death and idle warps: distortion (Horizontal / Interlaced / Vertical), amplitude, frequency, speed, compression; the same levers as the battle backgrounds
  - death duration
  - shadow: length, lean, darkness
- F11: feedback ticket · F12: screenshot

## Check
- [ ] Cut-outs: clean edges? Anything missing or left in (paper, straw, clouds)?
- [ ] Pixel size: 2 by default (T025).
- [ ] Color levels: want fewer colors?
- [ ] Shadow: opaque, length 0.3 (T025). It runs behind the text box; fine?
- [ ] Sizes relative to each other (the gashadokuro is a wide boss)
- [ ] Hit shake: fast enough? Far enough?
- [ ] Hit warp burst: wanted? Which distortion?
- [ ] Death: warp plus dissolve speed and strength
- [ ] Idle sway (off by default): want some?

## Feedback log

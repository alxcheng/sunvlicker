# battle_bg: warped battle backgrounds

Stage: 1. Feature
Status: in QA

Run: `cargo run`

EarthBound-style backgrounds: a tiled pattern, palette cycling, and each
scanline slid or squashed by a sine wave, with up to two layers added
together. Tone target: odd and slightly unsettling, not bright, not gory.

## Controls
- Up / Down: pick a preset · T: show/hide the battle text box · Space: pause time
- Debug window:
  - preset, Reset levers, **Log as code**, Add/Remove layer 2, editing layer 1/2
  - look: pattern, palette (with its kind and contrast), repeat (Grid/Mirror/HalfDrop), outline, blend (Add/Over), tile size, cycle mode/speed, **cycle from/to index**, scroll, opacity
  - warp: distortion type, amplitude, frequency, speed, compression, the three accelerations, effect period
- F11: feedback ticket (includes all lever values) · F12: screenshot

## Presets (26)
- **Your picks:** WORMS · MINDWELTS
- Giygas · Neon dream (neon outlines, Yume Nikki colors only) · Watching (oval almost-eyes) · Lava field · Hollow (eyes with see-through centers)
- Illusions: Rotating snakes · Café wall · Scintillating · Ward (Fraser spiral) · Floating (Ouchi) · Eye dazzler
- Motifs: Palace eaves (dancheong rosettes) · Thunder (Chinese meander) · Procession (stepped figures) · Serpent codex (step fret) · Moiré · Beadwork
- The first batch: Fever · Wrong sky · Static memory · Teeth · Drown · Bruise · Still (reference)

## Check
- [ ] Rotating snakes seem to turn when you look around them (not at them)
- [ ] Café wall mortar lines look tilted; Ward's circles look like a spiral; Floating's discs seem to slide
- [ ] Watching / Hollow read as *almost* eyes, not real ones
- [ ] Palettes: clashing or odd, high contrast. Any that are boring, muddy, or too much?
- [ ] Neon dream, Lava field: Yume Nikki-ish colors, but no borrowed shapes
- [ ] No seams where tiles meet with Mirror / HalfDrop repeats
- [ ] The text box stays readable over every preset (T to compare)
- [ ] Smooth at full speed (no stutter)

## Feedback log
- 2026-11-18: T011 (drop Jaundice; likes high-contrast clashing or odd palettes) and T012 (remove Checker) fixed. Added 19 palettes (Korean, Chinese, Andean, Mesoamerican, Navajo, Yume Nikki-inspired colors), illusion and motif patterns, cycle range, repeat, outline and Over blend. Closed.
- 2026-11-18: T014 and T015, saved your picks WORMS and MINDWELTS as presets 1–2 (all-caps = your final picks). You choose colors from now on; Claude's palettes stay in the list.

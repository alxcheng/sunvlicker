# sounds: retro synth presets and typing voices

Stage: 1. Feature
Status: in QA (current FOCUS)

Run: `cargo run`

## Controls
- Up / Down: pick a preset (it plays) · P: play again · Space: finish / retype the sample text
- The sample text retypes itself 1.5 s after it finishes, so you hear the voice continuously
- Debug window: preset, Play, Reset levers, **Log as code**, then every sound lever and typing lever
- Changing a lever replays the sound once you stop moving it (0.15 s)
- F11: write a feedback ticket (includes all lever values) · F12: screenshot · F2: layout guides

## Check
- [ ] Every preset makes a sound, with no click or pop at its start or end
- [ ] None of presets 1–17 sound harsh; compare with 18 "Classic NES (bright)"
- [ ] The 14 typing presets (plus the reference) blip along with the letters; spaces are silent
- [ ] Animalese: the same word sounds the same every time
- [ ] Moving each lever changes the sound the way its description in `docs/spec/synth.md` says
- [ ] The waveform panel changes with the levers
- [ ] Which presets do you like for which kind of character? (F11 or "Log as code")

## Feedback log
- 2026-11-18: most presets too harsh (triangle OK) → added 4 soft, flat clicks at the top: Soft click, Paper tick, Wood tock, Felt tap.
- 2026-11-18: still too harsh → researched UI sound guidance; all presets rebuilt to tested targets (peak ≤ 0.4, brightness ≤ 8%, attack ≥ 2 ms, 250–900 Hz, smooth or low-passed waves). Added brightness readout and a harsh reference preset.
- 2026-11-18: T008, your attack/death candidate saved as preset 18 "Attack/death? (T008)". Closed.

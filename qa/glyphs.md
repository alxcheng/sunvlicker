# glyphs: flipped and mirrored letters

Stage: 1. Feature
Status: not yet in QA

Run: `cargo run -- glyphs`

## Controls
- F2: baselines (red) under the plain and transformed rows
- F11: write a feedback ticket · F12: screenshot (both include font measurements)

## Check
- [ ] Each letter's top row is plain; the row under it is how dialogue draws it
- [ ] Yellow letters are the transformed ones; the label says Mirror or Flip
- [ ] Mirrored letters stay on the baseline
- [ ] Flipped letters keep their body on the line (tall parts like `l` hang below, as intended)
- [ ] Every transform is the one you want; tell me which letters to move between lists

## Feedback log
- 2026-11-18: T002–T005, E Q P B u mirrored → added to MIRRORED. Closed.
- 2026-11-18: T009, mirrored N crowded the U in "SUNVLICKER" → new rule: a transformed letter's ink stays exactly where the plain letter's ink would be (no per-letter exceptions); R and K are now mirrored. Closed.

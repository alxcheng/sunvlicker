# dialogue: chain of text boxes

Stage: 1. Feature
Status: in QA

Run: `cargo run`

## Controls
- Space / Enter: finish typing the page → next page → next box → loop to start
- Debug window: frames/letter, Restart, Jump to box 1–3
- F11: write a feedback ticket · F12: screenshot · F2: layout guides

## Check
- [ ] F11 pauses the game and opens the ticket editor; typing works without clicking; Save creates `qa/tickets/T001.md` + `.png` and the window lists it as open; Esc/Cancel discards it
- [ ] Box 1 (poem I, white border) types out, then Space moves to box 2
- [ ] Box 2 (poem II, yellow border) fits on one page at a smaller font (14), with no lone last word (T001)
- [ ] Box 3 (poem IV) shows the whole poem in the large box
- [ ] After the last box, Space restarts at box 1 with text hidden
- [ ] Jump buttons start the chosen box from the beginning
- [ ] Changing frames/letter changes typing speed right away

## Feedback log
- 2026-11-17: poem IV overflowed the small bottom box → fixed with pages; box made large.
- 2026-11-18: T001, box 2 left "spring" alone on page 2 → boxes may shrink up to 4 sizes below 16 to fit on one page; box 2 is now one page at 14. Closed; please recheck.
- 2026-11-18: T006, default typing speed set to 2 frames/letter. Closed.

# textbox: single text box

Stage: 1. Feature
Status: not yet in QA (current FOCUS is `dialogue`)

Run: `cargo run -- textbox`

## Controls
- Space / Enter: finish typing the page → next page → loop to start
- Debug window: poem picker, max font, width, height, frames/letter, Restart
- F11: write a feedback ticket · F12: screenshot · F2: layout guides

## Check
- [ ] Text types one letter every 2 frames (default) and Space shows the whole page
- [ ] Letters are flipped/mirrored per `FLIPPED` / `MIRRORED` in `src/ui/glyphs.rs`
- [ ] Text wraps by word and keeps the poems' indentation
- [ ] Shrinking the box shrinks the font, down to 16
- [ ] Below 16, the text splits into pages; no page starts with a blank line
- [ ] No text is ever drawn outside the box
- [ ] The state line (font, page, shown) matches what's on screen

## Feedback log

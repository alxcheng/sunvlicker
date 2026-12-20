# textbox_edges: text box edge cases

Stage: 1. Feature
Status: Claude's probe passes (every case breaks only the rules it should); not yet user QA

Run: `cargo run -- textbox_edges`

## Controls
- F2: layout guides (green text area, red baselines, blue line widths, magenta font/rows/page)

## Check
- [ ] Every case shows something sensible (or nothing, for empty / whitespace / the tiny box)
- [ ] The too-long word breaks across lines instead of leaving the box
- [ ] "max font under minimum" stays small (size 10) and isn't enlarged
- [ ] Indentation and runs of spaces are kept
- [ ] Non-ASCII: letters with accents show; ☃ ✓ — show as boxes (the font doesn't have them). Is that OK?

## Feedback log
- 2026-11-17 (Claude, probe): the tiny box drew text outside itself → fixed: no text is drawn when not even one row fits; the rule still reports it.
- 2026-11-17 (Claude, probe): a requested max font below 16 was raised to 16 → fixed.

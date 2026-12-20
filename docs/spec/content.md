# Test content

Test content exists only to exercise features in **Feature** scenes. The `game`
scene never uses it.

## Poems: `assets/test/poems/`

Poems I, II and IV of "Five Poems" by E. E. Cummings, *The Dial*, vol. 68,
May 1920. Public domain in the US.

| File | Poem | Wikisource page |
|---|---|---|
| `into-the-strenuous-briefness.txt` | I | `Page:The_Dial_(Volume_68).djvu/669` |
| `o-sweet-spontaneous.txt` | II | `…/670` |
| `in-just.txt` | IV | `…/672` |

Raw text was fetched with
`https://en.wikisource.org/w/index.php?title=<page>&action=raw`. Wikisource marks
these pages "not proofread".

### Transcription rules

- One poem line per text line. Stanza breaks are kept as one empty line.
- Trailing spaces on each line are removed.
- `{{gap|Nem}}` becomes `round(2 × N)` spaces (e.g. `1.5em` → 3, `2.5em` → 5,
  `3.5em` → 7, `6em` → 12). This applies at line starts (indentation) and in
  the middle of lines.
- Other wiki markup (`<poem>`, `{{block center}}`, headers) is dropped. Titles are
  not part of the text.
- Files end with one newline. The text box removes trailing whitespace anyway.

The files are embedded in the program at build time (`include_str!`), so a port
can embed them or load them as files.

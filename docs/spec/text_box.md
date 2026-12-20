# Text box

A rectangle with a background and border, holding word-wrapped text drawn with
`draw_flipped_text` (glyphs.md). The font size is fitted **once**, when the box
is created. Text that still doesn't fit is split into **pages**. The box
reveals text one character at a time; the caller decides when (dialogue.md).

## Style (`BoxStyle`)

| Field | Default | Meaning |
|---|---|---|
| font | built-in ProggyClean | |
| font_size | 32 | **Maximum** font size; may shrink to fit |
| background | BLACK | Fill of the whole rect |
| border_color | OFF_WHITE (e2eef8, colors.md) | |
| border_width | 2.0 | See the border quirk below |
| text_color | OFF_WHITE (e2eef8, colors.md) | |
| padding | 8.0 | Gap between the border and the text area |

`MIN_FONT_SIZE = 16`: the size long text is paged at.
`FIT_TOLERANCE = 4`: how many sizes below that a box may shrink to avoid
paging (ticket T001).

## Geometry

```
m          = border_width + padding                       # 10 with defaults
inner      = Rect(rect.x + m, rect.y + m, rect.w - 2m, rect.h - 2m)   # text area
line_h(s)  = measure("Hlgy", s).height * 1.2
rows(s)    = floor(inner.h / line_h(s)), as an unsigned int (negative → 0)
ascent(s)  = measure("Hl", s).ascent
baseline(i)= inner.y + i * line_h(fit) + ascent(fit)      # row i, from 0
```

`"Hlgy"` covers the tallest letters and descenders, and the 1.2 adds room for
flipped letters hanging below the baseline (glyphs.md). Baselines are never
drawn (they're visible only as debug guides).

**Border quirk (engine behavior to copy):** the outline is a band whose outer
edge is `rect` and whose inner edge is inset by `border_width / 2`. So a border
of 2.0 is 1 unit thick and lies entirely inside `rect`. The text area is inset
by the *full* `border_width + padding`.

## Building a box: `TextBox::new(rect, style, text)`

```
text     = text with trailing whitespace removed (Unicode whitespace)
fits(s)  = len(wrap(text, inner.w, width = measure(_, s).width)) <= rows(s)
fit      = fit_size(style.font_size, MIN_FONT_SIZE, FIT_TOLERANCE, fits)
           or, if none: min(MIN_FONT_SIZE, style.font_size)
pages    = paginate(wrap(text, inner.w, at fit), rows(fit))
page = 0, shown = 0

fit_size(max, min, tolerance, fits):
    floor = max(1, min(min, max) - tolerance)        # unsigned: saturates at 0, then max(1, …)
    return the largest s in max down to floor (inclusive) with fits(s), else none
```

- The search never starts above the requested size. A box asking for 10 tries
  10 down to 6, never 16.
- Order of preference: the largest size where everything fits on one page,
  down to `MIN_FONT_SIZE − FIT_TOLERANCE` (12 by default). If nothing fits,
  the text is paged at `MIN_FONT_SIZE` (16), the readable paging size, not 12.

`fit_size` test vectors:

| max | min | tol | fits when | result |
|---|---|---|---|---|
| 32 | 16 | 4 | always | 32 |
| 32 | 16 | 4 | s ≤ 13 | 13 |
| 32 | 16 | 4 | s ≤ 11 | none → page at 16 |
| 10 | 16 | 4 | s ≤ 6 | 6 |
| 10 | 16 | 4 | s ≤ 5 | none → page at 10 |
| 3 | 16 | 4 | s = 1 | 1 |

Reference result: poem II in the dialogue box (720×520, max 32) fits at
**14** on one page with 37 rows. At 16 it would need 35 rows with only 34
available.

## `wrap(text, max_w, width) -> lines`

`width(s)` measures a string. All comparisons are `width(s) <= max_w`.

```
lines = []
for paragraph in text.split('\n'):          # every \n starts a new row; empty paragraphs = blank rows
    line = ""
    for (i, word) in paragraph.split(' '):  # split on single spaces, KEEPING empty words
        candidate = word if i == 0 else line + " " + word
        if i == 0 or fits(candidate): line = candidate
        else: lines.push(line); line = word
        while not fits(line) and char_count(line) > 1:     # word wider than the box
            cut = the largest char index k in 1..char_count(line)-1 with fits(line[..k]),
                  or 1 if none fits
            lines.push(line[..cut]); line = line[cut..]
    lines.push(line)
```

Consequences a port must reproduce:

- Leading spaces are kept (indentation): `"    goat"` stays `"    goat"`.
- Runs of spaces inside a line are kept: `"a   b"` stays `"a   b"`.
- When a line breaks, the space at the break is dropped. If the break falls
  inside a run of spaces, the extra spaces start the next line.
- A single character wider than the box is still placed alone on a row (never
  dropped).

Test vectors (each character 1 unit wide):

| text | max_w | lines |
|---|---|---|
| `"a\n\nb"` | 10 | `["a", "", "b"]` |
| `"    goat-footed"` | 20 | `["    goat-footed"]` |
| `"aaa bbb ccc"` | 7 | `["aaa bbb", "ccc"]` |
| `"abcdefghij"` | 4 | `["abcd", "efgh", "ij"]` |
| `"abcdef gh"` | 4 | `["abcd", "ef", "gh"]` |

## `paginate(lines, rows) -> pages`

```
if rows == 0: return [[]]              # nothing fits: one empty page
pages = [[]]
for line in lines:
    if len(last page) >= rows: start a new empty page
    if last page is empty and line is whitespace-only: skip it   # no page starts blank
    else: append line to last page
if more than one page and the last page is empty: drop it
```

Test vectors:

| lines | rows | pages |
|---|---|---|
| `a b c` | 2 | `[[a, b], [c]]` |
| `a b "" c` | 2 | `[[a, b], [c]]` |
| `a b "" ""` | 2 | `[[a, b]]` |
| `a "" b` | 5 | `[[a, "", b]]` (blank rows inside a page stay) |
| (none) | 3 | `[[]]` |
| `a b` | 0 | `[[]]` |

## Typewriter state

- `page`: index of the current page. `shown`: characters visible **on that
  page**.
- `total` = the number of characters on the current page, summed over its lines.
  Line breaks are not characters; spaces are. Blank rows add 0.
- `step()`: if `shown < total`, `shown += 1` and return `Revealed { c, index, total }`:
  the character at position `shown − 1` of the page's lines joined without line
  breaks, its index, and `total`. Otherwise return none (dialogue.md, Voice).
- `show_all()`: `shown = total`.
- `is_done()`: `shown >= total`.
- `next_page()`: if another page exists, `page += 1, shown = 0`, return true;
  otherwise return false and change nothing.
- `reset()`: `page = 0, shown = 0`.

## Drawing

```
fill rect with background; outline rect (border quirk above)
remaining = shown
for (i, line) in current page:
    if remaining == 0: stop
    n = min(char_count(line), remaining)
    draw_flipped_text(first n chars of line, inner.x, baseline(i), fit, text_color)
    remaining -= n
```

Text is never drawn outside the current page, and a page never has more rows
than fit. That keeps all text inside the box, except when `rows == 0`, where
nothing is drawn.

## Rules (`check()`)

These must always hold; each broken rule is reported as one message. The probe
checks them every frame (scenes-and-tools.md):

1. `inner.w > 0` and `inner.h > 0` (there is room for text inside the border and padding).
2. Otherwise, `inner.h >= line_h(fit)` (at least one row fits). If it doesn't,
   text cannot be shown.
3. `fit <= style.font_size`.
4. Every page has `<= rows` lines.
5. No page starts with a whitespace-only line.
6. Every line is `<= inner.w` wide, unless it's a single character.
7. `shown <= total`.

## Debug guides (`draw_guides`)

Green outline = text area. For each row slot: a faint white line at the row top
and a red line at the baseline. A sky-blue bar 2 units under each baseline
shows that line's measured width. A magenta label under the box reads
`font F  rows R  page P/N`.

# Menus and dialogue choices

Menus are trees: a **branch** opens a submenu, a **leaf** does something, and
**Back** goes up a level. Dialogue choices are the same idea inside a
conversation: a line ends in a choice, and each answer leads to another node.

Files:
- `src/ui/menu.rs`: tree and navigation (pure)
- `src/ui/menu_view.rs`: layout and drawing
- `src/ui/choice.rs`: inline answer flow and movement (pure)
- `src/ui/conversation.rs`: branching conversation
- `src/ui/menu_sounds.rs`: blips
- `src/engine/input.rs`: input actions

Test scene: `menus` (`src/dev/scenes/menus.rs`, trees in `menu_trees.rs`).

**Design decisions** (made with the user):
- **Replace in place:** one box, showing only the open level, with a breadcrumb.
- **Two box kinds** (`Frame`):
  - **Battle menu** = `Frame::Fixed(DIALOGUE_RECT)`: always exactly the dialogue box's rect (`src/ui/text_box.rs`), so a menu and dialogue never share the screen.
  - **Main menu** = `Frame::Centered`: a small box fitted to the open level and centered on the screen (Yume Nikki-like). It resizes when you open or leave a submenu.
- Long lists **scroll**, with ▲/▼ marks.
- Choices sit **inline**, under the question, and wrap into rows.
- Lists and grids both **wrap** past the ends.
- The cursor is an **arrow plus a highlight bar**.
- Each menu **remembers** its cursor.
- Disabled items are **shown greyed** and blocked.
- **Back at the root closes** the menu.

## Input

| Action | Keys (pressed this frame) |
|---|---|
| `advance` (confirm) | Space, Enter, Z |
| `back` | Backspace, X |
| `up` `down` `left` `right` | arrow keys |
| `held_up` `held_down` `held_left` `held_right` | arrow keys **held down** this frame (walking on maps, world.md) |

Esc is not an action (and no longer quits; closing the window does). When several actions are pressed in
one frame, only the first in this order counts: confirm, back, up, down, left,
right (`Nav::from_input`).

## Tree

```
Menu { title, columns ≥ 1, items: [Item] }
Item { label, enabled, kind: Leaf(id) | Branch(Menu) }
```

A branch's label is its submenu's title.
- `cols = clamp(columns, 1, max(n, 1))`
- `rows = ceil(n / cols)`
- Items fill the grid row by row.

## Navigation

State:
- `path`: indices from the root to the open menu
- `cursor`
- `memory`: path → last cursor
- `open`

### Moves: `grid_move(i, n, c, dir)`
With `c = clamp(c, 1, n)`, `row = i / c`, `col = i mod c`:
- `row_len = min(c, n − row·c)`: items in this row
- `col_len = ceil((n − col) / c)`: rows that have an item in this column

| dir | result |
|---|---|
| left | `row·c + (col + row_len − 1) mod row_len` |
| right | `row·c + (col + 1) mod row_len` |
| up | `((row + col_len − 1) mod col_len)·c + col` |
| down | `((row + 1) mod col_len)·c + col` |

A move that doesn't change the index is `Nothing` (no sound): for example
left/right in a one-column list.

### Confirm, Back
- **Confirm:**
  - no item, or a disabled item → `Blocked`
  - Leaf → `Chose(id)`
  - Branch → `memory[path] = cursor`, push cursor onto path, `cursor = memory[path] or 0`, then `Opened`
- **Back:**
  - path empty and not `closable` (the title menu, `MenuState::unclosable()`) → `Nothing`
  - `memory[path] = cursor`
  - path not empty → pop it into cursor, then `Back`
  - path empty → `open = false`, then `Closed`
- **`reopen()`:** path cleared, `cursor = memory[[]] or 0`, open.
- **When closed:** every press is `Nothing`.

### Sounds (`menu_sounds.rs`)

| Event | Sound |
|---|---|
| Moved | Move |
| Opened, Chose | Confirm |
| Back, Closed | Back |
| Blocked | Error |

All four sounds meet the gentle-sound targets (synth.md).

| Sound | Params (unlisted = default) |
|---|---|
| Move | Triangle 560 Hz, attack 3 ms, hold 20 ms, release 30 ms, lowpass 0.45, volume 0.25 |
| Confirm | Triangle 480 Hz, attack 4 ms, hold 80 ms, release 60 ms, arp +7 at 45 ms, lowpass 0.5, volume 0.3 |
| Back | Sine 620 Hz, attack 5 ms, hold 50 ms, release 70 ms, slide −1.5 oct/s, volume 0.28 |
| Error | Triangle 260 Hz, attack 4 ms, hold 160 ms, release 50 ms, arp −1 at 40 ms, retrigger 80 ms, lowpass 0.3, volume 0.35 |

## Layout (`menu_view::layout`)

`DIALOGUE_RECT = (40, 410, 720, 160)`.

```
Frame = Fixed(rect)                                  # battle menu: rect = DIALOGUE_RECT
      | Centered { center, min_width, max_width, max_rows }   # menus scene: (400, 300), 0, 360, 6; title: (400, 370), 260, 420, 6
```

Style defaults:

| Field | Default |
|---|---|
| font_size | 24 |
| border_width | 2 |
| padding | 8 |
| row_gap | 4 |
| col_gap | 16 |
| show_header | true (the breadcrumb and its separator line) |
| uppercase | false: when true, every label and title is shown in capitals (measured after the change) |

Colors:
- background black, border `OFF_WHITE` (colors.md), header 75% grey
- text `OFF_WHITE`, disabled `OFF_WHITE` at 35%
- highlight (0.35, 0.10, 0.45)
- selected_text `OFF_WHITE`: the label and arrow on the highlight bar (a disabled item on the bar uses it at the disabled alpha)

Definitions:
- `width(s)` = `glyphs::measure(s).width`
- `lh` = text_box `line_height` = `1.2 × measure("Hlgy").height`
- `edge = border + padding`
- `arrow = round(0.6 × font_size)`

```
row_h    = lh + row_gap
header_h = show_header ? row_h + row_gap : 0

Fixed(rect):
  inner_w  = max(rect.w − 2·edge, 1)
  list_h   = rect.h − 2·edge − header_h
  visible  = min(rows, max(floor((list_h + row_gap) / row_h), 1))

Centered { center, min_width, max_width, max_rows }:
  visible   = min(rows, max(max_rows, 1))
  content_w = cols·(arrow + widest label) + (cols − 1)·col_gap
              + (visible < rows ? round(0.4·font_size) + 6 : 0)    # room for ▲/▼
  header_w  = show_header ? width(titles joined " > ") : 0
  inner_w   = ceil(max(min(max(content_w, header_w, min_width − 2·edge), max_width − 2·edge), 1))
  list_h    = max(visible·row_h − row_gap, lh)
  w, h      = inner_w + 2·edge, ceil(2·edge + header_h + list_h)
  rect      = (round(center.x − w/2), round(center.y − h/2), w, h)

col_w    = (inner_w − (cols − 1)·col_gap) / cols
item at grid (r, c), r in scroll..scroll+visible:
    x = rect.x + edge + c·(col_w + col_gap)
    y = rect.y + edge + header_h + (r − scroll)·row_h
    size col_w × lh; label = cut_to_fit(label, col_w − arrow)
```

In the battle menu at the default style, 4 rows are visible.

Without the header, the separator line isn't drawn and the items start right under the top edge.

**`cut_to_fit(text, max)`:**
- the text itself if it fits
- else the longest prefix + `".."` that fits
- else empty

**`breadcrumb(titles, max)`:**
- for skip = 0, 1, …: the text is `titles[skip..]` joined with `" > "`, prefixed with `".. > "` when skip > 0
- the first one that fits is used
- if none fits, the last title, cut to fit

**`scroll_for(cursor_row, scroll, visible, total)`:**
```
total ≤ visible or visible = 0: 0
context = visible ≥ 3 ? 1 : 0
if cursor_row < scroll + context:            scroll = max(cursor_row − context, 0)
if cursor_row + context ≥ scroll + visible:  scroll = cursor_row + context + 1 − visible
min(scroll, total − visible)
```
Scroll resets to 0 when the path changes.
- More above: `scroll > 0`.
- More below: `scroll + visible < rows`.

### Drawing
1. The box: fill, then a border of `border_width`.
2. The breadcrumb: glyph writing, header color, at `(box.x + edge, box.y + edge + ascent)`.
3. A 1 px separator line at `header bottom + row_gap`.
4. Each item, via `draw_option(rect, label, selected, enabled)`:
   - If selected and the bar is on: a highlight rect `(x − 2, y − 1, w + 4, h + 2)`.
   - If selected and the arrow is on: a triangle at `x + 2`, `s = 0.45·arrow`. It points right, is centred on `baseline − x_height/2 − 1`, and is `1.4s` tall and `s` wide.
   - The label in glyph writing at `(x + arrow, y + ascent)`, in the text color, or the disabled color.
5. ▲ / ▼ marks: triangles of size `0.4·font_size`.
   - Both sit at `x = box.right − border − padding − size`.
   - ▲ is just under the separator.
   - ▼ is just above the bottom border.

## Inline choices (`choice.rs`)

**`flow(labels, max_w, gap, arrow)`:**
- Each label is first cut to `max_w − arrow`.
- Each cell is `arrow + width(label)` wide.
- Going left to right: if the row already has cells and `x + gap + w > max_w`, start a new row at x = 0.
- Otherwise add `gap` (unless the cell is first in its row), place the cell, and advance x by its width.

**`choice_move(i, dir)`:**
- left/right: `i ∓ 1` / `i ± 1` over all answers, wrapping.
- up/down, when there's more than one row: go to row `(row ∓ 1) mod rows` / `(row ± 1) mod rows`. Pick the answer whose centre is nearest this one's centre; on a tie, the lower index.
- Otherwise: no move.

## Conversation

```
Node { text, next: End | Goto(node) | Choose([Answer { label, enabled, goto }]) }
```

**Layout.** On entering a node:
- Its answers are flowed at the box's font size:
  - `max_w` = the inner width
  - `gap = 1.5 × font_size`
  - `arrow` as above
- `answers_h = rows·lh + 0.4·lh` (0 if there are no answers).
- The question is a TextBox in `(x, y, w, h − answers_h)`, using the same style but an invisible background and border. It fits or pages as usual.
- Answer rows sit at the bottom of the inner area: row k's top = `inner.bottom − rows·lh + k·lh`.
- The conversation draws the outer frame itself.

**Choosing:** the node has answers, the question's **last page** is fully typed, and the answers are showing.

**Press:**
- **Confirm while typing:** show the page at once (`Skipped`).
- **While choosing:**
  - Confirm: a disabled answer → `Blocked`; otherwise go to its node → `Chose(i)`.
  - Arrows: `choice_move`.
  - Back: nothing. A choice can't be backed out of.
- **Otherwise:**
  - Confirm turns to the next page (`Next`).
  - On the last page:
    - End → finished (`Ended`)
    - Goto → that node (`Next`)
- Entering a node resets the cursor to 0 and resets the voice.

**Rules (`check`):**
- the answers fit inside the box
- the answers take ≤ 75% of the inner height
- every goto points at an existing node
- the question's text box rules hold

## Test vectors
- `grid_move` with 7 items, 3 columns (`0 1 2 / 3 4 5 / 6`):
  - right from 2 → 0; left from 0 → 2
  - down from 3 → 6; down from 6 → 0
  - down from 4 → 1 (column 1 has no row 2); up from 1 → 4
  - right from 6 → 6
- **Memory:**
  - Open "Things", move to index 2, Back.
  - Re-open: the cursor is 2.
- **Back at the root:** `Closed`; presses are now `Nothing`; `reopen()` restores the root cursor.
- `scroll_for`:
  - (3, 0, 4, 10) → 1
  - (9, 0, 4, 10) → 6
  - (5, 6, 4, 10) → 4
- **Layout** (10 px per char, lh 20, font 20, edge 10, row_gap 4) in `DIALOGUE_RECT`:
  - 4 rows are visible
  - the first row is at (50, 448), size 700 × 20
  - the box stays `DIALOGUE_RECT` for 1, 3 or 40 items
- **Centered** (same metrics, center (400, 300), max_width 400, max_rows 3): ["Rope", "Lantern"] titled "Bag" → 102 × 92, centered on (400, 300); without the header → height 64; 9 one-char items → 3 rows visible, width 12 + 10 + 14 + 20 = 56.
- **`flow`** (10 px per char, gap 20, arrow 10, max 300): four 12-char answers → rows 0 0 1 1.
- **`choice_move`** with row 0 = cells x 0/60/120, w 50, and row 1 = x 50, w 60: up from the row-1 cell → index 1.

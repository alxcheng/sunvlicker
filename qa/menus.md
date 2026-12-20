# menus: menu trees and dialogue choices

Stage: 1. Feature
Status: in QA

Run: `cargo run`

A menu is a tree. One box shows the level you're on ("replace in place"),
with a breadcrumb at the top. The menu box is always the dialogue box's
rect, so only one of the two is on screen at a time. The **main menu** is
different: a small box that fits its contents, centered on screen. Dialogue answers show up inside the text box,
under the question. The trees here are only stress tests for the system.

## Controls
- Arrows: move · Z / Space / Enter: confirm · X / Backspace: back
- Tab: next tree · M: reopen a closed menu (or restart the conversation) · R: reset
- Debug window:
  - tree picker, Reopen, Reset, **Log as code** (prints the style)
  - main menu only: max width, max visible rows
  - breadcrumb header on/off (each box kind keeps its own settings)
  - spacing: font size, padding, row gap, column gap, border width
  - cursor: arrow, highlight bar, bar color
  - sound: blips on/off, volume
- F11: feedback ticket (includes path, cursor, remembered cursors, style) · F12: screenshot

## Trees
0. Main menu: the small centered box. Continue is greyed; Settings and Collected (12 items, scrolls) open submenus, and the box resizes for each.
1. Commands: one column. Carry > Lantern > Use on is 4 levels deep.
2. Settings: lists in lists, a 1-item menu, a greyed branch (Language), a 4-column number grid (Sound > Volume).
3. Long list: 40 items, a couple of very long labels.
4. Ragged grid: 7 items in 3 columns, two greyed.
5. Deep: an 8-level chain.
6. Conversation: 3 short answers, 4 long ones that wrap into 2 rows, a single answer, a greyed answer, a long multi-page line, loops.

## Check (layout first)
- [ ] Main menu: size and centering feel right; resizing when you open Settings or Volume is OK (or should it keep one size?)
- [ ] Main menu: keep the breadcrumb ("Menu > Settings"), or turn it off?
- [ ] The menu sits exactly where dialogue does (Tab between Commands and Conversation to compare)
- [ ] 4 rows fit at size 24: enough? (font size / row gap change it)
- [ ] Breadcrumb: readable? When it gets long (Deep), the front is replaced by ".." — OK?
- [ ] Cursor: the arrow plus the bar; is the bar color right? Do you want both?
- [ ] Grids: column spacing; moving around the ragged grid's short last row feels natural
- [ ] Long list: the cursor keeps one row of context; ▲/▼ show when there's more
- [ ] Very long labels get cut with ".." at the box width. OK, or should they shrink?
- [ ] Back remembers where you were; Back at the top closes the menu
- [ ] Greyed items: visible, the cursor lands on them, confirming plays the error blip
- [ ] Conversation: answers sit under the question, wrap into rows, up/down jumps to the nearest answer
- [ ] Blips: soft enough? Distinct enough?

## Feedback log
- 2026-11-18: the menu box is now always the dialogue box's rect (your call; anchor/margin/max levers removed). T016: Commands is one column. Closed.
- 2026-11-18: added the main menu: small, fitted, centered (Yume Nikki-like). The dialogue-rect menu is the battle menu.

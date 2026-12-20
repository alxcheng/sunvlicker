# title: title screen

Stage: 2. Screen
Status: in QA

Run: `cargo run`

"sunvlicker" on top, the main menu under it, over an optical-illusion
background. The menu is the main-menu test tree, and it can't be closed.

## Controls
- Arrows: move · Z / Space / Enter: confirm · X / Backspace: back (does nothing at the top)
- Intro: the screen dissolves in from black (slow). Z/Space skips it, I replays it; debug: black before, dissolve time, dot size, steps
- Music loops while the title screen is open (debug window: volume, play/stop)
- Tab: next background (Bulge checker, your pick; Scintillating grid; Checker)
- W: every white on screen: off-white (e2eef8) ↔ pure white
- Debug window:
  - background picker, Log as code
  - title: size, baseline y, outline, "title = background's white"
  - menu: capitals, bar color, black letters on the bar, center y, min/max width, max rows, breadcrumb, font size, padding, row gap, border, blip volume
  - background: every backdrop lever (pattern, palette, tile, scroll, cycling, warp)
- F11: feedback ticket · F12: screenshot

## Check
- [ ] Intro dissolve: speed right? (approved in T023: 1 s, 1 px dots, 16 steps, after 0.4 s of black)
- [ ] Music: the title theme ("ambient" by Treethletress999) loops; is the volume right? (debug: music volume)
- [ ] Ambience (office room tone, AniCator) under the theme: balance right? Pitch (an octave down)? (debug: ambience volume, pitch + Apply)
- [ ] Credits: opens from the menu, readable, Back/confirm closes it
- [ ] Title: lowercase, its color matches the background's white (T017)
- [ ] Menu: capitals; selection is a white bar with black letters (T017)
- [ ] Menu width and position under the title feel right
- [ ] Back at the top does nothing
- [ ] Off-white or pure white (W)? (T018)
- [ ] Bulge checker: tile size right? (debug window, tile)
- [ ] Title outline and menu border are the same width (T020); is 4 px readable? ("outline + menu border px")
- [ ] Title outline: needed, or too heavy?

## Feedback log
- 2026-11-18: T017: lowercase title in the background's lightest color; menu in capitals; white bar, black letters. Closed.
- 2026-11-18: T018: Bulge checker is the default; W switches all whites between off-white and pure white. Your call which. Closed.
- 2026-11-18: T019: background columns slide up/down in turn (new backdrop lever, also in battle_bg). T020: menu border = title outline width, both 4 px (was 2 and 3). Closed.
- 2026-11-18: T021: off-white e2eef8 is now the game's white (`ui::colors::OFF_WHITE`) everywhere. Closed.
- 2026-11-18: T022: your settings saved as the defaults (Bulge checker at half brightness, horizontal wave 7 px, no column slide). The bar is exactly the off-white again; its color sliders are gone, and a check rule keeps every white identical. Closed.
- 2026-11-18: added the title theme ("ambient" by Treethletress999, CC BY 4.0) and a Credits option. Every credit is recorded in CREDITS.md and src/game/credits.rs.
- 2026-11-18: added the office ambience ("ambient01_office" by AniCator, CC BY 4.0), looping under the title theme; credited.
- 2026-11-18: the ambience plays an octave lower (half speed), per your note.
- 2026-11-18: the title screen dissolves in from black (1.8 s, after 0.4 s black), tunable in the debug window.
- 2026-11-18: T023: your approved settings are the defaults (dissolve 1 s, 1 px dots, 16 steps; title 90 at y 200; outline and border 5 px). Closed.
- 2026-11-18: T024: the title outline no longer looks blue during the dissolve (the off-screen frame let the blue clear show through its half-transparent edges). Closed.

- [ ] Credits come in pages (5) under the title: Confirm next page / close on the last, Left/Right turn, Back closes

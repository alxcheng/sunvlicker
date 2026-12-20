# Scenes and debug tools

## Scene contract

A scene is one runnable unit of the game: a feature on its own, a screen, or
the full game.

| Method | Required | Meaning |
|---|---|---|
| `update(dt, input)` | yes | Advance one frame |
| `draw()` | yes | Draw in game space |
| `draw_guides()` | no (default: nothing) | Developer overlay, drawn after `draw` |
| `debug_ui(ui)` | no | Scene controls in the debug window |
| `debug_state() -> text` | no (default: empty) | Saved with tickets, screenshots and probe captures |
| `check() -> [message]` | no (default: none) | Rules broken right now |
| `probe_script() -> [step]` | no (default below) | Scripted input for the probe |
| `probe_command(text)` | no (default: ignore) | A named action the probe can trigger |

## Registry

`scene::all()` = `dev::scenes::SCENES` (debug builds only) followed by
`game::SCENES`. Order matters: it is the order of the debug window's dropdown
and of `--probe all`.

| name | stage | Where | What it is |
|---|---|---|---|
| `glyphs` | Feature | dev | Every letter, plain and transformed |
| `textbox` | Feature | dev | One box, live layout sliders |
| `textbox_edges` | Feature | dev | 3×3 grid of edge cases, fully shown |
| `dialogue` | Feature | dev | 3-poem chain (I white, II yellow border, IV), box 40,40,720,520. Extra rule: every box fits on one page (T001) |
| `sounds` | Feature | dev | 18 synth presets (14 gentle typing voices, 3 UI sounds, 1 harsh reference), live levers, waveform with peak/brightness readout, typing demo. Unit test: every non-reference preset meets the gentle targets (synth.md). Rules: every preset audible, finite, starts/ends at 0 |
| `turn_order` | Feature | dev | Action-value turns in a front-view battle mock-up: turn strip (NOW plus the next 7) with a preview ghost for the highlighted command, telegraphed charge markers, interrupts; party cards beside a narrower box (T027) and enemy HP always visible; hit shake, warp burst and death dissolve (T028); Special list with MP header, costs, charge marks, disabled rows and MP preview; targeting with enemy HP emphasis, a target banner and heal previews; a stub attack check. Dummy party (KAI 12, MIO 10, ROU 8, ESE 14 speed) and enemies (OGRE 9, TIGER 11, DEATH 7). Stub numbers: attack 20, enemy lunge 14, charged blow 40; Defend halves damage; a hit ≥ 25% of max HP breaks a charge; the enemy AI charges 20% of the time. Plays the battle theme (looplicator, volume 0.5), faster as the party loses HP (0.8× at full HP up to 1.3×, switching at the loop seam); menu blips, a hit punch and a dust sound (placeholders); red damage and green heal numbers (levers in the debug window, plus a Test numbers button); the attack timing bar (red 2×, orange 1–0.5×, else miss); enemy misses by speed with a MISS popup (button: next enemy attack misses). Levers: music volume and stop/play, speeds, strip length, AV numbers, interrupt, force an enemy charge, restart. Rules: strip fits, forecast matches the real turns, no turn before a caster's marker, AV ≥ 0, HP/MP in range, ghost present, no layout overlaps. Probe: start, Defend and Evade ghosts, Special list, enemy target, charge marker, Mend on an ally, after an interrupt, an enemy charge, the attack check, an enemy mid-hit, an enemy mid-death. Commands: `hover <label>`, `confirm`, `back`, `target N`, `until-party`, `interrupt`, `force-charge`, `weaken`, `restart` |
| `impact_fx` | Feature | dev | The 47 impact effects (docs/spec/effects.md) on the Giygas background: a 12-column grid, each looping at 1×, with a 0.3 s pause; arrows pick; confirm plays the pick at scale 3 on a black ogre with the hit shake, warp and punch. Levers: impact, fps (default 12), scale, white/black. Rules: grid cells on screen and tall enough for every strip. Also a damage number (value lever, presets 20/7/136/1024, rise, hop, multiple hops (toggle, extra hops, hop shrink), stagger, hold, size). Probe: grid, hit 42 with 136 (first digit rising, digits in turn, settled), 28 in black. Commands: `select N`, `damage N`, `play`, `black` |
| `mapgen` | Feature | dev | Generated top-down maps (world.md) in 3/4 view with tiles cut from the downloaded packs (code-drawn where a style has no art). Starts at the forest hub (96×72, no wrap). The walker is the two-cell Eris Esra sprite. Held arrows walk (7 cells/s); stepping on a portal fades through to its sub-map: ruin → dungeon floor 1, hollow trees and holes → small rooms, floor doors → rooms, the road at the forest's bottom edge → the town (doors → stores and homes), ▼/▲ doors → stairwells, lift doors → elevator (walk into the panel or confirm facing it: pick a floor). Back opens the overview; in it back returns; Stages view (debug window) steps graph → corridors/paths → skin, left/right or confirm. Breadcrumb band on top, minimap top-right. Levers: view, minimap, shadows, face edge lines, grid, seed −1/+1/random (applies at once), go to forest / floor 1 / town, forest openness (Omori 0 … Yume Nikki 1), clearings, wrap (none / left-right / both), forest size, halls, rooms, loops, door spacing, pillars, floor size (these wait for Regenerate). Rules: the world.md rules and portal links for the current map, walker on walkable ground and on screen, camera inside non-wrapping maps. Probe: forest hub, overview, graph and path stages, a clearing, the seam, hollow room, burrow, floor 1 arrival, overview and 3 stages, a hall, a horizontal and a vertical corridor, 3 rooms, the stairwell, floor 2, the elevator and its panel, floor 4 from the elevator, mid-step, seed 2 floor overview, unwrapped forest, openness 0 and 1, town arrival, overview, plaza, street, a store, a town room, the forest road. Commands: `view walk\|overview\|stages`, `stage N`, `seed N`, `wrap none\|x\|both`, `openness F`, `go <tag>` (room0, hollow1, hole0, out, down, up, lower, upper, elevator, exit, ruin, road, store = the first store door), `panel [N]`, `goto open\|hcorridor\|vcorridor\|seam\|street\|under\|behind\|undertree\|ruin`, `walk <dir> N`, `midstep` |
| `enemy_fx` | Feature | dev | Stand-in enemies cut out of paintings (Ogre, Tiger, Leonard, Death, Dragon, Gashadokuro), pixelated (pixel 2), in a battle mock-up: battle background (default Giygas), 1–3 enemies laid out by width on the floor at y 370 with opaque flattened shadows (length 0.3; they may run behind the text box), battle text box. Left/Right target, Up/Down put the next/previous enemy in the target's place, H hit (fast shake + interlaced warp burst), K kill (horizontal warp while dissolving), R revive, Tab line-up, 1–3 count. Levers: enemy in each place, pixel size, color levels, silhouette, shake, burst, death, idle sway, shadow, background. Rules: sprites on screen, durations > 0, dead means no pixels left. Probe: three idle, mid-shake, mid-death, dead, the wide line-up, pixel 1, pixel 6, silhouette, each creature alone. Commands: `hit`, `kill`, `revive`, `target N`, `count N`, `lineup N`, `bg <name>`, `pixel N`, `silhouette on|off` |
| `title` | Screen | dev | The title screen. Opens with a dissolve in from black: Dissolve style (Bayer dither, cell 1, steps 16), out 0, hold 0.4 s of black, in 1.0 s (user-approved, T023). The screen is rendered into an off-screen target each frame while it runs; Confirm skips it, other input waits; I replays; levers for black time, dissolve time, dot size, steps. Then: "sunvlicker" (glyph writing, lowercase, in the background's lightest color, dark outline) over the main menu (centered, min width 260, border = the title outline width, 5 px; title size 90 at baseline y 200 (T023), capitals, white bar with black letters, can't be closed) over an illusion backdrop: Bulge checker (the user's pick and saved settings, T022: Frost, tile 100, opacity 0.5 (Add, so half brightness), Horizontal wave amplitude 7, frequency 0.05, speed 1, no column slide), Scintillating grid, Checker. Tab next background. W switches every white on screen (background palette, title, menu border, text, bar, greyed text at 35%) between off-white e2eef8 (Frost palette) and pure white ffffff (Mono palette). Rules: menu rules, menu open, menu border/text/bar and title all exactly the chosen white, title on screen and not over the menu. Menu gains Credits (opens the credits panel in pages that fit under the title; Confirm next page/close, Left/Right turn pages, Back closes). The title theme (0.5) and the office ambience (0.35) loop together (volume levers, play/stop each). Probe: each background, the bulge checker in pure white, the bulge checker after 3 s, then Back (nothing), Settings, Credits, Credits page 2, and Credits closed. Commands: `bg <name>`, `key <name>`, `whites pure\|off` |
| `menus` | Feature | dev | Menu trees and inline dialogue choices: a centered fitted main menu (resizes per level), and battle menus/conversations in the dialogue box's rect: 7 stress trees (main menu, one-column commands 4 deep, settings, 40-item long list, ragged grid, 8-deep chain, branching conversation). Tab tree, M reopen, R reset; levers for spacing, breadcrumb on/off, main-menu max width/rows (each box kind keeps its own levers), cursor look, sounds. Rules: box on screen, items inside the box, cursor visible, rows don't overlap, path valid; answers fit in the text box, gotos exist. Probe commands: `tree <name>`, `key confirm\|back\|up\|down\|left\|right`, `reopen` |
| `tiles` | Feature | dev | The art cut from the downloaded tilesets, after recoloring (world.md, Cut art). Pages (left/right): dungeon, forest, town and store atlases (slot numbers overlaid) and prop sheets (every variant), and the walker's walk and idle sheets with it walking and standing in all four directions. Debug window lists every prop's kind, variant count and first source rect. Probe: every page |
| `battle_bg` | Feature | dev | 9 warped battle-background presets (Giygas, Wrong sky, …) behind a battle text box; live levers per layer; pause; Log as code. Rules: 1–2 layers, tiles divide 400×300, palettes ≥ 2 colors, opacity in 0..1. Probe: every preset at 1 s and 3 s |
| `transitions` | Feature | dev | 15 retro transition presets between two demo screens (overworld A, battle B); overview sheet; scrub; live levers. Rules: mask styles cover 0 cells at t=0 and all at t=1; phase progress within 0..1 |
| `game` | Game | game | The real game start (title placeholder: "SUNVLICKER" in glyph writing, default font, size 48, centered on x, baseline at y = 300) |

Stages: **Feature** (a feature with test content), **Screen** (a real screen),
**Game** (the full start). See docs/QA.md.

## Which scene starts

```
release build:            "game", always
debug, args[1] == "--probe": probe mode (below)
debug, args[1] is a name: that scene; unknown name → print the list to stderr, use FOCUS
debug, no args:           FOCUS (a constant in src/scene.rs, currently "dialogue")
```

## Event log (`engine/logbook`, all builds)

`dlog!(fmt, args…)` formats a line as `[ssss.sss] message`, where the prefix is
the game time in seconds, right-aligned in 8 characters with 3 decimals. The
line is written to stderr (write errors are ignored, never a crash) and kept in
an in-memory ring of the last **500** lines.

What gets logged:
- the scene starting or being loaded
- dialogue: `finished typing (<state>)`, `next (<state>)`, `restart`
- debug window: guides on/off, screenshot or ticket saved or cancelled, and
  `RULE BROKEN: <rule>` / `rule ok again: <rule>` when a rule changes state

## Debug window (debug builds only)

A movable immediate-mode window at window position (10, 10), size 380 × (window height − 20, at least 300),
titled `Debug (F1)`. It is drawn on the real window after `present`, so it is
not scaled or letterboxed. It is open at start.

| Key | Action |
|---|---|
| F1 | Show/hide the window |
| F2 | Layout guides on/off (also a checkbox) |
| F11 | Write a feedback ticket (also a button) |
| F12 | Capture a screenshot (also a button) |

Contents, top to bottom:
1. `name (Stage)  N fps`
2. `rules: all ok`, or `rules: N BROKEN` plus the first 5 messages
3. the guides checkbox
4. a scene combo box (choosing a scene rebuilds it) and "Reload scene"
5. a separator; "Write feedback ticket (F11)", "Capture screenshot (F12)",
   `open tickets: T001 T003 …` or `none` (re-read from disk every 120 frames),
   and the last status message
6. a separator; the scene's `debug_ui`
7. a separator; `log (newest last):` and the last 6 log lines

Rules are checked every frame whether or not the window is open, so rule
changes are always logged.

### Screenshot (F12)

Writes two files into `qa/screenshots/` (created if missing; ignored by git):

- `<unix_seconds>_<scene>.png`: `screen.capture()` (800×600 game frame,
  upright, no bars, no debug window, guides only if they were on)
- `<unix_seconds>_<scene>.txt`:
  ```
  scene: <name>
  stage: <Stage>
  unix_time: <unix_seconds>

  state:
  <debug_state()>

  recent log (N lines, oldest first):
  <last 200 log lines>
  ```

### Feedback ticket (F11)

1. **Start.** Capture a draft: scene name, stage, unix time, `debug_state()`,
   the last 200 log lines, and `screen.capture()`. While the draft exists:
   - the main loop does not call `scene.update` (the game is paused)
   - the normal debug window is hidden, and debug keys other than Esc are
     ignored
2. **Editor.** A 520×330 window centered on the real window, titled
   `Feedback ticket (game paused)`. It holds a multi-line edit box (500×200)
   that keeps keyboard focus, plus "Save ticket" and "Cancel (Esc)" buttons.
   **Wrapping:** the edit box can't wrap text, so every frame the text is
   re-wrapped with `soft_wrap(text, max_chars)`, where
   `max_chars = max(10, floor((500 − 24) / advance("m" at size 16)))`. In any line
   longer than `max_chars`, the last space within the first `max_chars + 1`
   characters (not at position 0) becomes `\n`, repeatedly. Because it only
   swaps a space for a line break, the character count and so the cursor stay
   valid, and wrapping twice changes nothing. Words longer than a line are not
   broken. Breaks are never turned back into spaces, so deleting text leaves
   earlier breaks in place. The saved ticket keeps these breaks, and in markdown
   they display as one paragraph.
3. **Save.** Whitespace-only text shows "Write something first (or Cancel)."
   Otherwise:
   - `id = "T" + 3-digit number`, where the number is 1 + the highest `T<digits>`
     file stem in `qa/tickets/` (1 if none)
   - write `qa/tickets/<id>.png` and `qa/tickets/<id>.md`
   - log `ticket <id> saved`, then resume the game
4. **Cancel / Esc.** Discard the draft and resume the game.

`<id>.md` layout (exact):

```
# <id>: <title>

status: open
opened: YYYY-MM-DD HH:MM UTC (unix <seconds>)
scene: <name> (<Stage>)
screenshot: <id>.png

## Feedback

<text, trimmed>

## State

```text
<debug_state>
```

## Recent log (<N> lines, oldest first)

```text
<log lines>
```

## Resolution

(Claude: describe the fix and the date here, then set `status: closed`.)
```

- **Title:** the first non-empty trimmed line of the text, cut to 59
  characters + `…` if it is longer than 60, or `(no text)`.
- **Status:** the value after the first line starting with `status:`. A
  ticket is open when that value is exactly `open`.
- **Closing:** only Claude closes a ticket, by filling in Resolution and
  setting `status: closed` (docs/QA.md).
- **UTC date:** converted with the days-to-civil algorithm. Test vectors:
  0 → `1970-01-01 00:00`, 951782400 → `2000-02-29 00:00`.

### Crash report

A panic hook writes `qa/crashes/<unix_seconds>_crash.txt` (`panic: <info>`, a
blank line, then the recent-log section), then runs the default panic handler.

## Probe (Claude's test window, debug builds only)

`cargo run -- --probe <scene>` (default: FOCUS) or `--probe all` (every scene,
in registry order).

Sound is muted for the whole probe run (`engine::audio::set_muted(true)`).

For each scene:

1. Delete and recreate `target/probe/<scene>/`. Build the scene fresh.
2. Play `probe_script()`. Every frame uses a **fixed** `dt = 1/60`:
   - `Wait(n)`: n frames with no input
   - `Advance`: 1 frame with `advance = true`
   - `Capture(label)`: no frame; save the last drawn frame as `NN_<label>.png`
   - `Command(text)`: no frame; call `scene.probe_command(text)` (scene-defined, e.g. `overview`, `preset <name>`, `play`) and log `command: <text>`
     (NN = 01, 02, … in capture order). Append to `log.txt`:
     ```
     NN_<label>.png | frame F
         <debug_state, each line indented 4 spaces>
     ```
3. Each frame: `update` → `check()` (keep each distinct message with the first
   frame it appeared) → draw scene **with guides** → present → wait a frame.
4. Write `report.txt` and print it to stdout:
   ```
   scene: <name> (<Stage>)
   frames: <count>
   captures: <count>
   broken rules: none                 | broken rules: K
                                      |   [frame F] <message>   (sorted by message)
   ```

Exit code: **0** no broken rules in any probed scene, **1** at least one, **2**
unknown scene name. A window opens while it runs and closes when it finishes.

Default script: `Wait(1), Capture("start"), Wait(60), Capture("after-1s")`.
Dialogue scenes (`textbox` uses 3 rounds, `dialogue` 6):
`Wait(20), Capture("typing")`, then per round `r`:
`Advance, Wait(1), Capture("roundRR-page-shown"), Advance, Wait(1)`.

### Expected rules (`textbox_edges`)

Each edge case may name a substring of a rule it is *meant* to break. Matching
messages are removed. If none matched, the scene reports
`expected a broken rule containing "<substring>", got none` instead. So the
scene probes clean only when every rule fires exactly where it should.

Cases (label · text · max font · box size, or the whole cell · expected rule):

| label | text | max font | box | expected rule |
|---|---|---|---|---|
| empty | `""` | 24 | cell | none |
| whitespace only | `"   \n \n   "` | 24 | cell | none |
| word wider than box | `pneumonoultramicroscopicsilicovolcanoconiosis` | 24 | cell | none |
| leading blank lines | `"\n\n\nfirst line after three blank lines"` | 24 | cell | none |
| non-ascii | `"café naïve — ☃ ✓ ünïcödé"` | 24 | cell | none |
| box smaller than a row | `"hi there"` | 24 | 60×24 | `one row needs` |
| long text pages | poem II | 24 | cell | none |
| max font under minimum | `"requested size 10 is below the 16 minimum"` | 10 | cell | none |
| runs of spaces | `"a    b     c\n    indented   end   "` | 24 | cell | none |

Grid: margin 10. Cell = ((800 − 40)/3, (600 − 40)/3). A 14-unit yellow label
sits above each box, and the box fills the rest of the cell.

- `tools/cut_fx.py`: cuts the impact-effect sheet into flat white strips (docs/spec/effects.md).

# QA process

Two roles:

- **User = experience QA.** Checks how each piece looks and feels, in a small
  runnable **scene**, before it moves closer to the real game.
- **Claude = technical QA.** Before each handoff, finds edge cases and bugs
  with automated tests and the **probe** (Claude's own test window, below).

How everything works, in enough detail to port it: [docs/spec/](spec/README.md).

## The one command

```sh
cargo run
```

The user never changes this. Claude points it at the current work by editing
one line, `FOCUS` in `src/scene.rs`.

To rerun an older scene (regression check): `cargo run -- <scene>`. An unknown
name prints the list of scenes.

## Stages

Every feature goes through three QA passes, in order:

| Stage | What runs | Content | Passes when |
|---|---|---|---|
| 1. Feature | The feature alone, with debug controls | Test content (e.g. the Cummings poems in `assets/test/`) | Its checklist in `qa/<scene>.md` passes |
| 2. Screen | The real screen the feature lives on, other parts stubbed | Real game content | It works in context |
| 3. Game | `game`: the full game start | Real game content | It's reachable from boot and works |

Test content stays in feature scenes and is never used by `game`.

## Loop per stage

1. **Claude** builds the work and adds or updates its scene, its `check()`
   rules and its `probe_script()`.
2. **Claude's checks** (all must pass before handoff):
   - `cargo build` and `cargo build --release` with no warnings
   - `cargo test`
   - `cargo run -- --probe all` exits 0, and Claude has looked at the
     screenshots in `target/probe/<scene>/`
   - the spec in `docs/spec/` matches the change
3. **Claude** sets `FOCUS` to the scene, writes or updates `qa/<scene>.md`
   (what to check, controls, stage), and says what the probe found.
4. **User** runs `cargo run`, works through the checklist, and gives feedback:
   in chat, and/or as **tickets** (F11, see below).
5. **Claude** fixes, closes the tickets it resolved (see Tickets), and the user
   rechecks, until the user says it passes. At the start of each session and
   when asked, Claude lists open tickets:
   `grep -l "^status: open" qa/tickets/T*.md`.
6. **Claude** marks the stage passed in `qa/<scene>.md` (with the date) and
   moves to the next stage.

Old scenes stay registered, so earlier features can always be rechecked.

## Debug window (user's, debug builds only)

| Key | Action |
|---|---|
| F1 | Show/hide the debug window |
| F2 | Layout guides on/off |
| F11 | Write a feedback ticket (pauses the game) |
| F12 | Capture a screenshot |
| Esc | Cancels a ticket while writing one (no longer quits; close the window to quit) |

The window shows:
- the scene, stage and FPS
- **rules**: "all ok" or the broken ones
- a scene switcher and reload button
- the ticket and screenshot buttons, and the ids of **open tickets**
- the scene's own controls
- the last few **log** lines

### Tickets (F11): feedback that stays open until Claude closes it

1. Press F11 (or "Write feedback ticket"). The game **pauses**, and the
   screenshot, the scene's state and the last 200 log lines are captured at
   that moment.
2. Type the feedback in the box that appears (keys go to the box, not the
   game), then click **Save ticket**. Cancel or Esc discards it.
3. The ticket is saved as `qa/tickets/T<NNN>.md` + `T<NNN>.png` (numbered
   T001, T002, …), with `status: open`. Tickets are tracked in git.
4. **Closing (Claude only):** after fixing the issue and passing Claude's
   checks, Claude fills in the ticket's `## Resolution` (date, what changed,
   how it was verified, whether the user should recheck) and sets
   `status: closed`. A closed ticket disappears from the window's open list
   within about 2 seconds. Closed tickets stay as history.

Ticket file layout:

```markdown
# T001: <first line of the feedback>

status: open
opened: 2026-11-18 03:47 UTC (unix 1794973672)
scene: dialogue (Feature)
screenshot: T001.png

## Feedback
<what the user wrote>

## State
<scene state at the moment F11 was pressed>

## Recent log (N lines, oldest first)
<log>

## Resolution
<filled in by Claude when closing>
```

### Screenshots (F12)

Two files in `qa/screenshots/` (not tracked in git):
- `<time>_<scene>.png`: the game frame as you see it (with guides if they're on)
- `<time>_<scene>.txt`: the scene, stage, time, the scene's state, and the last
  200 log lines

Use these for quick "look at this" captures. Use a ticket for anything that
needs a fix.

### Crash reports

If the game crashes, `qa/crashes/<time>_crash.txt` gets the error and the
recent log.

**Layout guides (F2):**
- green = text area
- red lines = row baselines
- blue bars = measured line widths
- magenta label = font size, rows, page

Release builds (`cargo build --release`) leave all of this out and always
start `game`.

## Probe (Claude's window, debug builds only)

```sh
cargo run -- --probe <scene>     # or: --probe all
```

Plays the scene with scripted input at a fixed 60 fps and checks its rules on
every frame. It saves screenshots with guides drawn, plus `log.txt` and
`report.txt`, to `target/probe/<scene>/`. It exits non-zero if any rule broke.
A window flashes open while it runs. Details:
[spec/scenes-and-tools.md](spec/scenes-and-tools.md).

Scenes mainly there to stress features:
- `glyphs`: every letter, plain and transformed, plus font measurements
- `textbox_edges`: 9 edge cases (empty, too-long word, box smaller than a row,
  non-ASCII, …)

## Where code goes

| Folder | What | In release builds? |
|---|---|---|
| `src/engine/` | Platform layer: game screen, input, event log | yes |
| `src/ui/` | Reusable UI: glyphs, text box, dialogue | yes |
| `src/game/` | Real game screens (stages 2 and 3) | yes |
| `src/scene.rs` | Scene contract, registry, `FOCUS` | yes |
| `src/dev/` | Debug window, tickets, probe, **test scenes** (stage 1) | **no**, compiled out |

All player-facing text in `game/` and `ui/` is drawn with the glyph writing
(`ui::glyphs`); plain `draw_text` is for debug overlays and dev scenes only.

`game/` must never use `dev/` or `assets/test/`. Release builds enforce this:
`dev/` doesn't exist there, so such code won't compile.

## Adding a scene

1. **Test scene (stage 1):** add `src/dev/scenes/<name>.rs` with
   `pub fn build() -> Box<dyn Scene>`, and register it in `SCENES` in
   `src/dev/scenes/mod.rs` with `Stage::Feature`.
   **Game screen (stages 2 and 3):** add it under `src/game/` and register it
   in `SCENES` in `src/game/mod.rs`.
2. Implement `check` (rules), `draw_guides`, `debug_ui` (controls),
   `debug_state` (text saved with tickets and screenshots), and `probe_script`.
3. Write `qa/<name>.md` from the template below and update `docs/spec/`.

## Checklist template (`qa/<scene>.md`)

```markdown
# <scene>: <feature>

Stage: 1. Feature | 2. Screen | 3. Game
Status: in QA | passed YYYY-MM-DD

## Controls
- ...

## Check
- [ ] ...

## Feedback log
- YYYY-MM-DD: ...
```

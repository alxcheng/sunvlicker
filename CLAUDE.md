# turn-based

Rust + macroquad 0.4 turn-based game. Read `README.md` first (orientation and
repo map), then `docs/QA.md` (the process). The user does experience QA;
Claude does technical QA.

- **Session start:** list open feedback tickets
  (`grep -l "^status: open" qa/tickets/T*.md`) and mention them.
- Work moves dev scene (stage 1) → game screen (stage 2) → `game` (stage 3),
  with a QA pass at each stage.
- Code layout: shipped code goes in `src/engine/`, `src/ui/` and `src/game/`.
  Debug-only code and test scenes go in `src/dev/`, which is compiled out of
  release. `game/` never uses `dev/` or `assets/test/`.
- All player-facing game text uses the glyph writing (`ui::glyphs`). The
  game is called SUNVLICKER (the folder stays `turn-based`).
- Before every handoff: `cargo build` and `cargo build --release` with no
  warnings, `cargo test`, and `cargo run -- --probe all` exiting 0. Look at the
  probe screenshots in `target/probe/<scene>/` with Read.
- Then set `FOCUS` in `src/scene.rs` to the scene under QA and write or update
  `qa/<scene>.md`. The user only ever runs `cargo run`.
- Tickets (`qa/tickets/T*.md`): after fixing one, fill in `## Resolution`
  (date, change, verification, recheck needed?) and set `status: closed`.
  Never close a ticket without a fix or an explicit decision from the user.
- Keep `docs/spec/` precise enough to port the game to another language, and
  update it with every behavior change.

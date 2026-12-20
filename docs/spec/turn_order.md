# Turn order (action value), strip and battle HUD

The code is in:
- `src/game/battle/turn_order.rs` (pure, unit-tested)
- `src/game/battle/check.rs`
- `src/ui/turn_strip.rs`
- `src/ui/battle_hud.rs`

Design reasons are in `docs/design/battle.md`.

## Timeline
- `BASE = 10000`. A fighter `Unit { who: (side, slot), speed, av, alive, charge, defending, evading }`.
- `wait(speed) = BASE / max(speed, 0.01)`.
- **Start:** every unit `av = wait(speed)`, with no charge and no flags.
- **Entry key** of a living unit:
  - charging: `(charge.av, 0, side, slot)`
  - otherwise: `(av, 1, side, slot)`
  - side order: Party < Enemy
- **Next entry** = the smallest key. That gives the lowest AV first; on a tie, charge markers, then the party, then enemies, then the lower slot.
- **`next()`:**
  - take the smallest key's AV `e`
  - for every living unit: `av = max(av − e, 0)`, and `charge.av = max(charge.av − e, 0)`
  - the chosen unit's `defending` and `evading` become false
  - return `Act(who)`, or `Fire(who, charge)` with the charge after subtracting (av 0)
- **`finish(who, plan)`** after acting:
  - `Normal`: `av = wait(speed)`
  - `Defend`: `av = wait(speed)`, `defending = true`
  - `Evade`: `av = wait(2·speed)`, `evading = true`
  - `Charge(c)`: `charge = c` (fires `c.av` from now)
- **`finish_fire(who)`:** `charge = none`, `av = wait(speed)`.
- **`interrupt(who)`:** if charging, `charge = none`, `av = wait(speed)`, returns true.
- **`kill(who)`:** `alive = false`, `charge = none`.
- **`forecast(n)`:** on a copy, repeat `next()` n times. Assume `finish(Normal)` after each Act and `finish_fire` after each Fire. Nothing changes.
- **`forecast_if(actor, plan, n)`:** on a copy, `finish(actor, plan)` and then `forecast(n)`.

### Test vectors (speeds p0 10, p1 20, e0 5; waits 1000, 500, 2000)
- `forecast(7)`: p1, p0, p1, p1, p0, p1, e0
- After `next()` (p1): p0 av 500, e0 av 1500, p1 av 0.
- After that, `finish(p1, Evade)`: p1 av 250, evading. `finish(p1, Defend)`: av 500, defending.
- `forecast_if(p1, Normal, 3)`: p0, p1, p1. `forecast_if(p1, Evade, 3)`: p1, p0, p1.

## Checks (minigames)
- An action may name a `CheckKind` (`AttackTiming`). A `Check` (`update(dt, input)`, `draw(rect, font)`, `result() → Option<multiplier>`, and a probe-only `probe_stop(x)`) owns the dialogue rect until it has a result.

### Attack timing (`AttackTiming`)
- **`TimingBar`:** crit 0.025, hit 0.2 (shares of the bar width), sweep 1.0 s, linger 0.5 s.
- **Cursor:** `x = min(t / sweep, 1)`, moving left to right once. Confirm stops it at x. Reaching x = 1 without a press stops it there (a miss). The result counts `linger` seconds after the stop.
- **Multiplier** (`timing_multiplier`): `d = |x − 0.5|`, c = crit/2, h = hit/2, and edges count as inside (tolerance 1e-5).
  - d ≤ c → **2** (the red sliver; "CRITICAL")
  - d ≤ h → **1 − 0.5·(d − c)/(h − c)**, not below 0.5 (the orange zone; "HIT")
  - otherwise **0** ("MISS")
- **Vectors:** 0.5 → 2; 0.5125 → 2; 0.5127 → ≈1; 0.55625 → 0.75; 0.6 and 0.4 → 0.5; 0.61, 0 and 1 → 0.
- **Drawing** (in the box):
  - the box black with a 4 px OFF_WHITE border
  - the hint "STRIKE!  PRESS CONFIRM IN THE RED" (size 22, bold) centered at box top + 34
  - the bar at (box.x + 24, box.y + 56, box.w − 48, 40), with a 4 px OFF_WHITE frame outset 4
  - centered zones: orange (`TIMING_ORANGE` f0902c) `hit·w` wide, then red (`TIMING_RED` e02c2c) `crit·w` wide (at least 2 px)
  - the cursor: an OFF_WHITE bar 6 px wide, from 10 px above to 10 px below the bar, with a 2 px black outline
  - after the stop, the verdict word centered under the bar
- **In battle:** Attack's damage is `round(ATTACK × multiplier)` (ATTACK 20, so 40 / 10–20 / 0).
  - 0 is a miss: "X's attack misses Y." with a MISS popup, and no hit effects.
  - 2 prefixes the line with "Critical!".

## Hit chance (enemy attacks; `game::battle::hit`)
- `hit_chance(a, d) = clamp(0.75 + 0.03·(a − d), 0.2, 0.95)`, where `a` is the attacker's speed and `d` the defender's. An evading defender's speed is doubled.
- A roll in [0, 1) lands if it is below the chance.
- A miss says "X lunges at Y and misses." and pops an OFF_WHITE "MISS" over the target's card (the same pop animation as numbers).
- Charged enemy attacks always land.
- Vectors: (10, 10) → 0.75; (7, 14) → 0.54; (7, 28) → 0.2; (30, 1) → 0.95.
- Debug/probe: "Next enemy attack misses" / `force-miss`.

## Strip (`turn_strip`)
- **Cells:** `cell` 84×30, `gap` 6, `top` 28, centered on x 400, font 18. Text is bold (drawn twice, 1 px apart; T027). `width(n) = n·84 + (n−1)·6`.
- **Party cell:** fill OFF_WHITE, black name. **Enemy cell:** fill black, OFF_WHITE name. Both have a 1 px OFF_WHITE border.
- **Charge cell:** "!" before the name, plus an inner border inset 3 px.
- **Ghost:** a dashed 2 px OFF_WHITE outline (5 px dashes), no fill, OFF_WHITE text.
- **Now:** a 6 px frame outset 5 px, with a filled ▼ above the cell (T036; the "NOW" label is gone). The ▼ is 16 px wide and 10 px tall; its tip is 8 px above the cell top. The strip's `bottom` is `top + cell.h + 8` (the target bar).
- **Marked (the target):** a 4 px OFF_WHITE bar 4 px under the cell.
- **Labels:** cut with ".." to fit `cell.w − 10`, centered.
- **`bottom = top + cell.h + font + 4`.**
- **Contents:** the cell of the turn being taken (NOW), then `forecast_if(actor, plan, len−1)` while a command is highlighted, or `forecast(len−1)` otherwise. The actor's first cell in that forecast is the ghost. The default `len` is 8.

## HUD (`battle_hud`)
- **Cards:** `side_card_rects(n, menu, width)` places up to 4 cards beside the menu box, two stacked on each side. They fill left-top, left-bottom, right-top, right-bottom; `h = (menu.h − 8)/2`, with an 8 px gap from the box and between cards (T027). Each card shifts sideways by its `shake`. Each card is black with a 1 px OFF_WHITE border (3 px when active). Three lines: name, HP and MP.
  - `stat_text`: "HP now/max", or "HP now>to/max" when the preview differs.
  - A targeted card's name band is OFF_WHITE with a black name.
  - A knocked-out member is drawn at alpha 0.4, with "DOWN".
- **Bars** (44×6): filled to `min(now, to)`, outlined to `max(now, to)`, inside a frame at alpha 0.5.
- **Enemy HP label:** centered under the feet, 112×28 (emphasized: 132×34, a 2 px frame, font 20). Black at alpha 0.8, text "HP hp/max", and a bar inset 8 px.

## Music (`game/battle/tempo.rs`)
- `music_speed(party)`: `lost = 1 − Σ clamp(hp, 0, max) / Σ max` (0 if Σ max is 0).
- `speed = floor((0.8 + 0.5·lost)/0.05 + 1e-4)·0.05`, from 0.8 at full HP up to 1.3 at none (T030). The music starts at the speed for the party's starting HP.
- The battle theme's `TempoMusic` target is set to this every frame, so it changes at the next loop seam.
- Vectors: full HP gives 0.8; none gives 1.3; half gives 1.05; 90% gives 0.85; 81% gives 0.85.

## Hits and falls (T034)
- When damage brings a fighter to 0 HP:
  - it leaves the turn order at once
  - the message only says the hit ("X's attack hits Y for N.") while the hit animation plays
  - the fighter is queued in `falls`; its HP label stays, showing 0
- **Confirm in a message** is ignored while any hit (0.7 s) or death (dissolve) is still playing. Then:
  - if `falls` is not empty, the first one is told: "Y falls." The Dust sound plays and, for an enemy, the death dissolve starts.
  - otherwise the battle advances
- **Check rule:** a death must never start while that enemy's hit is playing.
- **Probe only:** `confirm` and `until-party` jump playing animations to their end first.

## Text weight (T035)
- The battle's ordinary text is bold: drawn twice, 1 px apart (`glyphs::draw_text_weight`). That covers the menu (`MenuStyle.bold`), the message box (`BoxStyle.bold`), the party cards and the enemy HP labels; the strip already was.
- Both style flags default to false elsewhere.

## Sounds
- **Menu blips** (`MenuSounds`):
  - Move: moving the cursor, including over targets
  - Confirm: confirm, opening a submenu, going on from a message, finishing a check
  - Back: back
  - Error: a disabled option
- **Numbers:** red damage and green heal numbers over the fighter (docs/spec/effects.md).
- **Battle sounds:** Hit on every damage dealt (party or enemy); Dust with each "falls." message.

## Battle layout (dev scene `turn_order`)
- Top to bottom:
  - the strip (y 28–80)
  - enemies on a floor at y 340, laid out by width (`line_up`), with HP labels from y 346
  - the battle box `BOX` = (200, 410, 400×160): the menu, messages and checks all use it
  - the party cards (180 wide) on both sides of it
- Hits shake the enemy (or the party card) and give enemies the hit warp burst; a death warps while dissolving. Same numbers as `enemy_fx` (sprite_fx.md).
- The menu uses font 22, row gap 1 and padding 6, so all five commands fit.
- **While targeting**, the menu stays as it is (T032; the T029 target panel was removed). The target is shown by the ▼ over it, its emphasized HP label (or the inverted name band on an ally card), and the bar under its strip cells.
- **Borders are twice as thick** (T029): the box 4 px; strip cells 2; the NOW frame 6, outset 5; ghost dashes 2 (T035: kept thin); charge inner border 2; cards 2 (the active card 6); bar frames 2; the emphasized enemy label 4.
- Enemy sprites must be ≤ 210 px tall (their top, minus 20 px for the ▼, stays under the strip).

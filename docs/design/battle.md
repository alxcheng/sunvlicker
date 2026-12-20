# Battle design

The battle mechanics are based on Final Fantasy IV, adapted to our own
game. They are only *mechanics*: nothing of FF IV's names, characters or
look. This file records what's decided, why, and what's still open. The
precise, portable rules for what's built live in `docs/spec/turn_order.md`.

## Decided (2026-11-18)

### Turns: action value, not real-time ATB
- Classic turns. Each fighter waits `10000 ÷ speed` *action value* (AV) for a turn. The lowest AV acts and that much is taken off everyone. Faster fighters act more often.
- Why: the player gets time to think (no real-time pressure), but speed still matters every turn.
- The known weakness is that turn order is hard to see. The turn strip and preview below exist to fix it.

### Every ordinary action costs the same time (FF IV way)
- After Attack, Defend, Item or a quick Special, your next wait is `10000 ÷ speed`. There are no per-action weights (those come from FFX; we chose not to).
- Strong Specials cost time through **charge time** instead. A charge marker goes onto the timeline and fires when it comes up. The caster has no turn of its own until then.
- **Charges are telegraphed:** the marker shows on the strip ("!NAME"), for the party and enemies alike. A heavy hit (≥ 25% of max HP, placeholder) or a stun **interrupts** a charge: the marker is removed and the caster waits a normal turn.

### Actions
- **Attack:** based on the character's weapon. Later it will use an Undertale-style timing minigame (a "success check").
- **Special:** abilities that cost MP. Some have their own minigame that takes over the menu box (later). The `Check` hook exists for this (`src/game/battle/check.rs`).
- **Defend:** DEF ×2 until your next turn starts.
- **Evade:** SPD ×2 until your next turn starts. Doubled speed counts for hit chance (which compares attacker and defender speed), and it **halves your next wait**. So Evade is also the tempo action.
- **Item:** use an item (no items yet).

### Party and view
- Front view (EarthBound-like): enemies stand over the battle background, the party isn't drawn, and no party sprites are needed.
- Up to 4 party members, no rows.

### Visibility (extremely important)
- **Turn strip** along the top: one line, the turn being taken ("NOW") and the next turns. Party cells are white with black names; enemy cells are black with white names. They're told apart by fill, not hue (colors are chosen by hand later).
- **Preview ghost:** while a command or Special is highlighted, the strip shows where your next turn would land (a dashed cell). A charging Special shows its "!" marker where it fires.
- **Party cards**, always visible, in a row above the menu box: name, HP and MP as numbers and bars. The acting member's card is framed.
- **Enemy HP:** always visible, as numbers and a bar under each enemy.
- **Targeting:**
  - an enemy target gets a ▼ above it, its HP label is enlarged, and its cells on the strip are underlined
  - a banner in the box says "TARGET: NAME HP x/y"
  - an ally target's card is inverted, and a heal previews "HP 40>90/110"
- **MP:** the Special list header shows "MP cur/max". Each row shows its cost and its charge (`*` to `***`). An unaffordable Special is greyed out and can't be chosen. The actor's card previews "MP 12>4/30".

## FF IV reference: what we keep and drop

| FF IV | Ours |
|---|---|
| ATB gauges in real time (Active / Wait) | Dropped: action value, turn-based |
| Equal cost for ordinary commands | Kept |
| Spell cast time | Kept as charge time, telegraphed and interruptible |
| 5 members, front/back rows | Dropped: up to 4, no rows |
| Side view with party sprites | Dropped: front view |
| Enemy HP hidden unless scanned | Dropped: always visible |
| Defend | Kept (DEF ×2) |
| Per-character unique commands (Jump, Steal...) | Open: maybe as Specials |

## Attack timing (decided 2026-11-18)
- The bar has a small red sliver in the middle (2× damage) inside an orange zone that is 20% of the bar (1× down to 0.5× at its edges). The rest of the bar is a miss.
- Enemies miss by the speed comparison (a placeholder formula until accuracy is designed).

## Audio
- Battle music speeds up as the party loses HP: it starts at 0.8× and reaches 1.3× at none left (T030). It's tape-style (the pitch rises too), and it changes at the loop seam.
- Placeholder sounds: menu blips, a hit punch, an enemy turning to dust. A heal sound will come from the user.

## Open questions
- Ability levels: how they grow, and what a level changes (power, MP cost, charge time?).
- Weapons: stats, and how Attack uses them (power, hit count, element?).
- Damage formula, and the hit-chance formula (placeholder: `0.75 + 0.03·(attacker speed − target speed)`, clamped to 0.2..0.95, with Evade doubling the target's speed).
- The attack-timing minigame and the Specials' minigames (the `Check` hook is ready).
- Statuses (poison, sleep, stun...). Stun interrupts charges.
- Enemy AI and boss scripting.
- Items and the inventory.
- Winning and losing: rewards, game over.
- More attack effects for sprites (to test later in `enemy_fx`).

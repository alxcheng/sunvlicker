# turn_order: action-value turns and battle visibility

Stage: 1. Feature
Status: in QA

Run: `cargo run`

A front-view battle mock-up to judge **how readable the turn order and the
numbers are**. Fighters and numbers are dummies; there's no real damage
formula. Design and open questions: `docs/design/battle.md`.

## Controls
- Arrows move, confirm chooses, back goes back.
- On your turn: Attack, Special (list), Defend, Evade, Item.
- Targeting: arrows pick a target; confirm or back.
- The Attack "timing check" is a stub: press confirm.
- Messages: confirm to go on. Shift+R restarts.
- Debug window:
  - restart, interrupt charges, make the next enemy charge
  - music volume (default 0.5), stop/play music
  - AV numbers (shows every fighter's AV)
  - strip length
  - every fighter's speed (wait = 10000 / speed)
- F11: feedback ticket · F12: screenshot

## Check
- [ ] Strip: can you tell party turns (white) from enemy turns (black) at a glance?
- [ ] Ghost: highlight Attack, Defend and Evade. Is it obvious where your next turn lands? Evade should land sooner.
- [ ] Charges: choose Wither (**). Is the "!ESE" marker clear? When an enemy charges ("!TIGER"), do you notice it in time to Defend or Evade?
- [ ] Party cards beside the box (T027): HP and MP easy to read? Is the acting member's frame clear?
- [ ] Hits and deaths (T028): enemy shake and warp burst, party card shake, death dissolve
- [ ] Enemy HP under each enemy: readable over the background?
- [ ] Targeting: the ▼, the enlarged HP label, the strip underline and the TARGET banner. Enough? Too much?
- [ ] Mend on an ally: is the "HP 40>90" preview clear?
- [ ] Special list: MP header, costs, charge stars, greyed Hollow Call, the card's "MP 12>4" preview
- [ ] Battle music: volume right? Does it loop seamlessly? Does it speed up as the party loses HP (0.8× at full HP up to 1.3×, at the loop seam; the debug window shows the speed)?
- [ ] Sounds: menu blips, the hit punch, the dust on death (placeholders)
- [ ] Targeting (T032): the menu stays; is the ▼ plus the highlighted HP label enough? Thick borders right?
- [ ] Attack bar: a sweep of about 1 s; the red sliver doubles damage; orange 1× down to half; the rest misses. Is it fair? Is the speed right?
- [ ] Enemy misses: MISS pops over the card ("Next enemy attack misses" in the debug window forces one)
- [ ] Numbers: red damage over enemies and cards, green heals (Mend). Debug window: number levers, Test numbers button
- [ ] Hit impact: the white burst over an enemy when hit (pick another in `impact_fx`)
- [ ] Killing hit (T034): hit message and animation first; confirm waits for it; then "X falls." with the dust
- [ ] Current turn (T036): ▼ above the cell instead of NOW
- [ ] Text weight (T035): menu, messages, cards readable? Ghost dashes thin enough?
- [ ] Music loop (T033): no warp or click where the loop wraps, including when the speed changes?
- [ ] Anything missing from the screen you'd want to know?

## Feedback log

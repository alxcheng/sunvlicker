# Effects

## Impact effects (`game::effects`, `ui::effect`)

**Source:** bdragon1727's "Free Effect Bullet Impact Explosion 32x32" (see CREDITS.md). Only the yellow sheet is used, since color is thrown away.

### Cutting (`tools/cut_fx.py`)
Run with `python -I tools/cut_fx.py <yellow sheet> assets/fx/impact`.
- **Sheet:** 640×512 in 32 px cells. The 4-frame blocks start at cell columns 6, 11 and 16. The left blocks (single frames, odd 3-frame rows) are skipped.
- **Rows:** in each block, every vertical band of art (alpha ≥ 128) is snapped out to the 32 px grid.
  - Overlapping bands merge.
  - A band taller than 64 px is split into 32 px rows.
  - A 64 px row whose middle line has ≤ 2 art pixels on either side of it is split in two.
  - A row with fewer than 3 non-empty frames is dropped.
- **Output:**
  - `NN.png` (00–46, in block order, top to bottom), 128 px wide (4 frames × 32)
  - 32 or 64 px tall
  - alpha ≥ 128 becomes opaque white (255,255,255,255), everything else fully transparent
- **Result:** 47 animations. #28 is 64 px tall (a flame wall with drips); the rest are 32 px.

### Playing (`FrameAnim`)
- `frames = round(texture width / 32)`, frame = 32 × texture height.
- `frame_at(t, fps, frames)`: `None` if t < 0; otherwise `floor(t·fps)`, or `None` once that reaches `frames`. So it plays once.
- **Drawing:** frame `f` is drawn centered on a point, at `scale` screen px per strip px (position rounded), with nearest filtering. It is tinted one color: the texture is white with hard alpha, so the result is one opaque color.
- Vectors at fps 12, 4 frames: t −0.01 → none; 0 → 0; 0.09 → 1; 0.32 → 3; 0.34 → none.

### In battle (`turn_order`)
- When an enemy takes damage, `HIT_IMPACT` (42, a spike that bursts and opens to a ring; T038) plays over it.
- It is drawn at 12 fps, scale 3, OFF_WHITE, centered at the sprite's middle (feet − half its height), and timed by the enemy's hit clock.
- It isn't drawn once the enemy is dying.
- The debug window can pick another impact.

## Damage numbers (`ui::damage_numbers`, T039)
- **Style** (`NumberStyle`, the user's settings since T040): font 38, rise 25 px, hop 0.3 s, bounces on, bounce_count 2, bounce 0.3, stagger 0.07 s, hold 0.8 s.
- **Digit lift** `u` seconds after a digit starts (`digit_lift`):
  - `None` if u < 0
  - **Hops:** hop 0 has height `rise` and lasts `hop`. If `bounces` is on, `bounce_count` more follow. Hop i has height `rise·bounce^i` and lasts `hop·(√bounce)^i`.
  - Within a hop, `v` seconds in, the lift is `4·h·(v/d)·(1−v/d)`. The hops run back to back, then it's 0 for good.
  - With bounces off, that's one pop and fall.
- **Timing:** digit i starts at `i·stagger` (left first). The number lasts `(digits−1)·stagger + (sum of hop times) + hold`, then is gone.
- **Drawing:**
  - glyph writing, centered on x
  - each digit at its own advance, lifted above the baseline
  - a black outline (8 offsets of 2 px)
  - the digit itself bold (drawn twice, 1 px apart) in one opaque color: `DAMAGE_RED` for damage, `HEAL_GREEN` for healing
- **Vectors:**
  - bounces off: peak `rise` at hop/2; 0 at hop and every time after
  - with bounces on: 0.3·rise at hop + d1/2, where d1 = hop·√0.3; 0.09·rise at hop + d1 + d2/2, where d2 = d1·√0.3; then 0
- **`Popup { value, at, color, t }`:** `update_popups` ages them and drops each once `t` passes its duration; `draw_popups` draws them.
- **Shown in `impact_fx`** on play (red), resting 40 px above the sprite's middle.
- **In battle (`turn_order`):**
  - every damage dealt shows a red number (the amount after Defend halving)
  - every heal shows a green number (HP actually restored)
  - **where:** an enemy's number rests at (its x, floor − half its height − 40); a party member's at (its card's center x, card top + 28)
  - numbers draw over the strip and cards, are cleared on restart, and don't hold up messages

### Test
`impacts_are_white_strips`: every strip is 128 px wide, its height is a multiple of 32, and every pixel is transparent or opaque white.

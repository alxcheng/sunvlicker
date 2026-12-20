# Battle backdrops (warped backgrounds)

Animated battle backgrounds in the style of EarthBound (and its final boss,
Giygas). File: `src/ui/backdrop.rs`. Test scene: `battle_bg`
(`src/dev/scenes/battle_bg.rs`, presets in `backdrop_presets.rs`).

## Background (research)

- EarthBound's backgrounds are a small tiled image plus three tricks:
  - **palette cycling:** colors rotate through the palette, often only a sub-range, so the art seems to move without being redrawn
  - **per-scanline distortion:** the SNES changed the scroll registers on every line via HDMA
  - **two layers**
- Distortion math, from the ROM decoding in gjtorikian's
  Earthbound-Battle-Backgrounds-JS (`src/rom/distorter.js`):
  - `S(y) = round(A · sin(F·y + speed·t))`
  - three types: horizontal, horizontal interlaced, vertical
  - amplitude, frequency and compression each have an *acceleration*, and effects loop
- **Tone:** odd and slightly unsettling.
  - Palettes are high contrast. They either clash (colors that "shouldn't" go together) or are unusual combinations that still work.
  - Sources: Korean palace dancheong and obangsaek, Chinese imperial colors, Andean (Paracas) and Mesoamerican textiles and codices, Navajo eye-dazzler weaving, Huichol beadwork.
  - Yume Nikki palettes were used as **color reference only**. No patterns or figures from it.
- **Optical illusions** (Kitaoka's rotating snakes, café wall, scintillating grid, Fraser spiral, Ouchi) and textile motifs (step fret, thunder meander, lotus rosette) give the patterns structure.

## Constants

- Resolution: `BG_W × BG_H = 400 × 300`, drawn stretched to the 800×600 game
  screen with nearest filtering (each background pixel is 2×2).
- `TILE_SIZES = [20, 25, 50, 100]`: the sizes the debug window offers.

## Levers (`Layer`)

| Lever | Default | Meaning |
|---|---|---|
| pattern | Stripes | Tile pattern (below) |
| tile | 50 | Tile size in background px |
| repeat | Grid | Grid, Mirror, HalfDrop (below) |
| outline | false | Keep only the edges between colors (below) |
| palette | Static | Color list (below) |
| cycle_speed | 0 | Palette steps per second |
| cycle_mode | Rotate | Rotate (wrap) or PingPong (back and forth) |
| cycle_range | (0, 255) | Only indices start..=end cycle; end is clamped to n − 1 |
| scroll | (0, 0) | px/s, background px |
| column_speed | 0 | px/s; columns slide vertically in turn (0 = off) |
| column_width | 12.5 | background px per column (one Bulge square at tile 100) |
| distortion | None | None, Horizontal, Interlaced, Vertical |
| amplitude | 0 | px |
| frequency | 0.05 | radians per line |
| speed | 1 | radians per second |
| compression | 1 | Vertical only: source lines per output line |
| amplitude_accel, frequency_accel, compression_accel | 0 | change per second |
| effect_period | 0 | accelerations restart every N s (0 = never) |
| blend | Add | Add, or Over (below) |
| opacity | 1 | weight (Add) or alpha (Over) |

`BackdropParams { layers }`: one or two layers. Layer 1 is drawn first.

## Patterns

`sample(u, v)` for (u, v) in [0, 1)² inside a tile returns one of two kinds of sample:
- `Value(v)`: a position on the palette ramp. Palette index = `min(floor(clamp(v, 0, 1) · n), n − 1)`.
- `Role(r)`: a fixed part of a motif, with r in 0..8. Palette index = `r mod n`.

Notation:
- `dx = u − ½`, `dy = v − ½`
- `r = sqrt(dx² + dy²)`, `d = 2r`
- `angle = (atan2(dy, dx) / 2π) mod 1`
- `ramp(x) = Value(x mod 1)`, with Euclidean mod
- `DARK = Value(0)`, `MID = Value(0.5)`, `LIGHT = Value(0.999)`
- `step(k, of) = Value((k + ½) / of)`
- `parity(a, b)` = `(floor(a) + floor(b))` is even

### Motifs

| Pattern | Definition |
|---|---|
| Eye | `o = 2·sqrt(dx² + (dy/0.7)²)`; `o < 0.22` → DARK, else `ramp(2o)`. Oval rings around a dark center: almost eyes, not quite |
| Rosette | `θ = atan2(dy, dx)`, `p1 = 0.14 + 0.30·|cos 4θ|`, `p2 = 0.20 + 0.36·|cos(4θ + π/2)|`. Role, first match wins: `d < 0.07` → 6; `< 0.12` → 1; `< 0.7·p1` → 3; `< p1` → 2; `< 0.7·p2` → 5; `< p2` → 4; `d ∈ [0.62, 0.68) ∪ [0.76, 0.80)` → 1; `d ∈ [0.68, 0.76)` → 6; else 0 |
| Meander | 9×9 cells `i = min(floor(9u), 8)`, `j` likewise. `square_spiral(i, j, 9)` = ring k → Role `1 + (k/2 mod 2)`, else Role 0 |
| StepFret | 10×10 cells. First match wins: `i + j > 11` → 1 (stairs); `= 11` → 3 (stair edge); `i < 5 ∧ j < 5`: `square_spiral(i, j, 5)` → 2, else 0; `(i = j ∨ i = j + 1) ∧ i ≥ 4` → 2 (stem); else 0 |
| Walker | 16×16 grid `WALKER` (appendix); `Role(digit at row min(floor(16v), 15), column min(floor(16u), 15))` |
| Speckle | for k = 0..13: centre `(hash01(3k), hash01(3k+1))`, radius `[0.025, 0.04, 0.06][min(floor(3·hash01(3k+2)), 2)]`, distance measured with wrap-around (`min(|a|, 1 − |a|)` per axis). The first dot that contains the point → Role `1 + k mod 2`. None → Role 0 |

`square_spiral(i, j, g)`: `k = min(i, j, g−1−i, g−1−j)`, `link = (i = k ∧ j = k + 1)`. The cell is wall when `k` is even and not `link`, or when `k` is odd and `link`. The result is k for a wall, none otherwise. This gives one continuous square spiral.

`hash01(i)` (u32 wrapping):
```
x = i · 0x9E3779B1 XOR 0x85EBCA6B
x ^= x >> 15
x = x · 0x2C1B3C6D
x ^= x >> 12
result = (x >> 8) / 2^24
```

### Optical illusions

| Pattern | Definition |
|---|---|
| RotatingSnakes | `d ≥ 0.96` → `step(1, 4)`. Else `ring = min(floor(d/0.96 · 6), 5)`, `g = max(round(2π(ring + ½)/4), 1)`, `b = floor(angle · 4g) mod 4`, and the result is `step(ring even ? b : 3 − b, 4)`. With the Snakes palette the blocks run black → blue → white → yellow, the order that makes the rings seem to turn |
| CafeWall | `row = min(floor(4v), 3)`; `frac(4v) < 0.1` → MID (mortar); else `parity(2u + [0, 0.25, 0.5, 0.25][row], 0)` ? DARK : LIGHT |
| Scintillating | `gu = frac(2u)`, `gv = frac(2v)`, `w(a) = min(|a|, 1 − |a|)`. `w(gu − 0.1)² + w(gv − 0.1)² < 0.14²` → LIGHT (dot); `gu < 0.2 ∨ gv < 0.2` → MID (bar); else DARK |
| Fraser | `ring = floor(5d)`, `f = frac(5d)`. `d < 1 ∧ 0.25 ≤ f < 0.75` → `parity(32·angle + 1.5f, 0)` ? DARK : LIGHT (tilted cord); else `parity(16·angle, ring)` ? `step(1, 4)` : `step(2, 4)` |
| Checker | `parity(4u, 4v)` ? DARK : LIGHT (4×4 squares per tile) |
| Bulge | `cu = 8u`, `cv = 8v`, `fu = frac(cu)`, `fv = frac(cv)`, `dark = parity(cu, cv)`. near(f) = `0.06 ≤ f < 0.34`, far(f) = `0.66 ≤ f < 0.94`. If `(cu < 4) = (cv < 4)` then dot = `(near(fu) ∧ near(fv)) ∨ (far(fu) ∧ far(fv))`, else dot = `(far(fu) ∧ near(fv)) ∨ (near(fu) ∧ far(fv))`. Result: `dark ≠ dot` ? DARK : LIGHT (small squares of the other color in two opposite corners; the diagonal flips by quadrant, so the grid seems to bulge) |
| Ouchi | `d < 0.6` → `parity(24u, 6v)`, else `parity(6u, 24v)`; even → DARK, odd → LIGHT |
| EyeDazzler | `qx = floor(16|dx|)/16`, `qy` likewise, `tooth = 0.12·|frac((u − v)·8) − ½|` (Euclidean frac), result `ramp(4(qx + qy) + tooth)` |

### Simple ramps

| Pattern | Definition |
|---|---|
| Spiral | `ramp(2d + atan2(dy, dx)/2π)` |
| Rings | `ramp(3d)` |
| Stripes | `ramp(u + v)` |
| Diamonds | `ramp(3(|dx| + |dy|))` |
| Zigzag | `ramp(2v + |frac(2u) − ½|)` |

## Building a tile

1. For tile pixel `(x, y)`, sample at `u = (x + ½)/tile`, `v = (y + ½)/tile` and store the palette index.
2. **outline:** for each pixel, compare it with its right neighbour and its lower neighbour, wrapping inside the tile.
   - If either differs, the pixel becomes the largest of the three indices.
   - Otherwise it becomes 0.
   - Any motif becomes line art on color 0.

## Repeat: plane pixel (x, y) → tile pixel

```
tx = floor(x / s)
if HalfDrop and tx odd: y += floor(s / 2)
ty = floor(y / s); lx = x mod s; ly = y mod s          # Euclidean
if Mirror: if tx odd: lx = s − 1 − lx;  if ty odd: ly = s − 1 − ly
```

## Rendering a frame at time t

```
acc = black
for each layer in order:
    steps = floor(max(t · cycle_speed, 0))
    color(i) = palette[cycled_in_range(i, steps, n, cycle_mode, cycle_range)]
    te = effect_period > 0 ? t mod effect_period : t
    A = amplitude + amplitude_accel·te
    F = frequency + frequency_accel·te
    C = compression + compression_accel·te
    S(y) = round(A · sin(F·y + speed·t))
    (sx, sy) = (round(scroll.x·t), round(scroll.y·t))
    col(x) = column_speed = 0 or column_width < 1: 0
             else: d = round(column_speed·t); floor(x / column_width) even ? d : −d
             (even columns' content moves up, odd ones' down)
    for each line y:
        (dx, src_y) = None:       (0, y)
                      Horizontal: (S(y), y)
                      Interlaced: (y even ? −S(y) : S(y), y)
                      Vertical:   (0, floor(S(y) + y·C))
        for each x:
            i = tile index at plane pixel (x + dx + sx, src_y + sy + col(x))
            Add:  acc += color(i) · opacity
            Over: if i ≠ 0: acc = acc · (1 − opacity) + color(i) · opacity
pixel = clamp(acc, 0, 1)
```

Over treats palette index 0, before cycling, as see-through, like SNES color 0.

`cycled_index(i, s, n, mode)`:
- n < 2 → 0
- Rotate: `(i + s) mod n`
- PingPong: `m = (i + s) mod (2n − 2)`, then `m < n ? m : 2n − 2 − m`

`cycled_in_range(i, s, n, mode, (a, b))`:
- `b' = min(b, n − 1)`
- If `i < a`, `i > b'` or `b' ≤ a`, the result is `i`.
- Else `a + cycled_index(i − a, s, b' − a + 1, mode)`.

## Palettes (hex, in order)

Kind:
- **Classic:** the first set
- **Clash:** colors that "shouldn't" be together
- **Odd:** uncommon combinations that still hold together
- **Dream:** Yume Nikki-inspired colors
- **Illusion**

Every non-Classic palette has a WCAG contrast ratio of at least 7 between its darkest and lightest colors. Every Clash palette has two colors with saturation > 0.3 whose hues are at least 120° apart.

| Palette | Kind | Colors |
|---|---|---|
| Blood | Classic | 000000 1a0000 3d0000 6b0505 9c0f0f c42a1f 6b0505 1a0000 |
| Bruise | Classic | 120a1c 2e1745 4f2a6b 7a4f8c a6a04a 4f2a6b |
| WrongSky | Classic | c99aa4 e0bcc0 b7c9a8 92a88a d8d2b0 a47b85 |
| Static | Classic | 101414 2f3a3a 5d6b6a 8fa3a1 2f3a3a 4c8a86 |
| Bone | Classic | 0b0a08 e8e0cc b8ac90 0b0a08 6e6450 |
| Deep | Classic | 02080c 06222b 0d3d45 1d5e5a 0d3d45 06222b |
| Fever | Classic | 2a0a3a 5c1a6b d4622a f0a03c 8c2a5c |
| Obangsaek | Clash | 101010 1d3c9c c41e2a 1d3c9c c41e2a f0c419 f4f1e8 |
| Dancheong | Clash | 141414 3c6e57 2e4a8f d2462c 7a2e22 6fae8a 7fb3e0 f2ede0 |
| Imperial | Clash | 1a1010 8f1d14 d23b26 2f8a6a 1f3a7a f2c230 f6ead0 |
| Dazzler | Clash | 120f14 2b2f6e 2f7a3a b81c24 e0602a 8c8c8c f2efe8 |
| Huipil | Clash | 0e0b10 d6157a 9bd21b 1fb5b0 f2731e f5e94a f6f0f6 |
| Sickroom | Clash | 1c1424 5e3a6e e0848c 9fd8c0 d2a92a eef4ee |
| Paracas | Odd | 0a0505 3d0a0a 8c1c13 c9341b e8742a f5b83d fbe6a0 |
| Codex | Odd | 3a2a2e 120c0e e8dcc4 9c3a5c c9a1a6 120c0e f6f0e0 |
| Mural | Odd | 1a1618 e0303a 3f9a9a 8a8a3a d48aa0 e8dcb8 |
| Ochre | Odd | 1a1410 7a2e1a c06a2a d8b27a 6f8494 f1ebdd |
| Celadon | Odd | 161412 5c1418 9a2a2a 4f7a68 8fb9a2 cfe0c8 f1ead6 |
| Porcelain | Odd | 0c1430 1a3a8c 3d64b8 d03a2a 8fa8dc e8eef6 f8f8fa |
| NeonLine | Dream | 000000 ff2a3a b8ff2a 2ae8f0 c8a0ff ff6ac8 ffffff |
| Ember | Dream | 000000 3a0000 e01010 ff7a10 ffd820 fff4b0 |
| Lavender | Dream | 05030a 2a1848 6a4ab0 a58cf0 d8ccff ffffff |
| Swamp | Dream | 0c1a12 1d3b2c 2f6a5a 7a8a2a d8d23a e0302a f0f0c0 |
| Lava | Dream | c8301a f07a1a f5b23a 2a0804 a8d8f0 f0f8ff |
| Sepia | Dream | 140a06 3a2414 7a5232 b88a5a e0c49a f6ead2 |
| Snakes | Illusion | 000000 1e3cc8 ffffff e8d21e |
| Mono | Illusion | 000000 808080 ffffff |
| Frost | Illusion | 000000 8a96a0 e2eef8 |

## Test vectors

- Rotate, n = 4, from 0: 0 1 2 3 0. PingPong, n = 4, from 0: 0 1 2 3 2 1 0 1.
- `cycled_in_range` with range (3, 4), n = 7: indices 0 and 6 never move; 3 → 4 and 4 → 3 after one step.
- `tile_local`, s = 10:
  - Grid (13, 4) → (3, 4)
  - Mirror (13, 4) → (6, 4), (3, 14) → (3, 5), (−1, 0) → (0, 0)
  - HalfDrop (13, 4) → (3, 9)
- `square_spiral` on 5×5 has 17 wall cells; (0, 1) is the gap; (1, 2) and (2, 2) are walls.
- Eye: center → Value(0); (0.7, 0.5) and (0.5, 0.64) give the same value.
- `sample_index`:
  - Value(0.999), n = 6 → 5
  - Value(0.5), n = 7 → 3
  - Role(6), n = 4 → 2
- With amplitude 1, amplitude_accel 2, effect_period 4: A(1 s) = A(5 s) = 3.
- Vertical with amplitude 0, compression 2: line 10 shows source line 20.
- Horizontal with frequency 0, phase π/2, amplitude 5: every line shows the pixel 5 to its right.
- Over: pixels where the top layer's tile index is 0 are identical to the bottom layer alone.

## Appendix: WALKER (rows top to bottom)

```
0000000000000000
0000111111100000
0000122222100330
0000124142100000
0001124142100330
0011122222100000
0110011111100330
0100000222000000
0100002333200000
0110002222200000
0010002333200000
0011002222200000
0001000202000000
0011002002000000
0010002002000000
0011022002200000
```

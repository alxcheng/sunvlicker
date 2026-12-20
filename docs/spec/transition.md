# Screen transitions

Retro-style transitions between two screens. File: `src/ui/transition.rs`.
Test scene: `transitions` (`src/dev/scenes/transitions.rs`, presets in
`transition_presets.rs`).

## Background (research)

- **Old consoles worked in tiles.** NES, SNES and Game Boy screens were built
  from 8×8 tiles and palettes, so transitions covered the screen tile by tile or
  stepped the palette. A visible cell grid and choppy steps are the authentic
  look, so `cell` and `steps` are first-class levers.
- **Threshold maps.** Pokémon-style battle transitions are usually recreated
  with one mechanism: a gradient (threshold) image plus a cutoff that rises
  from 0 to 1. A pixel is covered while its gradient value is below the cutoff.
  Every pattern is just a different gradient. Here the gradient is computed per
  cell instead of stored as an image.
- **Dissolves** use ordered dithering: compare against a 4×4 Bayer matrix.
- **Image-based classics** (Mosaic, Melt, Push and Crossdither are *direct*: one phase, no cover color):
  - the SNES mosaic register (pixelate)
  - stepped palette fades
  - the Doom screen melt (columns of the old frame slide down at staggered speeds)
  - the Zelda room scroll (the new room pushes the old one)
  - white flashes before a battle

## Levers (`TransitionParams`)

| Lever | Default | Meaning |
|---|---|---|
| out_style | Fade | Covers the old screen (or the whole move, for direct styles) |
| in_style | Fade | Uncovers the new screen (ignored for direct styles) |
| out_time / hold_time / in_time | 0.5 / 0.1 / 0.5 s | Phase lengths |
| color | BLACK | Cover color |
| cell | 8 | Cell size in game px; rendered at `max(cell × dest.w / 800, 2)` dest px |
| steps | 0 | Quantize progress to N steps (0 = smooth) |
| flashes | 3 | Blinks for Flash |
| seed | 1 | Dissolve jitter, melt randomness |

`duration` = `out_time` for direct styles, otherwise `out + hold + in`.

## Timeline

```
phase_at(p, e):                     # out, in floored to 1e-4; hold to 0
    e < out:                 Out(e / out)
    direct(out_style):       Done
    e < out + hold:          Hold                  # fully covered; the screens swap here
    e < out + hold + in:     In((e − out − hold) / in)
    else:                    Done
swapped = phase is not Out
```

## Drawing a frame: `draw(p, phase, from, to, dest)`

`from` and `to` are game-sized render-target textures. `dest` is any rect, so
the same code draws full screen or thumbnails. Render targets are stored
upside down: a game-space source rect `(x, y, w, h)` is sampled at
`(x, H − y − h, w, h)` and drawn with `flip_y`.

```
Out(t): style = out_style, t = quantize(t, steps), uncovering = false, under = from
In(t):  style = in_style,  t = quantize(t, steps), uncovering = true,  under = to
Hold:   draw to, then a full rect of color
Done:   draw to
amount = uncovering ? 1 − t : t
quantize(t, n) = n == 0 ? t : floor(t × n) / n
```

| Style | Frame |
|---|---|
| Fade | `under`, then a full rect of color with alpha × `amount` |
| Flash | `under`, then a full color rect if `flash_covered(amount)`: `amount ≥ 1` or `floor(amount × 2 × max(flashes, 1))` is odd |
| Mosaic (direct) | `from` pixelated, then `to` pixelated on top with alpha `mosaic_blend(t)`; block = `mosaic_block(t)` game px (each block shows its top-left pixel; in a scaled dest a block is at least 2 dest px) |
| Melt (direct) | `to`, then `from` in 4-px columns; column i is drawn shifted down by `melt_offset(t, delay_i) × H` and clipped to the screen |
| Crossdither (direct) | `from`, then, for every cell where `covered(threshold(Dissolve), t, false)`, the same rect of `to` (runs merged per row): the Dissolve dither straight from one screen to the other (ticket T013) |
| Push (direct) | `s = t × W`: `from`'s columns `s..W` at the left, `to`'s columns `0..s` at the right |
| mask styles | `under`, then every cell where `covered(threshold, t, uncovering)` in color (horizontal runs merged into one rect) |

`mosaic_block(t) = [1, 4, 8, 16, 32][min(floor(peak × 5), 4)]` with `peak = 1 − |2t − 1|` (sharp at both ends, coarsest in the middle).
`mosaic_blend(t) = t ≥ 1 ? 1 : quantize(clamp((t − 0.3) / 0.4, 0, 1), 4)`: the new screen blends in over the coarsest part, in 4 steps (ticket T010: blend the screens instead of fading to black).

`covered(th, t, uncovering) = th < (uncovering ? 1 − t : t)`. Uncovering plays
the covering pattern backwards: the last cells to close are the first to open.

### Threshold map (mask styles)

Grid: `cell_px = max(cell × dest.w / 800, 2)`, `cols = ceil(dest.w / cell_px)`,
`rows = ceil(dest.h / cell_px)`. For cell `(x, y)`: `u = (x + 0.5) / cols`,
`v = (y + 0.5) / rows`, and `aspect = dest.w / dest.h`. Every threshold is clamped to
`[0, 0.9999]`, so every cell is covered at t = 1 and none at t = 0.

| Style | threshold |
|---|---|
| Wipe | `u` |
| Iris | `1 − sqrt(((u − ½)·aspect)² + (v − ½)²) / sqrt(¼·aspect² + ¼)` |
| Bars | `u` if `(y / 2)` is even, else `1 − u` (bars 2 cells tall) |
| Blinds | `((y mod 4) + 0.5) / 4` |
| Checker | `0.5 × (((x / 2) + (y / 2)) mod 2) + 0.5 × u` |
| Dissolve | `(BAYER4[y mod 4][x mod 4] + hash01(x, y, seed)) / 16` |
| Spiral | `spiral_rank(x, y, cols, rows) / (cols × rows)` |
| Diamond | `0.7 × (|x mod 6 − 2.5| + |y mod 6 − 2.5|) / 6 + 0.3 × u` |
| Clock | `(atan2((u − ½)·aspect, −(v − ½)) / 2π) mod 1` (starts at 12 o'clock, clockwise) |

`BAYER4 = [[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]]`.

`hash01(x, y, seed)`: `h = x·73856093 XOR y·19349663 XOR seed·83492791`
(wrapping u32), then `h ^= h >> 13; h = h · 0x5bd1e995; h ^= h >> 15`, giving `(h >> 8) / 2^24`.

`spiral_rank`: a clockwise spiral from the top-left corner, winding inward.

```
k = min(x, y, cols−1−x, rows−1−y); w = cols − 2k; h = rows − 2k
outer = cols·rows − w·h; (lx, ly) = (x − k, y − k)
pos = h == 1: lx | w == 1: ly | ly == 0: lx | lx == w−1: (w−1) + ly
    | ly == h−1: (w−1) + (h−1) + (w−1−lx) | else: 2(w−1) + (h−1) + (h−1−ly)
rank = outer + pos
```

### Melt

```
delays(columns, seed): rng = max(seed, 1), xorshift32 (x ^= x<<13; x ^= x>>17; x ^= x<<5)
    step = next() mod 16
    column 0: step;  column i > 0: step = clamp(step + (next() mod 3) − 1, 0, 15)
    delay = step / 15 × 0.35
melt_offset(t, delay) = p², with p = clamp((t − delay) / 0.65, 0, 1)
```

Neighbouring columns differ by at most one step, which gives the Doom look,
and every column is gone by t = 1.

## Test vectors

- `spiral_rank` on 4×4: (0,0) → 0, (3,0) → 3, (3,1) → 4, (0,1) → 11, (1,1) → 12. It is a permutation for 1×1, 1×5, 5×1, 4×4, 7×3 and 3×8.
- `quantize(0.37, 4) = 0.25`, `quantize(0.99, 4) = 0.75`, `quantize(1, 4) = 1`.
- Phases with out 0.5, hold 0.1, in 0.4:
  - 0 → Out(0)
  - 0.25 → Out(0.5)
  - 0.55 → Hold
  - 0.8 → In(0.5)
  - 1.0 → Done
- Flash with 3 flashes, sampled at i/6 + 0.01: off, on, off, on, off, on. It is on at 1.
- Every mask style covers 0 cells at t = 0, all cells at t = 1, and coverage never decreases as t increases.

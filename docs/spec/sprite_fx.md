# Sprite effects

`src/ui/sprite.rs`. A sprite is cut-out RGBA art (one PNG pixel per screen
pixel; sprites.md) made into pixel art by a `Look`. It's drawn with its
**feet** (the middle of its bottom row) at a floor point.

## Look (pixel art)

`Look { pixel 2, levels 0, silhouette true }` (opaque black by default):
- **Pixelate** with `pixelate(rgba, w, h, k = pixel, levels)`:
  - The output is `ceil(w/k) × ceil(h/k)`.
  - Blocks line up from the **bottom** row: `pad = ceil(h/k)·k − h` empty rows above the top.
  - A block is opaque when at least half of its in-image pixels have alpha ≥ 128.
  - Its color is the rounded mean of those opaque pixels, posterized.
  - Empty bottom rows are dropped.
- **Posterize** with `posterize(c, n)`: unchanged when `n < 2`, otherwise `round(round(c/255·(n−1))/(n−1)·255)`.
- The sprite is drawn at `pixel` screen pixels per sprite pixel.
- A silhouette is drawn with tint black.
- Changing `pixel` or `levels` rebuilds the image and keeps the dissolve progress.

## Drawing
- `scale = pixel`, and `(w, h)` is the pixelated size.
- **Unwarped:** the texture at `(feet.x − w·scale/2 + dx, feet.y − h·scale)`, rounded, with size `(w, h)·scale`.
- **Warped:** row by row. For each output row `y` in 0..h:
  - `(shift, src) = wave.line(distortion, y)`, using the backdrop's `Wave` and `Distortion` (backdrop.md)
  - skip the row if `src` is outside `0..h`
  - otherwise draw source row `src` at `(left + shift·scale, top + y·scale)`, size `(w·scale, max(scale, 1))`
- `Warp { distortion, amplitude, frequency, speed, compression }`: amplitude is in screen px and frequency in radians per screen row.
- At time `t`, strength `k` and pixel size `p`, it is `Wave::new(amplitude·k/p, frequency·p, compression, speed·t)`. Rows are sprite rows, so they shift by whole sprite pixels.

## Shadow (flattened silhouette)

`ShadowStyle { squash 0.3, skew 0.8, alpha 1 }`: opaque by default. A long shadow may run behind the text box, which covers it. The corners for a screen size `(w, h)`:

```
depth = squash·h,  lean = skew·depth
TL (feet.x − w/2, feet.y)                 uv (0, 1)
TR (feet.x + w/2, feet.y)                 uv (1, 1)
BR (feet.x + w/2 + lean, feet.y + depth)  uv (1, 0)
BL (feet.x − w/2 + lean, feet.y + depth)  uv (0, 0)
```

- The texture is mirrored vertically: the feet row touches the feet, and the head lies farthest away.
- It's drawn as a two-triangle mesh with vertex color black at `alpha·fade`. It is drawn before the sprite and moves with the shake.

## Hit

`Hit { shake 12 px, hz 10, duration 0.7 s, burst: Interlaced, amplitude 10, frequency 0.5, speed 20 }` (slower and more pronounced since T031).

**Shake offset** `t` seconds in:
- 0 if `t < 0` or `t ≥ duration`
- otherwise `shake · side · (1 − t/duration)`, where `side = +1` if `floor(2·hz·t)` is even, else `−1`
- At 10 Hz and 60 fps it holds each side for 3 frames (at 30 Hz it would flip every frame).

**Burst strength:** `1 − t/duration` inside the hit, otherwise 0. The burst warp uses that strength.

## Death

`Death { duration 1.2 s, warp: Horizontal, amplitude 24, frequency 0.25, speed 25 }`. With progress `p = clamp(t/duration, 0, 1)`:
- the warp strength is `p`, so it gets stronger and stronger
- the sprite is dissolved to `p`
- the shadow fade is `1 − p`
- at `t ≥ duration` the enemy is gone and isn't drawn

**Dissolve:**
- Each pixel `(x, y)` of a `w × h` sprite has a threshold `transition::threshold(Dissolve, x, y, w, h, 1, seed 7)`: the transitions' Bayer 4×4 plus jitter.
- At progress `t`, a pixel is hidden when `threshold < t`. Hidden means alpha 0 in a copy of the image, which is re-uploaded to the texture.
- `t = 1` hides everything, because thresholds are below 1.
- The shadow uses the same texture, so it dissolves too.

## Idle sway

An optional warp that's always on: Horizontal, amplitude 0 (off), frequency 0.12, speed 2.

## Which warp shows

The death warp takes priority over the hit burst while the burst's strength is above 0. The hit burst takes priority over the idle sway, which shows only when its amplitude is above 0.

## Test vectors
- `pixelate`, 3×3, k 2, red channel with rows `[10, 20, ·] [30, 50, 90] [70, ·, ·]` (· = transparent): 2×2 output; top-left 15, top-right transparent, bottom-left 50, bottom-right 90.
- `posterize(100, 0) = 100`, `(100, 2) = 0`, `(200, 2) = 255`, `(100, 3) = 128`.
- `shake_offset` with hz 30 and duration 0.35, at frames 0, 1, 2 (60 fps, +1e-4 s): +, −, +; frame 10 is smaller than frame 0; 0 at `duration`. With the default (hz 10), the sides at frames 0, 2, 3, 5, 6 are +, +, −, −, +.
- Dissolve of a 16×12 image: 192 visible at t = 0, between 48 and 144 at 0.5, 0 at 1.
- `shadow_corners(feet (100, 300), size (40, 80), squash 0.25, skew 1)`: (80, 300), (120, 300), (140, 320), (100, 320).
- `death_progress` at −1, 0.6, 9 s (1.2 s death): 0, 0.5, 1.

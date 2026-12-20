# Screen

The game always renders at a fixed **800 × 600** (4:3). That image is scaled
into the window as large as fits, centered, with black bars filling the rest.

## Window

- Title `SUNVLICKER`. Starts windowed (not fullscreen) at the engine default of
  800×600. Resizable is the engine default.
- No quit key: closing the window quits. Esc does nothing in the game (in debug builds it only cancels a ticket being written).

## Game screen

- An off-screen render target, `SIZE = (800, 600)`, sampled **nearest-neighbor**
  when scaled, so pixels stay crisp.
- A 2D camera maps game space `(0,0)–(800,600)` onto the target, with y down.
- `begin()`: all following drawing goes to the target.
- `present()`:
  1. Switch drawing back to the window and clear it to **BLACK**. That black
     is the bars.
  2. Compute the letterbox rect `r` (below) and draw the target texture into
     `r`.
  3. **Y-flip:** in OpenGL-style engines a render target reads back upside
     down, so the texture is drawn with a vertical flip. A port must check
     which way its engine needs. The test is that text in the game screen
     reads upright.

## Letterbox rect

Given the window size `W = (screen_width, screen_height)` in window units and
`S = (800, 600)`:

```
scale = min(W.x / S.x, W.y / S.y)
fit   = S * scale
pos   = (W - fit) / 2
r     = Rect(pos.x, pos.y, fit.x, fit.y)
```

The scale is not rounded, so it may be a fraction (e.g. 1.37).

| Window | scale | r |
|---|---|---|
| 800×600 | 1.0 | (0, 0, 800, 600) |
| 1600×600 | 1.0 | (400, 0, 800, 600): bars left and right |
| 800×1200 | 1.0 | (0, 300, 800, 600): bars top and bottom |
| 2000×743 | 1.238… | (504.7, 0, 990.7, 743) |

## Screenshots (`capture`)

Debug builds only. `capture()` returns the render target's pixels as an
800×600 RGBA image: the game frame alone, without bars or the debug window, at
game resolution, whatever the window size. PNG export flips rows, so the saved
file is upright.

## Drawing off-screen (`draw_offscreen`)

`draw_offscreen(target, draw)` renders into a game-sized render target, for
example a screen captured as the "to" side of a transition. It uses game
coordinates and returns to the default camera afterwards.

Blending inside it:
- color: `src·srcα + dst·(1 − srcα)`, which is the usual blend
- **alpha:** `src·1 + dst·(1 − srcα)`

So a pixel that is opaque stays opaque. With the default blend the alpha would
become `srcα² + dstα·(1 − srcα)`, which is less than 1 for half-transparent
edges such as text antialiasing and outlines. The texture would then let
whatever is under it show through when drawn; in T024 that was the dark-blue
clear behind the title's outline.

It's implemented as macroquad's default shaders with this blend state.

`keep_opaque(draw)` uses the same blend for drawing on the current camera
(the game screen itself). Map drawing uses it so shadows darken the frame
rather than thinning its alpha (world.md).

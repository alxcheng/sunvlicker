"""Cuts bdragon1727's "Free Effect Bullet Impact Explosion 32x32" sheet into
one strip PNG per animation, as a flat white shape with hard alpha (the game
tints it one opaque color). Spec: docs/spec/effects.md.

Usage: python -I tools/cut_fx.py <yellow sheet png> assets/fx/impact

The sheet is 640x512 in 32x32 cells. Three blocks hold 4-frame animations
(cell columns 6-9, 11-14, 16-19). Each animation is one band of rows: a band
of art is snapped out to the 32 px grid; bands taller than 64 px are split
into 32 px rows. The left blocks (single frames, 3-frame odds) are skipped.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

CELL = 32
BLOCKS = [6, 11, 16]  # first cell column of each 4-frame block
FRAMES = 4
ALPHA_CUT = 128


def bands(v):
    out, s = [], None
    for i, x in enumerate(v):
        if x and s is None:
            s = i
        if not x and s is not None:
            out.append((s, i))
            s = None
    if s is not None:
        out.append((s, len(v)))
    return out


def rows_of(mask):
    rows = []
    for s, e in bands(mask.any(1)):
        top, bottom = s // CELL * CELL, -(-e // CELL) * CELL
        if bottom - top > 2 * CELL:
            rows += [(y, y + CELL) for y in range(top, bottom, CELL)]
        else:
            rows.append((top, bottom))
    merged = []
    for r in rows:
        if merged and r[0] < merged[-1][1]:
            merged[-1] = (merged[-1][0], max(merged[-1][1], r[1]))
        else:
            merged.append(r)
    # A 64 px row whose art barely crosses its middle line (<= 2 px) is two animations.
    split = []
    for top, bottom in merged:
        mid = top + CELL
        if bottom - top == 2 * CELL and min(mask[mid - 1].sum(), mask[mid].sum()) <= 2:
            split += [(top, mid), (mid, bottom)]
        else:
            split.append((top, bottom))
    return split


def main(src, out_dir):
    a = np.array(Image.open(src).convert("RGBA"))
    solid = a[..., 3] >= ALPHA_CUT
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    for old in out.glob("*.png"):
        old.unlink()
    n = 0
    for col in BLOCKS:
        x0, x1 = col * CELL, (col + FRAMES) * CELL
        block = solid[:, x0:x1]
        for top, bottom in rows_of(block):
            strip = block[top:bottom]
            frames = [strip[:, i * CELL:(i + 1) * CELL] for i in range(FRAMES)]
            if sum(f.any() for f in frames) < 3:
                continue  # not an animation
            rgba = np.zeros(strip.shape + (4,), np.uint8)
            rgba[strip] = (255, 255, 255, 255)
            Image.fromarray(rgba).save(out / f"{n:02d}.png")
            n += 1
    print(f"{n} animations")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])

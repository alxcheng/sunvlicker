"""Cut enemy sprites out of paintings (spec: docs/spec/sprites.md).

    python3 -I tools/cutout_sprites.py [NAME ...]     (needs: pip install pillow numpy scipy)

For each sprite below:
1. Crop the source. `pieces` are side-by-side crops joined edge to edge,
   which closes the gutters between the panels of a triptych.
2. Build a mask: the color key (`key`), plus every `include` polygon, and
   only inside the `limit` polygons if there are any. Then
   open (drop features thinner than `open`·2 px), close gaps up to `close` px wide (ink outlines), fill holes smaller than
   `fill` px, cut every `exclude` polygon and every pixel matching `never`, and drop specks smaller than `speck` px.
3. Trim to the mask's bounds and resize to `height` px tall. Colors are
   area-averaged and premultiplied by the mask, so the background doesn't
   bleed in. Alpha is hard: 255 where the resized mask is ≥ 0.5, otherwise 0.
4. Write assets/enemies/NAME.png. The bottom row is the feet.
Polygons are in source-image pixels.
"""

import sys

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

SRC = "assets/source/enemy_art/"
OUT = "assets/enemies/"


def bone(rgb):
    """Light, unsaturated pixels (bone, paper-white, gray shading)."""
    mx, mn = rgb.max(axis=2), rgb.min(axis=2)
    sat = (mx - mn) / np.maximum(mx, 1)
    return (rgb.mean(axis=2) > 105) & (sat < 0.32)


def ink(rgb):
    """Anything that isn't the white paper."""
    mx, mn = rgb.max(axis=2), rgb.min(axis=2)
    sat = (mx - mn) / np.maximum(mx, 1)
    return (rgb.mean(axis=2) < 185) | (sat > 0.3)


def dark_ink(rgb):
    """Black brushwork and strong paint; stripes and face fill in as holes.
    (Paper that darkens toward the photo's edge stays out.)"""
    mx, mn = rgb.max(axis=2), rgb.min(axis=2)
    sat = (mx - mn) / np.maximum(mx, 1)
    return (rgb.mean(axis=2) < 120) | (sat > 0.35)


def jade(rgb):
    """Not the yellow paper and not the pink cloud ribbons (used inside the dragon's outline)."""
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    pink = r - g > 18
    return ~yellow_paper(rgb) & ~pink


def yellow_paper(rgb):
    r, b = rgb[..., 0], rgb[..., 2]
    return (r - b > 30) & (rgb.mean(axis=2) > 168)


def bones_and_rags(rgb):
    """Death's brown body: not sky, not grass, not the gilded spears (used inside its outline)."""
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    mx, mn = rgb.max(axis=2), rgb.min(axis=2)
    sat = (mx - mn) / np.maximum(mx, 1)
    return ~(b > r + 15) & ~(g > r + 15) & ~((sat > 0.55) & (r > b))


def saturated(rgb):
    """Straw and paint: never part of the skeleton, even inside a filled hole."""
    mx, mn = rgb.max(axis=2), rgb.min(axis=2)
    return (mx - mn) / np.maximum(mx, 1) > 0.33


def sky_or_grass(rgb):
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    return (b > r + 15) | (g > r + 15)


def blue(rgb):
    """The oni's blue skin."""
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    return (b - r > 30) & (b - g > 10)


SPRITES = {
    "gashadokuro": {
        "source": "takiyasha_and_the_skeleton_spectre_by_kuniyoshi.png",
        # Middle and right panels; the black gutter (x 1325..1339) is left out.
        "pieces": [(688, 26, 1325, 760), (1340, 26, 1972, 760)],
        "key": bone,
        "never": saturated,
        "open": 0,
        "close": 3,
        "fill": 900,
        "speck": 400,
        "include": [],
        "exclude": [
            # Mitsukuni and the retainer, under the skull (middle panel).
            [(688, 480), (780, 500), (880, 560), (960, 615), (1000, 640), (1110, 655), (1240, 660), (1325, 690), (1325, 760), (688, 760)],
            # Straw and curtain left of the fingers.
            [(688, 300), (712, 300), (712, 520), (688, 520)],
            # The two red name cartouches.
            [(1032, 440), (1078, 440), (1078, 610), (1032, 610)],
            [(1220, 535), (1255, 535), (1255, 650), (1220, 650)],
            # The straw cloak entering at the bottom of the right panel.
            [(1340, 745), (1984, 735), (1984, 760), (1340, 760)],
        ],
        "height": 200,
    },
    "ogre": {
        "source": "blue_oni_ogre_painting.png",
        "pieces": [(0, 0, 446, 448)],
        "key": blue,
        "open": 0,
        "close": 2,
        "fill": 2500,
        "speck": 60,
        "include": [
            # Horns.
            [(44, 66), (70, 80), (105, 94), (135, 90), (147, 100), (142, 120), (105, 116), (75, 101), (54, 86)],
            [(112, 22), (124, 34), (140, 49), (153, 57), (152, 74), (137, 71), (127, 56), (117, 40)],
            # Hair behind the head, and the ear.
            [(124, 98), (133, 60), (166, 52), (168, 112), (130, 116)],
            [(112, 118), (130, 111), (146, 124), (136, 142), (118, 136)],
            # Hair down the back.
            [(62, 148), (78, 150), (68, 200), (58, 238), (42, 262), (31, 254), (41, 214), (51, 180)],
            # Arm bracelets.
            [(54, 188), (121, 194), (119, 223), (57, 216)],
            [(197, 197), (226, 197), (226, 226), (199, 226)],
            # Tiger-skin loincloth.
            [(34, 298), (60, 284), (100, 288), (200, 244), (240, 231), (264, 244), (264, 300), (250, 332), (226, 362), (190, 366), (140, 352), (100, 342), (60, 332), (34, 320)],
            # Pearl anklets.
            [(137, 348), (161, 348), (161, 396), (139, 396)],
            [(317, 321), (361, 321), (361, 346), (317, 346)],
            # Claws.
            [(394, 324), (421, 324), (433, 345), (426, 373), (399, 366)],
            [(224, 366), (256, 366), (256, 406), (224, 406)],
        ],
        "exclude": [
            # The pine and mountain in the top-right corner.
            [(330, 0), (446, 0), (446, 140), (330, 140)],
        ],
        "height": 180,
    },
    "tiger": {
        "source": "black_tiger_painting.png",
        "pieces": [(0, 0, 1125, 1491)],
        "key": dark_ink,
        "open": 1,
        "close": 3,
        "fill": 40000,
        "speck": 3000,
        "include": [],
        "exclude": [
            # The cloud symbol under the paw.
            [(615, 1075), (880, 1075), (880, 1491), (615, 1491)],
        ],
        "height": 200,
    },
    "dragon": {
        "source": "chinese_dragon_print.png",
        "pieces": [(0, 0, 597, 900)],
        "key": jade,
        "never": yellow_paper,
        # A rough outline around the dragon; the key does the fine edge.
        "limit": [[(45, 40), (150, 40), (200, 80), (300, 100), (360, 160), (450, 180), (510, 200), (510, 330), (440, 350),
                   (420, 420), (470, 500), (480, 600), (470, 750), (380, 760), (330, 720), (300, 720), (260, 790), (190, 840),
                   (110, 840), (90, 760), (150, 720), (200, 680), (190, 620), (120, 620), (60, 620), (40, 560), (50, 440),
                   (120, 430), (190, 420), (200, 360), (120, 360), (110, 280), (190, 270), (200, 210), (160, 170), (150, 140),
                   (60, 150), (45, 100)]],
        # Opening drops the clouds' thin outlines and the paper's speckle.
        "open": 1,
        "close": 3,
        "fill": 600,
        "speck": 300,
        "include": [],
        "exclude": [],
        "height": 200,
    },
    "death": {
        "source": "death_manuscript_miniature.png",
        "pieces": [(0, 0, 1341, 2000)],
        "key": bones_and_rags,
        "never": sky_or_grass,
        # Traced by hand: the figure overlaps spears, people and landscape.
        "limit": [[(655, 280), (705, 262), (735, 300), (730, 380), (765, 420), (800, 400), (800, 250), (830, 205), (885, 192),
                   (945, 205), (980, 245), (995, 300), (1000, 380), (980, 415), (1010, 450), (1030, 530), (1040, 640),
                   (1045, 730), (1030, 790), (980, 850), (920, 900), (870, 960), (860, 1100), (870, 1300), (880, 1450),
                   (900, 1560), (880, 1600), (850, 1620), (860, 1700), (830, 1725), (790, 1720), (780, 1650), (790, 1550),
                   (770, 1400), (760, 1250), (750, 1100), (740, 1000), (720, 950), (700, 900), (690, 860), (660, 860),
                   (640, 800), (600, 700), (590, 640), (595, 560), (620, 480), (650, 400), (650, 330)]],
        "open": 1,
        "close": 4,
        "fill": 8000,
        "speck": 2000,
        "include": [],
        "exclude": [],
        "height": 210,
    },
    "leonard": {
        "source": "leonard_dictionnaire_infernal.png",
        "pieces": [(0, 0, 570, 570)],
        "key": ink,
        # Traced by hand around the figure and the sword, leaving out the
        # landscape and the signatures; the ink gives the fine edge.
        "limit": [
            [(183, 90), (240, 80), (280, 60), (292, 52), (330, 58), (380, 52), (445, 57), (463, 68), (440, 78), (395, 82),
             (420, 88), (472, 97), (484, 104), (470, 114), (425, 104), (385, 98), (360, 102), (350, 125), (390, 142),
             (412, 160), (420, 190), (447, 200), (452, 232), (440, 245), (445, 262), (400, 265), (385, 262), (388, 320),
             (392, 348), (368, 352), (362, 420), (348, 478), (382, 494), (388, 512), (325, 514), (322, 490), (330, 470),
             (338, 420), (320, 380), (300, 380), (295, 420), (280, 480), (262, 502), (185, 507), (195, 488), (240, 474),
             (256, 420), (270, 372), (262, 345), (262, 315), (272, 295), (262, 262), (250, 232), (215, 225), (150, 222),
             (140, 200), (165, 195), (210, 183), (240, 165), (280, 145), (300, 130), (290, 110), (275, 95), (250, 92),
             (215, 100), (185, 98)],
            # The sword.
            [(88, 128), (112, 124), (128, 158), (160, 200), (245, 298), (236, 307), (150, 215), (118, 170), (92, 140)],
        ],
        "open": 0,
        "close": 2,
        "fill": 5000,
        "speck": 30,
        "include": [],
        "exclude": [],
        "height": 205,
    },
}


def polygon_mask(shape, polys):
    img = Image.new("L", (shape[1], shape[0]), 0)
    d = ImageDraw.Draw(img)
    for p in polys:
        d.polygon(p, fill=255)
    return np.asarray(img) > 0


def cut(name, cfg):
    full = np.asarray(Image.open(SRC + cfg["source"]).convert("RGB")).astype(np.float32)
    keep_full = cfg["key"](full) | polygon_mask(full.shape, cfg["include"])
    if cfg.get("limit"):
        keep_full &= polygon_mask(full.shape, cfg["limit"])
    out_full = polygon_mask(full.shape, cfg["exclude"])
    rgb = np.concatenate([full[y0:y1, x0:x1] for x0, y0, x1, y1 in cfg["pieces"]], axis=1)
    keep = np.concatenate([keep_full[y0:y1, x0:x1] for x0, y0, x1, y1 in cfg["pieces"]], axis=1)
    out = np.concatenate([out_full[y0:y1, x0:x1] for x0, y0, x1, y1 in cfg["pieces"]], axis=1)

    if cfg["open"]:
        keep = ndimage.binary_opening(keep, iterations=cfg["open"])
    keep = ndimage.binary_closing(keep, iterations=cfg["close"])
    holes, n = ndimage.label(~keep)
    sizes = ndimage.sum(~keep, holes, range(1, n + 1))
    edge = set(np.unique(np.concatenate([holes[0], holes[-1], holes[:, 0], holes[:, -1]])))
    for i, s in enumerate(sizes, 1):
        if s < cfg["fill"] and i not in edge:
            keep[holes == i] = True
    keep &= ~out
    if cfg.get("never"):
        keep &= ~cfg["never"](rgb)
    parts, n = ndimage.label(keep)
    sizes = ndimage.sum(keep, parts, range(1, n + 1))
    for i, s in enumerate(sizes, 1):
        if s < cfg["speck"]:
            keep[parts == i] = False

    ys, xs = np.nonzero(keep)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    rgb, keep = rgb[y0:y1, x0:x1], keep[y0:y1, x0:x1].astype(np.float32)
    h = cfg["height"]
    w = max(1, round(h * (x1 - x0) / (y1 - y0)))

    def shrink(a):
        return np.asarray(Image.fromarray(a.astype(np.float32), "F").resize((w, h), Image.BOX))

    m = shrink(keep)
    color = np.stack([shrink(rgb[..., c] * keep) for c in range(3)], axis=2) / np.maximum(m, 1e-6)[..., None]
    rgba = np.zeros((h, w, 4), np.uint8)
    rgba[..., :3] = np.clip(np.round(color), 0, 255)
    rgba[..., 3] = np.where(m >= 0.5, 255, 0)
    rgba[rgba[..., 3] == 0] = 0
    # The feet must touch the bottom row (the threshold can leave it empty).
    while not rgba[-1, :, 3].any():
        rgba = rgba[:-1]
    Image.fromarray(rgba, "RGBA").save(OUT + name + ".png")
    print(f"CUT {OUT}{name}.png {rgba.shape[1]}x{rgba.shape[0]}")


def main():
    names = sys.argv[1:] or list(SPRITES)
    for n in names:
        cut(n, SPRITES[n])


main()

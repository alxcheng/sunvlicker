//! Map tiles drawn by code (no art files): one 16 × 16 px atlas per look
//! (dungeon, forest, hollow, burrow), painted from a palette. Edged masses
//! (wall tops, canopy, water, paths) are "blob" autotiles assembled from
//! quarter tiles. Placeholder colors; the user picks the real ones.
//! Spec: docs/spec/world.md (Tiles).

use macroquad::prelude::*;

use crate::game::world::map::Style;
use crate::ui::colors::hex;
use crate::ui::tile_art::Ramp;

fn hexes(c: [u32; 5]) -> Ramp {
    c.map(hex)
}

/// Art pixels per tile side.
pub const TILE: u16 = 16;
/// Tiles per atlas row.
pub const COLS: u16 = 16;

/// Atlas slots.
pub mod slot {
    /// Floor by tone 0..=5.
    pub const FLOOR: u16 = 0;
    pub const STAIRS: u16 = 6;
    pub const HOLE: u16 = 7;
    /// Five variants each (see `quarter_variant`).
    pub const WALL_TOP: u16 = 8;
    /// A tree's head (the cell above its stump), on a clear ground. 14–17 unused.
    pub const TREE_HEAD: u16 = 13;
    pub const WATER: u16 = 18;
    pub const PATH: u16 = 23;
    pub const FACE_TOP: u16 = 28;
    pub const FACE_MID: u16 = 29;
    pub const FACE_BOTTOM: u16 = 30;
    /// A face one cell tall (lip and base both).
    pub const FACE_SINGLE: u16 = 31;
    /// A tree's stump (its own cell), on a clear ground; TRUNK_ALT mirrored.
    pub const TRUNK: u16 = 32;
    pub const DOOR_TOP: u16 = 33;
    pub const DOOR_BOTTOM: u16 = 34;
    pub const DOORWAY_TOP: u16 = 35;
    pub const DOORWAY_BOTTOM: u16 = 36;
    pub const LIFT_TOP: u16 = 37;
    pub const LIFT_BOTTOM: u16 = 38;
    pub const EXIT: u16 = 39;
    pub const PANEL: u16 = 40;
    pub const TRUNK_ALT: u16 = 41;
    /// Lush (dark) grass patches over the floor, five variants: forest tone 4.
    pub const LUSH: u16 = 42;
    pub const COUNT: u16 = 47;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    /// Outside the map.
    pub void: Color,
    pub floor: Color,
    pub floor_alt: Color,
    pub floor_fleck: Color,
    pub floor_line: Color,
    pub path: Color,
    pub path_fleck: Color,
    pub top: Color,
    pub top_fleck: Color,
    pub top_rim: Color,
    pub face: Color,
    pub face_line: Color,
    pub face_lip: Color,
    pub face_base: Color,
    pub door: Color,
    pub door_frame: Color,
    pub dark: Color,
    pub stairs: Color,
    pub stairs_line: Color,
    pub water: Color,
    pub water_line: Color,
    pub canopy: Color,
    pub canopy_light: Color,
    pub canopy_dark: Color,
    pub trunk: Color,
    pub trunk_dark: Color,
    pub accent: Color,
    pub object_top: Color,
    pub object_face: Color,
    pub object_line: Color,
    /// Shadow strength under faces (0..1).
    pub shadow: f32,
    /// Ramps the cut art is recolored onto (`tile_art`): ground and walls,
    /// props, canopy, paths, water.
    pub ramp: Ramp,
    pub ramp_prop: Ramp,
    pub ramp_canopy: Ramp,
    pub ramp_path: Ramp,
    pub ramp_water: Ramp,
}

/// Placeholder palettes. Odd and a little cold.
pub fn palette(style: Style) -> Palette {
    let base = Palette {
        void: hex(0x050507),
        floor: hex(0x2a2a33),
        floor_alt: hex(0x24242c),
        floor_fleck: hex(0x34343f),
        floor_line: hex(0x1d1d24),
        path: hex(0x3a342c),
        path_fleck: hex(0x463e34),
        top: hex(0x0e0e13),
        top_fleck: hex(0x15151c),
        top_rim: hex(0x5c5c70),
        face: hex(0x44444f),
        face_line: hex(0x30303a),
        face_lip: hex(0x6a6a7a),
        face_base: hex(0x1a1a20),
        door: hex(0x4b3326),
        door_frame: hex(0x24242b),
        dark: hex(0x08080a),
        stairs: hex(0x3a3a46),
        stairs_line: hex(0x1c1c22),
        water: hex(0x14243a),
        water_line: hex(0x3a5a7a),
        canopy: hex(0x183022),
        canopy_light: hex(0x2c4a34),
        canopy_dark: hex(0x0c1a12),
        trunk: hex(0x3a2a20),
        trunk_dark: hex(0x110c0a),
        accent: hex(0xc8443c),
        object_top: hex(0x6a6a78),
        object_face: hex(0x45454f),
        object_line: hex(0x1a1a20),
        shadow: 0.45,
        ramp: hexes([0x07070a, 0x1d1d24, 0x2e2e38, 0x55556a, 0x9a9aac]),
        ramp_prop: hexes([0x050507, 0x1a1a20, 0x3a3a46, 0x6a6a7a, 0xc8ccd8]),
        ramp_canopy: hexes([0x040806, 0x0c1a12, 0x12241a, 0x183022, 0x2c4a34]),
        ramp_path: hexes([0x0c0a08, 0x1e1914, 0x2c2620, 0x3a342c, 0x4e4538]),
        ramp_water: hexes([0x05080d, 0x0c1626, 0x14243a, 0x2a4462, 0x3a5a7a]),
    };
    match style {
        Style::Dungeon => base,
        Style::Forest => Palette {
            void: hex(0x060a07),
            floor: hex(0x26382a),
            floor_alt: hex(0x213226),
            floor_fleck: hex(0x34503a),
            floor_line: hex(0x1a281d),
            accent: hex(0xd8c8e8),
            object_top: hex(0x5a5048),
            object_face: hex(0x3c342e),
            object_line: hex(0x16120f),
            shadow: 0.4,
            ramp: hexes([0x060a07, 0x142018, 0x1d2c21, 0x26382a, 0x3e5a44]),
            ramp_prop: hexes([0x040605, 0x12201a, 0x2e4434, 0x5a6a5c, 0xd8dccf]),
            ..base
        },
        // Placeholders for the user to pick: a dim sepia town, a sickly store.
        Style::Town => Palette {
            void: hex(0x0a0807),
            floor: hex(0x3a332b),
            top: hex(0x14100d),
            top_rim: hex(0x6a5e4c),
            face: hex(0x4a4036),
            face_lip: hex(0x7a6e5c),
            face_base: hex(0x1a1512),
            accent: hex(0xc8443c),
            shadow: 0.4,
            ramp: hexes([0x0b0908, 0x2a221e, 0x4a4038, 0x7a6e5c, 0xb8ac90]),
            ramp_prop: hexes([0x0b0908, 0x2e2520, 0x55493e, 0x8a7c66, 0xcfc2a2]),
            ..base
        },
        Style::Store => Palette {
            void: hex(0x050706),
            floor: hex(0x2e3a32),
            top: hex(0x0c110e),
            top_rim: hex(0x55645a),
            face: hex(0x3a463e),
            face_lip: hex(0x6a7a6e),
            face_base: hex(0x141a16),
            accent: hex(0xd8e8a8),
            ramp: hexes([0x060807, 0x18201b, 0x2e3a32, 0x55645a, 0xa8b8a8]),
            ramp_prop: hexes([0x060807, 0x1c2620, 0x3a4a40, 0x6e8274, 0xc8d8c4]),
            ..base
        },
        Style::Hollow => Palette {
            floor: hex(0x3a2c22),
            floor_alt: hex(0x33261d),
            floor_fleck: hex(0x46362a),
            floor_line: hex(0x241a13),
            top: hex(0x120d0a),
            top_fleck: hex(0x1a130f),
            top_rim: hex(0x6a5040),
            face: hex(0x4a3628),
            face_line: hex(0x33251b),
            face_lip: hex(0x6a503c),
            face_base: hex(0x1c140f),
            ..base
        },
        Style::Burrow => Palette {
            floor: hex(0x2e261f),
            floor_alt: hex(0x29221b),
            floor_fleck: hex(0x3a3027),
            floor_line: hex(0x1e1914),
            top: hex(0x0d0b09),
            top_fleck: hex(0x16120f),
            top_rim: hex(0x5a4a3c),
            face: hex(0x3e3228),
            face_line: hex(0x2e251d),
            face_lip: hex(0x56463a),
            face_base: hex(0x171310),
            ..base
        },
    }
}

/// Which of the 5 variants a quarter uses, from its neighbours: `v` the one
/// above/below it, `h` the one beside it, `d` the diagonal (true = same mass).
/// 0 fill, 1 outer corner (isolated tile), 2 edge on top/bottom, 3 edge on
/// left/right, 4 inner corner.
pub fn quarter_variant(v: bool, h: bool, d: bool) -> u16 {
    match (v, h) {
        (false, false) => 1,
        (true, false) => 3,
        (false, true) => 2,
        (true, true) if !d => 4,
        _ => 0,
    }
}

/// Small deterministic hash for speckles.
fn speck(t: u16, x: u16, y: u16) -> u32 {
    let mut h = (t as u32).wrapping_mul(73_856_093) ^ (x as u32).wrapping_mul(19_349_663) ^ (y as u32).wrapping_mul(83_492_791);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}

struct Painter<'a> {
    img: &'a mut Image,
    slot: u16,
}

impl Painter<'_> {
    fn origin(&self) -> (u32, u32) {
        ((self.slot % COLS) as u32 * TILE as u32, (self.slot / COLS) as u32 * TILE as u32)
    }

    fn px(&mut self, x: i32, y: i32, c: Color) {
        if (0..TILE as i32).contains(&x) && (0..TILE as i32).contains(&y) {
            let (ox, oy) = self.origin();
            self.img.set_pixel(ox + x as u32, oy + y as u32, c);
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.px(xx, yy, c);
            }
        }
    }

    /// Scatter `c` over about 1 in `every` pixels.
    fn flecks(&mut self, c: Color, every: u32, seed: u16) {
        for y in 0..TILE {
            for x in 0..TILE {
                if speck(self.slot * 31 + seed, x, y) % every == 0 {
                    self.px(x as i32, y as i32, c);
                }
            }
        }
    }
}

/// The atlas image for a look: `COLS` × 3 tiles.
pub fn atlas_image(style: Style) -> Image {
    let p = &palette(style);
    let mut img = Image::gen_image_color(COLS * TILE, slot::COUNT.div_ceil(COLS) * TILE, Color::new(0.0, 0.0, 0.0, 0.0));
    let mut paint = |s: u16, f: &dyn Fn(&mut Painter)| f(&mut Painter { img: &mut img, slot: s });

    // Floors by tone. Dungeon: 0 plain, 1 cracked, 2 small corridor tiles,
    // 3 plain, 4-5 big hall slabs (a checker of the two). Forest: 0-3 grass,
    // 4 dark grass, 5 flowers. Hollow: planks. Burrow: packed earth.
    for tone in 0..6u16 {
        paint(slot::FLOOR + tone, &|t| match style {
            Style::Dungeon | Style::Town | Style::Store => {
                t.rect(0, 0, 16, 16, if tone == 4 { p.floor_alt } else { p.floor });
                t.flecks(p.floor_fleck, 9, tone);
                match tone {
                    1 => {
                        for (x, y) in [(3, 4), (4, 5), (5, 5), (6, 6), (6, 7), (7, 8), (9, 8), (10, 9)] {
                            t.px(x, y, p.floor_line);
                        }
                    }
                    2 => {
                        // Corridors: worn flagstones, one joint across (not brick-like).
                        t.rect(0, 0, 16, 1, p.floor_line);
                        t.rect(5, 0, 1, 1, p.floor_fleck);
                    }
                    4 | 5 => {
                        t.rect(0, 0, 16, 1, p.floor_line);
                        t.rect(0, 0, 1, 16, p.floor_line);
                    }
                    _ => {}
                }
            }
            Style::Forest => {
                let dark = tone == 4;
                t.rect(0, 0, 16, 16, if dark { p.floor_alt } else { p.floor });
                // Grass blades: two-pixel strokes at scattered spots.
                for y in 0..16u16 {
                    for x in 0..16u16 {
                        if speck(tone * 7 + 1, x, y) % 23 == 0 {
                            let c = if dark { p.floor_line } else { p.floor_fleck };
                            t.px(x as i32, y as i32, c);
                            t.px(x as i32, y as i32 - 1, c);
                        }
                    }
                }
                if tone == 5 {
                    for (x, y) in [(3, 4), (11, 7), (6, 12)] {
                        t.rect(x - 1, y, 3, 1, p.accent);
                        t.rect(x, y - 1, 1, 3, p.accent);
                        t.px(x, y, p.floor_alt);
                    }
                }
            }
            Style::Hollow => {
                t.rect(0, 0, 16, 16, p.floor);
                for row in 0..4 {
                    let y = row * 4;
                    t.rect(0, y + 3, 16, 1, p.floor_line);
                    t.rect(((row * 5 + tone as i32 * 3) % 16) as i32, y, 1, 3, p.floor_line);
                }
                t.flecks(p.floor_fleck, 13, tone);
            }
            Style::Burrow => {
                t.rect(0, 0, 16, 16, if tone % 2 == 1 { p.floor_alt } else { p.floor });
                t.flecks(p.floor_fleck, 7, tone);
                t.flecks(p.floor_line, 17, tone + 9);
            }
        });
    }
    paint(slot::STAIRS, &|t| {
        t.rect(0, 0, 16, 16, p.stairs);
        for y in (0..16).step_by(4) {
            t.rect(0, y + 3, 16, 1, p.stairs_line);
            t.rect(0, y, 16, 1, p.face_lip);
        }
    });
    paint(slot::HOLE, &|t| {
        t.rect(0, 0, 16, 16, p.floor);
        t.flecks(p.floor_fleck, 9, 3);
        t.rect(3, 5, 10, 7, p.dark);
        t.rect(2, 6, 12, 5, p.dark);
        t.rect(4, 4, 8, 1, p.floor_line);
        t.rect(3, 5, 10, 1, p.trunk_dark);
    });

    // Edged masses: 5 variants each.
    let mass = |t: &mut Painter, v: u16, base: Color, fleck: Color, rim: Color, every: u32| {
        t.rect(0, 0, 16, 16, base);
        t.flecks(fleck, every, v);
        let (top_bottom, sides, corners, inner) = match v {
            1 => (true, true, true, false),
            2 => (true, false, false, false),
            3 => (false, true, false, false),
            4 => (false, false, false, true),
            _ => (false, false, false, false),
        };
        if top_bottom {
            t.rect(0, 0, 16, 2, rim);
            t.rect(0, 14, 16, 2, rim);
        }
        if sides {
            t.rect(0, 0, 2, 16, rim);
            t.rect(14, 0, 2, 16, rim);
        }
        if corners {
            // Rounded: clear the outermost corner pixels.
            for (x, y) in [(0, 0), (15, 0), (0, 15), (15, 15)] {
                t.px(x, y, Color::new(0.0, 0.0, 0.0, 0.0));
            }
        }
        if inner {
            for (x, y) in [(0, 0), (14, 0), (0, 14), (14, 14)] {
                t.rect(x, y, 2, 2, rim);
            }
        }
    };
    for v in 0..5 {
        paint(slot::WALL_TOP + v, &|t| mass(t, v, p.top, p.top_fleck, p.top_rim, 7));
        paint(slot::WATER + v, &|t| {
            mass(t, v, p.water, p.water, p.water_line, 99);
            for y in [4, 10] {
                t.rect(3 + (y % 3), y, 4, 1, p.water_line);
            }
        });
        paint(slot::PATH + v, &|t| {
            mass(t, v, p.path, p.path_fleck, p.floor_alt, 6);
        });
        paint(slot::LUSH + v, &|t| mass(t, v, p.floor_alt, p.floor_fleck, p.floor_alt, 7));
    }
    // A tree's head: a round crown, leaf clusters, clear corners.
    paint(slot::TREE_HEAD, &|t| {
        t.rect(2, 1, 12, 15, p.canopy_dark);
        t.rect(1, 3, 14, 11, p.canopy_dark);
        t.rect(3, 2, 10, 13, p.canopy);
        t.rect(2, 4, 12, 9, p.canopy);
        for (x, y) in [(4, 4), (9, 6), (5, 10), (10, 11)] {
            t.rect(x, y, 3, 2, p.canopy_light);
        }
    });

    // Wall faces: bricks with a light lip on top and a dark base.
    let bricks = |t: &mut Painter| {
        t.rect(0, 0, 16, 16, p.face);
        for row in 0..4 {
            let y = row * 4;
            t.rect(0, y + 3, 16, 1, p.face_line);
            let off = if row % 2 == 0 { 0 } else { 4 };
            t.rect(off, y, 1, 3, p.face_line);
            t.rect(off + 8, y, 1, 3, p.face_line);
        }
    };
    paint(slot::FACE_TOP, &|t| {
        bricks(t);
        t.rect(0, 0, 16, 2, p.face_lip);
    });
    paint(slot::FACE_MID, &|t| bricks(t));
    paint(slot::FACE_BOTTOM, &|t| {
        bricks(t);
        t.rect(0, 13, 16, 3, p.face_base);
    });
    paint(slot::FACE_SINGLE, &|t| {
        bricks(t);
        t.rect(0, 0, 16, 2, p.face_lip);
        t.rect(0, 13, 16, 3, p.face_base);
    });
    paint(slot::PANEL, &|t| {
        bricks(t);
        t.rect(0, 13, 16, 3, p.face_base);
        t.rect(4, 2, 8, 9, p.door_frame);
        t.rect(5, 3, 6, 7, p.dark);
        t.px(7, 5, p.accent);
        t.px(7, 7, p.face_lip);
    });

    // Tree stumps (a tree's own cell; its head is TREE_HEAD, one cell up).
    for (s, shift) in [(slot::TRUNK, 0), (slot::TRUNK_ALT, 3)] {
        paint(s, &|t| {
            // The crown's underside, then one trunk; the ground stays clear.
            t.rect(1, 0, 14, 5, p.canopy_dark);
            t.rect(3, 5, 10, 1, p.canopy_dark);
            let x = 6 + shift / 3;
            t.rect(x, 5, 4, 10, p.trunk);
            t.rect(x, 5, 1, 10, p.trunk_dark);
            t.rect(x - 1, 14, 6, 2, p.trunk_dark);
        });
    }

    // Doors fill their whole tile (T043), two cells tall: the top in the
    // face row above, the bottom in the door cell.
    let frame = |t: &mut Painter, top: bool| {
        if top {
            bricks(t);
            t.rect(0, 0, 16, 2, p.face_lip);
            t.rect(0, 3, 16, 13, p.door_frame);
        } else {
            t.rect(0, 0, 16, 16, p.door_frame);
        }
    };
    let planks = |t: &mut Painter, y0: i32, h: i32| {
        t.rect(1, y0, 14, h, p.door);
        for x in [5, 10] {
            t.rect(x, y0, 1, h, p.face_base);
        }
    };
    paint(slot::DOOR_TOP, &|t| {
        frame(t, true);
        planks(t, 4, 12);
        t.rect(1, 4, 14, 1, p.face_base);
    });
    paint(slot::DOOR_BOTTOM, &|t| {
        frame(t, false);
        planks(t, 0, 15);
        t.rect(12, 3, 2, 2, p.accent);
    });
    paint(slot::DOORWAY_TOP, &|t| {
        frame(t, true);
        t.rect(1, 4, 14, 12, p.dark);
    });
    paint(slot::DOORWAY_BOTTOM, &|t| {
        frame(t, false);
        t.rect(1, 0, 14, 16, p.dark);
        for y in (2..16).step_by(4) {
            t.rect(1, y, 14, 1, p.stairs_line);
            t.rect(2, y + 1, 12, 1, p.stairs);
        }
    });
    paint(slot::LIFT_TOP, &|t| {
        frame(t, true);
        t.rect(1, 4, 14, 12, p.face_lip);
        t.rect(7, 4, 2, 12, p.door_frame);
        t.rect(6, 3, 4, 1, p.accent);
    });
    paint(slot::LIFT_BOTTOM, &|t| {
        frame(t, false);
        t.rect(1, 0, 14, 15, p.face_lip);
        t.rect(7, 0, 2, 15, p.door_frame);
    });
    paint(slot::EXIT, &|t| {
        t.rect(0, 0, 16, 16, p.floor);
        t.flecks(p.floor_fleck, 9, 7);
        t.rect(0, 0, 2, 16, p.top_rim);
        t.rect(14, 0, 2, 16, p.top_rim);
        t.rect(3, 2, 10, 8, p.door);
        t.rect(4, 3, 8, 6, p.accent);
        t.rect(2, 12, 12, 4, p.dark);
    });
    crate::ui::cut_tiles::overlay(style, p, &mut img);
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarter_variants_cover_every_case() {
        assert_eq!(quarter_variant(true, true, true), 0);
        assert_eq!(quarter_variant(false, false, true), 1);
        assert_eq!(quarter_variant(false, true, true), 2);
        assert_eq!(quarter_variant(true, false, false), 3);
        assert_eq!(quarter_variant(true, true, false), 4);
    }

    #[test]
    fn atlas_holds_every_slot() {
        let img = atlas_image(Style::Dungeon);
        assert_eq!(img.width as u16, COLS * TILE);
        assert!(img.height as u16 >= slot::COUNT.div_ceil(COLS) * TILE);
        // Wall face lip is painted (not transparent).
        let (x, y) = ((slot::FACE_TOP % COLS) as u32 * 16, (slot::FACE_TOP / COLS) as u32 * 16);
        assert!(img.get_pixel(x + 3, y).a > 0.99);
    }
}

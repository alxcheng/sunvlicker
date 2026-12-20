//! Which cut art goes where: atlas slots painted over the code-drawn tiles,
//! and each style's prop sheet. Sources and rects are in sheet pixels.
//! Spec: docs/spec/world.md (Cut art).

use std::collections::HashMap;

use macroquad::prelude::*;

use crate::game::world::map::{ObjectKind, Style};
use crate::ui::colors::{hex, OFF_WHITE};
use crate::ui::map_tiles::{slot, Palette, COLS, TILE};
use crate::ui::tile_art::{blit, blob, luminance, piece, pixels, ramp_color, Blit, Piece, Ramp, Sheet};

/// The walker's ramp: dark outline up to the game's off-white.
pub fn walker_ramp() -> Ramp {
    [hex(0x08080a), hex(0x2a2a33), hex(0x6a6a7a), hex(0xb8c0cc), OFF_WHITE]
}

fn slot_xy(s: u16) -> (i32, i32) {
    ((s % COLS) as i32 * TILE as i32, (s / COLS) as i32 * TILE as i32)
}

use Sheet::{Gb, HorrorHouse as Hh, Outdoors};

/// Horror House floor planks.
const PLANKS: Piece = piece(Hh, 0, 80, 16, 16);
/// A floor crack.
const CRACK: Piece = piece(Hh, 147, 147, 9, 10);
/// GameBoy: the forest-wall column, one round tree per 16 × 32: crowns
/// (top half) stack into a dense wall of trees; the bottom half is the
/// crown's underside and the trunk. Light green and cream are ground (skipped).
const GB_CROWNS: Piece = piece(Gb, 0, 32, 16, 16);
const GB_TRUNK: Piece = piece(Gb, 0, 48, 16, 16);
const GB_CREAM: [u8; 3] = [224, 248, 207];
const GB_LIGHT: [u8; 3] = [134, 192, 108];
/// GameBoy grass, 16 × 16 from four 8 px tiles each, all on one base green.
const GB_GRASS: [Piece; 4] = [piece(Gb, 120, 32, 16, 16), piece(Gb, 136, 32, 16, 16), piece(Gb, 120, 48, 16, 16), piece(Gb, 136, 48, 16, 16)];
/// Plain grass with only a few blades (dark grass starts from it).
const GB_PLAIN: Piece = piece(Gb, 112, 56, 16, 16);
/// A few cream flowers on the base green.
const GB_SPARSE_FLOWERS: Piece = piece(Gb, 128, 56, 16, 16);
/// 16x16 Outdoors, RPG Maker style: each ground is a 3 × 3 blob (outer
/// edges) plus a 2 × 2 cross (inner corners) beside it.
const GRASS: Piece = piece(Outdoors, 0, 0, 48, 48);
const GRASS_INNER: Piece = piece(Outdoors, 48, 0, 32, 32);
const SAND: Piece = piece(Outdoors, 0, 48, 48, 48);
const SAND_INNER: Piece = piece(Outdoors, 48, 48, 32, 32);
const WATER: Piece = piece(Outdoors, 0, 96, 48, 48);
const WATER_INNER: Piece = piece(Outdoors, 48, 96, 32, 32);
/// Their rims sit about 7 px in, so pieces are cut 4 px in (see `blob`).
const OUTDOORS_INSET: i32 = 4;

/// A source color of `sheet` on `ramp`, through the sheet's range.
fn sheet_color(sheet: Sheet, c: [u8; 3], ramp: &Ramp) -> Color {
    let src = pixels(sheet);
    ramp_color(ramp, (luminance([c[0], c[1], c[2], 255]) - src.lum_lo) / (src.lum_hi - src.lum_lo))
}

/// The five wall-top variants drawn from a border profile: `profile[d]` is
/// the color `d` pixels in from an exposed edge (outer corners take the
/// nearer edge, inner corners the farther), `fill` beyond it.
fn profile_tops(img: &mut Image, sheet: Sheet, profile: &[[u8; 3]], fill: [u8; 3], ramp: &Ramp) {
    for v in 0..5u16 {
        let (ox, oy) = slot_xy(slot::WALL_TOP + v);
        for y in 0..16i32 {
            for x in 0..16i32 {
                let dx = if x < 8 { x } else { 15 - x };
                let dy = if y < 8 { y } else { 15 - y };
                let d = match v {
                    1 => dx.min(dy),
                    2 => dy,
                    3 => dx,
                    4 => dx.max(dy),
                    _ => 99,
                } as usize;
                let c = profile.get(d).copied().unwrap_or(fill);
                img.set_pixel((ox + x) as u32, (oy + y) as u32, sheet_color(sheet, c, ramp));
            }
        }
    }
}

/// Wall faces from per-row colors (top, middle, bottom and single-row slots).
fn faces(img: &mut Image, sheet: Sheet, top: &[[u8; 3]], mid: [u8; 3], base: &[[u8; 3]], ramp: &Ramp) {
    let row = |s: u16, y: i32| -> [u8; 3] {
        let from_bottom = 15 - y;
        let lip = matches!(s, slot::FACE_TOP | slot::FACE_SINGLE);
        let foot = matches!(s, slot::FACE_BOTTOM | slot::FACE_SINGLE);
        if lip && (y as usize) < top.len() {
            top[y as usize]
        } else if foot && (from_bottom as usize) < base.len() {
            base[base.len() - 1 - from_bottom as usize]
        } else {
            mid
        }
    };
    for s in [slot::FACE_TOP, slot::FACE_MID, slot::FACE_BOTTOM, slot::FACE_SINGLE] {
        let (ox, oy) = slot_xy(s);
        for y in 0..16 {
            let c = sheet_color(sheet, row(s, y), ramp);
            for x in 0..16 {
                img.set_pixel((ox + x) as u32, (oy + y) as u32, c);
            }
        }
    }
}

/// Fills slot `s` with `pc` repeated (for 8 px pieces).
fn tiled(img: &mut Image, s: u16, pc: Piece, ramp: &Ramp) {
    let (ox, oy) = slot_xy(s);
    let mut y = 0;
    while y < TILE as i32 {
        let mut x = 0;
        while x < TILE as i32 {
            blit(img, ox + x, oy + y, piece(pc.sheet, pc.x, pc.y, pc.w.min(16 - x), pc.h.min(16 - y)), ramp, Blit::default());
            x += pc.w;
        }
        y += pc.h;
    }
}

/// Paints the cut art for `style` over its code-drawn atlas.
pub fn overlay(style: Style, p: &Palette, img: &mut Image) {
    match style {
        Style::Dungeon => dungeon(p, img),
        Style::Forest => forest(p, img),
        Style::Town => town(p, img),
        Style::Store => store(p, img),
        _ => {}
    }
}

fn put(img: &mut Image, s: u16, pc: Piece, ramp: &Ramp, how: Blit) {
    let (x, y) = slot_xy(s);
    blit(img, x, y, pc, ramp, how);
}

/// Horror House: plank floors; wall tops in its border profile (from the
/// edge in: dark, light, light, dark, dark, then dark fill); plain gray faces
/// with a dark top line and base.
fn dungeon(p: &Palette, img: &mut Image) {
    let r = &p.ramp;
    let none = Blit::default();
    let shifted = |shift: f32| Blit { shift, ..none };
    for (tone, shift) in [(0, 0.0), (1, 0.0), (2, -0.08), (3, 0.0), (4, 0.05), (5, -0.03)] {
        put(img, slot::FLOOR + tone, PLANKS, r, shifted(shift));
    }
    let (cx, cy) = slot_xy(slot::FLOOR + 1);
    blit(img, cx + 3, cy + 3, CRACK, r, none);

    let g = |v: u8| [v, v, v];
    profile_tops(img, Hh, &[g(37), g(138), g(138), g(37), g(37)], g(37), r);
    faces(img, Hh, &[g(37), g(138)], g(110), &[g(90), g(37)], r);
}

/// GameBoy outdoor: grass, the hedge mass as canopy, trunks; 16x16 Outdoors'
/// sand and water as paths and water.
fn clear(img: &mut Image, s: u16) {
    let (x, y) = slot_xy(s);
    for dy in 0..TILE as u32 {
        for dx in 0..TILE as u32 {
            img.set_pixel(x as u32 + dx, y as u32 + dy, Color::new(0.0, 0.0, 0.0, 0.0));
        }
    }
}

/// A GameBoy pixel at (x, y) of `pc` (wrapping) on `ramp`, moved by `shift`.
fn gb_at(pc: Piece, x: i32, y: i32, ramp: &Ramp, shift: f32) -> Color {
    let src = pixels(Gb);
    let c = src.at(pc.x + x.rem_euclid(pc.w), pc.y + y.rem_euclid(pc.h));
    ramp_color(ramp, (luminance(c) - src.lum_lo) / (src.lum_hi - src.lum_lo) + shift)
}

fn forest(p: &Palette, img: &mut Image) {
    let none = Blit::default();
    for (tone, g) in GB_GRASS.iter().enumerate() {
        put(img, slot::FLOOR + tone as u16, *g, &p.ramp, none);
    }
    // Tone 4 is plain grass here; its lush patch is the LUSH overlay.
    put(img, slot::FLOOR + 4, GB_PLAIN, &p.ramp, none);
    put(img, slot::FLOOR + 5, GB_SPARSE_FLOWERS, &p.ramp, none);

    // A tree: the forest-wall column's crown is its head, the trunk half its
    // stump; light green is ground, left clear for the floor under it (T056).
    clear(img, slot::TREE_HEAD);
    put(img, slot::TREE_HEAD, GB_CROWNS, &p.ramp_canopy, Blit { skip: Some(GB_LIGHT), ..none });
    for (s, flip_x) in [(slot::TRUNK, false), (slot::TRUNK_ALT, true)] {
        clear(img, s);
        put(img, s, GB_TRUNK, &p.ramp_canopy, Blit { skip: Some(GB_LIGHT), flip_x, ..none });
    }

    // Ground blending from the tileset's own autotiles (T056): lush grass
    // takes the Outdoors grass shape (outer edges and inner corners) filled
    // with GameBoy grass a shade darker, its ragged rim darker still.
    for v in 0..5 {
        clear(img, slot::LUSH + v);
    }
    blob(img, slot_xy, slot::LUSH, GRASS, Some(GRASS_INNER), OUTDOORS_INSET, &p.ramp, none);
    let src = pixels(Outdoors);
    let fill = src.at(GRASS.x + 24, GRASS.y + 24);
    let fill = sheet_color(Outdoors, [fill[0], fill[1], fill[2]], &p.ramp);
    for v in 0..5 {
        let (ox, oy) = slot_xy(slot::LUSH + v);
        for y in 0..16 {
            for x in 0..16 {
                let c = img.get_pixel((ox + x) as u32, (oy + y) as u32);
                if c.a > 0.5 {
                    let shift = if c == fill { -0.1 } else { -0.2 };
                    img.set_pixel((ox + x) as u32, (oy + y) as u32, gb_at(GB_PLAIN, x, y, &p.ramp, shift));
                }
            }
        }
    }
    for v in 0..5 {
        clear(img, slot::PATH + v);
        clear(img, slot::WATER + v);
    }
    blob(img, slot_xy, slot::PATH, SAND, Some(SAND_INNER), OUTDOORS_INSET, &p.ramp_path, none);
    blob(img, slot_xy, slot::WATER, WATER, Some(WATER_INNER), OUTDOORS_INSET, &p.ramp_water, none);
}

const AZ_DARK: [u8; 3] = [42, 32, 41];
const AZ_CREAM: [u8; 3] = [224, 218, 182];
const AZ_ROOF: [u8; 3] = [124, 129, 108];
const AZ_BROWN: [u8; 3] = [90, 71, 62];

/// Azul: paving, checker plazas, steps, terrace walls with a cream ledge,
/// roofs with a cream rim, shop doors.
fn town(p: &Palette, img: &mut Image) {
    let r = &p.ramp;
    let a = |x, y, w, h| piece(Sheet::Azul, x, y, w, h);
    tiled(img, slot::FLOOR, a(16, 16, 8, 8), r);
    tiled(img, slot::FLOOR + 1, a(8, 16, 8, 8), r);
    tiled(img, slot::FLOOR + 2, a(48, 40, 8, 16), r);
    tiled(img, slot::FLOOR + 3, a(0, 32, 8, 8), r);
    tiled(img, slot::FLOOR + 4, a(16, 32, 8, 8), r);
    tiled(img, slot::FLOOR + 5, a(8, 32, 8, 8), r);
    tiled(img, slot::STAIRS, a(8, 0, 8, 16), r);
    profile_tops(img, Sheet::Azul, &[AZ_DARK, AZ_CREAM, AZ_CREAM, AZ_DARK], AZ_ROOF, r);
    put(img, slot::FACE_TOP, a(32, 0, 16, 16), r, Blit::default());
    put(img, slot::FACE_SINGLE, a(32, 0, 16, 16), r, Blit::default());
    put(img, slot::FACE_MID, a(32, 8, 16, 16), r, Blit::default());
    put(img, slot::FACE_BOTTOM, a(32, 8, 16, 16), r, Blit::default());
    for s in [slot::FACE_BOTTOM, slot::FACE_SINGLE] {
        let (ox, oy) = slot_xy(s);
        for x in 0..16 {
            img.set_pixel((ox + x) as u32, (oy + 14) as u32, sheet_color(Sheet::Azul, AZ_BROWN, r));
            img.set_pixel((ox + x) as u32, (oy + 15) as u32, sheet_color(Sheet::Azul, AZ_DARK, r));
        }
    }
    put(img, slot::DOOR_TOP, a(24, 64, 16, 16), r, Blit::default());
    put(img, slot::DOOR_BOTTOM, a(24, 40, 16, 16), r, Blit::default());
}

const GB_DARK: [u8; 3] = [7, 24, 33];
const GB_MID: [u8; 3] = [48, 104, 80];

/// 7-11: diamond and checker floors; GameBoy-green walls.
fn store(p: &Palette, img: &mut Image) {
    let r = &p.ramp;
    let st = |x, y| piece(Sheet::Store, x, y, 16, 16);
    for tone in 0..6 {
        put(img, slot::FLOOR + tone, st(if tone == 1 { 16 } else { 0 }, 96), r, Blit::default());
    }
    profile_tops(img, Sheet::Store, &[GB_DARK, GB_CREAM, GB_CREAM, GB_DARK], GB_DARK, r);
    faces(img, Sheet::Store, &[GB_DARK, GB_CREAM], GB_LIGHT, &[GB_MID, GB_DARK], r);
}

/// One prop's pieces: variants, each drawn with `how` on the prop ramp.
struct Prop {
    kind: ObjectKind,
    variants: Vec<Piece>,
    how: Blit,
    /// Clear this rect (relative to the piece) to the color at its top-left
    /// minus one pixel: blanks a sign's lettering.
    blank: Option<(i32, i32, i32, i32)>,
    /// Drawn all in the palette's accent color instead of the ramp.
    accent: bool,
}

fn prop(kind: ObjectKind, variants: Vec<Piece>) -> Prop {
    Prop { kind, variants, how: Blit::default(), blank: None, accent: false }
}

fn props(style: Style) -> Vec<Prop> {
    use ObjectKind as K;
    let h = |x, y, w, ht| piece(Hh, x, y, w, ht);
    match style {
        Style::Dungeon => vec![
            prop(K::Bed, vec![h(228, 4, 24, 40)]),
            prop(K::Desk, vec![h(210, 48, 44, 20)]),
            prop(K::Shelf, vec![h(208, 80, 32, 54)]),
            prop(K::Crate, vec![h(17, 80, 14, 16), h(33, 80, 14, 16)]),
            prop(K::Barrel, vec![h(49, 80, 14, 16), h(65, 80, 14, 16)]),
            prop(K::Tv, vec![h(64, 164, 32, 28), h(96, 164, 32, 28)]),
            prop(K::Fridge, vec![h(180, 144, 24, 32)]),
            prop(K::Toilet, vec![h(0, 193, 16, 31)]),
            prop(K::Tub, vec![h(117, 214, 39, 36)]),
            prop(K::Dresser, vec![h(208, 176, 16, 32), h(240, 177, 16, 31)]),
            prop(K::Stool, vec![h(240, 88, 16, 16)]),
            prop(K::Doll, vec![h(202, 1, 12, 13), h(170, 1, 11, 11), h(137, 4, 13, 11)]),
            prop(K::Figure, vec![h(4, 19, 8, 25), h(20, 19, 8, 25), h(36, 19, 8, 25)]),
            Prop { kind: K::Pentagram, variants: vec![piece(Sheet::Pentagram, 416, 0, 32, 32)], how: Blit::default(), blank: None, accent: true },
            prop(K::Picture, vec![h(84, 49, 24, 14), h(116, 49, 24, 14), h(84, 65, 24, 14), h(116, 65, 24, 14)]),
            prop(K::Portrait, vec![h(145, 49, 14, 14), h(161, 49, 14, 14), h(177, 49, 14, 14), h(145, 65, 14, 14), h(161, 65, 14, 14), h(177, 65, 14, 14)]),
            prop(K::Mirror, vec![h(17, 194, 15, 30)]),
            Prop { kind: K::Sign, variants: vec![h(52, 49, 24, 14)], how: Blit::default(), blank: Some((3, 3, 18, 8)), accent: false },
        ],
        Style::Forest => {
            let g = |s, x| piece(s, x, 0, 16, 16);
            vec![
                prop(K::Bramble, [Sheet::GbDeadTree1, Sheet::GbDeadTree2, Sheet::GbDeadTree3].iter().flat_map(|&t| (0..4).map(move |i| g(t, i * 16))).collect()),
                prop(K::Bush, vec![g(Sheet::GbBush, 0), g(Sheet::GbBush, 16)]),
                prop(K::Boulder, vec![g(Sheet::GbBoulder2, 0), g(Sheet::GbBoulder2, 16), piece(Sheet::GbBoulder1, 0, 0, 16, 16), piece(Sheet::GbBoulder1, 16, 16, 16, 16)]),
                prop(K::Pebbles, (0..4).map(|i| piece(Sheet::GbSmallRocks, i * 8, 0, 8, 8)).collect()),
                prop(K::Signpost, vec![g(Sheet::GbSignpost, 0)]),
                prop(K::Clown, vec![g(Sheet::GbClown, 0)]),
                prop(K::Stone, vec![piece(Sheet::GbBoulder1, 16, 0, 16, 16)]),
            ]
        }
        Style::Town => {
            let a = |x, y, w, ht| piece(Sheet::Azul, x, y, w, ht);
            vec![
                prop(K::Picture, vec![a(24, 56, 16, 8), a(0, 48, 24, 16)]),
                prop(K::Portrait, vec![a(40, 56, 8, 8)]),
                prop(K::Sign, vec![a(40, 40, 8, 16)]),
                prop(K::Mirror, vec![a(0, 64, 24, 8)]),
                prop(K::Fence, vec![a(32, 24, 16, 8), a(48, 24, 16, 8)]),
                prop(K::Pole, vec![a(56, 40, 8, 24)]),
            ]
        }
        Style::Store => {
            let st = |x, y, w, ht| piece(Sheet::Store, x, y, w, ht);
            vec![
                prop(K::ColdCase, (0..5).map(|i| st(i * 16, 182, 16, 26)).collect()),
                prop(K::StoreShelf, vec![st(32, 112, 40, 23), st(72, 112, 32, 23)]),
                prop(K::Counter, vec![st(72, 96, 32, 15)]),
                prop(K::Cat, vec![st(96, 184, 8, 16)]),
            ]
        }
        _ => Vec::new(),
    }
}

/// Every prop of `style` recolored and packed in rows into one image, with
/// each kind's variant rects.
pub fn prop_sheet(style: Style) -> (Image, HashMap<ObjectKind, Vec<Rect>>) {
    let p = crate::ui::map_tiles::palette(style);
    let list = props(style);
    const W: i32 = 256;
    // Shelf packing: left to right, wrapping rows.
    let mut places = Vec::new();
    let (mut x, mut y, mut row_h) = (0, 0, 0);
    for pr in &list {
        for v in &pr.variants {
            if x + v.w > W {
                x = 0;
                y += row_h + 1;
                row_h = 0;
            }
            places.push((x, y));
            x += v.w + 1;
            row_h = row_h.max(v.h);
        }
    }
    let height = (y + row_h + 1).max(1);
    let mut img = Image::gen_image_color(W as u16, height as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    let mut rects: HashMap<ObjectKind, Vec<Rect>> = HashMap::new();
    let mut at = places.into_iter();
    for pr in &list {
        for v in &pr.variants {
            let (px, py) = at.next().expect("a place per variant");
            let ramp = if pr.accent { [p.accent; 5] } else { p.ramp_prop };
            blit(&mut img, px, py, *v, &ramp, pr.how);
            if let Some((bx, by, bw, bh)) = pr.blank {
                let c = img.get_pixel((px + bx - 1) as u32, (py + by - 1) as u32);
                for yy in by..by + bh {
                    for xx in bx..bx + bw {
                        img.set_pixel((px + xx) as u32, (py + yy) as u32, c);
                    }
                }
            }
            rects.entry(pr.kind).or_default().push(Rect::new(px as f32, py as f32, v.w as f32, v.h as f32));
        }
    }
    (img, rects)
}

/// The list of (kind, variant pieces) for the tile browser.
pub fn prop_sources(style: Style) -> Vec<(ObjectKind, Vec<Piece>)> {
    props(style).into_iter().map(|p| (p.kind, p.variants)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_prop_piece_is_inside_its_sheet_and_not_empty() {
        for style in [Style::Dungeon, Style::Forest, Style::Town, Style::Store] {
            for (kind, variants) in prop_sources(style) {
                for v in variants {
                    let src = pixels(v.sheet);
                    assert!(v.x >= 0 && v.y >= 0 && v.x + v.w <= src.w as i32 && v.y + v.h <= src.h as i32, "{kind:?} {v:?} outside");
                    let opaque = (0..v.h).flat_map(|y| (0..v.w).map(move |x| (x, y))).filter(|&(x, y)| src.at(v.x + x, v.y + y)[3] > 0).count();
                    assert!(opaque * 12 >= (v.w * v.h) as usize, "{kind:?} {v:?} mostly empty");
                }
            }
        }
    }

    #[test]
    fn prop_sheets_have_a_rect_per_variant() {
        for style in [Style::Dungeon, Style::Forest, Style::Town, Style::Store] {
            let (img, rects) = prop_sheet(style);
            for (kind, variants) in prop_sources(style) {
                let r = &rects[&kind];
                assert_eq!(r.len(), variants.len());
                assert!(r.iter().all(|r| r.right() <= img.width as f32 && r.bottom() <= img.height as f32));
            }
        }
    }
}

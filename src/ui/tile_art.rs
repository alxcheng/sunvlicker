//! Art cut from the downloaded tilesets (credited in CREDITS.md), recolored
//! onto an area's ramp so every area keeps one look and its colors stay the
//! user's to pick. A piece is a rect of a sheet; recoloring maps each pixel's
//! brightness, scaled over the sheet's own darkest..lightest, along the ramp.
//! Spec: docs/spec/world.md (Cut art).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use macroquad::prelude::*;

/// The source sheets, as downloaded (unchanged files in `assets/tiles/`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sheet {
    /// Horror House Tileset by Asset Bakery (16 px).
    HorrorHouse,
    /// Its pentagram, 14 frames of 32 × 32.
    Pentagram,
    /// Eris Esra's 16x32 character template: walk and idle, 4 frames × 5 rows of 32 × 32.
    WalkerWalk,
    WalkerIdle,
    /// MaterialFuture's GameBoy outdoor tileset (8 px tiles).
    Gb,
    GbDeadTree1,
    GbDeadTree2,
    GbDeadTree3,
    GbBush,
    GbBoulder1,
    GbBoulder2,
    GbSmallRocks,
    GbClown,
    GbSignpost,
    /// Alex's Assets' 16x16 Outdoors Tileset (CC0).
    Outdoors,
    /// Adam Saltsman's Azul (8 px tiles).
    Azul,
    /// Reakain's GB Studio 7-11 tileset (8 px tiles).
    Store,
}

pub const SHEETS: [Sheet; 17] = [
    Sheet::HorrorHouse,
    Sheet::Pentagram,
    Sheet::WalkerWalk,
    Sheet::WalkerIdle,
    Sheet::Gb,
    Sheet::GbDeadTree1,
    Sheet::GbDeadTree2,
    Sheet::GbDeadTree3,
    Sheet::GbBush,
    Sheet::GbBoulder1,
    Sheet::GbBoulder2,
    Sheet::GbSmallRocks,
    Sheet::GbClown,
    Sheet::GbSignpost,
    Sheet::Outdoors,
    Sheet::Azul,
    Sheet::Store,
];

/// The GameBoy sprites' transparent key color.
const GB_KEY: [u8; 3] = [101, 255, 0];

impl Sheet {
    pub fn bytes(self) -> &'static [u8] {
        match self {
            Sheet::HorrorHouse => include_bytes!("../../assets/tiles/horror_house.png"),
            Sheet::Pentagram => include_bytes!("../../assets/tiles/horror_house_pentagram.png"),
            Sheet::WalkerWalk => include_bytes!("../../assets/tiles/walker_walk.png"),
            Sheet::WalkerIdle => include_bytes!("../../assets/tiles/walker_idle.png"),
            Sheet::Gb => include_bytes!("../../assets/tiles/gb_outdoor.png"),
            Sheet::GbDeadTree1 => include_bytes!("../../assets/tiles/gb_dead_tree_01.png"),
            Sheet::GbDeadTree2 => include_bytes!("../../assets/tiles/gb_dead_tree_02.png"),
            Sheet::GbDeadTree3 => include_bytes!("../../assets/tiles/gb_dead_tree_03.png"),
            Sheet::GbBush => include_bytes!("../../assets/tiles/gb_bush_01.png"),
            Sheet::GbBoulder1 => include_bytes!("../../assets/tiles/gb_boulder_01.png"),
            Sheet::GbBoulder2 => include_bytes!("../../assets/tiles/gb_boulder_02.png"),
            Sheet::GbSmallRocks => include_bytes!("../../assets/tiles/gb_small_rocks_01.png"),
            Sheet::GbClown => include_bytes!("../../assets/tiles/gb_clown_01.png"),
            Sheet::GbSignpost => include_bytes!("../../assets/tiles/gb_signpost_01.png"),
            Sheet::Outdoors => include_bytes!("../../assets/tiles/outdoors.png"),
            Sheet::Azul => include_bytes!("../../assets/tiles/azul_tiles.png"),
            Sheet::Store => include_bytes!("../../assets/tiles/store.png"),
        }
    }

    /// A color that counts as transparent, for sheets that use one.
    fn key(self) -> Option<[u8; 3]> {
        match self {
            Sheet::GbDeadTree1
            | Sheet::GbDeadTree2
            | Sheet::GbDeadTree3
            | Sheet::GbBush
            | Sheet::GbBoulder1
            | Sheet::GbBoulder2
            | Sheet::GbSmallRocks
            | Sheet::GbClown
            | Sheet::GbSignpost => Some(GB_KEY),
            _ => None,
        }
    }
}

/// A decoded sheet: RGBA, with the key color already made transparent, and
/// its brightness range over opaque pixels.
#[derive(Debug, Clone)]
pub struct Pixels {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<[u8; 4]>,
    pub lum_lo: f32,
    pub lum_hi: f32,
}

impl Pixels {
    pub fn at(&self, x: i32, y: i32) -> [u8; 4] {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return [0; 4];
        }
        self.rgba[(y as u32 * self.w + x as u32) as usize]
    }
}

/// Brightness 0..1 (Rec. 601 weights).
pub fn luminance(p: [u8; 4]) -> f32 {
    (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32) / 255.0
}

fn decode(sheet: Sheet) -> Pixels {
    let img = Image::from_file_with_format(sheet.bytes(), Some(ImageFormat::Png)).expect("bundled tile sheet decodes");
    let (w, h) = (img.width as u32, img.height as u32);
    let key = sheet.key();
    let rgba: Vec<[u8; 4]> = img
        .bytes
        .chunks_exact(4)
        .map(|c| {
            let p = [c[0], c[1], c[2], c[3]];
            if p[3] < 128 || key == Some([p[0], p[1], p[2]]) {
                [0, 0, 0, 0]
            } else {
                [p[0], p[1], p[2], 255]
            }
        })
        .collect();
    let lums = rgba.iter().filter(|p| p[3] > 0).map(|&p| luminance(p));
    let (lo, hi) = lums.fold((1.0f32, 0.0f32), |(lo, hi), l| (lo.min(l), hi.max(l)));
    Pixels { w, h, rgba, lum_lo: lo, lum_hi: hi.max(lo + 1e-3) }
}

/// The decoded sheet (decoded once).
pub fn pixels(sheet: Sheet) -> std::sync::Arc<Pixels> {
    static CACHE: OnceLock<Mutex<HashMap<Sheet, std::sync::Arc<Pixels>>>> = OnceLock::new();
    let mut c = CACHE.get_or_init(Default::default).lock().expect("tile cache lock");
    c.entry(sheet).or_insert_with(|| std::sync::Arc::new(decode(sheet))).clone()
}

/// Colors from dark to light. A pixel at brightness `t` (0..1 over its
/// sheet's range) takes the color `t` of the way along the stops.
pub type Ramp = [Color; 5];

pub fn ramp_color(ramp: &Ramp, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0) * (ramp.len() - 1) as f32;
    let i = (t.floor() as usize).min(ramp.len() - 2);
    let f = t - i as f32;
    let (a, b) = (ramp[i], ramp[i + 1]);
    Color::new(a.r + (b.r - a.r) * f, a.g + (b.g - a.g) * f, a.b + (b.b - a.b) * f, 1.0)
}

/// A rect of a sheet, in its pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub sheet: Sheet,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub const fn piece(sheet: Sheet, x: i32, y: i32, w: i32, h: i32) -> Piece {
    Piece { sheet, x, y, w, h }
}

/// How a piece is put down.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Blit {
    pub flip_x: bool,
    /// Added to brightness before the ramp (−1..1): darker or lighter variants.
    pub shift: f32,
    /// Pixels with this exact source color are skipped (an opaque sheet's background).
    pub skip: Option<[u8; 3]>,
}

/// Draws `p` recolored onto `dst` with its top-left at (dx, dy).
pub fn blit(dst: &mut Image, dx: i32, dy: i32, p: Piece, ramp: &Ramp, how: Blit) {
    let src = pixels(p.sheet);
    for y in 0..p.h {
        for x in 0..p.w {
            let sx = if how.flip_x { p.x + p.w - 1 - x } else { p.x + x };
            let c = src.at(sx, p.y + y);
            if c[3] == 0 || how.skip == Some([c[0], c[1], c[2]]) {
                continue;
            }
            let (tx, ty) = (dx + x, dy + y);
            if tx < 0 || ty < 0 || tx >= dst.width as i32 || ty >= dst.height as i32 {
                continue;
            }
            let t = (luminance(c) - src.lum_lo) / (src.lum_hi - src.lum_lo) + how.shift;
            dst.set_pixel(tx as u32, ty as u32, ramp_color(ramp, t));
        }
    }
}

/// `p` recolored as its own image.
pub fn image(p: Piece, ramp: &Ramp, how: Blit) -> Image {
    let mut img = Image::gen_image_color(p.w as u16, p.h as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    blit(&mut img, 0, 0, p, ramp, how);
    img
}

/// Fills a 16 × 16 slot's quarters from a rounded mass `m` (at least 16 × 16;
/// its 8 × 8 corners, edges and middle are the 9-slice), as the 5 blob
/// variants of `map_tiles::quarter_variant`: slot `base + v` for v 0..5.
/// Inner corners (4) come from `inner` when the tileset has them (RPG
/// Maker style: a 32 × 32 block with a notch in each outer corner; each
/// quarter is the 8 × 8 at that corner). Without it they are the fill with
/// the side edge's outermost color at each tile corner.
///
/// `inset` moves the edge and corner pieces that many pixels in from the
/// mass's border: a tileset whose 16 px blob tiles have their rim about
/// 7 px in (16x16 Outdoors) uses 4, so each 8 × 8 piece holds its rim
/// rather than only the clear margin outside it.
#[allow(clippy::too_many_arguments)]
pub fn blob(dst: &mut Image, slot_xy: impl Fn(u16) -> (i32, i32), base: u16, m: Piece, inner: Option<Piece>, inset: i32, ramp: &Ramp, how: Blit) {
    let i = inset;
    let (r, b) = (m.w - 8 - i, m.h - 8 - i);
    let (mx, my) = (m.w / 2 - 4, m.h / 2 - 4);
    let q = |x: i32, y: i32| piece(m.sheet, m.x + x, m.y + y, 8, 8);
    // [TL, TR, BL, BR] quarter sources per variant.
    let fill = [q(mx, my); 4];
    let outer = [q(i, i), q(r, i), q(i, b), q(r, b)];
    let topbot = [q(mx, i), q(mx, i), q(mx, b), q(mx, b)];
    let side = [q(i, my), q(r, my), q(i, my), q(r, my)];
    let notch = inner.map(|n| {
        let c = |x: i32, y: i32| piece(n.sheet, n.x + x, n.y + y, 8, 8);
        [c(i, i), c(n.w - 8 - i, i), c(i, n.h - 8 - i), c(n.w - 8 - i, n.h - 8 - i)]
    });
    for (v, set) in [fill, outer, topbot, side, notch.unwrap_or(fill)].iter().enumerate() {
        let (ox, oy) = slot_xy(base + v as u16);
        for (i, &qp) in set.iter().enumerate() {
            let (qx, qy) = ((i % 2) as i32 * 8, (i / 2) as i32 * 8);
            blit(dst, ox + qx, oy + qy, qp, ramp, Blit { flip_x: false, ..how });
        }
        if v == 4 && notch.is_none() {
            // The edge color: the side edge's outermost opaque pixel.
            let src = pixels(m.sheet);
            let edge = (0..8).map(|x| src.at(m.x + x, m.y + my + 4)).find(|c| c[3] > 0);
            if let Some(c) = edge {
                let t = (luminance(c) - src.lum_lo) / (src.lum_hi - src.lum_lo) + how.shift;
                let col = ramp_color(ramp, t);
                for (cx, cy) in [(0, 0), (15, 0), (0, 15), (15, 15)] {
                    dst.set_pixel((ox + cx) as u32, (oy + cy) as u32, col);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sheet_decodes_with_opaque_pixels() {
        for s in SHEETS {
            let p = pixels(s);
            assert!(p.w > 0 && p.h > 0, "{s:?}");
            assert!(p.rgba.iter().any(|c| c[3] > 0), "{s:?} is empty");
        }
    }

    #[test]
    fn gb_sprites_lose_their_key_color() {
        let p = pixels(Sheet::GbClown);
        assert!(p.rgba.iter().all(|c| c[3] == 0 || [c[0], c[1], c[2]] != GB_KEY));
        assert!(p.rgba.iter().any(|c| c[3] == 0));
    }

    #[test]
    fn ramp_runs_end_to_end() {
        let r: Ramp = [BLACK, BLACK, GRAY, WHITE, WHITE];
        assert_eq!(ramp_color(&r, 0.0), Color::new(0.0, 0.0, 0.0, 1.0));
        assert_eq!(ramp_color(&r, 1.0), Color::new(1.0, 1.0, 1.0, 1.0));
        assert_eq!(ramp_color(&r, 2.0), ramp_color(&r, 1.0));
    }
}

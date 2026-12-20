//! Warped battle backgrounds in the style of EarthBound (and its final boss,
//! Giygas): tiled patterns, palette cycling, and per-scanline sine distortion,
//! with up to two layers. Spec: docs/spec/backdrop.md.
//!
//! Rendered on the CPU at a low resolution (`BG_W` × `BG_H`, drawn at 2×),
//! one scanline at a time, which is how the SNES did it (HDMA changed the
//! scroll registers every line).

use std::f32::consts::{FRAC_PI_2, TAU};

use macroquad::prelude::*;

pub const BG_W: usize = 400;
pub const BG_H: usize = 300;
/// Tile sizes offered by the debug window (all divide both `BG_W` and `BG_H`).
pub const TILE_SIZES: [usize; 4] = [20, 25, 50, 100];

/// What a pattern says about one tile pixel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sample {
    /// A position on the palette ramp, in [0, 1): index `floor(v × n)`.
    Value(f32),
    /// A fixed part of a motif (pupil, outline, ...): index `role mod n`.
    Role(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    // Motifs
    /// Oval rings around a dark center: almost eyes, not quite.
    Eye,
    /// Dancheong-style lotus rosette (Korean palace eaves).
    Rosette,
    /// Leiwen "thunder" square spiral (Chinese meander).
    Meander,
    /// Stepped fret: a spiral hook beside a staircase (Mesoamerican / Andean).
    StepFret,
    /// A stepped figure walking: box head, striped body, zigzag legs.
    Walker,
    /// Scattered dots on a flat field.
    Speckle,
    // Optical illusions
    /// Kitaoka's rotating snakes: rings seem to turn while still.
    RotatingSnakes,
    /// Café wall: straight mortar lines look tilted.
    CafeWall,
    /// Scintillating grid: dark dots flicker in the white crossings.
    Scintillating,
    /// Fraser spiral: twisted-cord circles that read as a spiral.
    Fraser,
    /// Ouchi: a disc of vertical bricks floats over horizontal bricks.
    Ouchi,
    /// Navajo eye dazzler: serrated stepped diamonds that vibrate.
    EyeDazzler,
    /// A plain fine checkerboard (4×4 squares per tile).
    Checker,
    /// Kitaoka-style bulge: a checkerboard (8×8 per tile) with small squares
    /// of the other color in two opposite corners of every square; the
    /// diagonal flips by quadrant, so the straight grid seems to bulge.
    Bulge,
    // Simple ramps
    /// A swirl in every tile.
    Spiral,
    /// Concentric rings.
    Rings,
    /// Diagonal bands.
    Stripes,
    /// Nested diamonds.
    Diamonds,
    /// Stacked chevrons, like rows of teeth.
    Zigzag,
}

/// Original stepped figure (16×16; digits are roles).
pub const WALKER: [&str; 16] = [
    "0000000000000000",
    "0000111111100000",
    "0000122222100330",
    "0000124142100000",
    "0001124142100330",
    "0011122222100000",
    "0110011111100330",
    "0100000222000000",
    "0100002333200000",
    "0110002222200000",
    "0010002333200000",
    "0011002222200000",
    "0001000202000000",
    "0011002002000000",
    "0010002002000000",
    "0011022002200000",
];

/// Small integer hash to [0, 1) (Speckle dot placement).
pub fn hash01(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x >> 8) as f32 / 16_777_216.0
}

/// Square-spiral wall test on a `g`×`g` grid (g odd): every even ring is wall
/// except one gap at (k, k+1); every odd ring is empty except the connector
/// at (k, k+1). Returns the ring index when the cell is wall.
fn square_spiral(i: i32, j: i32, g: i32) -> Option<i32> {
    let k = i.min(j).min(g - 1 - i).min(g - 1 - j);
    let at_link = i == k && j == k + 1;
    let wall = if k % 2 == 0 { !at_link } else { at_link };
    wall.then_some(k)
}

fn ramp(role: u32, roles: u32) -> Sample {
    Sample::Value((role as f32 + 0.5) / roles as f32)
}

const DARK: Sample = Sample::Value(0.0);
const MID: Sample = Sample::Value(0.5);
const LIGHT: Sample = Sample::Value(0.999);

impl Pattern {
    pub const ALL: [Pattern; 19] = [
        Pattern::Eye,
        Pattern::Rosette,
        Pattern::Meander,
        Pattern::StepFret,
        Pattern::Walker,
        Pattern::Speckle,
        Pattern::RotatingSnakes,
        Pattern::CafeWall,
        Pattern::Scintillating,
        Pattern::Fraser,
        Pattern::Ouchi,
        Pattern::EyeDazzler,
        Pattern::Checker,
        Pattern::Bulge,
        Pattern::Spiral,
        Pattern::Rings,
        Pattern::Stripes,
        Pattern::Diamonds,
        Pattern::Zigzag,
    ];

    /// The pattern at (u, v) in [0, 1)² inside a tile.
    pub fn sample(self, u: f32, v: f32) -> Sample {
        let (dx, dy) = (u - 0.5, v - 0.5);
        let r = (dx * dx + dy * dy).sqrt(); // 0 center .. 0.5 edge midpoints
        let d = r * 2.0;
        let angle = (dy.atan2(dx) / TAU).rem_euclid(1.0);
        let parity = |a: f32, b: f32| (a.floor() as i32 + b.floor() as i32).rem_euclid(2) == 0;
        let ramp_of = |x: f32| Sample::Value(x.rem_euclid(1.0));
        match self {
            Pattern::Eye => {
                // Rings around a dark center, squashed into an oval (0.7 as tall
                // as wide): almost eyes, not quite.
                let o = 2.0 * (dx * dx + (dy / 0.7).powi(2)).sqrt();
                if o < 0.22 { DARK } else { ramp_of(o * 2.0) }
            }
            Pattern::Rosette => {
                let th = dy.atan2(dx);
                let p1 = 0.14 + 0.30 * (4.0 * th).cos().abs();
                let p2 = 0.20 + 0.36 * (4.0 * th + FRAC_PI_2).cos().abs();
                let role = if d < 0.07 {
                    6
                } else if d < 0.12 {
                    1
                } else if d < p1 * 0.7 {
                    3
                } else if d < p1 {
                    2
                } else if d < p2 * 0.7 {
                    5
                } else if d < p2 {
                    4
                } else if (0.62..0.68).contains(&d) || (0.76..0.80).contains(&d) {
                    1
                } else if (0.68..0.76).contains(&d) {
                    6
                } else {
                    0
                };
                Sample::Role(role)
            }
            Pattern::Meander => {
                let (i, j) = (((u * 9.0) as i32).min(8), ((v * 9.0) as i32).min(8));
                match square_spiral(i, j, 9) {
                    Some(k) => Sample::Role(1 + ((k / 2) % 2) as u8),
                    None => Sample::Role(0),
                }
            }
            Pattern::StepFret => {
                let (i, j) = (((u * 10.0) as i32).min(9), ((v * 10.0) as i32).min(9));
                let role = if i + j > 11 {
                    1
                } else if i + j == 11 {
                    3
                } else if i < 5 && j < 5 {
                    if square_spiral(i, j, 5).is_some() { 2 } else { 0 }
                } else if (i == j || i == j + 1) && i >= 4 {
                    2
                } else {
                    0
                };
                Sample::Role(role)
            }
            Pattern::Walker => {
                let (i, j) = (((u * 16.0) as usize).min(15), ((v * 16.0) as usize).min(15));
                Sample::Role(WALKER[j].as_bytes()[i] - b'0')
            }
            Pattern::Speckle => {
                const RADII: [f32; 3] = [0.025, 0.04, 0.06];
                for k in 0..14u32 {
                    let (px, py) = (hash01(3 * k), hash01(3 * k + 1));
                    let size = ((hash01(3 * k + 2) * 3.0) as usize).min(2);
                    let wrap = |a: f32| a.abs().min(1.0 - a.abs());
                    let (wx, wy) = (wrap(u - px), wrap(v - py));
                    if wx * wx + wy * wy < RADII[size] * RADII[size] {
                        return Sample::Role(1 + (k % 2) as u8);
                    }
                }
                Sample::Role(0)
            }
            Pattern::RotatingSnakes => {
                // 6 rings; each ring holds 4·g roughly square blocks repeating
                // black → dark → white → light, the direction alternating by ring.
                if d >= 0.96 {
                    return ramp(1, 4);
                }
                let ring = ((d / 0.96 * 6.0) as u32).min(5);
                let groups = ((TAU * (ring as f32 + 0.5) / 4.0).round() as u32).max(1);
                let block = ((angle * (4 * groups) as f32) as u32) % 4;
                ramp(if ring % 2 == 0 { block } else { 3 - block }, 4)
            }
            Pattern::CafeWall => {
                let row = ((v * 4.0) as usize).min(3);
                if (v * 4.0).fract() < 0.1 {
                    return MID;
                }
                let offset = [0.0, 0.25, 0.5, 0.25][row];
                if parity(u * 2.0 + offset, 0.0) { DARK } else { LIGHT }
            }
            Pattern::Scintillating => {
                let (gu, gv) = ((u * 2.0).fract(), (v * 2.0).fract());
                let wrap = |a: f32| a.abs().min(1.0 - a.abs());
                let (wx, wy) = (wrap(gu - 0.1), wrap(gv - 0.1));
                if wx * wx + wy * wy < 0.14 * 0.14 {
                    LIGHT
                } else if gu < 0.2 || gv < 0.2 {
                    MID
                } else {
                    DARK
                }
            }
            Pattern::Fraser => {
                let rr = d * 5.0;
                let (ring, fr) = (rr.floor(), rr.fract());
                if d < 1.0 && (0.25..0.75).contains(&fr) {
                    if parity(angle * 32.0 + fr * 1.5, 0.0) { DARK } else { LIGHT }
                } else if parity(angle * 16.0, ring) {
                    ramp(1, 4)
                } else {
                    ramp(2, 4)
                }
            }
            Pattern::Ouchi => {
                let even = if d < 0.6 { parity(u * 24.0, v * 6.0) } else { parity(u * 6.0, v * 24.0) };
                if even { DARK } else { LIGHT }
            }
            Pattern::EyeDazzler => {
                let q = 1.0 / 16.0;
                let (qx, qy) = ((dx.abs() / q).floor() * q, (dy.abs() / q).floor() * q);
                let tooth = (((u - v) * 8.0).rem_euclid(1.0) - 0.5).abs() * 0.12;
                ramp_of((qx + qy) * 4.0 + tooth)
            }
            Pattern::Checker => {
                if parity(u * 4.0, v * 4.0) { DARK } else { LIGHT }
            }
            Pattern::Bulge => {
                let (cu, cv) = (u * 8.0, v * 8.0);
                let (fu, fv) = (cu.fract(), cv.fract());
                let dark = parity(cu, cv);
                // Small squares 0.28 of a cell, inset 0.06 from the corner.
                let (lo, hi) = (0.06, 0.34);
                let near = |f: f32| (lo..hi).contains(&f);
                let far = |f: f32| ((1.0 - hi)..(1.0 - lo)).contains(&f);
                // Quadrant of the tile: same sign → "\" corners, else "/" corners.
                let backslash = (cu < 4.0) == (cv < 4.0);
                let dot = if backslash {
                    (near(fu) && near(fv)) || (far(fu) && far(fv))
                } else {
                    (far(fu) && near(fv)) || (near(fu) && far(fv))
                };
                if dark != dot { DARK } else { LIGHT }
            }
            Pattern::Spiral => ramp_of(d * 2.0 + dy.atan2(dx) / TAU),
            Pattern::Rings => ramp_of(d * 3.0),
            Pattern::Stripes => ramp_of(u + v),
            Pattern::Diamonds => ramp_of((dx.abs() + dy.abs()) * 3.0),
            Pattern::Zigzag => ramp_of(v * 2.0 + ((u * 2.0).fract() - 0.5).abs()),
        }
    }
}

/// Palette index for a sample in an `n`-color palette.
pub fn sample_index(s: Sample, n: usize) -> usize {
    let n = n.max(1);
    match s {
        Sample::Value(v) => ((v.clamp(0.0, 1.0) * n as f32) as usize).min(n - 1),
        Sample::Role(r) => r as usize % n,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distortion {
    None,
    /// Each line slides sideways by a sine of its height.
    Horizontal,
    /// Like Horizontal, but even and odd lines slide opposite ways.
    Interlaced,
    /// Each line shows a different source line: squash, stretch, ripple.
    Vertical,
}

impl Distortion {
    pub const ALL: [Distortion; 4] = [Distortion::None, Distortion::Horizontal, Distortion::Interlaced, Distortion::Vertical];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleMode {
    /// Colors march through the palette and wrap around.
    Rotate,
    /// Colors march back and forth (EarthBound's third cycle type).
    PingPong,
}

/// How tiles repeat across the plane (textile repeats).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    /// Every tile the same.
    Grid,
    /// Odd tile columns flipped left-right, odd tile rows flipped up-down.
    Mirror,
    /// Odd tile columns shifted down by half a tile.
    HalfDrop,
}

impl Repeat {
    pub const ALL: [Repeat; 3] = [Repeat::Grid, Repeat::Mirror, Repeat::HalfDrop];
}

/// How a layer combines with the layers under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blend {
    /// Colors add (SNES color math).
    Add,
    /// Drawn on top; palette index 0 is see-through (SNES color 0).
    Over,
}

/// Where a palette comes from / what it's for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteKind {
    /// The first set (muted, uneasy).
    Classic,
    /// High contrast, colors that "shouldn't" be together.
    Clash,
    /// High contrast, uncommon combinations that still hold together.
    Odd,
    /// Yume Nikki-inspired: saturated or neon on black.
    Dream,
    /// Ordered for an optical illusion.
    Illusion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Palette {
    // Classic
    Blood,
    Bruise,
    WrongSky,
    Static,
    Bone,
    Deep,
    Fever,
    // Clash
    Obangsaek,
    Dancheong,
    Imperial,
    Dazzler,
    Huipil,
    Sickroom,
    // Odd
    Paracas,
    Codex,
    Mural,
    Ochre,
    Celadon,
    Porcelain,
    // Dream
    NeonLine,
    Ember,
    Lavender,
    Swamp,
    Lava,
    Sepia,
    // Illusion
    Snakes,
    /// Black, grey, white (the scintillating grid's colors).
    Mono,
    /// Black and a pale blue (the user's bulge-checker reference).
    Frost,
}

impl Palette {
    pub const ALL: [Palette; 28] = [
        Palette::Blood,
        Palette::Bruise,
        Palette::WrongSky,
        Palette::Static,
        Palette::Bone,
        Palette::Deep,
        Palette::Fever,
        Palette::Obangsaek,
        Palette::Dancheong,
        Palette::Imperial,
        Palette::Dazzler,
        Palette::Huipil,
        Palette::Sickroom,
        Palette::Paracas,
        Palette::Codex,
        Palette::Mural,
        Palette::Ochre,
        Palette::Celadon,
        Palette::Porcelain,
        Palette::NeonLine,
        Palette::Ember,
        Palette::Lavender,
        Palette::Swamp,
        Palette::Lava,
        Palette::Sepia,
        Palette::Snakes,
        Palette::Mono,
        Palette::Frost,
    ];

    pub fn kind(self) -> PaletteKind {
        use Palette::*;
        match self {
            Blood | Bruise | WrongSky | Static | Bone | Deep | Fever => PaletteKind::Classic,
            Obangsaek | Dancheong | Imperial | Dazzler | Huipil | Sickroom => PaletteKind::Clash,
            Paracas | Codex | Mural | Ochre | Celadon | Porcelain => PaletteKind::Odd,
            NeonLine | Ember | Lavender | Swamp | Lava | Sepia => PaletteKind::Dream,
            Snakes | Mono | Frost => PaletteKind::Illusion,
        }
    }

    /// The colors as 0xRRGGBB.
    pub fn hex(self) -> &'static [u32] {
        match self {
            Palette::Blood => &[0x000000, 0x1a0000, 0x3d0000, 0x6b0505, 0x9c0f0f, 0xc42a1f, 0x6b0505, 0x1a0000],
            Palette::Bruise => &[0x120a1c, 0x2e1745, 0x4f2a6b, 0x7a4f8c, 0xa6a04a, 0x4f2a6b],
            Palette::WrongSky => &[0xc99aa4, 0xe0bcc0, 0xb7c9a8, 0x92a88a, 0xd8d2b0, 0xa47b85],
            Palette::Static => &[0x101414, 0x2f3a3a, 0x5d6b6a, 0x8fa3a1, 0x2f3a3a, 0x4c8a86],
            Palette::Bone => &[0x0b0a08, 0xe8e0cc, 0xb8ac90, 0x0b0a08, 0x6e6450],
            Palette::Deep => &[0x02080c, 0x06222b, 0x0d3d45, 0x1d5e5a, 0x0d3d45, 0x06222b],
            Palette::Fever => &[0x2a0a3a, 0x5c1a6b, 0xd4622a, 0xf0a03c, 0x8c2a5c],
            Palette::Obangsaek => &[0x101010, 0x1d3c9c, 0xc41e2a, 0x1d3c9c, 0xc41e2a, 0xf0c419, 0xf4f1e8],
            Palette::Dancheong => &[0x141414, 0x3c6e57, 0x2e4a8f, 0xd2462c, 0x7a2e22, 0x6fae8a, 0x7fb3e0, 0xf2ede0],
            Palette::Imperial => &[0x1a1010, 0x8f1d14, 0xd23b26, 0x2f8a6a, 0x1f3a7a, 0xf2c230, 0xf6ead0],
            Palette::Dazzler => &[0x120f14, 0x2b2f6e, 0x2f7a3a, 0xb81c24, 0xe0602a, 0x8c8c8c, 0xf2efe8],
            Palette::Huipil => &[0x0e0b10, 0xd6157a, 0x9bd21b, 0x1fb5b0, 0xf2731e, 0xf5e94a, 0xf6f0f6],
            Palette::Sickroom => &[0x1c1424, 0x5e3a6e, 0xe0848c, 0x9fd8c0, 0xd2a92a, 0xeef4ee],
            Palette::Paracas => &[0x0a0505, 0x3d0a0a, 0x8c1c13, 0xc9341b, 0xe8742a, 0xf5b83d, 0xfbe6a0],
            Palette::Codex => &[0x3a2a2e, 0x120c0e, 0xe8dcc4, 0x9c3a5c, 0xc9a1a6, 0x120c0e, 0xf6f0e0],
            Palette::Mural => &[0x1a1618, 0xe0303a, 0x3f9a9a, 0x8a8a3a, 0xd48aa0, 0xe8dcb8],
            Palette::Ochre => &[0x1a1410, 0x7a2e1a, 0xc06a2a, 0xd8b27a, 0x6f8494, 0xf1ebdd],
            Palette::Celadon => &[0x161412, 0x5c1418, 0x9a2a2a, 0x4f7a68, 0x8fb9a2, 0xcfe0c8, 0xf1ead6],
            Palette::Porcelain => &[0x0c1430, 0x1a3a8c, 0x3d64b8, 0xd03a2a, 0x8fa8dc, 0xe8eef6, 0xf8f8fa],
            Palette::NeonLine => &[0x000000, 0xff2a3a, 0xb8ff2a, 0x2ae8f0, 0xc8a0ff, 0xff6ac8, 0xffffff],
            Palette::Ember => &[0x000000, 0x3a0000, 0xe01010, 0xff7a10, 0xffd820, 0xfff4b0],
            Palette::Lavender => &[0x05030a, 0x2a1848, 0x6a4ab0, 0xa58cf0, 0xd8ccff, 0xffffff],
            Palette::Swamp => &[0x0c1a12, 0x1d3b2c, 0x2f6a5a, 0x7a8a2a, 0xd8d23a, 0xe0302a, 0xf0f0c0],
            Palette::Lava => &[0xc8301a, 0xf07a1a, 0xf5b23a, 0x2a0804, 0xa8d8f0, 0xf0f8ff],
            Palette::Sepia => &[0x140a06, 0x3a2414, 0x7a5232, 0xb88a5a, 0xe0c49a, 0xf6ead2],
            Palette::Snakes => &[0x000000, 0x1e3cc8, 0xffffff, 0xe8d21e],
            Palette::Mono => &[0x000000, 0x808080, 0xffffff],
            Palette::Frost => &[0x000000, 0x8a96a0, 0xe2eef8],
        }
    }

    /// WCAG contrast ratio between the darkest and lightest color.
    pub fn contrast(self) -> f32 {
        let (lo, hi) = self.hex().iter().map(|&c| luminance(c)).fold((1f32, 0f32), |(lo, hi), l| (lo.min(l), hi.max(l)));
        (hi + 0.05) / (lo + 0.05)
    }

    pub fn colors(self) -> Vec<Color> {
        self.hex()
            .iter()
            .map(|&c| Color::from_rgba((c >> 16) as u8, (c >> 8) as u8, c as u8, 255))
            .collect()
    }
}

/// Every lever of one layer.
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    pub pattern: Pattern,
    /// Tile size in background pixels.
    pub tile: usize,
    pub repeat: Repeat,
    /// Draw only the edges between colors (line art on palette color 0).
    pub outline: bool,
    pub palette: Palette,
    /// Palette steps per second (0 = still).
    pub cycle_speed: f32,
    pub cycle_mode: CycleMode,
    /// Only palette indices `start..=end` cycle; the rest stay put.
    pub cycle_range: (u8, u8),
    /// Pixels per second.
    pub scroll: Vec2,
    /// Columns `column_width` px wide slide vertically, alternating: even
    /// columns move up, odd ones down, at this many px/s (0 = off).
    pub column_speed: f32,
    pub column_width: f32,
    pub distortion: Distortion,
    /// Sine amplitude in pixels.
    pub amplitude: f32,
    /// Radians per line: higher = tighter waves.
    pub frequency: f32,
    /// Radians per second: how fast the waves travel.
    pub speed: f32,
    /// Vertical only: source lines per output line (1 = none, <1 stretch, >1 squash).
    pub compression: f32,
    /// Change per second of amplitude, frequency and compression.
    pub amplitude_accel: f32,
    pub frequency_accel: f32,
    pub compression_accel: f32,
    /// The accelerations restart every this many seconds (0 = never), like
    /// EarthBound's looping effects, so a growing warp doesn't run away.
    pub effect_period: f32,
    pub blend: Blend,
    /// Weight (Add) or alpha (Over).
    pub opacity: f32,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            pattern: Pattern::Stripes,
            tile: 50,
            repeat: Repeat::Grid,
            outline: false,
            palette: Palette::Static,
            cycle_speed: 0.0,
            cycle_mode: CycleMode::Rotate,
            cycle_range: (0, 255),
            scroll: Vec2::ZERO,
            column_speed: 0.0,
            column_width: 12.5,
            distortion: Distortion::None,
            amplitude: 0.0,
            frequency: 0.05,
            speed: 1.0,
            compression: 1.0,
            amplitude_accel: 0.0,
            frequency_accel: 0.0,
            compression_accel: 0.0,
            effect_period: 0.0,
            blend: Blend::Add,
            opacity: 1.0,
        }
    }
}

/// A background: one or two layers, layer 1 at the bottom.
#[derive(Debug, Clone, PartialEq)]
pub struct BackdropParams {
    pub layers: Vec<Layer>,
}

/// Index into a palette of `n` colors after `steps` cycle steps.
pub fn cycled_index(index: usize, steps: usize, n: usize, mode: CycleMode) -> usize {
    if n < 2 {
        return 0;
    }
    match mode {
        CycleMode::Rotate => (index + steps) % n,
        CycleMode::PingPong => {
            let period = 2 * n - 2;
            let m = (index + steps) % period;
            if m < n { m } else { period - m }
        }
    }
}

/// `cycled_index` restricted to `range` (inclusive, end clamped to n − 1).
pub fn cycled_in_range(index: usize, steps: usize, n: usize, mode: CycleMode, range: (u8, u8)) -> usize {
    let (start, end) = (range.0 as usize, (range.1 as usize).min(n.saturating_sub(1)));
    if index < start || index > end || end <= start {
        return index;
    }
    start + cycled_index(index - start, steps, end - start + 1, mode)
}

/// The per-line offset of a layer at time `t` (EarthBound's S(y)).
#[derive(Debug, Clone, Copy)]
pub struct Wave {
    amplitude: f32,
    frequency: f32,
    compression: f32,
    phase: f32,
}

impl Wave {
    /// A wave from its four values (sprites use this; layers use `at`).
    pub fn new(amplitude: f32, frequency: f32, compression: f32, phase: f32) -> Self {
        Self { amplitude, frequency, compression, phase }
    }

    pub fn at(layer: &Layer, t: f32) -> Self {
        let te = if layer.effect_period > 0.0 { t % layer.effect_period } else { t };
        Self {
            amplitude: layer.amplitude + layer.amplitude_accel * te,
            frequency: layer.frequency + layer.frequency_accel * te,
            compression: layer.compression + layer.compression_accel * te,
            phase: layer.speed * t,
        }
    }

    /// round(A · sin(F·y + phase)).
    pub fn s(&self, y: usize) -> i32 {
        (self.amplitude * (self.frequency * y as f32 + self.phase).sin()).round() as i32
    }

    /// Source (x shift, source line) for output line `y` under `distortion`.
    pub fn line(&self, distortion: Distortion, y: usize) -> (i32, i32) {
        match distortion {
            Distortion::None => (0, y as i32),
            Distortion::Horizontal => (self.s(y), y as i32),
            Distortion::Interlaced => (if y % 2 == 0 { -self.s(y) } else { self.s(y) }, y as i32),
            Distortion::Vertical => (0, (self.s(y) as f32 + y as f32 * self.compression).floor() as i32),
        }
    }
}

/// Tile-local pixel for plane pixel (x, y) under a repeat.
pub fn tile_local(x: i32, y: i32, size: i32, repeat: Repeat) -> (i32, i32) {
    let (tx, mut y) = (x.div_euclid(size), y);
    if repeat == Repeat::HalfDrop && tx.rem_euclid(2) == 1 {
        y += size / 2;
    }
    let ty = y.div_euclid(size);
    let (mut lx, mut ly) = (x.rem_euclid(size), y.rem_euclid(size));
    if repeat == Repeat::Mirror {
        if tx.rem_euclid(2) == 1 {
            lx = size - 1 - lx;
        }
        if ty.rem_euclid(2) == 1 {
            ly = size - 1 - ly;
        }
    }
    (lx, ly)
}

/// A layer's tile, precomputed as palette indices.
struct TileMap {
    size: usize,
    repeat: Repeat,
    indices: Vec<u8>,
}

impl TileMap {
    fn new(layer: &Layer) -> Self {
        let size = layer.tile.max(1);
        let n = layer.palette.hex().len();
        let mut indices: Vec<u8> = (0..size * size)
            .map(|i| {
                let (x, y) = (i % size, i / size);
                let s = layer.pattern.sample((x as f32 + 0.5) / size as f32, (y as f32 + 0.5) / size as f32);
                sample_index(s, n) as u8
            })
            .collect();
        if layer.outline {
            indices = outline(&indices, size);
        }
        Self { size, repeat: layer.repeat, indices }
    }

    fn at(&self, x: i32, y: i32) -> usize {
        let s = self.size as i32;
        let (lx, ly) = tile_local(x, y, s, self.repeat);
        self.indices[(ly * s + lx) as usize] as usize
    }
}

/// Edge detection: a pixel whose right or lower neighbour (wrapping) has a
/// different index becomes the larger of the differing indices; all others 0.
pub fn outline(indices: &[u8], size: usize) -> Vec<u8> {
    (0..size * size)
        .map(|i| {
            let (x, y) = (i % size, i / size);
            let own = indices[i];
            let right = indices[y * size + (x + 1) % size];
            let down = indices[((y + 1) % size) * size + x];
            if right != own || down != own { own.max(right).max(down) } else { 0 }
        })
        .collect()
}

/// Vertical source offset of screen column `x` at time `t`: column
/// `k = floor(x / column_width)` reads `+round(speed·t)` lines lower when k is
/// even (its content moves up) and `−round(speed·t)` when odd (moves down).
pub fn column_offset(layer: &Layer, x: usize, t: f32) -> i32 {
    if layer.column_speed == 0.0 || layer.column_width < 1.0 {
        return 0;
    }
    let d = (layer.column_speed * t).round() as i32;
    if ((x as f32 / layer.column_width) as usize) % 2 == 0 { d } else { -d }
}

/// Renders the background at time `t` into `rgba` (`BG_W` × `BG_H` × 4 bytes).
/// (`Backdrop` keeps its tiles between frames; this one-shot form is for tests.)
#[cfg(test)]
pub fn render(params: &BackdropParams, t: f32, rgba: &mut [u8]) {
    let maps: Vec<TileMap> = params.layers.iter().map(TileMap::new).collect();
    render_with(params, &maps, t, rgba);
}

fn render_with(params: &BackdropParams, maps: &[TileMap], t: f32, rgba: &mut [u8]) {
    let mut acc = vec![[0f32; 3]; BG_W * BG_H];
    for (layer, map) in params.layers.iter().zip(maps) {
        let colors = layer.palette.colors();
        let n = colors.len();
        let steps = (t * layer.cycle_speed).max(0.0) as usize;
        let lut: Vec<[f32; 3]> = (0..n)
            .map(|i| {
                let c = colors[cycled_in_range(i, steps, n, layer.cycle_mode, layer.cycle_range)];
                [c.r, c.g, c.b]
            })
            .collect();
        let a = layer.opacity;
        let wave = Wave::at(layer, t);
        let (sx, sy) = ((layer.scroll.x * t).round() as i32, (layer.scroll.y * t).round() as i32);
        let columns: Vec<i32> = (0..BG_W).map(|x| column_offset(layer, x, t)).collect();
        for y in 0..BG_H {
            let (dx, src_y) = wave.line(layer.distortion, y);
            let row = &mut acc[y * BG_W..(y + 1) * BG_W];
            for (x, px) in row.iter_mut().enumerate() {
                let index = map.at(x as i32 + dx + sx, src_y + sy + columns[x]);
                let c = lut[index];
                match layer.blend {
                    Blend::Add => {
                        px[0] += c[0] * a;
                        px[1] += c[1] * a;
                        px[2] += c[2] * a;
                    }
                    Blend::Over => {
                        if index != 0 {
                            px[0] = px[0] * (1.0 - a) + c[0] * a;
                            px[1] = px[1] * (1.0 - a) + c[1] * a;
                            px[2] = px[2] * (1.0 - a) + c[2] * a;
                        }
                    }
                }
            }
        }
    }
    for (px, out) in acc.iter().zip(rgba.chunks_exact_mut(4)) {
        out[0] = (px[0].clamp(0.0, 1.0) * 255.0) as u8;
        out[1] = (px[1].clamp(0.0, 1.0) * 255.0) as u8;
        out[2] = (px[2].clamp(0.0, 1.0) * 255.0) as u8;
        out[3] = 255;
    }
}

/// A live background: params, its rendered image, and a texture to draw.
pub struct Backdrop {
    params: BackdropParams,
    maps: Vec<TileMap>,
    image: Image,
    texture: Texture2D,
    t: f32,
}

impl Backdrop {
    pub fn new(params: BackdropParams) -> Self {
        let image = Image::gen_image_color(BG_W as u16, BG_H as u16, BLACK);
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        let maps = params.layers.iter().map(TileMap::new).collect();
        let mut b = Self { params, maps, image, texture, t: 0.0 };
        b.refresh();
        b
    }

    pub fn params(&self) -> &BackdropParams {
        &self.params
    }

    /// Replace the levers (rebuilds the tiles if they changed).
    pub fn set_params(&mut self, params: BackdropParams) {
        if params != self.params {
            self.maps = params.layers.iter().map(TileMap::new).collect();
            self.params = params;
            self.refresh();
        }
    }

    pub fn time(&self) -> f32 {
        self.t
    }

    pub fn update(&mut self, dt: f32) {
        self.t += dt;
        self.refresh();
    }

    fn refresh(&mut self) {
        render_with(&self.params, &self.maps, self.t, &mut self.image.bytes);
        self.texture.update(&self.image);
    }

    /// Draws the background stretched over `dest` (pixel-sharp).
    pub fn draw(&self, dest: Rect) {
        draw_texture_ex(&self.texture, dest.x, dest.y, WHITE, DrawTextureParams {
            dest_size: Some(dest.size()),
            ..Default::default()
        });
    }
}

/// WCAG relative luminance of 0xRRGGBB.
pub fn luminance(rgb: u32) -> f32 {
    let lin = |c: u32| {
        let c = (c & 0xff) as f32 / 255.0;
        if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(rgb >> 16) + 0.7152 * lin(rgb >> 8) + 0.0722 * lin(rgb)
}

/// Hue in degrees and saturation (HSV) of 0xRRGGBB.
#[cfg(test)]
pub fn hue_sat(rgb: u32) -> (f32, f32) {
    let (r, g, b) = (((rgb >> 16) & 0xff) as f32 / 255.0, ((rgb >> 8) & 0xff) as f32 / 255.0, (rgb & 0xff) as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let delta = max - min;
    let hue = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    (hue, if max == 0.0 { 0.0 } else { delta / max })
}

#[cfg(test)]
mod tests {

    #[test]
    fn wave_new_matches_wave_at() {
        let layer = Layer { amplitude: 5.0, frequency: 0.2, speed: 3.0, compression: 1.5, distortion: Distortion::Vertical, ..Layer::default() };
        let (a, b) = (Wave::at(&layer, 0.7), Wave::new(5.0, 0.2, 1.5, 3.0 * 0.7));
        for y in [0, 7, 40] {
            assert_eq!(a.line(Distortion::Vertical, y), b.line(Distortion::Vertical, y));
        }
    }

    #[test]
    fn columns_alternate_up_and_down() {
        let layer = Layer { column_speed: 4.0, column_width: 12.5, ..Layer::default() };
        assert_eq!((column_offset(&layer, 0, 2.0), column_offset(&layer, 12, 2.0)), (8, 8));
        assert_eq!((column_offset(&layer, 13, 2.0), column_offset(&layer, 24, 2.0)), (-8, -8));
        assert_eq!(column_offset(&layer, 25, 2.0), 8);
        assert_eq!(column_offset(&Layer::default(), 13, 2.0), 0);
    }

    use super::*;

    fn layer(distortion: Distortion) -> Layer {
        Layer { distortion, amplitude: 7.0, frequency: 0.1, speed: 2.0, ..Default::default() }
    }

    #[test]
    fn patterns_stay_in_range() {
        for p in Pattern::ALL {
            for i in 0..60 {
                for j in 0..60 {
                    match p.sample(i as f32 / 60.0, j as f32 / 60.0) {
                        Sample::Value(v) => assert!((0.0..1.0).contains(&v), "{p:?} {v}"),
                        Sample::Role(r) => assert!(r < 8, "{p:?} {r}"),
                    }
                }
            }
        }
    }

    #[test]
    fn walker_grid_is_square_digits() {
        assert!(WALKER.iter().all(|row| row.len() == 16 && row.bytes().all(|b| (b'0'..=b'7').contains(&b))));
    }

    #[test]
    fn eye_is_an_oval_with_a_dark_center() {
        assert_eq!(Pattern::Eye.sample(0.5, 0.5), Sample::Value(0.0));
        // 0.2 across matches 0.14 down: the rings are 0.7 as tall as wide.
        assert_eq!(Pattern::Eye.sample(0.7, 0.5), Pattern::Eye.sample(0.5, 0.64));
    }

    #[test]
    fn square_spiral_is_one_path() {
        // 5×5: ring 0 minus the gap, the connector, the center.
        let walls: Vec<(i32, i32)> =
            (0..5).flat_map(|j| (0..5).map(move |i| (i, j))).filter(|&(i, j)| square_spiral(i, j, 5).is_some()).collect();
        assert_eq!(walls.len(), 16 - 1 + 1 + 1);
        assert!(square_spiral(0, 1, 5).is_none());
        assert!(square_spiral(1, 2, 5).is_some());
        assert!(square_spiral(2, 2, 5).is_some());
    }

    #[test]
    fn sample_indices() {
        assert_eq!(sample_index(Sample::Value(0.0), 6), 0);
        assert_eq!(sample_index(Sample::Value(0.999), 6), 5);
        assert_eq!(sample_index(Sample::Value(0.5), 7), 3);
        assert_eq!(sample_index(Sample::Role(6), 4), 2);
    }

    #[test]
    fn palette_cycles() {
        let rot: Vec<usize> = (0..5).map(|s| cycled_index(0, s, 4, CycleMode::Rotate)).collect();
        assert_eq!(rot, vec![0, 1, 2, 3, 0]);
        let pp: Vec<usize> = (0..8).map(|s| cycled_index(0, s, 4, CycleMode::PingPong)).collect();
        assert_eq!(pp, vec![0, 1, 2, 3, 2, 1, 0, 1]);
        assert_eq!(cycled_index(3, 9, 1, CycleMode::Rotate), 0);
    }

    #[test]
    fn cycle_range_leaves_the_rest_alone() {
        let r = (3, 4);
        for s in 0..6 {
            assert_eq!(cycled_in_range(0, s, 7, CycleMode::Rotate, r), 0);
            assert_eq!(cycled_in_range(6, s, 7, CycleMode::Rotate, r), 6);
        }
        assert_eq!(cycled_in_range(3, 1, 7, CycleMode::Rotate, r), 4);
        assert_eq!(cycled_in_range(4, 1, 7, CycleMode::Rotate, r), 3);
        assert_eq!(cycled_in_range(2, 3, 4, CycleMode::Rotate, (0, 255)), 1); // whole palette
    }

    #[test]
    fn repeats_map_tiles() {
        assert_eq!(tile_local(3, 4, 10, Repeat::Grid), (3, 4));
        assert_eq!(tile_local(13, 4, 10, Repeat::Grid), (3, 4));
        assert_eq!(tile_local(13, 4, 10, Repeat::Mirror), (6, 4));
        assert_eq!(tile_local(3, 14, 10, Repeat::Mirror), (3, 5));
        assert_eq!(tile_local(-1, 0, 10, Repeat::Mirror), (0, 0)); // tile −1 is odd
        assert_eq!(tile_local(13, 4, 10, Repeat::HalfDrop), (3, 9));
        assert_eq!(tile_local(3, 4, 10, Repeat::HalfDrop), (3, 4));
    }

    #[test]
    fn outline_keeps_only_edges() {
        // 4×4: a 2×2 block of 3 in a field of 0.
        let mut t = vec![0u8; 16];
        for (x, y) in [(1, 1), (2, 1), (1, 2), (2, 2)] {
            t[y * 4 + x] = 3;
        }
        let o = outline(&t, 4);
        assert_eq!(o[1 * 4 + 1], 0); // block interior-ish: right and down are 3
        assert_eq!(o[2 * 4 + 2], 3); // right/down edge of the block
        assert_eq!(o[0], 0); // far field
        assert_eq!(o[0 * 4 + 1], 3); // just above the block
    }

    #[test]
    fn new_palettes_are_high_contrast() {
        for p in Palette::ALL.into_iter().filter(|p| p.kind() != PaletteKind::Classic) {
            let ratio = p.contrast();
            assert!(ratio >= 7.0, "{p:?} contrast {ratio:.1}");
        }
    }

    #[test]
    fn clash_palettes_have_opposite_hues() {
        for p in Palette::ALL.into_iter().filter(|p| p.kind() == PaletteKind::Clash) {
            let hs: Vec<(f32, f32)> = p.hex().iter().map(|&c| hue_sat(c)).filter(|&(_, s)| s > 0.3).collect();
            let opposite = hs.iter().any(|a| {
                hs.iter().any(|b| {
                    let dh = (a.0 - b.0).abs();
                    dh.min(360.0 - dh) >= 120.0
                })
            });
            assert!(opposite, "{p:?}");
        }
    }

    #[test]
    fn snakes_palette_is_in_illusion_order() {
        // black < dark < light < white in luminance: index 0, 1, 3, 2.
        let l: Vec<f32> = Palette::Snakes.hex().iter().map(|&c| luminance(c)).collect();
        assert!(l[0] < l[1] && l[1] < l[3] && l[3] < l[2]);
    }

    #[test]
    fn distortion_lines() {
        let w = Wave::at(&layer(Distortion::Horizontal), 0.5);
        assert_eq!(w.line(Distortion::None, 10), (0, 10));
        let s = w.s(10);
        assert_eq!(s, (7.0f32 * (0.1f32 * 10.0 + 1.0).sin()).round() as i32);
        assert_eq!(w.line(Distortion::Horizontal, 10), (s, 10));
        assert_eq!(w.line(Distortion::Interlaced, 10), (-s, 10));
        assert_eq!(w.line(Distortion::Interlaced, 11), (w.s(11), 11));
        let flat = Wave::at(&Layer { amplitude: 0.0, compression: 1.0, ..layer(Distortion::Vertical) }, 3.0);
        assert!((0..BG_H).all(|y| flat.line(Distortion::Vertical, y) == (0, y as i32)));
        let squash = Wave::at(&Layer { amplitude: 0.0, compression: 2.0, ..layer(Distortion::Vertical) }, 0.0);
        assert_eq!(squash.line(Distortion::Vertical, 10), (0, 20));
    }

    #[test]
    fn effect_period_restarts_accelerations() {
        let l = Layer { amplitude: 1.0, amplitude_accel: 2.0, effect_period: 4.0, ..Default::default() };
        assert_eq!(Wave::at(&l, 1.0).amplitude, 3.0);
        assert_eq!(Wave::at(&l, 5.0).amplitude, 3.0);
    }

    #[test]
    fn undistorted_render_is_the_tiled_pattern_and_deterministic() {
        let params = BackdropParams { layers: vec![Layer { pattern: Pattern::Rings, tile: 25, ..Default::default() }] };
        let mut a = vec![0u8; BG_W * BG_H * 4];
        render(&params, 0.0, &mut a);
        let px = |x: usize, y: usize| a[(y * BG_W + x) * 4..(y * BG_W + x) * 4 + 4].to_vec();
        assert_eq!(px(3, 4), px(3 + 25, 4));
        assert_eq!(px(3, 4), px(3, 4 + 25));
        let mut b = vec![0u8; BG_W * BG_H * 4];
        render(&params, 0.0, &mut b);
        assert_eq!(a, b);
        assert!(a.chunks(4).all(|p| p[3] == 255));
    }

    #[test]
    fn over_blend_skips_color_zero() {
        let bottom = Layer { pattern: Pattern::Stripes, palette: Palette::Ember, ..Default::default() };
        let top = Layer { pattern: Pattern::Speckle, palette: Palette::NeonLine, blend: Blend::Over, ..Default::default() };
        let (mut a, mut b) = (vec![0u8; BG_W * BG_H * 4], vec![0u8; BG_W * BG_H * 4]);
        render(&BackdropParams { layers: vec![bottom.clone()] }, 0.0, &mut a);
        render(&BackdropParams { layers: vec![bottom, top.clone()] }, 0.0, &mut b);
        let map = TileMap::new(&top);
        let (mut same, mut covered) = (0, 0);
        for y in 0..BG_H {
            for x in 0..BG_W {
                let i = (y * BG_W + x) * 4;
                if map.at(x as i32, y as i32) == 0 {
                    assert_eq!(a[i..i + 3], b[i..i + 3]);
                    same += 1;
                } else {
                    covered += 1;
                }
            }
        }
        assert!(same > 0 && covered > 0);
    }

    #[test]
    fn horizontal_distortion_shifts_rows() {
        let base = Layer { pattern: Pattern::Stripes, tile: 50, ..Default::default() };
        let shifted = Layer {
            distortion: Distortion::Horizontal,
            amplitude: 5.0,
            frequency: 0.0,
            speed: std::f32::consts::FRAC_PI_2,
            ..base.clone()
        };
        let (mut a, mut b) = (vec![0u8; BG_W * BG_H * 4], vec![0u8; BG_W * BG_H * 4]);
        render(&BackdropParams { layers: vec![base] }, 1.0, &mut a);
        render(&BackdropParams { layers: vec![shifted] }, 1.0, &mut b);
        let px = |buf: &[u8], x: usize, y: usize| buf[(y * BG_W + x) * 4..(y * BG_W + x) * 4 + 3].to_vec();
        assert_eq!(px(&b, 10, 7), px(&a, 15, 7));
    }

    #[test]
    fn render_time_is_reasonable() {
        let l = Layer { distortion: Distortion::Interlaced, amplitude: 9.0, repeat: Repeat::Mirror, ..Default::default() };
        let params = BackdropParams { layers: vec![l.clone(), Layer { blend: Blend::Over, ..l }] };
        let mut buf = vec![0u8; BG_W * BG_H * 4];
        let start = std::time::Instant::now();
        for i in 0..10 {
            render(&params, i as f32 * 0.1, &mut buf);
        }
        assert!(start.elapsed().as_secs_f32() < 2.0, "{:?}", start.elapsed());
    }
}

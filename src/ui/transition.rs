//! Retro screen transitions (NES/SNES/Game Boy style). Spec: docs/spec/transition.md.
//!
//! Most styles share one mechanism, the threshold map: the screen is split into
//! cells (the retro "tiles"), each cell has a threshold in [0, 1), and a cell is
//! covered while `threshold < t`. Only the threshold function differs between a
//! wipe, an iris, a spiral and so on.

use std::f32::consts::TAU;

use macroquad::prelude::*;

/// Mosaic block sizes in game pixels, in order (SNES-style coarse steps).
const MOSAIC_SIZES: [f32; 5] = [1.0, 4.0, 8.0, 16.0, 32.0];
/// Melt: columns are this many game pixels wide.
const MELT_COLUMN: f32 = 4.0;
/// Melt: the latest a column starts, as a fraction of the duration.
const MELT_MAX_DELAY: f32 = 0.35;
/// Melt: start delays come in this many steps (Doom used 16).
const MELT_DELAY_STEPS: i32 = 16;
/// Never draw cells smaller than this many destination pixels (keeps thumbnails cheap).
const MIN_CELL_PX: f32 = 2.0;
/// Bars are this many cells tall; Blinds bands this many cells; Checker squares this many cells.
const BAR_CELLS: usize = 2;
const BLIND_CELLS: usize = 4;
const CHECKER_CELLS: usize = 2;
/// Diamond tiles are this many cells across.
const DIAMOND_CELLS: usize = 6;
/// Largest threshold, so every cell is covered at t = 1.
const MAX_THRESHOLD: f32 = 0.9999;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Whole screen fades to the color (stepped by `steps`, e.g. 4 = NES palette fade).
    Fade,
    /// Left to right.
    Wipe,
    /// Circle closing on the center (Mario).
    Iris,
    /// Alternating bars from the left and right (Pokémon wild battle).
    Bars,
    /// Venetian blinds closing.
    Blinds,
    /// Checkerboard: half the squares, then the other half.
    Checker,
    /// Ordered (Bayer) dither dissolve.
    Dissolve,
    /// Tiles fill in a clockwise spiral from the edge (Final Fantasy, Pokémon).
    Spiral,
    /// Diamonds grow in a sweep across the screen (SNES RPGs).
    Diamond,
    /// Radial sweep like a clock hand.
    Clock,
    /// Blinks to the color `flashes` times, ending covered (battle start).
    Flash,
    /// Pixelates while blending into the new screen, then sharpens (SNES
    /// mosaic). One phase.
    Mosaic,
    /// The old screen melts down in columns, revealing the new one (Doom). One phase.
    Melt,
    /// The new screen pushes the old one off to the left (Zelda rooms). One phase.
    Push,
    /// Dither straight from the old screen into the new one, using the
    /// Dissolve pattern, with no color in between. One phase.
    Crossdither,
}

impl Style {
    pub const ALL: [Style; 15] = [
        Style::Fade,
        Style::Wipe,
        Style::Iris,
        Style::Bars,
        Style::Blinds,
        Style::Checker,
        Style::Dissolve,
        Style::Spiral,
        Style::Diamond,
        Style::Clock,
        Style::Flash,
        Style::Mosaic,
        Style::Melt,
        Style::Push,
        Style::Crossdither,
    ];

    /// Moves directly from the old screen to the new one, with no cover in
    /// between (one phase: hold and the in-style are not used).
    pub fn is_direct(self) -> bool {
        matches!(self, Style::Mosaic | Style::Melt | Style::Push | Style::Crossdither)
    }

    /// Uses a per-cell threshold map.
    pub fn is_mask(self) -> bool {
        !matches!(self, Style::Fade | Style::Flash | Style::Mosaic | Style::Melt | Style::Push | Style::Crossdither)
    }
}

/// Every lever of a transition.
#[derive(Debug, Clone, PartialEq)]
pub struct TransitionParams {
    /// Covers the old screen (or the whole move, for direct styles).
    pub out_style: Style,
    /// Uncovers the new screen.
    pub in_style: Style,
    pub out_time: f32,
    /// Fully covered between out and in; the screens swap here.
    pub hold_time: f32,
    pub in_time: f32,
    pub color: Color,
    /// Cell ("tile") size in game pixels: bigger = chunkier.
    pub cell: f32,
    /// Quantize progress to this many steps (0 = smooth): choppier, more retro.
    pub steps: u8,
    /// Flash style: number of blinks.
    pub flashes: u8,
    /// Dissolve jitter and melt randomness.
    pub seed: u32,
}

impl Default for TransitionParams {
    fn default() -> Self {
        Self {
            out_style: Style::Fade,
            in_style: Style::Fade,
            out_time: 0.5,
            hold_time: 0.1,
            in_time: 0.5,
            color: BLACK,
            cell: 8.0,
            steps: 0,
            flashes: 3,
            seed: 1,
        }
    }
}

impl TransitionParams {
    /// Total length in seconds.
    pub fn duration(&self) -> f32 {
        if self.out_style.is_direct() { self.out_time } else { self.out_time + self.hold_time + self.in_time }
    }
}

/// Where a transition is at a moment in time. `t` is local progress in [0, 1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Covering the old screen (or moving, for direct styles).
    Out(f32),
    /// Fully covered; the new screen is behind the cover.
    Hold,
    /// Uncovering the new screen.
    In(f32),
    Done,
}

impl Phase {
    /// True once the new screen is the one underneath.
    pub fn swapped(self) -> bool {
        !matches!(self, Phase::Out(_))
    }
}

/// The phase at `elapsed` seconds into a transition.
pub fn phase_at(p: &TransitionParams, elapsed: f32) -> Phase {
    let (out, hold, inn) = (p.out_time.max(1e-4), p.hold_time.max(0.0), p.in_time.max(1e-4));
    if elapsed < out {
        return Phase::Out((elapsed / out).max(0.0));
    }
    if p.out_style.is_direct() {
        return Phase::Done;
    }
    if elapsed < out + hold {
        return Phase::Hold;
    }
    if elapsed < out + hold + inn {
        return Phase::In((elapsed - out - hold) / inn);
    }
    Phase::Done
}

/// A running transition: params plus a clock.
#[derive(Debug, Clone)]
pub struct Transition {
    pub params: TransitionParams,
    elapsed: Option<f32>,
}

impl Transition {
    pub fn new(params: TransitionParams) -> Self {
        Self { params, elapsed: None }
    }

    pub fn start(&mut self) {
        self.elapsed = Some(0.0);
    }

    pub fn update(&mut self, dt: f32) {
        if let Some(e) = self.elapsed.as_mut() {
            *e += dt;
        }
    }

    /// Jump to a moment (debug scrubbing). `None` stops it.
    pub fn set_elapsed(&mut self, elapsed: Option<f32>) {
        self.elapsed = elapsed;
    }

    pub fn elapsed(&self) -> Option<f32> {
        self.elapsed
    }

    /// `None` when not running.
    pub fn phase(&self) -> Option<Phase> {
        self.elapsed.map(|e| phase_at(&self.params, e))
    }

    pub fn is_running(&self) -> bool {
        self.phase().is_some_and(|p| p != Phase::Done)
    }
}

/// `t` rounded down to `steps` levels (0 = unchanged). 1 stays 1.
pub fn quantize(t: f32, steps: u8) -> f32 {
    if steps == 0 { t } else { (t * f32::from(steps)).floor() / f32::from(steps) }
}

/// 4×4 ordered-dither matrix, values 0..15.
pub const BAYER4: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// A well-mixed number in [0, 1) for a cell.
fn hash01(x: usize, y: usize, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663) ^ seed.wrapping_mul(83_492_791);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// Position of cell (x, y) in a clockwise spiral that starts at the top-left
/// corner and winds inward. 0..cols*rows, each value once.
pub fn spiral_rank(x: usize, y: usize, cols: usize, rows: usize) -> usize {
    let k = x.min(y).min(cols - 1 - x).min(rows - 1 - y);
    let (w, h) = (cols - 2 * k, rows - 2 * k);
    let outer = cols * rows - w * h;
    let (lx, ly) = (x - k, y - k);
    let pos = if h == 1 {
        lx
    } else if w == 1 {
        ly
    } else if ly == 0 {
        lx
    } else if lx == w - 1 {
        (w - 1) + ly
    } else if ly == h - 1 {
        (w - 1) + (h - 1) + (w - 1 - lx)
    } else {
        2 * (w - 1) + (h - 1) + (h - 1 - ly)
    };
    outer + pos
}

/// Threshold in [0, 1) of cell (x, y) on a `cols` × `rows` grid, for mask
/// styles; `None` for the others. `aspect` = grid width / height in pixels.
pub fn threshold(style: Style, x: usize, y: usize, cols: usize, rows: usize, aspect: f32, seed: u32) -> Option<f32> {
    let u = (x as f32 + 0.5) / cols as f32;
    let v = (y as f32 + 0.5) / rows as f32;
    let t = match style {
        Style::Wipe => u,
        Style::Iris => {
            // Distance from the center in screen-shaped units, 1 at the corners.
            let (dx, dy) = ((u - 0.5) * aspect, v - 0.5);
            let max = (0.25 * aspect * aspect + 0.25).sqrt();
            1.0 - (dx * dx + dy * dy).sqrt() / max
        }
        Style::Bars => {
            if (y / BAR_CELLS) % 2 == 0 { u } else { 1.0 - u }
        }
        Style::Blinds => ((y % BLIND_CELLS) as f32 + 0.5) / BLIND_CELLS as f32,
        Style::Checker => {
            let odd = ((x / CHECKER_CELLS) + (y / CHECKER_CELLS)) % 2;
            odd as f32 * 0.5 + u * 0.5
        }
        Style::Dissolve => (f32::from(BAYER4[y % 4][x % 4]) + hash01(x, y, seed)) / 16.0,
        Style::Spiral => spiral_rank(x, y, cols, rows) as f32 / (cols * rows) as f32,
        Style::Diamond => {
            let c = (DIAMOND_CELLS as f32 - 1.0) / 2.0;
            let local = ((x % DIAMOND_CELLS) as f32 - c).abs() + ((y % DIAMOND_CELLS) as f32 - c).abs();
            (local / (2.0 * c + 1.0)) * 0.7 + u * 0.3
        }
        Style::Clock => {
            let (dx, dy) = ((u - 0.5) * aspect, v - 0.5);
            (dx.atan2(-dy) / TAU).rem_euclid(1.0)
        }
        Style::Fade | Style::Flash | Style::Mosaic | Style::Melt | Style::Push | Style::Crossdither => return None,
    };
    Some(t.clamp(0.0, MAX_THRESHOLD))
}

/// Whether a cell with this threshold is covered: while covering, at progress
/// `t`; while uncovering, at `1 − t` (the same pattern, played backwards).
pub fn covered(threshold: f32, t: f32, uncovering: bool) -> bool {
    threshold < if uncovering { 1.0 - t } else { t }
}

/// Flash: covered during odd blinks, and at the very end.
pub fn flash_covered(t: f32, flashes: u8) -> bool {
    t >= 1.0 || ((t * 2.0 * f32::from(flashes.max(1))).floor() as u32) % 2 == 1
}

/// Melt: start delay of each column as a fraction of the duration. A seeded
/// random walk, so neighbouring columns differ by at most one step (Doom).
pub fn melt_delays(columns: usize, seed: u32) -> Vec<f32> {
    let mut rng = seed.max(1);
    let mut next = || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let mut step = (next() % MELT_DELAY_STEPS as u32) as i32;
    (0..columns)
        .map(|i| {
            if i > 0 {
                step = (step + (next() % 3) as i32 - 1).clamp(0, MELT_DELAY_STEPS - 1);
            }
            step as f32 / (MELT_DELAY_STEPS - 1) as f32 * MELT_MAX_DELAY
        })
        .collect()
}

/// Melt: how far down a column has slid, 0..1 of the height (accelerating).
pub fn melt_offset(t: f32, delay: f32) -> f32 {
    let p = ((t - delay) / (1.0 - MELT_MAX_DELAY)).clamp(0.0, 1.0);
    p * p
}

/// Grid of cells for a destination rect: (cell size in dest pixels, cols, rows).
fn grid(p: &TransitionParams, dest: Rect) -> (f32, usize, usize) {
    let cell = (p.cell * dest.w / crate::engine::screen::SIZE.x).max(MIN_CELL_PX);
    (cell, (dest.w / cell).ceil() as usize, (dest.h / cell).ceil() as usize)
}

/// Counts covered cells for a mask style at (t, uncovering) on the full screen
/// grid. Used by rules and tests; `None` for non-mask styles.
pub fn covered_count(p: &TransitionParams, style: Style, t: f32, uncovering: bool) -> Option<(usize, usize)> {
    let size = crate::engine::screen::SIZE;
    let (_, cols, rows) = grid(p, Rect::new(0.0, 0.0, size.x, size.y));
    let aspect = size.x / size.y;
    let mut n = 0;
    for y in 0..rows {
        for x in 0..cols {
            if covered(threshold(style, x, y, cols, rows, aspect, p.seed)?, t, uncovering) {
                n += 1;
            }
        }
    }
    Some((n, cols * rows))
}

/// Draws a render-target texture region. `src` is in game coordinates
/// (y down); render targets are stored upside down, so it is mirrored here.
fn blit(tex: &Texture2D, src: Rect, dest: Rect) {
    blit_tinted(tex, src, dest, WHITE);
}

fn blit_tinted(tex: &Texture2D, src: Rect, dest: Rect, tint: Color) {
    let h = tex.height();
    draw_texture_ex(tex, dest.x, dest.y, tint, DrawTextureParams {
        dest_size: Some(dest.size()),
        source: Some(Rect::new(src.x, h - src.y - src.h, src.w, src.h)),
        flip_y: true,
        ..Default::default()
    });
}

/// Draws the frame at `phase` into `dest`. `from` and `to` are the old and new
/// screens as render-target textures (game-sized).
pub fn draw(p: &TransitionParams, phase: Phase, from: &Texture2D, to: &Texture2D, dest: Rect) {
    let full = Rect::new(0.0, 0.0, from.width(), from.height());
    let (style, t, uncovering, under) = match phase {
        Phase::Out(t) => (p.out_style, quantize(t, p.steps), false, from),
        Phase::Hold => {
            blit(to, full, dest);
            draw_rectangle(dest.x, dest.y, dest.w, dest.h, p.color);
            return;
        }
        Phase::In(t) => (p.in_style, quantize(t, p.steps), true, to),
        Phase::Done => {
            blit(to, full, dest);
            return;
        }
    };
    let amount = if uncovering { 1.0 - t } else { t };

    match style {
        Style::Melt => draw_melt(p, t, from, to, dest),
        Style::Push => {
            let s = t * full.w;
            let scale = dest.w / full.w;
            blit(from, Rect::new(s, 0.0, full.w - s, full.h), Rect::new(dest.x, dest.y, dest.w - s * scale, dest.h));
            if s > 0.0 {
                blit(to, Rect::new(0.0, 0.0, s, full.h), Rect::new(dest.x + dest.w - s * scale, dest.y, s * scale, dest.h));
            }
        }
        Style::Mosaic => {
            let block = mosaic_block(t);
            draw_mosaic(from, block, dest, WHITE);
            draw_mosaic(to, block, dest, Color::new(1.0, 1.0, 1.0, mosaic_blend(t)));
        }
        Style::Fade => {
            blit(under, full, dest);
            draw_rectangle(dest.x, dest.y, dest.w, dest.h, Color { a: p.color.a * amount, ..p.color });
        }
        Style::Flash => {
            blit(under, full, dest);
            // Uncovering plays the blinks backwards from covered.
            if flash_covered(amount, p.flashes) {
                draw_rectangle(dest.x, dest.y, dest.w, dest.h, p.color);
            }
        }
        Style::Crossdither => {
            blit(from, full, dest);
            let scale = full.w / dest.w;
            for_covered_runs(p, Style::Dissolve, t, false, dest, |r| {
                let src = Rect::new((r.x - dest.x) * scale, (r.y - dest.y) * scale, r.w * scale, r.h * scale);
                blit(to, src, r);
            });
        }
        mask => {
            blit(under, full, dest);
            for_covered_runs(p, mask, t, uncovering, dest, |r| draw_rectangle(r.x, r.y, r.w, r.h, p.color));
        }
    }
}

/// Calls `fill` with every run of covered cells (merged horizontally per row),
/// in `dest` coordinates.
fn for_covered_runs(p: &TransitionParams, style: Style, t: f32, uncovering: bool, dest: Rect, mut fill: impl FnMut(Rect)) {
    let (cell, cols, rows) = grid(p, dest);
    let aspect = dest.w / dest.h;
    for y in 0..rows {
        let top = dest.y + y as f32 * cell;
        let h = cell.min(dest.y + dest.h - top);
        let mut run: Option<usize> = None;
        for x in 0..=cols {
            let on = x < cols
                && threshold(style, x, y, cols, rows, aspect, p.seed).is_some_and(|th| covered(th, t, uncovering));
            match (on, run) {
                (true, None) => run = Some(x),
                (false, Some(start)) => {
                    let left = dest.x + start as f32 * cell;
                    let right = (dest.x + x as f32 * cell).min(dest.x + dest.w);
                    fill(Rect::new(left, top, right - left, h));
                    run = None;
                }
                _ => {}
            }
        }
    }
}

/// Mosaic block size at `t`: coarser toward the middle, sharp at both ends
/// (`[1, 4, 8, 16, 32]`, indexed by how close `t` is to ½).
pub fn mosaic_block(t: f32) -> f32 {
    let peak = 1.0 - (2.0 * t - 1.0).abs(); // 0 at the ends, 1 in the middle
    MOSAIC_SIZES[((peak * MOSAIC_SIZES.len() as f32) as usize).min(MOSAIC_SIZES.len() - 1)]
}

/// Mosaic: opacity of the new screen at `t`. It blends in while the picture is
/// most pixelated (t from 0.3 to 0.7), in 4 steps, like SNES color math.
pub fn mosaic_blend(t: f32) -> f32 {
    if t >= 1.0 {
        return 1.0;
    }
    quantize(((t - 0.3) / 0.4).clamp(0.0, 1.0), 4)
}

/// Pixelates `tex` into `block`-sized squares (game pixels): each block shows
/// its top-left pixel, like the SNES mosaic.
fn draw_mosaic(tex: &Texture2D, block: f32, dest: Rect, tint: Color) {
    let full = Rect::new(0.0, 0.0, tex.width(), tex.height());
    if tint.a <= 0.0 {
        return;
    }
    if block <= 1.0 {
        blit_tinted(tex, full, dest, tint);
        return;
    }
    let scale = dest.w / full.w;
    // In small destinations, use bigger source blocks so a block is >= MIN_CELL_PX on screen.
    let block = block.max(MIN_CELL_PX / scale);
    let (cols, rows) = ((full.w / block).ceil() as usize, (full.h / block).ceil() as usize);
    for by in 0..rows {
        for bx in 0..cols {
            let (sx, sy) = (bx as f32 * block, by as f32 * block);
            let w = block.min(full.w - sx);
            let h = block.min(full.h - sy);
            blit_tinted(tex, Rect::new(sx, sy, 1.0, 1.0), Rect::new(dest.x + sx * scale, dest.y + sy * scale, w * scale, h * scale), tint);
        }
    }
}

/// Doom melt: `to` underneath, `from` sliding down in staggered columns.
fn draw_melt(p: &TransitionParams, t: f32, from: &Texture2D, to: &Texture2D, dest: Rect) {
    let full = Rect::new(0.0, 0.0, from.width(), from.height());
    blit(to, full, dest);
    let columns = (full.w / MELT_COLUMN).ceil() as usize;
    let scale = dest.w / full.w;
    for (i, delay) in melt_delays(columns, p.seed).into_iter().enumerate() {
        let x = i as f32 * MELT_COLUMN;
        let w = MELT_COLUMN.min(full.w - x);
        let drop = melt_offset(t, delay) * full.h;
        if drop >= full.h {
            continue;
        }
        let src = Rect::new(x, 0.0, w, full.h - drop);
        blit(from, src, Rect::new(dest.x + x * scale, dest.y + drop * scale, w * scale, (full.h - drop) * scale));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MASKS: [Style; 9] = [
        Style::Wipe,
        Style::Iris,
        Style::Bars,
        Style::Blinds,
        Style::Checker,
        Style::Dissolve,
        Style::Spiral,
        Style::Diamond,
        Style::Clock,
    ];

    #[test]
    fn mask_styles_are_the_threshold_ones() {
        for s in Style::ALL {
            assert_eq!(s.is_mask(), MASKS.contains(&s), "{s:?}");
            assert_eq!(threshold(s, 0, 0, 4, 3, 1.33, 1).is_some(), s.is_mask(), "{s:?}");
        }
    }

    #[test]
    fn thresholds_in_range_and_coverage_monotonic() {
        let (cols, rows) = (37, 23);
        for style in MASKS {
            let th: Vec<f32> = (0..rows)
                .flat_map(|y| (0..cols).map(move |x| (x, y)))
                .map(|(x, y)| threshold(style, x, y, cols, rows, 1.6, 7).unwrap())
                .collect();
            assert!(th.iter().all(|t| (0.0..1.0).contains(t)), "{style:?} out of range");
            let count = |t: f32, unc: bool| th.iter().filter(|&&h| covered(h, t, unc)).count();
            assert_eq!(count(0.0, false), 0, "{style:?} covers at t=0");
            assert_eq!(count(1.0, false), th.len(), "{style:?} not full at t=1");
            assert_eq!(count(0.0, true), th.len(), "{style:?} uncover starts full");
            assert_eq!(count(1.0, true), 0, "{style:?} uncover ends empty");
            let mut last = 0;
            for i in 0..=20 {
                let n = count(i as f32 / 20.0, false);
                assert!(n >= last, "{style:?} coverage went down");
                last = n;
            }
        }
    }

    #[test]
    fn spiral_is_a_permutation_starting_top_left_clockwise() {
        for (cols, rows) in [(1, 1), (1, 5), (5, 1), (4, 4), (7, 3), (3, 8)] {
            let mut ranks: Vec<usize> =
                (0..rows).flat_map(|y| (0..cols).map(move |x| spiral_rank(x, y, cols, rows))).collect();
            ranks.sort();
            assert_eq!(ranks, (0..cols * rows).collect::<Vec<_>>(), "{cols}x{rows}");
        }
        assert_eq!(spiral_rank(0, 0, 4, 4), 0);
        assert_eq!(spiral_rank(3, 0, 4, 4), 3);
        assert_eq!(spiral_rank(3, 1, 4, 4), 4); // turns down the right edge
        assert_eq!(spiral_rank(0, 1, 4, 4), 11); // back up the left edge
        assert_eq!(spiral_rank(1, 1, 4, 4), 12); // inner ring
    }

    #[test]
    fn bayer_has_each_value_once() {
        let mut v: Vec<u8> = BAYER4.iter().flatten().copied().collect();
        v.sort();
        assert_eq!(v, (0..16).collect::<Vec<u8>>());
    }

    #[test]
    fn quantize_steps() {
        assert_eq!(quantize(0.37, 0), 0.37);
        assert_eq!(quantize(0.37, 4), 0.25);
        assert_eq!(quantize(0.99, 4), 0.75);
        assert_eq!(quantize(1.0, 4), 1.0);
    }

    #[test]
    fn phases_in_order_and_swap_once() {
        let p = TransitionParams { out_time: 0.5, hold_time: 0.1, in_time: 0.4, ..Default::default() };
        assert_eq!(phase_at(&p, 0.0), Phase::Out(0.0));
        assert_eq!(phase_at(&p, 0.25), Phase::Out(0.5));
        assert_eq!(phase_at(&p, 0.55), Phase::Hold);
        assert!(matches!(phase_at(&p, 0.8), Phase::In(t) if (t - 0.5).abs() < 1e-5));
        assert_eq!(phase_at(&p, 1.0), Phase::Done);
        let mut tr = Transition::new(p);
        tr.start();
        let mut swaps = 0;
        let mut was = false;
        for _ in 0..120 {
            tr.update(1.0 / 60.0);
            let now = tr.phase().unwrap().swapped();
            if now && !was {
                swaps += 1;
            }
            assert!(!(was && !now), "un-swapped");
            was = now;
        }
        assert_eq!(swaps, 1);
        assert!(!tr.is_running());
    }

    #[test]
    fn direct_styles_have_one_phase() {
        let p = TransitionParams { out_style: Style::Melt, out_time: 1.0, ..Default::default() };
        assert_eq!(p.duration(), 1.0);
        assert!(matches!(phase_at(&p, 0.9), Phase::Out(_)));
        assert_eq!(phase_at(&p, 1.0), Phase::Done);
    }

    #[test]
    fn mosaic_blends_while_coarsest() {
        assert_eq!(mosaic_block(0.0), 1.0);
        assert_eq!(mosaic_block(0.5), 32.0);
        assert_eq!(mosaic_block(0.99), 1.0);
        assert_eq!(mosaic_blend(0.2), 0.0);
        assert_eq!(mosaic_blend(0.51), 0.5);
        assert_eq!(mosaic_blend(0.8), 1.0);
        assert!(Style::Mosaic.is_direct());
    }

    #[test]
    fn flash_blinks_and_ends_covered() {
        let seq: Vec<bool> = (0..6).map(|i| flash_covered(i as f32 / 6.0 + 0.01, 3)).collect();
        assert_eq!(seq, vec![false, true, false, true, false, true]);
        assert!(flash_covered(1.0, 3));
    }

    #[test]
    fn melt_columns_walk_and_finish() {
        let d = melt_delays(200, 5);
        assert_eq!(d, melt_delays(200, 5));
        assert_ne!(d, melt_delays(200, 6));
        let step = MELT_MAX_DELAY / (MELT_DELAY_STEPS - 1) as f32;
        assert!(d.windows(2).all(|w| (w[0] - w[1]).abs() <= step + 1e-6));
        assert!(d.iter().all(|&x| (0.0..=MELT_MAX_DELAY).contains(&x)));
        assert!(d.iter().all(|&x| melt_offset(0.0, x) == 0.0 && melt_offset(1.0, x) >= 1.0));
    }
}

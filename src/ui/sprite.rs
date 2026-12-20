//! Battle sprites: an image drawn standing on the floor, pixelated into
//! square blocks, with its flattened shadow, and the effects: a fast side-to-side hit shake, warps
//! (the battle backgrounds' per-row sine distortion, faster), and a death that
//! warps while the sprite dissolves in the transitions' Bayer dither.
//! Spec: docs/spec/sprite_fx.md.

use macroquad::prelude::*;

use crate::ui::backdrop::{Distortion, Wave};
use crate::ui::transition::{covered, threshold, Style};

/// How a sprite is turned into pixel art at run time.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    /// Screen pixels per sprite pixel (1 = the art as cut out).
    pub pixel: u32,
    /// Levels per color channel (0 = keep every color).
    pub levels: u32,
    /// Draw the sprite solid black.
    pub silhouette: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self { pixel: 2, levels: 0, silhouette: true }
    }
}

/// The cut-out art, its pixelated image and texture; the texture can be dissolved.
pub struct Sprite {
    base: Image,
    image: Image,
    texture: Texture2D,
    /// Each pixel's dissolve threshold (the transitions' Dissolve, 1 px cells).
    thresholds: Vec<f32>,
    /// Current dissolve progress (0 = whole).
    dissolve: f32,
    visible: usize,
    look: Look,
}

impl Sprite {
    pub fn from_png(bytes: &[u8], look: &Look) -> Result<Self, String> {
        let base = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).map_err(|e| e.to_string())?;
        let texture = Texture2D::from_image(&base);
        texture.set_filter(FilterMode::Nearest);
        let mut sprite = Self { image: base.clone(), base, texture, thresholds: Vec::new(), dissolve: 0.0, visible: 0, look: look.clone() };
        sprite.rebuild();
        Ok(sprite)
    }

    fn rebuild(&mut self) {
        let (bytes, w, h) = pixelate(&self.base.bytes, self.base.width as usize, self.base.height as usize, self.look.pixel.max(1) as usize, self.look.levels);
        self.image = Image { bytes, width: w as u16, height: h as u16 };
        self.texture = Texture2D::from_image(&self.image);
        self.texture.set_filter(FilterMode::Nearest);
        self.thresholds = dissolve_thresholds(w, h, 7);
        let mut masked = self.image.clone();
        self.visible = dissolve_alpha(&mut masked.bytes, &self.thresholds, self.dissolve);
        self.texture.update(&masked);
    }

    /// Changes the pixel size, color levels or silhouette (keeps the dissolve).
    pub fn set_look(&mut self, look: &Look) {
        if *look == self.look {
            return;
        }
        let rebuild = look.pixel != self.look.pixel || look.levels != self.look.levels;
        self.look = look.clone();
        if rebuild {
            self.rebuild();
        }
    }

    /// Screen pixels per sprite pixel.
    pub fn pixel(&self) -> f32 {
        self.look.pixel.max(1) as f32
    }

    /// Size in sprite pixels.
    pub fn size(&self) -> Vec2 {
        vec2(f32::from(self.image.width), f32::from(self.image.height))
    }

    /// Size on screen.
    pub fn screen_size(&self) -> Vec2 {
        self.size() * self.pixel()
    }

    /// Opaque pixels left showing.
    pub fn visible_pixels(&self) -> usize {
        self.visible
    }

    /// Hides every pixel whose threshold is below `t` (0 = whole, 1 = gone).
    pub fn set_dissolve(&mut self, t: f32) {
        let t = t.clamp(0.0, 1.0);
        if t == self.dissolve {
            return;
        }
        self.dissolve = t;
        let mut masked = self.image.clone();
        self.visible = dissolve_alpha(&mut masked.bytes, &self.thresholds, t);
        self.texture.update(&masked);
    }
}

/// Shrinks RGBA art into `k`×`k` blocks, lined up from the bottom row so the
/// feet stay whole. A block is opaque when at least half of its in-image
/// pixels are; its color is the mean of its opaque pixels, posterized to
/// `levels` per channel when `levels` ≥ 2. Empty rows at the bottom are
/// dropped. Returns (bytes, width, height).
pub fn pixelate(rgba: &[u8], w: usize, h: usize, k: usize, levels: u32) -> (Vec<u8>, usize, usize) {
    let k = k.max(1);
    let (w2, h2) = (w.div_ceil(k), h.div_ceil(k));
    let pad = h2 * k - h; // empty source rows above the top
    let mut out = vec![0u8; w2 * h2 * 4];
    for by in 0..h2 {
        for bx in 0..w2 {
            let (mut sum, mut opaque, mut total) = ([0u32; 3], 0u32, 0u32);
            for sy in (by * k).saturating_sub(pad)..((by + 1) * k).saturating_sub(pad).min(h) {
                for sx in bx * k..((bx + 1) * k).min(w) {
                    let p = &rgba[(sy * w + sx) * 4..][..4];
                    total += 1;
                    if p[3] >= 128 {
                        opaque += 1;
                        for c in 0..3 {
                            sum[c] += u32::from(p[c]);
                        }
                    }
                }
            }
            if total == 0 || opaque * 2 < total {
                continue;
            }
            let o = &mut out[(by * w2 + bx) * 4..][..4];
            for c in 0..3 {
                o[c] = posterize((sum[c] as f32 / opaque as f32).round() as u8, levels);
            }
            o[3] = 255;
        }
    }
    let mut h2 = h2;
    while h2 > 1 && out[(h2 - 1) * w2 * 4..h2 * w2 * 4].chunks_exact(4).all(|p| p[3] == 0) {
        h2 -= 1;
        out.truncate(h2 * w2 * 4);
    }
    (out, w2, h2)
}

/// Rounds a channel to `levels` evenly spaced values (0 or 1 = unchanged).
pub fn posterize(c: u8, levels: u32) -> u8 {
    if levels < 2 {
        return c;
    }
    let n = (levels - 1) as f32;
    ((f32::from(c) / 255.0 * n).round() / n * 255.0).round() as u8
}

/// Per-pixel thresholds for a `w`×`h` sprite (row-major).
pub fn dissolve_thresholds(w: usize, h: usize, seed: u32) -> Vec<f32> {
    (0..h).flat_map(|y| (0..w).map(move |x| threshold(Style::Dissolve, x, y, w, h, 1.0, seed).unwrap_or(0.0))).collect()
}

/// Zeroes the alpha of every covered pixel of `rgba` at progress `t`;
/// returns how many opaque pixels remain.
pub fn dissolve_alpha(rgba: &mut [u8], thresholds: &[f32], t: f32) -> usize {
    let mut left = 0;
    for (px, &th) in rgba.chunks_exact_mut(4).zip(thresholds) {
        if covered(th, t, false) {
            px[3] = 0;
        } else if px[3] > 0 {
            left += 1;
        }
    }
    left
}

/// The flattened silhouette on the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct ShadowStyle {
    /// Shadow height as a share of the sprite's height.
    pub squash: f32,
    /// Sideways lean of the far edge, per pixel of shadow height.
    pub skew: f32,
    pub alpha: f32,
}

impl Default for ShadowStyle {
    fn default() -> Self {
        Self { squash: 0.3, skew: 0.8, alpha: 1.0 }
    }
}

/// Shadow quad corners (top-left, top-right, bottom-right, bottom-left) for a
/// sprite `size` (already scaled) standing at `feet`. The top edge is the feet;
/// the far edge is `squash·h` below, shifted `skew·squash·h` sideways. The
/// texture is mirrored vertically (the feet row touches the feet).
pub fn shadow_corners(feet: Vec2, size: Vec2, style: &ShadowStyle) -> [Vec2; 4] {
    let half = size.x / 2.0;
    let depth = style.squash * size.y;
    let lean = style.skew * depth;
    [
        vec2(feet.x - half, feet.y),
        vec2(feet.x + half, feet.y),
        vec2(feet.x + half + lean, feet.y + depth),
        vec2(feet.x - half + lean, feet.y + depth),
    ]
}

pub fn draw_shadow(sprite: &Sprite, feet: Vec2, style: &ShadowStyle, fade: f32) {
    let c = shadow_corners(feet, sprite.screen_size(), style);
    let color = Color::new(0.0, 0.0, 0.0, (style.alpha * fade).clamp(0.0, 1.0));
    // uv v = 1 is the sprite's bottom (feet) row; v = 0 its top, laid farthest.
    let uv = [vec2(0.0, 1.0), vec2(1.0, 1.0), vec2(1.0, 0.0), vec2(0.0, 0.0)];
    let vertices = c.iter().zip(uv).map(|(p, t)| Vertex::new(p.x, p.y, 0.0, t.x, t.y, color)).collect();
    draw_mesh(&Mesh { vertices, indices: vec![0, 1, 2, 0, 2, 3], texture: Some(sprite.texture.clone()) });
}

/// A per-row warp: the battle backgrounds' levers.
#[derive(Debug, Clone, PartialEq)]
pub struct Warp {
    pub distortion: Distortion,
    /// Sine amplitude in screen pixels.
    pub amplitude: f32,
    /// Radians per screen row.
    pub frequency: f32,
    /// Radians per second.
    pub speed: f32,
    /// Vertical only: source rows per output row.
    pub compression: f32,
}

impl Warp {
    /// The wave at time `t`, amplitude scaled by `strength`, in the rows of a
    /// sprite drawn `pixel` screen pixels per sprite pixel (so rows shift by
    /// whole sprite pixels).
    pub fn wave(&self, t: f32, strength: f32, pixel: f32) -> Wave {
        Wave::new(self.amplitude * strength / pixel, self.frequency * pixel, self.compression, self.speed * t)
    }
}

/// Draws the sprite with its feet at `feet`, shifted `dx`, warped per row
/// (a wave from `Warp::wave`). Rows whose source falls outside the sprite are
/// skipped. A silhouette is drawn solid black.
pub fn draw_sprite(sprite: &Sprite, feet: Vec2, dx: f32, warp: Option<(Distortion, Wave)>) {
    let (size, scale) = (sprite.size(), sprite.pixel());
    let tint = if sprite.look.silhouette { BLACK } else { WHITE };
    let top_left = vec2(feet.x - size.x * scale / 2.0 + dx, feet.y - size.y * scale);
    match warp {
        None | Some((Distortion::None, _)) => {
            draw_texture_ex(&sprite.texture, top_left.x.round(), top_left.y.round(), tint, DrawTextureParams {
                dest_size: Some(size * scale),
                ..Default::default()
            });
        }
        Some((distortion, wave)) => {
            for y in 0..size.y as usize {
                let (shift, src) = wave.line(distortion, y);
                if src < 0 || src as f32 >= size.y {
                    continue;
                }
                draw_texture_ex(
                    &sprite.texture,
                    (top_left.x + shift as f32 * scale).round(),
                    (top_left.y + y as f32 * scale).round(),
                    tint,
                    DrawTextureParams {
                        source: Some(Rect::new(0.0, src as f32, size.x, 1.0)),
                        dest_size: Some(vec2(size.x * scale, scale.max(1.0))),
                        ..Default::default()
                    },
                );
            }
        }
    }
}

/// The hit: a very fast side-to-side shake plus a short warp burst.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    /// Shake distance in screen pixels.
    pub shake: f32,
    /// Side changes per second ÷ 2 (30 = a new side every 1/60 s).
    pub hz: f32,
    pub duration: f32,
    pub burst: Warp,
}

impl Default for Hit {
    fn default() -> Self {
        Self {
            // Slower and more pronounced (T031): wider, a side change every 0.05 s, longer.
            shake: 12.0,
            hz: 10.0,
            duration: 0.7,
            burst: Warp { distortion: Distortion::Interlaced, amplitude: 10.0, frequency: 0.5, speed: 20.0, compression: 1.0 },
        }
    }
}

/// Shake offset `t` seconds into a hit: ±shake, flipping every 1/(2·hz) s,
/// fading linearly to 0 over the duration; 0 outside it.
pub fn shake_offset(hit: &Hit, t: f32) -> f32 {
    if t < 0.0 || t >= hit.duration || hit.duration <= 0.0 {
        return 0.0;
    }
    let side = if ((t * 2.0 * hit.hz).floor() as i64) % 2 == 0 { 1.0 } else { -1.0 };
    hit.shake * side * (1.0 - t / hit.duration)
}

/// How strong the hit's warp burst is `t` seconds in: 1 → 0 over the duration.
pub fn burst_strength(hit: &Hit, t: f32) -> f32 {
    if t < 0.0 || t >= hit.duration || hit.duration <= 0.0 { 0.0 } else { 1.0 - t / hit.duration }
}

/// Defeat: the sprite warps harder and harder while it dissolves away.
#[derive(Debug, Clone, PartialEq)]
pub struct Death {
    pub duration: f32,
    pub warp: Warp,
}

impl Default for Death {
    fn default() -> Self {
        Self {
            duration: 1.2,
            warp: Warp { distortion: Distortion::Horizontal, amplitude: 24.0, frequency: 0.25, speed: 25.0, compression: 1.0 },
        }
    }
}

/// Progress `t` seconds into a death, 0..1.
pub fn death_progress(death: &Death, t: f32) -> f32 {
    if death.duration <= 0.0 { 1.0 } else { (t / death.duration).clamp(0.0, 1.0) }
}

/// Idle sway: a gentle warp always on (off when its amplitude is 0).
pub fn idle_default() -> Warp {
    Warp { distortion: Distortion::Horizontal, amplitude: 0.0, frequency: 0.12, speed: 2.0, compression: 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shake_flips_every_frame_at_30_hz_and_fades() {
        let hit = Hit { hz: 30.0, duration: 0.35, ..Hit::default() };
        let at = |frame: usize| shake_offset(&hit, frame as f32 / 60.0 + 1e-4);
        assert!(at(0) > 0.0 && at(1) < 0.0 && at(2) > 0.0);
        assert!(at(0).abs() > at(10).abs());
        assert_eq!(shake_offset(&hit, hit.duration), 0.0);
        assert_eq!(shake_offset(&hit, -0.1), 0.0);
        // The default (10 Hz) holds each side for 3 frames.
        let slow = Hit::default();
        let side = |frame: usize| shake_offset(&slow, frame as f32 / 60.0 + 1e-4).signum();
        assert_eq!([side(0), side(2), side(3), side(5), side(6)], [1.0, 1.0, -1.0, -1.0, 1.0]);
    }

    #[test]
    fn dissolve_runs_from_whole_to_gone() {
        let (w, h) = (16, 12);
        let th = dissolve_thresholds(w, h, 7);
        let mut img = vec![255u8; w * h * 4];
        assert_eq!(dissolve_alpha(&mut img.clone(), &th, 0.0), w * h);
        let half = dissolve_alpha(&mut img.clone(), &th, 0.5);
        assert!(half > w * h / 4 && half < w * h * 3 / 4, "{half}");
        assert_eq!(dissolve_alpha(&mut img, &th, 1.0), 0);
    }

    #[test]
    fn shadow_starts_at_the_feet_and_leans() {
        let s = ShadowStyle { squash: 0.25, skew: 1.0, alpha: 0.5 };
        let c = shadow_corners(vec2(100.0, 300.0), vec2(40.0, 80.0), &s);
        assert_eq!(c[0], vec2(80.0, 300.0));
        assert_eq!(c[1], vec2(120.0, 300.0));
        assert_eq!(c[2], vec2(140.0, 320.0));
        assert_eq!(c[3], vec2(100.0, 320.0));
    }

    #[test]
    fn pixelate_averages_blocks_from_the_bottom() {
        // 3 wide, 3 tall, k 2: blocks line up from the bottom row, so the top
        // block row covers source row 0 only (one padding row above).
        let px = |r: u8, a: u8| [r, 0, 0, a];
        let rows = [[px(10, 255), px(20, 255), px(0, 0)], [px(30, 255), px(50, 255), px(90, 255)], [px(70, 255), px(0, 0), px(0, 0)]];
        let bytes: Vec<u8> = rows.iter().flatten().flatten().copied().collect();
        let (out, w, h) = pixelate(&bytes, 3, 3, 2, 0);
        assert_eq!((w, h), (2, 2));
        assert_eq!(&out[0..4], &[15, 0, 0, 255]); // (10 + 20) / 2
        assert_eq!(out[7], 0); // top-right: 0 of 1 opaque
        assert_eq!(&out[8..12], &[50, 0, 0, 255]); // 30, 50, 70: 3 of 4 opaque
        assert_eq!(&out[12..16], &[90, 0, 0, 255]); // 1 of 2 opaque: half counts
    }

    #[test]
    fn posterize_rounds_to_levels() {
        assert_eq!((posterize(100, 0), posterize(100, 2), posterize(200, 2), posterize(100, 3)), (100, 0, 255, 128));
    }

    #[test]
    fn death_progress_clamps() {
        let d = Death::default();
        assert_eq!((death_progress(&d, -1.0), death_progress(&d, 0.6), death_progress(&d, 9.0)), (0.0, 0.5, 1.0));
    }
}

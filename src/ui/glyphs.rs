//! Drawing text with some letters flipped upside down or mirrored.

use std::sync::OnceLock;

use macroquad::prelude::*;

/// The game font's file. It is also macroquad's built-in default font, so
/// `get_default_font()` draws exactly these glyphs.
pub const FONT_BYTES: &[u8] = include_bytes!("../../assets/fonts/ProggyClean.ttf");

/// Glyph metrics (ink bounds) of the game font, loaded once.
fn metrics_font() -> &'static fontdue::Font {
    static FONT: OnceLock<fontdue::Font> = OnceLock::new();
    FONT.get_or_init(|| fontdue::Font::from_bytes(FONT_BYTES, fontdue::FontSettings::default()).expect("bundled font"))
}

/// Left bearing and ink width of `c` at `size`, in game units. Matches how
/// macroquad rasterizes: at `ceil(size × dpi)` pixels, then scaled back by `dpi`.
fn ink(c: char, size: u16, dpi: f32) -> (f32, f32) {
    let px = (f32::from(size) * dpi).ceil();
    let m = metrics_font().metrics(c, px);
    (m.xmin as f32 / dpi, m.width as f32 / dpi)
}

/// Where to put a transformed glyph's origin so its ink lands exactly where
/// the plain glyph's ink would be (`pen + bearing .. pen + bearing + width`).
/// Mirroring or rotating 180° draws the ink leftward from the origin, starting
/// `bearing` before it, so the origin goes at the ink's far side plus one
/// bearing. This one rule keeps spacing identical to plain text (ticket T009).
pub fn transformed_origin_x(pen: f32, bearing: f32, ink_width: f32) -> f32 {
    pen + 2.0 * bearing + ink_width
}

/// Letters drawn upside down by `draw_flipped_text`. Case-sensitive.
const FLIPPED: &str = "ijklcvHTFJLCVA";

/// Letters mirrored left-to-right by `draw_flipped_text`. Case-sensitive.
/// Takes priority over `FLIPPED`; the two lists share no letters.
const MIRRORED: &str = "NSZXIOzxoanteyrfDmWwGEQPBuRK";

/// How `draw_flipped_text` changes a character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transform {
    /// Mirrored left-to-right.
    Mirror,
    /// Rotated 180°.
    Flip,
}

/// The transform applied to `c`, if any. `MIRRORED` wins over `FLIPPED`.
pub fn transform_of(c: char) -> Option<Transform> {
    if MIRRORED.contains(c) {
        Some(Transform::Mirror)
    } else if FLIPPED.contains(c) {
        Some(Transform::Flip)
    } else {
        None
    }
}

/// Width, height and baseline offset of `text` in `font` at `size`.
pub fn measure(text: &str, font: &Font, size: u16) -> TextDimensions {
    measure_text(text, Some(font), size, 1.0)
}

/// `draw_flipped_text`, heavier when `bold`: drawn twice, 1 px apart (the
/// same advance, so measurements don't change).
pub fn draw_text_weight(text: &str, x: f32, y: f32, font: &Font, size: u16, color: Color, bold: bool) {
    draw_flipped_text(text, x, y, font, size, color);
    if bold {
        draw_flipped_text(text, x + 1.0, y, font, size, color);
    }
}

/// Draws `text` with its baseline-left at (x, y), mirroring the letters in `MIRRORED`
/// and rotating the letters in `FLIPPED` 180° in place. Lowercase letters flip around
/// the middle of the x-height and capitals around the middle of the cap height, so
/// they stay on the line. Horizontally, a transformed letter's ink stays where
/// the plain letter's ink would be (`transformed_origin_x`), so spacing never changes.
pub fn draw_flipped_text(text: &str, x: f32, y: f32, font: &Font, size: u16, color: Color) {
    let x_height = measure("x", font, size).offset_y;
    let cap_height = measure("H", font, size).offset_y;

    let dpi = macroquad::miniquad::window::dpi_scale();
    let mut pen = x;
    let mut buf = [0u8; 4];
    for c in text.chars() {
        let s = c.encode_utf8(&mut buf);
        let advance = measure(s, font, size).width;

        // A negative x-scale drawn from the right edge mirrors the glyph left-to-right;
        // rotating by PI around (ox, oy) turns it upside down in place.
        let transform = transform_of(c);
        let far_side = || {
            let (bearing, width) = ink(c, size, dpi);
            transformed_origin_x(pen, bearing, width)
        };
        let (ox, oy, rotation, font_scale_aspect) = match transform {
            Some(Transform::Mirror) => (far_side(), y, 0.0, -1.0),
            Some(Transform::Flip) => {
                let h = if c.is_uppercase() { cap_height } else { x_height };
                (far_side(), y - h, std::f32::consts::PI, 1.0)
            }
            None => (pen, y, 0.0, 1.0),
        };

        draw_text_ex(s, ox, oy, TextParams {
            font: Some(font),
            font_size: size,
            color,
            rotation,
            font_scale_aspect,
            ..Default::default()
        });
        pen += advance;
    }
}

#[cfg(test)]
mod tests {
    use super::{metrics_font, transform_of, transformed_origin_x, Transform, FLIPPED, MIRRORED};

    /// Mirroring draws ink leftward from the origin, starting `bearing` before
    /// it: ink = [origin − bearing − width, origin − bearing]. With the T009
    /// origin, that equals the plain ink [pen + bearing, pen + bearing + width].
    #[test]
    fn transformed_ink_stays_in_place() {
        for (pen, bearing, width) in [(0.0, 3.0, 18.0), (42.0, 3.0, 18.0), (10.0, 6.0, 6.0), (5.0, 0.0, 21.0)] {
            let o = transformed_origin_x(pen, bearing, width);
            assert_eq!((o - bearing - width, o - bearing), (pen + bearing, pen + bearing + width));
        }
    }

    /// The bug behind T009: ProggyClean letters are off-center in their cell
    /// (3 px left, 0 px right at size 48), so mirroring in the cell moved ink.
    #[test]
    fn game_font_letters_are_off_center() {
        let m = metrics_font().metrics('N', 48.0);
        assert_eq!((m.xmin, m.width, m.advance_width), (3, 18, 21.0));
    }

    #[test]
    fn lists_share_no_letters() {
        for c in FLIPPED.chars() {
            assert!(!MIRRORED.contains(c), "{c:?} is in both lists");
        }
    }

    #[test]
    fn transforms_are_case_sensitive_and_mirror_wins() {
        assert_eq!(transform_of('N'), Some(Transform::Mirror));
        assert_eq!(transform_of('n'), Some(Transform::Mirror));
        assert_eq!(transform_of('H'), Some(Transform::Flip));
        assert_eq!(transform_of('h'), None);
        assert_eq!(transform_of('b'), None);
        assert_eq!(transform_of(' '), None);
    }
}


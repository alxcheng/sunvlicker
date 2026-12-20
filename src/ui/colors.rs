//! The game's shared colors. Spec: docs/spec/colors.md.

use macroquad::prelude::Color;

/// The game's white (T021): a pale blue off-white, e2eef8. Use it wherever
/// something is "white"; pure white is only for neutral texture tints.
pub const OFF_WHITE_HEX: u32 = 0xe2eef8;
pub const OFF_WHITE: Color = Color { r: 0xe2 as f32 / 255.0, g: 0xee as f32 / 255.0, b: 0xf8 as f32 / 255.0, a: 1.0 };

/// Damage numbers: an off red, c8443c (T040).
pub const DAMAGE_RED_HEX: u32 = 0xc8443c;
pub const DAMAGE_RED: Color = hex(DAMAGE_RED_HEX);
/// Healing numbers: a bright green, 3cff64 (T040).
pub const HEAL_GREEN_HEX: u32 = 0x3cff64;
pub const HEAL_GREEN: Color = hex(HEAL_GREEN_HEX);

/// Attack bar: the red sliver (2×), e02c2c.
pub const TIMING_RED_HEX: u32 = 0xe02c2c;
pub const TIMING_RED: Color = hex(TIMING_RED_HEX);
/// Attack bar: the orange zone (1× down to 0.5×), f0902c.
pub const TIMING_ORANGE_HEX: u32 = 0xf0902c;
pub const TIMING_ORANGE: Color = hex(TIMING_ORANGE_HEX);

/// An opaque color from 0xRRGGBB.
pub const fn hex(h: u32) -> Color {
    Color { r: ((h >> 16) & 0xff) as f32 / 255.0, g: ((h >> 8) & 0xff) as f32 / 255.0, b: (h & 0xff) as f32 / 255.0, a: 1.0 }
}

/// `color` at alpha `a`.
pub const fn with_alpha(color: Color, a: f32) -> Color {
    Color { r: color.r, g: color.g, b: color.b, a }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_white_matches_its_hex() {
        let h = OFF_WHITE_HEX;
        let byte = |c: f32| (c * 255.0).round() as u32;
        assert_eq!((byte(OFF_WHITE.r) << 16) | (byte(OFF_WHITE.g) << 8) | byte(OFF_WHITE.b), h);
        let back = |c: Color| (byte(c.r) << 16) | (byte(c.g) << 8) | byte(c.b);
        assert_eq!(back(DAMAGE_RED), DAMAGE_RED_HEX);
        assert_eq!(back(HEAL_GREEN), HEAL_GREEN_HEX);
    }
}

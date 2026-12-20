//! Impact effects: bdragon1727's "Free Effect Bullet Impact Explosion
//! 32x32", cut by tools/cut_fx.py into one strip per animation (4 frames,
//! each 32 px wide), white with hard alpha. They are drawn tinted one opaque
//! color. Credits: CREDITS.md. Spec: docs/spec/effects.md.

/// Frame width of every strip.
pub const IMPACT_FRAME_W: f32 = 32.0;

/// Played on the enemy when an attack lands: a spike that bursts and opens
/// to a ring (T038; was 43). In battle at 12 fps, scale 3.
pub const HIT_IMPACT: usize = 42;

pub const IMPACTS: [&[u8]; 47] = [
    include_bytes!("../../assets/fx/impact/00.png"),
    include_bytes!("../../assets/fx/impact/01.png"),
    include_bytes!("../../assets/fx/impact/02.png"),
    include_bytes!("../../assets/fx/impact/03.png"),
    include_bytes!("../../assets/fx/impact/04.png"),
    include_bytes!("../../assets/fx/impact/05.png"),
    include_bytes!("../../assets/fx/impact/06.png"),
    include_bytes!("../../assets/fx/impact/07.png"),
    include_bytes!("../../assets/fx/impact/08.png"),
    include_bytes!("../../assets/fx/impact/09.png"),
    include_bytes!("../../assets/fx/impact/10.png"),
    include_bytes!("../../assets/fx/impact/11.png"),
    include_bytes!("../../assets/fx/impact/12.png"),
    include_bytes!("../../assets/fx/impact/13.png"),
    include_bytes!("../../assets/fx/impact/14.png"),
    include_bytes!("../../assets/fx/impact/15.png"),
    include_bytes!("../../assets/fx/impact/16.png"),
    include_bytes!("../../assets/fx/impact/17.png"),
    include_bytes!("../../assets/fx/impact/18.png"),
    include_bytes!("../../assets/fx/impact/19.png"),
    include_bytes!("../../assets/fx/impact/20.png"),
    include_bytes!("../../assets/fx/impact/21.png"),
    include_bytes!("../../assets/fx/impact/22.png"),
    include_bytes!("../../assets/fx/impact/23.png"),
    include_bytes!("../../assets/fx/impact/24.png"),
    include_bytes!("../../assets/fx/impact/25.png"),
    include_bytes!("../../assets/fx/impact/26.png"),
    include_bytes!("../../assets/fx/impact/27.png"),
    include_bytes!("../../assets/fx/impact/28.png"),
    include_bytes!("../../assets/fx/impact/29.png"),
    include_bytes!("../../assets/fx/impact/30.png"),
    include_bytes!("../../assets/fx/impact/31.png"),
    include_bytes!("../../assets/fx/impact/32.png"),
    include_bytes!("../../assets/fx/impact/33.png"),
    include_bytes!("../../assets/fx/impact/34.png"),
    include_bytes!("../../assets/fx/impact/35.png"),
    include_bytes!("../../assets/fx/impact/36.png"),
    include_bytes!("../../assets/fx/impact/37.png"),
    include_bytes!("../../assets/fx/impact/38.png"),
    include_bytes!("../../assets/fx/impact/39.png"),
    include_bytes!("../../assets/fx/impact/40.png"),
    include_bytes!("../../assets/fx/impact/41.png"),
    include_bytes!("../../assets/fx/impact/42.png"),
    include_bytes!("../../assets/fx/impact/43.png"),
    include_bytes!("../../assets/fx/impact/44.png"),
    include_bytes!("../../assets/fx/impact/45.png"),
    include_bytes!("../../assets/fx/impact/46.png"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::{Image, ImageFormat};

    /// White, hard alpha, 4 frames of 32 px, rows of 32 px.
    #[test]
    fn impacts_are_white_strips() {
        for (i, png) in IMPACTS.iter().enumerate() {
            let img = Image::from_file_with_format(png, Some(ImageFormat::Png)).unwrap();
            assert_eq!(img.width, 128, "{i}");
            assert!(img.height % 32 == 0, "{i}");
            for px in img.bytes.chunks_exact(4) {
                assert!(px[3] == 0 || px[..] == [255, 255, 255, 255], "{i}: {px:?}");
            }
        }
    }
}

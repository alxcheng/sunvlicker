//! Stand-in enemy art: figures cut out of old paintings and prints by
//! tools/cutout_sprites.py (spec docs/spec/sprites.md; sources in CREDITS.md).
//! Each PNG is drawn one PNG pixel per screen pixel before pixelation.

pub struct EnemyArt {
    pub name: &'static str,
    pub png: &'static [u8],
}

pub const STAND_INS: &[EnemyArt] = &[
    EnemyArt { name: "Ogre", png: include_bytes!("../../assets/enemies/ogre.png") },
    EnemyArt { name: "Tiger", png: include_bytes!("../../assets/enemies/tiger.png") },
    EnemyArt { name: "Leonard", png: include_bytes!("../../assets/enemies/leonard.png") },
    EnemyArt { name: "Death", png: include_bytes!("../../assets/enemies/death.png") },
    EnemyArt { name: "Dragon", png: include_bytes!("../../assets/enemies/dragon.png") },
    EnemyArt { name: "Gashadokuro", png: include_bytes!("../../assets/enemies/gashadokuro.png") },
];

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::{Image, ImageFormat};

    /// Every cut-out: hard (0/255) alpha, fits above the floor, feet on the bottom row.
    #[test]
    fn stand_ins_are_clean_cutouts() {
        for art in STAND_INS {
            let img = Image::from_file_with_format(art.png, Some(ImageFormat::Png)).expect(art.name);
            let (w, h) = (img.width as usize, img.height as usize);
            assert!(h <= 320, "{}: {h} px tall", art.name);
            assert!(img.bytes.chunks_exact(4).all(|p| p[3] == 0 || p[3] == 255), "{}: soft alpha", art.name);
            let bottom = &img.bytes[(h - 1) * w * 4..];
            assert!(bottom.chunks_exact(4).any(|p| p[3] == 255), "{}: feet not on the bottom row", art.name);
        }
    }
}

//! Every credit for things the game uses that we didn't make. Keep this and
//! `CREDITS.md` in step: add an entry here the moment an asset arrives.
//! Spec: docs/spec/credits.md.

/// One credited work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Credit {
    /// What it is in the game ("Music", "Font").
    pub role: &'static str,
    pub title: &'static str,
    pub author: &'static str,
    /// Short license name, as shown in the game.
    pub license: &'static str,
    /// Where it came from, without "https://".
    pub source: &'static str,
    /// The file(s) in `assets/`.
    pub file: &'static str,
}

pub const CREDITS: &[Credit] = &[
    Credit {
        role: "Music",
        title: "ambient",
        author: "Treethletress999",
        license: "CC BY 4.0",
        source: "freesound.org/s/683404",
        file: "assets/music/ambient_piano_by_treethletress999.mp3 (original), .wav (converted, played)",
    },
    Credit {
        role: "Battle music",
        title: "136 BPM Industrial Ambient Loop #13985",
        author: "looplicator",
        license: "CC BY 4.0",
        source: "freesound.org/s/808988",
        file: "assets/music/industrial_ambient_loop_136bpm_by_looplicator.wav",
    },
    Credit {
        role: "Ambience",
        title: "ambient01_office",
        author: "AniCator",
        license: "CC BY 4.0",
        source: "freesound.org/s/25450",
        file: "assets/music/office_room_tone_loop_by_anicator.wav",
    },
    Credit {
        role: "Effects",
        title: "Free Effect Bullet Impact Explosion 32x32",
        author: "bdragon1727",
        license: "Free for non-commercial use; commercial use needs a contribution",
        source: "bdragon1727.itch.io/free-effect-bullet-impact-explosion-32x32",
        file: "assets/fx/impact/",
    },
    Credit {
        role: "Enemy art",
        title: "Takiyasha the Witch and the Skeleton Spectre (c. 1844)",
        author: "Utagawa Kuniyoshi",
        license: "Public domain",
        source: "woodblock triptych; copy supplied by the developer",
        file: "assets/enemies/gashadokuro.png",
    },
    Credit {
        role: "Enemy art",
        title: "Leonard, Dictionnaire Infernal (1863)",
        author: "Louis Le Breton (drawing), Jarrault (engraving)",
        license: "Public domain",
        source: "Collin de Plancy, Dictionnaire Infernal (1863); copy supplied by the developer",
        file: "assets/enemies/leonard.png",
    },
    Credit {
        role: "Enemy art",
        title: "Death miniature, illuminated manuscript",
        author: "Unknown illuminator",
        license: "Unconfirmed (likely public domain)",
        source: "to be confirmed",
        file: "assets/enemies/death.png",
    },
    Credit {
        role: "Enemy art",
        title: "Blue oni painting",
        author: "Unknown artist",
        license: "Unconfirmed",
        source: "to be confirmed",
        file: "assets/enemies/ogre.png",
    },
    Credit {
        role: "Enemy art",
        title: "Black tiger painting",
        author: "Unknown artist",
        license: "Unconfirmed",
        source: "to be confirmed",
        file: "assets/enemies/tiger.png",
    },
    Credit {
        role: "Enemy art",
        title: "Chinese dragon print",
        author: "Unknown artist",
        license: "Unconfirmed",
        source: "to be confirmed",
        file: "assets/enemies/dragon.png",
    },
    Credit {
        role: "Map art",
        title: "Horror House Tileset",
        author: "Asset Bakery",
        license: "Free; modified versions marked as modified",
        source: "assetbakery.itch.io/horror-house-tileset",
        file: "assets/tiles/horror_house.png, horror_house_pentagram.png",
    },
    Credit {
        role: "Walker",
        title: "Character Templates Pack 4.1 (original character template)",
        author: "Eris Esra",
        license: "Free in games; credit appreciated",
        source: "erisesra.itch.io/character-templates-pack",
        file: "assets/tiles/walker_walk.png, walker_idle.png",
    },
    Credit {
        role: "Map art",
        title: "GameBoy Assets and Sprites v1.2",
        author: "MaterialFuture",
        license: "Free to use",
        source: "materialfuture.itch.io/gameboy-assets",
        file: "assets/tiles/gb_outdoor.png, gb_*.png",
    },
    Credit {
        role: "Map art",
        title: "16x16 Outdoors Tileset",
        author: "Alex's Assets",
        license: "CC0",
        source: "alexs-assets.itch.io/16x16-outdoors-tileset",
        file: "assets/tiles/outdoors.png",
    },
    Credit {
        role: "Map art",
        title: "Azul",
        author: "Adam Saltsman",
        license: "Public domain",
        source: "adamatomic.itch.io/azul",
        file: "assets/tiles/azul_tiles.png",
    },
    Credit {
        role: "Map art",
        title: "GB Studio 7-11 Tileset",
        author: "Reakain",
        license: "Free, may modify; no redistribution",
        source: "reakain.itch.io/gb-studio-7-11-tileset",
        file: "assets/tiles/store.png",
    },
    Credit {
        role: "Font",
        title: "ProggyClean",
        author: "Tristan Grimmer",
        license: "MIT",
        source: "github.com/bluescan/proggyfonts",
        file: "assets/fonts/ProggyClean.ttf",
    },
];

/// The lines a credits screen shows: per credit, its role, then
/// "title by author", then "license  source", with a blank line between.
pub fn lines() -> Vec<String> {
    let mut out = Vec::new();
    for (i, c) in CREDITS.iter().enumerate() {
        if i > 0 {
            out.push(String::new());
        }
        out.push(c.role.to_owned());
        out.push(format!("{} by {}", c.title, c.author));
        out.push(format!("{}  {}", c.license, c.source));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_credit_is_complete_and_listed_in_credits_md() {
        let md = include_str!("../../CREDITS.md");
        for c in CREDITS {
            for field in [c.role, c.title, c.author, c.license, c.source, c.file] {
                assert!(!field.trim().is_empty(), "{c:?}");
            }
            assert!(md.contains(c.author) && md.contains(c.source), "{} missing from CREDITS.md", c.title);
        }
        assert_eq!(lines().len(), CREDITS.len() * 4 - 1);
    }
}

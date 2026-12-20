//! Template battle backgrounds for the `battle_bg` scene (test content).
//! The tone is odd and slightly unsettling: EarthBound's warped backgrounds
//! (and Giygas), colors inspired by Yume Nikki (colors only), optical illusions, and motifs and
//! palettes from Korean, Chinese, Andean, Mesoamerican and Navajo art.

use macroquad::prelude::vec2;

use crate::ui::backdrop::{BackdropParams, Blend, CycleMode, Distortion, Layer, Palette, Pattern, Repeat};

pub struct Preset {
    pub name: &'static str,
    pub hint: &'static str,
    pub params: BackdropParams,
}

fn one(layer: Layer) -> BackdropParams {
    BackdropParams { layers: vec![layer] }
}

/// Two layers added together at 55% each.
fn two(a: Layer, b: Layer) -> BackdropParams {
    BackdropParams { layers: vec![Layer { opacity: 0.55, ..a }, Layer { opacity: 0.55, ..b }] }
}

/// `top` drawn over `bottom`, palette color 0 of `top` see-through.
fn over(bottom: Layer, top: Layer) -> BackdropParams {
    BackdropParams { layers: vec![bottom, Layer { blend: Blend::Over, ..top }] }
}

pub fn presets() -> Vec<Preset> {
    let d = Layer::default();
    vec![
        // Your final picks (all caps), exactly as saved from your tickets.
        Preset {
            name: "WORMS",
            hint: "Your pick (T014): outlined neon zigzags, mirrored, drifting diagonally with a sideways wave.",
            params: one(Layer {
                pattern: Pattern::Zigzag,
                tile: 100,
                repeat: Repeat::Mirror,
                outline: true,
                palette: Palette::NeonLine,
                cycle_speed: 4.0,
                cycle_range: (1, 5),
                scroll: vec2(26.450592, 19.609375),
                distortion: Distortion::Horizontal,
                amplitude: 12.597129,
                frequency: 0.3,
                speed: 3.0,
                opacity: 0.7105856,
                ..d.clone()
            }),
        },
        Preset {
            name: "MINDWELTS",
            hint: "Your pick (T015): two ring layers drifting apart into moiré. Works with almost any colors.",
            params: two(
                Layer { pattern: Pattern::Rings, tile: 25, palette: Palette::Sickroom, scroll: vec2(5.0, 0.0), ..d.clone() },
                Layer { pattern: Pattern::Rings, tile: 20, palette: Palette::Porcelain, scroll: vec2(-5.0, 3.0), ..d.clone() },
            ),
        },
        Preset {
            name: "Giygas",
            hint: "Red spiral, interlaced and growing, over slow rings. You cannot grasp its true form.",
            params: two(
                Layer {
                    pattern: Pattern::Spiral,
                    tile: 100,
                    palette: Palette::Blood,
                    cycle_speed: 10.0,
                    cycle_mode: CycleMode::PingPong,
                    distortion: Distortion::Interlaced,
                    amplitude: 6.0,
                    frequency: 0.06,
                    speed: 2.2,
                    amplitude_accel: 4.0,
                    effect_period: 6.0,
                    ..d.clone()
                },
                Layer {
                    pattern: Pattern::Rings,
                    tile: 50,
                    palette: Palette::Blood,
                    cycle_speed: 4.0,
                    scroll: vec2(0.0, -8.0),
                    distortion: Distortion::Horizontal,
                    amplitude: 18.0,
                    frequency: 0.025,
                    speed: -1.3,
                    ..d.clone()
                },
            ),
        },
        Preset {
            name: "Neon dream",
            hint: "Neon lines on black (Yume Nikki-inspired colors): outlined rosettes with a shimmer.",
            params: one(Layer {
                pattern: Pattern::Rosette,
                tile: 100,
                repeat: Repeat::Mirror,
                outline: true,
                palette: Palette::NeonLine,
                cycle_speed: 4.0,
                cycle_range: (1, 5),
                scroll: vec2(6.0, 0.0),
                distortion: Distortion::Interlaced,
                amplitude: 2.0,
                frequency: 0.3,
                speed: 3.0,
                ..d.clone()
            }),
        },
        Preset {
            name: "Watching",
            hint: "Oval rings with dark centers. Almost eyes. Drifting very slowly.",
            params: one(Layer {
                pattern: Pattern::Eye,
                tile: 50,
                repeat: Repeat::HalfDrop,
                palette: Palette::Ochre,
                cycle_speed: 1.5,
                cycle_mode: CycleMode::PingPong,
                scroll: vec2(-4.0, 2.0),
                distortion: Distortion::Horizontal,
                amplitude: 3.0,
                frequency: 0.02,
                speed: 0.8,
                ..d.clone()
            }),
        },
        Preset {
            name: "Lava field",
            hint: "Orange and gold dots on a vermilion field, rippling upward.",
            params: one(Layer {
                pattern: Pattern::Speckle,
                tile: 50,
                repeat: Repeat::HalfDrop,
                palette: Palette::Lava,
                cycle_speed: 2.0,
                cycle_range: (1, 2),
                scroll: vec2(0.0, -6.0),
                distortion: Distortion::Vertical,
                amplitude: 5.0,
                frequency: 0.03,
                speed: 1.0,
                ..d.clone()
            }),
        },
        Preset {
            name: "Hollow",
            hint: "Oval eyes drawn over a second layer; their dark centers are holes you see through.",
            params: over(
                Layer {
                    pattern: Pattern::Rings,
                    tile: 100,
                    palette: Palette::Blood,
                    cycle_speed: 6.0,
                    distortion: Distortion::Interlaced,
                    amplitude: 4.0,
                    frequency: 0.07,
                    speed: 2.0,
                    ..d.clone()
                },
                Layer {
                    pattern: Pattern::Eye,
                    tile: 50,
                    repeat: Repeat::HalfDrop,
                    palette: Palette::Celadon,
                    cycle_speed: 1.0,
                    cycle_range: (3, 6),
                    scroll: vec2(-6.0, 0.0),
                    distortion: Distortion::Horizontal,
                    amplitude: 3.0,
                    frequency: 0.03,
                    speed: 0.7,
                    ..d.clone()
                },
            ),
        },
        Preset {
            name: "Rotating snakes",
            hint: "Kitaoka's illusion: the rings seem to turn even though they're nearly still. Look around it.",
            params: one(Layer {
                pattern: Pattern::RotatingSnakes,
                tile: 100,
                palette: Palette::Snakes,
                distortion: Distortion::Horizontal,
                amplitude: 1.0,
                frequency: 0.02,
                speed: 0.3,
                ..d.clone()
            }),
        },
        Preset {
            name: "Café wall",
            hint: "The mortar lines are perfectly straight and parallel. A slow wave makes the tilt worse.",
            params: one(Layer {
                pattern: Pattern::CafeWall,
                tile: 50,
                palette: Palette::Porcelain,
                distortion: Distortion::Horizontal,
                amplitude: 3.0,
                frequency: 0.05,
                speed: 0.6,
                ..d.clone()
            }),
        },
        Preset {
            name: "Scintillating",
            hint: "Red grid, white crossings: dark dots flicker in the corners of your eye.",
            params: one(Layer {
                pattern: Pattern::Scintillating,
                tile: 50,
                palette: Palette::Dazzler,
                distortion: Distortion::Interlaced,
                amplitude: 1.0,
                frequency: 0.5,
                speed: 6.0,
                ..d.clone()
            }),
        },
        Preset {
            name: "Ward",
            hint: "Fraser spiral in hospital mint and meat pink: circles that insist they're a spiral.",
            params: one(Layer {
                pattern: Pattern::Fraser,
                tile: 100,
                palette: Palette::Sickroom,
                distortion: Distortion::Vertical,
                amplitude: 3.0,
                frequency: 0.03,
                speed: 0.7,
                ..d.clone()
            }),
        },
        Preset {
            name: "Floating",
            hint: "Ouchi illusion: discs of vertical bricks seem to slide loose from the horizontal ones as it scrolls.",
            params: one(Layer {
                pattern: Pattern::Ouchi,
                tile: 100,
                palette: Palette::Obangsaek,
                scroll: vec2(12.0, 6.0),
                ..d.clone()
            }),
        },
        Preset {
            name: "Eye dazzler",
            hint: "Navajo eye-dazzler diamonds: red against indigo and green, ping-ponging.",
            params: one(Layer {
                pattern: Pattern::EyeDazzler,
                tile: 50,
                palette: Palette::Dazzler,
                cycle_speed: 4.0,
                cycle_mode: CycleMode::PingPong,
                distortion: Distortion::Horizontal,
                amplitude: 6.0,
                frequency: 0.04,
                speed: 1.2,
                ..d.clone()
            }),
        },
        Preset {
            name: "Palace eaves",
            hint: "Dancheong lotus rosettes, vermilion against mineral green, gently breathing.",
            params: one(Layer {
                pattern: Pattern::Rosette,
                tile: 100,
                repeat: Repeat::Mirror,
                palette: Palette::Dancheong,
                cycle_speed: 2.0,
                cycle_range: (2, 5),
                distortion: Distortion::Vertical,
                amplitude: 4.0,
                frequency: 0.03,
                speed: 0.8,
                ..d.clone()
            }),
        },
        Preset {
            name: "Thunder",
            hint: "Chinese thunder meander in cinnabar and jade, combed by an interlaced warp.",
            params: one(Layer {
                pattern: Pattern::Meander,
                tile: 50,
                palette: Palette::Imperial,
                cycle_speed: 1.0,
                cycle_range: (1, 4),
                scroll: vec2(8.0, 0.0),
                distortion: Distortion::Interlaced,
                amplitude: 3.0,
                frequency: 0.08,
                speed: 2.0,
                ..d.clone()
            }),
        },
        Preset {
            name: "Procession",
            hint: "Stepped figures marching sideways in Andean textile reds; their bodies change color.",
            params: one(Layer {
                pattern: Pattern::Walker,
                tile: 50,
                repeat: Repeat::HalfDrop,
                palette: Palette::Paracas,
                cycle_speed: 3.0,
                cycle_range: (2, 5),
                scroll: vec2(-14.0, 0.0),
                distortion: Distortion::Horizontal,
                amplitude: 2.0,
                frequency: 0.05,
                speed: 1.0,
                ..d.clone()
            }),
        },
        Preset {
            name: "Serpent codex",
            hint: "Stepped frets in mauve and bone, squashed and stretched.",
            params: one(Layer {
                pattern: Pattern::StepFret,
                tile: 50,
                repeat: Repeat::Mirror,
                palette: Palette::Codex,
                distortion: Distortion::Vertical,
                amplitude: 8.0,
                frequency: 0.03,
                speed: 1.0,
                compression: 1.2,
                ..d.clone()
            }),
        },
        Preset {
            name: "Moiré",
            hint: "Two ring layers of different sizes drifting apart: the interference makes new shapes.",
            params: two(
                Layer { pattern: Pattern::Rings, tile: 25, palette: Palette::Porcelain, scroll: vec2(5.0, 0.0), ..d.clone() },
                Layer { pattern: Pattern::Rings, tile: 20, palette: Palette::Porcelain, scroll: vec2(-5.0, 3.0), ..d.clone() },
            ),
        },
        Preset {
            name: "Beadwork",
            hint: "Huichol-style magenta, chartreuse and turquoise diamonds with a wobble.",
            params: one(Layer {
                pattern: Pattern::Diamonds,
                tile: 25,
                repeat: Repeat::HalfDrop,
                palette: Palette::Huipil,
                cycle_speed: 5.0,
                distortion: Distortion::Interlaced,
                amplitude: 4.0,
                frequency: 0.1,
                speed: 2.0,
                ..d.clone()
            }),
        },
        Preset {
            name: "Fever",
            hint: "Two layers fighting: a squashing eye dazzler and an interlaced spiral.",
            params: two(
                Layer {
                    pattern: Pattern::EyeDazzler,
                    tile: 50,
                    palette: Palette::Fever,
                    cycle_speed: 5.0,
                    distortion: Distortion::Vertical,
                    amplitude: 10.0,
                    frequency: 0.03,
                    speed: 2.0,
                    compression: 0.9,
                    ..d.clone()
                },
                Layer {
                    pattern: Pattern::Spiral,
                    tile: 50,
                    palette: Palette::Bruise,
                    cycle_speed: 6.0,
                    distortion: Distortion::Interlaced,
                    amplitude: 10.0,
                    frequency: 0.05,
                    speed: -2.5,
                    ..d.clone()
                },
            ),
        },
        Preset {
            name: "Wrong sky",
            hint: "Pastel bands that breathe vertically. Pleasant colors, wrong motion.",
            params: one(Layer {
                pattern: Pattern::Stripes,
                tile: 50,
                palette: Palette::WrongSky,
                cycle_speed: 2.0,
                scroll: vec2(10.0, -6.0),
                distortion: Distortion::Vertical,
                amplitude: 6.0,
                frequency: 0.04,
                speed: 1.5,
                compression: 1.0,
                compression_accel: 0.04,
                effect_period: 8.0,
                ..d.clone()
            }),
        },
        Preset {
            name: "Static memory",
            hint: "Grey diamonds with a fast scanline shimmer, like a bad tape.",
            params: one(Layer {
                pattern: Pattern::Diamonds,
                tile: 25,
                palette: Palette::Static,
                cycle_speed: 3.0,
                distortion: Distortion::Interlaced,
                amplitude: 2.0,
                frequency: 0.6,
                speed: 9.0,
                ..d.clone()
            }),
        },
        Preset {
            name: "Teeth",
            hint: "Rows of chevrons swaying side to side.",
            params: one(Layer {
                pattern: Pattern::Zigzag,
                tile: 20,
                palette: Palette::Bone,
                cycle_speed: 1.0,
                scroll: vec2(0.0, 12.0),
                distortion: Distortion::Horizontal,
                amplitude: 8.0,
                frequency: 0.09,
                speed: 3.0,
                ..d.clone()
            }),
        },
        Preset {
            name: "Drown",
            hint: "Dark rings rising and stretching, slowly.",
            params: one(Layer {
                pattern: Pattern::Rings,
                tile: 100,
                palette: Palette::Deep,
                cycle_speed: 2.0,
                scroll: vec2(0.0, -10.0),
                distortion: Distortion::Vertical,
                amplitude: 12.0,
                frequency: 0.02,
                speed: 1.0,
                compression: 0.8,
                compression_accel: 0.03,
                effect_period: 10.0,
                ..d.clone()
            }),
        },
        Preset {
            name: "Bruise",
            hint: "Purple diamonds with a slow, deep sideways wave.",
            params: one(Layer {
                pattern: Pattern::Diamonds,
                tile: 50,
                palette: Palette::Bruise,
                cycle_speed: 3.0,
                cycle_mode: CycleMode::PingPong,
                distortion: Distortion::Horizontal,
                amplitude: 24.0,
                frequency: 0.015,
                speed: 0.7,
                ..d.clone()
            }),
        },
        Preset {
            name: "Still (reference)",
            hint: "No warp, only palette cycling: compare to see what the distortion adds.",
            params: one(Layer { pattern: Pattern::Stripes, tile: 50, palette: Palette::Static, cycle_speed: 3.0, ..d }),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The user's saved picks must keep their exact values.
    #[test]
    fn saved_picks_match_tickets() {
        let all = presets();
        let worms = &all.iter().find(|p| p.name == "WORMS").unwrap().params.layers[0];
        assert_eq!((worms.pattern, worms.tile, worms.repeat, worms.outline), (Pattern::Zigzag, 100, Repeat::Mirror, true));
        assert_eq!((worms.palette, worms.cycle_range, worms.blend), (Palette::NeonLine, (1, 5), Blend::Add));
        assert_eq!((worms.amplitude, worms.opacity, worms.scroll), (12.597129, 0.7105856, vec2(26.450592, 19.609375)));
        let mind = &all.iter().find(|p| p.name == "MINDWELTS").unwrap().params.layers;
        assert_eq!(mind.len(), 2);
        assert_eq!((mind[0].palette, mind[0].tile, mind[0].opacity), (Palette::Sickroom, 25, 0.55));
        assert_eq!((mind[1].palette, mind[1].tile, mind[1].scroll), (Palette::Porcelain, 20, vec2(-5.0, 3.0)));
    }
}

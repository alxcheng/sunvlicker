//! Template transitions for the `transitions` scene (test content), each
//! modelled on a classic. Tweak in the debug window and "Log as code" to keep one.

use macroquad::prelude::WHITE;

use crate::ui::transition::{Style, TransitionParams};

pub struct Preset {
    pub name: &'static str,
    pub hint: &'static str,
    pub params: TransitionParams,
}

fn preset(name: &'static str, hint: &'static str, params: TransitionParams) -> Preset {
    Preset { name, hint, params }
}

fn both(style: Style) -> TransitionParams {
    TransitionParams { out_style: style, in_style: style, ..TransitionParams::default() }
}

pub fn presets() -> Vec<Preset> {
    // Your favourites first (T010): Dissolve is the default.
    vec![
        preset(
            "Dissolve",
            "Ordered (Bayer) dither: the screen breaks into a pattern of dots.",
            TransitionParams { cell: 4.0, steps: 8, out_time: 0.6, hold_time: 0.1, in_time: 0.6, ..both(Style::Dissolve) },
        ),
        preset(
            "Dissolve (direct)",
            "The same dither, but straight from one screen into the other: no black in between.",
            TransitionParams { cell: 4.0, steps: 8, out_time: 1.0, ..both(Style::Crossdither) },
        ),
        preset(
            "Cut to black",
            "Hard cut to black, 0.5 s of nothing, hard cut back.",
            TransitionParams { out_time: 0.0, hold_time: 0.5, in_time: 0.0, steps: 1, ..both(Style::Fade) },
        ),
        preset(
            "SNES mosaic",
            "Pixelates while the two screens blend into each other, then sharpens.",
            TransitionParams { out_time: 1.0, ..both(Style::Mosaic) },
        ),
        preset(
            "Doom melt",
            "The old screen melts down in staggered columns.",
            TransitionParams { out_time: 1.2, ..both(Style::Melt) },
        ),
        preset(
            "NES fade",
            "Fade to black in 4 palette steps, like NES games (they couldn't fade smoothly).",
            TransitionParams { steps: 4, out_time: 0.4, hold_time: 0.15, in_time: 0.4, ..both(Style::Fade) },
        ),
        preset(
            "Smooth fade",
            "Modern smooth fade, for comparison with the stepped one.",
            TransitionParams { steps: 0, ..both(Style::Fade) },
        ),
        preset(
            "Iris",
            "Circle closes on the center, then opens (Mario, Looney Tunes).",
            TransitionParams { cell: 4.0, out_time: 0.7, hold_time: 0.2, in_time: 0.6, ..both(Style::Iris) },
        ),
        preset(
            "Pokémon bars",
            "Alternating bars sweep in from both sides (wild battle).",
            TransitionParams { cell: 8.0, steps: 16, out_time: 0.6, hold_time: 0.1, in_time: 0.5, ..both(Style::Bars) },
        ),
        preset(
            "Spiral",
            "Big tiles fill in a spiral from the edge (Final Fantasy, Pokémon trainer battle).",
            TransitionParams { cell: 50.0, out_time: 0.8, hold_time: 0.1, in_time: 0.4, in_style: Style::Fade, steps: 0, ..both(Style::Spiral) },
        ),
        preset(
            "Diamond",
            "Diamonds grow while sweeping across (SNES-era RPGs).",
            TransitionParams { cell: 8.0, out_time: 0.7, hold_time: 0.1, in_time: 0.7, ..both(Style::Diamond) },
        ),
        preset(
            "Blinds",
            "Venetian blinds close, then open.",
            TransitionParams { cell: 8.0, steps: 8, out_time: 0.5, hold_time: 0.1, in_time: 0.5, ..both(Style::Blinds) },
        ),
        preset(
            "Checker",
            "Half the squares, then the other half.",
            TransitionParams { cell: 25.0, steps: 8, out_time: 0.5, hold_time: 0.1, in_time: 0.5, ..both(Style::Checker) },
        ),
        preset(
            "Clock",
            "A sweep like a clock hand.",
            TransitionParams { cell: 4.0, out_time: 0.7, hold_time: 0.1, in_time: 0.7, ..both(Style::Clock) },
        ),
        preset(
            "Wipe",
            "Straight left-to-right wipe, in coarse steps.",
            TransitionParams { cell: 8.0, steps: 10, out_time: 0.4, hold_time: 0.1, in_time: 0.4, ..both(Style::Wipe) },
        ),
        preset(
            "Zelda push",
            "The new room pushes the old one off screen.",
            TransitionParams { out_time: 0.8, ..both(Style::Push) },
        ),
        preset(
            "Battle flash",
            "Three white flashes, then bars open on the battle.",
            TransitionParams {
                out_style: Style::Flash,
                in_style: Style::Bars,
                color: WHITE,
                flashes: 3,
                cell: 8.0,
                steps: 16,
                out_time: 0.6,
                hold_time: 0.1,
                in_time: 0.5,
                ..TransitionParams::default()
            },
        ),
    ]
}

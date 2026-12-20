//! The full game start. Features are added here only after passing QA on their
//! own and on their screen (docs/QA.md). Placeholder until the first screen exists.
//! All player-facing text is drawn with the glyph writing (ui::glyphs).

use macroquad::prelude::*;

use crate::engine::input::Input;
use crate::engine::screen::SIZE;
use crate::scene::Scene;
use crate::ui::colors::OFF_WHITE;
use crate::ui::glyphs::{draw_flipped_text, measure};

pub const TITLE: &str = "SUNVLICKER";

pub fn build() -> Box<dyn Scene> {
    Box::new(Game { font: get_default_font() })
}

struct Game {
    font: Font,
}

impl Scene for Game {
    fn update(&mut self, _dt: f32, _input: &Input) {}

    fn draw(&self) {
        let size = 48;
        let width = measure(TITLE, &self.font, size).width;
        draw_flipped_text(TITLE, (SIZE.x - width) / 2.0, SIZE.y / 2.0, &self.font, size, OFF_WHITE);
    }
}

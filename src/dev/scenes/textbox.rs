//! Feature scene: a single text box, with live layout controls.

use macroquad::prelude::*;
use macroquad::ui::{hash, Ui};

use super::poems::POEMS;
use super::{advance_on_input, dialogue_probe_script, typing_speed_ui};
use crate::scene::{ProbeStep, Scene};
use crate::ui::dialogue::Dialogue;
use crate::engine::input::Input;
use crate::engine::screen::SIZE;
use crate::ui::text_box::{BoxStyle, TextBox};

pub fn build() -> Box<dyn Scene> {
    Box::new(TextBoxScene::new())
}

struct TextBoxScene {
    font: Font,
    poem: usize,
    font_size: f32,
    /// Box size; the box is centered on screen.
    size: Vec2,
    /// A one-box dialogue, so typing and paging work the same as in the game.
    dialogue: Dialogue,
}

impl TextBoxScene {
    fn new() -> Self {
        let mut scene = Self {
            font: get_default_font(),
            poem: 0,
            font_size: 32.0,
            size: vec2(720.0, 520.0),
            dialogue: Dialogue::new(Vec::new()),
        };
        scene.rebuild();
        scene
    }

    /// Lays the box out again from the current settings.
    fn rebuild(&mut self) {
        let pos = (SIZE - self.size) / 2.0;
        let rect = Rect::new(pos.x, pos.y, self.size.x, self.size.y);
        let style = BoxStyle { font_size: self.font_size as u16, ..BoxStyle::new(self.font.clone()) };
        let step_seconds = self.dialogue.step_seconds;
        self.dialogue = Dialogue::new(vec![TextBox::new(rect, style, POEMS[self.poem].1)]);
        self.dialogue.step_seconds = step_seconds;
    }
}

impl Scene for TextBoxScene {
    fn update(&mut self, dt: f32, input: &Input) {
        self.dialogue.update(dt);
        advance_on_input(&mut self.dialogue, input);
    }

    fn draw(&self) {
        self.dialogue.draw();
    }

    fn draw_guides(&self) {
        self.dialogue.draw_guides();
    }

    fn check(&self) -> Vec<String> {
        self.dialogue.check()
    }

    fn probe_script(&self) -> Vec<ProbeStep> {
        dialogue_probe_script(3)
    }

    fn debug_ui(&mut self, ui: &mut Ui) {
        let before = (self.poem, self.font_size as u16, self.size);

        let names: Vec<&str> = POEMS.iter().map(|(title, _)| *title).collect();
        ui.combo_box(hash!(), "poem", &names, &mut self.poem);
        ui.slider(hash!(), "max font", 16.0..64.0, &mut self.font_size);
        ui.slider(hash!(), "width", 100.0..SIZE.x, &mut self.size.x);
        ui.slider(hash!(), "height", 60.0..SIZE.y, &mut self.size.y);
        typing_speed_ui(ui, &mut self.dialogue);

        // Layout changed: rebuild and show the whole page so the new fit is visible.
        if (self.poem, self.font_size as u16, self.size) != before {
            self.rebuild();
            self.dialogue.show_all();
        }
        if ui.button(None, "Restart") {
            self.dialogue.restart();
        }
        ui.label(None, &self.dialogue.debug_state());
    }

    fn debug_state(&self) -> String {
        format!(
            "poem: {}\nmax font: {}\nbox: {}x{}\nframes/letter: {}\n{}",
            POEMS[self.poem].0,
            self.font_size as u16,
            self.size.x as u32,
            self.size.y as u32,
            (self.dialogue.step_seconds * 60.0).round(),
            self.dialogue.debug_state(),
        )
    }
}

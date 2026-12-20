//! Feature scene: a chain of three text boxes with different styles.

use macroquad::prelude::*;
use macroquad::ui::Ui;

use super::poems::POEMS;
use super::{advance_on_input, dialogue_probe_script, typing_speed_ui};
use crate::scene::{ProbeStep, Scene};
use crate::ui::dialogue::Dialogue;
use crate::engine::input::Input;
use crate::ui::text_box::{BoxStyle, TextBox};

pub fn build() -> Box<dyn Scene> {
    let style = BoxStyle::new(get_default_font());
    let big = Rect::new(40.0, 40.0, 720.0, 520.0);
    let [(_, i), (_, ii), (_, iv)] = POEMS;

    Box::new(DialogueScene {
        dialogue: Dialogue::new(vec![
            TextBox::new(big, style.clone(), i),
            TextBox::new(big, BoxStyle { border_color: YELLOW, ..style.clone() }, ii),
            TextBox::new(big, style, iv),
        ]),
    })
}

struct DialogueScene {
    dialogue: Dialogue,
}

impl Scene for DialogueScene {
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

    /// Text box rules, plus: each poem fits on one page in the big box. A box
    /// that pages here means the fit tolerance regressed (ticket T001).
    fn check(&self) -> Vec<String> {
        let mut problems = self.dialogue.check();
        for (i, pages) in self.dialogue.page_counts().into_iter().enumerate() {
            if pages > 1 {
                problems.push(format!("box {}: needs {pages} pages; every poem should fit on one (T001)", i + 1));
            }
        }
        problems
    }

    /// Enough rounds to see every page of all three boxes and the loop back to box 1.
    fn probe_script(&self) -> Vec<ProbeStep> {
        dialogue_probe_script(6)
    }

    fn debug_ui(&mut self, ui: &mut Ui) {
        typing_speed_ui(ui, &mut self.dialogue);
        if ui.button(None, "Restart") {
            self.dialogue.restart();
        }
        for i in 0..self.dialogue.box_count() {
            if ui.button(None, format!("Jump to box {}", i + 1).as_str()) {
                self.dialogue.jump_to(i);
            }
        }
        ui.label(None, &self.dialogue.debug_state());
    }

    fn debug_state(&self) -> String {
        format!(
            "frames/letter: {}\n{}",
            (self.dialogue.step_seconds * 60.0).round(),
            self.dialogue.debug_state(),
        )
    }
}

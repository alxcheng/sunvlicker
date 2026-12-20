//! A chain of text boxes the player steps through one at a time.

use crate::ui::text_box::TextBox;
use crate::ui::voice::Voice;

/// Default typing speed: one letter every 2 frames at 60 fps (ticket T006).
pub const DEFAULT_STEP_SECONDS: f32 = 2.0 / 60.0;

pub struct Dialogue {
    boxes: Vec<TextBox>,
    current: usize,
    /// Time since the last letter appeared.
    timer: f32,
    /// Seconds between letters.
    pub step_seconds: f32,
    /// Typing sound; `None` = silent.
    pub voice: Option<Voice>,
}

impl Dialogue {
    pub fn new(boxes: Vec<TextBox>) -> Self {
        Self { boxes, current: 0, timer: 0.0, step_seconds: DEFAULT_STEP_SECONDS, voice: None }
    }

    /// Types out the current box. Time-based, so speed doesn't depend on frame rate.
    pub fn update(&mut self, dt: f32) {
        self.timer += dt;
        while self.timer >= self.step_seconds {
            self.timer -= self.step_seconds;
            let revealed = self.boxes.get_mut(self.current).and_then(TextBox::step);
            if let (Some(r), Some(voice)) = (revealed, self.voice.as_mut()) {
                voice.reveal(r);
            }
        }
    }

    /// The "next" button: finishes the current page if it's still typing,
    /// otherwise turns to the box's next page, or moves on to the next box.
    pub fn advance(&mut self) {
        let Some(b) = self.boxes.get_mut(self.current) else { return };
        if !b.is_done() {
            b.show_all();
            crate::dlog!("dialogue: finished typing ({})", self.debug_state());
            return;
        }
        if !b.next_page() {
            self.current += 1;
        }
        self.timer = 0.0;
        if let Some(voice) = self.voice.as_mut() {
            voice.reset();
        }
        crate::dlog!("dialogue: next ({})", self.debug_state());
    }

    /// Shows the rest of the current page right away.
    pub fn show_all(&mut self) {
        if let Some(b) = self.boxes.get_mut(self.current) {
            b.show_all();
        }
    }

    /// True when the current page is fully shown (or the dialogue is finished).
    pub fn page_done(&self) -> bool {
        self.boxes.get(self.current).is_none_or(TextBox::is_done)
    }

    /// True once the player has advanced past the last box.
    pub fn is_finished(&self) -> bool {
        self.current >= self.boxes.len()
    }

    /// Starts again from the first box, with all text hidden.
    pub fn restart(&mut self) {
        self.boxes.iter_mut().for_each(TextBox::reset);
        self.current = 0;
        self.timer = 0.0;
        if let Some(voice) = self.voice.as_mut() {
            voice.reset();
        }
        crate::dlog!("dialogue: restart");
    }

    /// Restarts at box `index` (clamped to the last box).
    pub fn jump_to(&mut self, index: usize) {
        self.restart();
        self.current = index.min(self.boxes.len().saturating_sub(1));
    }

    pub fn box_count(&self) -> usize {
        self.boxes.len()
    }

    /// Page count of each box, in order.
    pub fn page_counts(&self) -> Vec<usize> {
        self.boxes.iter().map(TextBox::page_count).collect()
    }

    /// One-line summary for the debug window and feedback captures.
    pub fn debug_state(&self) -> String {
        match self.boxes.get(self.current) {
            Some(b) => format!("box {}/{}  {}", self.current + 1, self.boxes.len(), b.debug_state()),
            None => "finished".to_owned(),
        }
    }

    /// Layout rules broken by any box, prefixed with the box number.
    pub fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        for (i, b) in self.boxes.iter().enumerate() {
            problems.extend(b.check().into_iter().map(|p| format!("box {}: {p}", i + 1)));
        }
        if self.current > self.boxes.len() {
            problems.push(format!("current box {} is past the end ({})", self.current, self.boxes.len()));
        }
        problems
    }

    pub fn draw(&self) {
        if let Some(b) = self.boxes.get(self.current) {
            b.draw();
        }
    }

    pub fn draw_guides(&self) {
        if let Some(b) = self.boxes.get(self.current) {
            b.draw_guides();
        }
    }
}

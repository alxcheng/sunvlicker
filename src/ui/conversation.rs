//! A branching conversation: a tree (or graph) of lines where some end in a
//! choice. Answers appear inline in the same text box, under the question.
//! Spec: docs/spec/menu.md.

use macroquad::prelude::*;

use crate::ui::choice::{choice_move, flow, ChoiceLayout};
use crate::ui::dialogue::DEFAULT_STEP_SECONDS;
use crate::ui::glyphs::measure;
use crate::ui::menu::Nav;
use crate::ui::menu_view::{draw_option, CursorLook};
use crate::ui::text_box::{line_height, BoxStyle, TextBox};
use crate::ui::voice::Voice;

#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub label: String,
    pub enabled: bool,
    /// Node to go to.
    pub goto: usize,
}

impl Answer {
    pub fn new(label: &str, goto: usize) -> Self {
        Self { label: label.to_owned(), enabled: true, goto }
    }

    pub fn disabled(self) -> Self {
        Self { enabled: false, ..self }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Next {
    End,
    Goto(usize),
    Choose(Vec<Answer>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub text: String,
    pub next: Next,
}

impl Node {
    pub fn new(text: &str, next: Next) -> Self {
        Self { text: text.to_owned(), next }
    }
}

/// What a press did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConvEvent {
    /// Finished typing the page at once.
    Skipped,
    /// Next page or next node.
    Next,
    Moved,
    /// Picked answer `index` (going to its node).
    Chose(usize),
    Blocked,
    Ended,
    Nothing,
}

/// Space between answers in a row, in font sizes.
const ANSWER_GAP_EM: f32 = 1.5;
/// Space between the question and the answers, in line heights.
const QUESTION_GAP_LINES: f32 = 0.4;

pub struct Conversation {
    nodes: Vec<Node>,
    current: Option<usize>,
    rect: Rect,
    style: BoxStyle,
    pub look: CursorLook,
    text: TextBox,
    choices: ChoiceLayout,
    pub cursor: usize,
    timer: f32,
    pub step_seconds: f32,
    pub voice: Option<Voice>,
}

impl Conversation {
    pub fn new(nodes: Vec<Node>, rect: Rect, style: BoxStyle, look: CursorLook) -> Self {
        let text = TextBox::new(rect, style.clone(), "");
        let mut c = Self {
            nodes,
            current: None,
            rect,
            style,
            look,
            text,
            choices: ChoiceLayout::default(),
            cursor: 0,
            timer: 0.0,
            step_seconds: DEFAULT_STEP_SECONDS,
            voice: None,
        };
        c.go(0);
        c
    }

    pub fn current(&self) -> Option<usize> {
        self.current
    }

    pub fn is_finished(&self) -> bool {
        self.current.is_none()
    }

    fn answers(&self) -> &[Answer] {
        match self.current.map(|i| &self.nodes[i].next) {
            Some(Next::Choose(a)) => a,
            _ => &[],
        }
    }

    fn inner(&self) -> Rect {
        let m = self.style.border_width + self.style.padding;
        Rect::new(self.rect.x + m, self.rect.y + m, self.rect.w - 2.0 * m, self.rect.h - 2.0 * m)
    }

    fn answer_line_height(&self) -> f32 {
        line_height(&self.style.font, self.style.font_size)
    }

    /// Height taken by the answers at the bottom of the box (0 = none).
    fn answers_height(&self) -> f32 {
        if self.choices.rows == 0 {
            return 0.0;
        }
        let lh = self.answer_line_height();
        self.choices.rows as f32 * lh + QUESTION_GAP_LINES * lh
    }

    /// Jumps to node `index` (past the end = finished).
    pub fn go(&mut self, index: usize) {
        self.current = (index < self.nodes.len()).then_some(index);
        self.cursor = 0;
        self.timer = 0.0;
        let Some(i) = self.current else { return };
        let size = self.style.font_size;
        let font = self.style.font.clone();
        let width = |s: &str| measure(s, &font, size).width;
        let labels: Vec<&str> = self.answers().iter().map(|a| a.label.as_str()).collect();
        self.choices = flow(&labels, self.inner().w, f32::from(size) * ANSWER_GAP_EM, CursorLook::arrow_space(size), &width);
        // The question gets the rest of the box (its own border is invisible;
        // the conversation draws the frame).
        let question = Rect::new(self.rect.x, self.rect.y, self.rect.w, self.rect.h - self.answers_height());
        let invisible = BoxStyle { background: BLANK, border_color: BLANK, ..self.style.clone() };
        self.text = TextBox::new(question, invisible, &self.nodes[i].text);
        if let Some(v) = self.voice.as_mut() {
            v.reset();
        }
    }

    /// Answers are showing (and selectable): the question's last page is typed out.
    pub fn choosing(&self) -> bool {
        !self.answers().is_empty() && self.text.is_done() && self.text.is_last_page()
    }

    pub fn update(&mut self, dt: f32) {
        if self.current.is_none() {
            return;
        }
        self.timer += dt;
        while self.timer >= self.step_seconds {
            self.timer -= self.step_seconds;
            let revealed = self.text.step();
            if let (Some(r), Some(voice)) = (revealed, self.voice.as_mut()) {
                voice.reveal(r);
            }
        }
    }

    pub fn press(&mut self, nav: Nav) -> ConvEvent {
        let Some(i) = self.current else { return ConvEvent::Nothing };
        if nav == Nav::Confirm && !self.text.is_done() {
            self.text.show_all();
            return ConvEvent::Skipped;
        }
        if self.choosing() {
            return match nav {
                Nav::Confirm => {
                    let a = &self.answers()[self.cursor];
                    if !a.enabled {
                        return ConvEvent::Blocked;
                    }
                    let (picked, goto) = (self.cursor, a.goto);
                    self.go(goto);
                    ConvEvent::Chose(picked)
                }
                Nav::Back => ConvEvent::Nothing,
                dir => {
                    let next = choice_move(&self.choices, self.cursor, dir);
                    if next == self.cursor {
                        ConvEvent::Nothing
                    } else {
                        self.cursor = next;
                        ConvEvent::Moved
                    }
                }
            };
        }
        if nav != Nav::Confirm {
            return ConvEvent::Nothing;
        }
        if self.text.next_page() {
            return ConvEvent::Next;
        }
        match self.nodes[i].next.clone() {
            Next::End => {
                self.current = None;
                ConvEvent::Ended
            }
            Next::Goto(n) => {
                self.go(n);
                ConvEvent::Next
            }
            Next::Choose(_) => ConvEvent::Nothing,
        }
    }

    pub fn draw(&self) {
        if self.current.is_none() {
            return;
        }
        let (r, s) = (self.rect, &self.style);
        draw_rectangle(r.x, r.y, r.w, r.h, s.background);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, s.border_width, s.border_color);
        self.text.draw();
        if self.choosing() {
            for (i, (cell, answer)) in self.choices.cells.iter().zip(self.answers()).enumerate() {
                let rect = self.cell_rect(cell.row, cell.x, cell.w);
                draw_option(rect, &cell.label, i == self.cursor, answer.enabled, &self.look, &s.font, s.font_size, false);
            }
        }
    }

    fn cell_rect(&self, row: usize, x: f32, w: f32) -> Rect {
        let inner = self.inner();
        let lh = self.answer_line_height();
        let top = inner.y + inner.h - self.choices.rows as f32 * lh;
        Rect::new(inner.x + x, top + row as f32 * lh, w, lh)
    }

    pub fn draw_guides(&self) {
        if self.current.is_none() {
            return;
        }
        self.text.draw_guides();
        for c in &self.choices.cells {
            let r = self.cell_rect(c.row, c.x, c.w);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, if c.cut { RED } else { ORANGE });
        }
    }

    pub fn check(&self) -> Vec<String> {
        if self.current.is_none() {
            return Vec::new();
        }
        let mut problems = self.text.check();
        let inner = self.inner();
        for (c, a) in self.choices.cells.iter().zip(self.answers()) {
            let r = self.cell_rect(c.row, c.x, c.w);
            if r.x < inner.x - 0.5 || r.right() > inner.right() + 0.5 || r.y < inner.y - 0.5 || r.bottom() > inner.bottom() + 0.5 {
                problems.push(format!("answer {:?} sits outside the box", a.label));
            }
        }
        if self.answers_height() > inner.h * 0.75 {
            problems.push(format!("answers take {:.0} of {:.0} px; little room for the question", self.answers_height(), inner.h));
        }
        for (n, node) in self.nodes.iter().enumerate() {
            let targets: Vec<usize> = match &node.next {
                Next::End => vec![],
                Next::Goto(t) => vec![*t],
                Next::Choose(a) => a.iter().map(|a| a.goto).collect(),
            };
            if let Some(t) = targets.iter().find(|&&t| t >= self.nodes.len()) {
                problems.push(format!("node {n} points at missing node {t}"));
            }
        }
        problems
    }

    pub fn debug_state(&self) -> String {
        format!(
            "node {:?}  choosing {}  cursor {}  answer rows {}  {}",
            self.current,
            self.choosing(),
            self.cursor,
            self.choices.rows,
            self.text.debug_state()
        )
    }
}

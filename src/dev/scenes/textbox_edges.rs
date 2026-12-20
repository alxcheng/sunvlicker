//! Feature scene: a grid of text boxes, each fed an edge case, fully shown.
//! Mainly for the probe; also useful for eyeballing layout.

use macroquad::prelude::*;

use super::poems::POEMS;
use crate::scene::Scene;
use crate::engine::input::Input;
use crate::engine::screen::SIZE;
use crate::ui::text_box::{BoxStyle, TextBox};

pub fn build() -> Box<dyn Scene> {
    let style = BoxStyle { font_size: 24, ..BoxStyle::new(get_default_font()) };
    let [_, (_, poem_ii), _] = POEMS;

    // (label, text, max font, box size inside the cell (None = fill the cell),
    //  rule the case is expected to break (None = must break no rules))
    let cases: [(&str, &str, u16, Option<Vec2>, Option<&str>); 9] = [
        ("empty", "", 24, None, None),
        ("whitespace only", "   \n \n   ", 24, None, None),
        ("word wider than box", "pneumonoultramicroscopicsilicovolcanoconiosis", 24, None, None),
        ("leading blank lines", "\n\n\nfirst line after three blank lines", 24, None, None),
        ("non-ascii", "café naïve — ☃ ✓ ünïcödé", 24, None, None),
        ("box smaller than a row", "hi there", 24, Some(vec2(60.0, 24.0)), Some("one row needs")),
        ("long text pages", poem_ii, 24, None, None),
        ("max font under minimum", "requested size 10 is below the 16 minimum", 10, None, None),
        ("runs of spaces", "a    b     c\n    indented   end   ", 24, None, None),
    ];

    let margin = 10.0;
    let label_h = 14.0;
    let cell = vec2((SIZE.x - margin * 4.0) / 3.0, (SIZE.y - margin * 4.0) / 3.0);

    let cases = cases
        .into_iter()
        .enumerate()
        .map(|(i, (label, text, font_size, size, expect))| {
            let origin = vec2(
                margin + (i % 3) as f32 * (cell.x + margin),
                margin + (i / 3) as f32 * (cell.y + margin),
            );
            let size = size.unwrap_or(vec2(cell.x, cell.y - label_h));
            let rect = Rect::new(origin.x, origin.y + label_h, size.x, size.y);
            let mut text_box = TextBox::new(rect, BoxStyle { font_size, ..style.clone() }, text);
            text_box.show_all();
            Case { label, origin, text_box, expect }
        })
        .collect();

    Box::new(EdgesScene { cases })
}

struct Case {
    label: &'static str,
    origin: Vec2,
    text_box: TextBox,
    /// Part of the message of a rule this case is meant to break.
    expect: Option<&'static str>,
}

impl Case {
    /// The box's broken rules, minus the expected one. If the expected rule
    /// did *not* fire, that itself is reported.
    fn check(&self) -> Vec<String> {
        let mut problems = self.text_box.check();
        if let Some(expect) = self.expect {
            let before = problems.len();
            problems.retain(|p| !p.contains(expect));
            if problems.len() == before {
                problems.push(format!("expected a broken rule containing {expect:?}, got none"));
            }
        }
        problems.into_iter().map(|p| format!("{}: {p}", self.label)).collect()
    }
}

struct EdgesScene {
    cases: Vec<Case>,
}

impl Scene for EdgesScene {
    fn update(&mut self, _dt: f32, _input: &Input) {}

    fn draw(&self) {
        for case in &self.cases {
            draw_text(case.label, case.origin.x, case.origin.y + 11.0, 16.0, YELLOW);
            case.text_box.draw();
        }
    }

    fn draw_guides(&self) {
        for case in &self.cases {
            case.text_box.draw_guides();
        }
    }

    fn check(&self) -> Vec<String> {
        self.cases.iter().flat_map(Case::check).collect()
    }

    fn debug_state(&self) -> String {
        self.cases
            .iter()
            .map(|c| format!("{}: {}", c.label, c.text_box.debug_state()))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

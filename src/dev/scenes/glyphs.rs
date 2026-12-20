//! Feature scene: every letter, plain above and as `draw_flipped_text` draws it
//! below, so the FLIPPED / MIRRORED lists can be checked letter by letter.

use macroquad::prelude::*;

use crate::scene::Scene;
use crate::ui::glyphs::{draw_flipped_text, measure, transform_of};
use crate::engine::input::Input;

pub fn build() -> Box<dyn Scene> {
    Box::new(GlyphsScene { font: get_default_font() })
}

const SIZE: u16 = 40;
const ROWS: [&str; 4] = ["abcdefghijklm", "nopqrstuvwxyz", "ABCDEFGHIJKLM", "NOPQRSTUVWXYZ"];

struct GlyphsScene {
    font: Font,
}

impl Scene for GlyphsScene {
    fn update(&mut self, _dt: f32, _input: &Input) {}

    fn draw(&self) {
        let cell = 56.0;
        for (r, row) in ROWS.iter().enumerate() {
            let top = 30.0 + r as f32 * 140.0;
            for (i, c) in row.chars().enumerate() {
                let x = 30.0 + i as f32 * cell;
                let mut buf = [0u8; 4];
                let s: &str = c.encode_utf8(&mut buf);
                let color = match transform_of(c) {
                    Some(_) => YELLOW,
                    None => WHITE,
                };
                draw_text_ex(s, x, top + 40.0, TextParams { font: Some(&self.font), font_size: SIZE, color, ..Default::default() });
                draw_flipped_text(s, x, top + 95.0, &self.font, SIZE, color);
                let label = match transform_of(c) {
                    Some(t) => format!("{t:?}"),
                    None => "-".to_owned(),
                };
                draw_text(&label, x, top + 120.0, 14.0, GRAY);
            }
        }
    }

    fn draw_guides(&self) {
        // Baselines of the plain and transformed rows.
        for r in 0..ROWS.len() {
            let top = 30.0 + r as f32 * 140.0;
            for y in [top + 40.0, top + 95.0] {
                draw_line(20.0, y, 780.0, y, 1.0, Color::new(1.0, 0.2, 0.2, 0.6));
            }
        }
        let width = measure("m", &self.font, SIZE).width;
        draw_text(&format!("advance('m') = {width:.1}px"), 30.0, 590.0, 16.0, MAGENTA);
    }

    /// The transform of every letter, plus font measurements a port can compare
    /// against (docs/spec/glyphs.md).
    fn debug_state(&self) -> String {
        let transforms = ROWS
            .concat()
            .chars()
            .filter_map(|c| transform_of(c).map(|t| format!("{c}:{t:?}")))
            .collect::<Vec<_>>()
            .join(" ");
        let mut metrics = String::from("size | adv(m) adv(space) | ascent(x) ascent(H) ascent(Hl) | height(Hlgy)");
        for size in [10, 16, 24, 32, 48] {
            let m = |s: &str| measure(s, &self.font, size);
            metrics.push_str(&format!(
                "\n{size:>4} | {:>6.2} {:>10.2} | {:>9.2} {:>9.2} {:>10.2} | {:>12.2}",
                m("m").width,
                m(" ").width,
                m("x").offset_y,
                m("H").offset_y,
                m("Hl").offset_y,
                m("Hlgy").height,
            ));
        }
        format!("{transforms}\n{metrics}")
    }
}

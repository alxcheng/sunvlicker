//! The turn strip: one line of upcoming turns along the top of the battle.
//! Party cells are filled white with black names; enemy cells are black with
//! white names (told apart by fill, not hue). A ▼ above it and a thick
//! frame mark the turn being taken (T036); a dashed ghost cell shows where the actor's next turn lands for
//! the highlighted action; "!" marks a charging ability.
//! Spec: docs/spec/turn_order.md (Strip).

use macroquad::prelude::*;

use crate::ui::colors::OFF_WHITE;
use crate::ui::glyphs::{draw_text_weight, measure};
use crate::ui::menu_view::cut_to_fit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellKind {
    Party,
    Enemy,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub label: String,
    pub kind: CellKind,
    /// A charge marker ("!" before the name, double border).
    pub charge: bool,
    /// Where the actor's next turn lands (dashed outline, no fill).
    pub ghost: bool,
    /// The turn being taken now (thick frame, ▼ above it).
    pub now: bool,
    /// Belongs to the fighter under the target cursor (bar under it).
    pub marked: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StripStyle {
    pub center_x: f32,
    pub top: f32,
    pub cell: Vec2,
    pub gap: f32,
    pub font_size: u16,
}

impl Default for StripStyle {
    fn default() -> Self {
        Self { center_x: 400.0, top: 28.0, cell: vec2(84.0, 30.0), gap: 6.0, font_size: 18 }
    }
}

/// Total width of `n` cells.
pub fn width(n: usize, style: &StripStyle) -> f32 {
    if n == 0 { 0.0 } else { n as f32 * style.cell.x + (n - 1) as f32 * style.gap }
}

/// Cell rectangles, centered on `center_x`.
pub fn rects(n: usize, style: &StripStyle) -> Vec<Rect> {
    let left = style.center_x - width(n, style) / 2.0;
    (0..n).map(|i| Rect::new(left + i as f32 * (style.cell.x + style.gap), style.top, style.cell.x, style.cell.y)).collect()
}

/// Lowest point drawn (the target bar under the cells, or the NOW frame).
pub fn bottom(style: &StripStyle) -> f32 {
    style.top + style.cell.y + 8.0
}

/// The ▼ over the current turn: (left, right, tip) for a cell `r`. The tip
/// is 8 px above the cell, the base 10 px higher, 16 px wide.
pub fn now_arrow(r: Rect) -> [Vec2; 3] {
    let cx = r.x + r.w / 2.0;
    [vec2(cx - 8.0, r.y - 18.0), vec2(cx + 8.0, r.y - 18.0), vec2(cx, r.y - 8.0)]
}

pub fn draw(cells: &[Cell], style: &StripStyle, font: &Font) {
    let size = style.font_size;
    let ascent = measure("H", font, size).offset_y;
    for (cell, r) in cells.iter().zip(rects(cells.len(), style)) {
        let (fill, ink) = match cell.kind {
            CellKind::Party => (OFF_WHITE, BLACK),
            CellKind::Enemy => (BLACK, OFF_WHITE),
        };
        if cell.ghost {
            draw_dashed_rect(r, OFF_WHITE);
        } else {
            draw_rectangle(r.x, r.y, r.w, r.h, fill);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, OFF_WHITE);
        }
        if cell.charge {
            draw_rectangle_lines(r.x + 4.0, r.y + 4.0, r.w - 8.0, r.h - 8.0, 2.0, if cell.ghost { OFF_WHITE } else { ink });
        }
        if cell.now {
            draw_rectangle_lines(r.x - 5.0, r.y - 5.0, r.w + 10.0, r.h + 10.0, 6.0, OFF_WHITE);
            let [a, b, c] = now_arrow(r);
            draw_triangle(a, b, c, OFF_WHITE);
        }
        if cell.marked && !cell.now {
            draw_rectangle(r.x, r.y + r.h + 4.0, r.w, 4.0, OFF_WHITE);
        }
        let text = if cell.charge { format!("!{}", cell.label) } else { cell.label.clone() };
        let width = |s: &str| measure(s, font, size).width;
        let (text, _) = cut_to_fit(&text, r.w - 10.0, &width);
        let w = width(&text);
        let color = if cell.ghost { OFF_WHITE } else { ink };
        draw_bold(&text, r.x + (r.w - w) / 2.0, r.y + (r.h + ascent) / 2.0, font, size, color);
    }
}

/// Bolder letters (T027).
fn draw_bold(text: &str, x: f32, y: f32, font: &Font, size: u16, color: Color) {
    draw_text_weight(text, x, y, font, size, color, true);
}

fn draw_dashed_rect(r: Rect, color: Color) {
    let dash = 5.0;
    let mut x = r.x;
    while x < r.x + r.w {
        let e = (x + dash).min(r.x + r.w);
        draw_line(x, r.y, e, r.y, 2.0, color);
        draw_line(x, r.y + r.h, e, r.y + r.h, 2.0, color);
        x += dash * 2.0;
    }
    let mut y = r.y;
    while y < r.y + r.h {
        let e = (y + dash).min(r.y + r.h);
        draw_line(r.x, y, r.x, e, 2.0, color);
        draw_line(r.x + r.w, y, r.x + r.w, e, 2.0, color);
        y += dash * 2.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_cells_fit_the_screen_centered() {
        let s = StripStyle::default();
        let r = rects(8, &s);
        assert_eq!(width(8, &s), 8.0 * 84.0 + 7.0 * 6.0);
        assert_eq!(bottom(&s), 28.0 + 30.0 + 8.0);
        // The ▼ sits above the NOW frame (outset 5) and on screen.
        let [a, _, tip] = now_arrow(r[0]);
        assert!(a.y >= 0.0 && tip.y < r[0].y - 5.0);
        assert!((r[0].x - (800.0 - r[7].right())).abs() < 1e-3);
        assert!(r[0].x >= 0.0 && r[7].right() <= 800.0);
    }
}

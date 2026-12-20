//! Dialogue answers laid out inline: they flow left to right like words and
//! wrap into rows; the cursor moves along the flow (left/right) or to the
//! nearest answer in the next row (up/down). Pure; spec: docs/spec/menu.md.

use crate::ui::menu::Nav;
use crate::ui::menu_view::cut_to_fit;

/// One answer's place: row, and x/width relative to the start of the row.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub row: usize,
    pub x: f32,
    pub w: f32,
    pub label: String,
    pub cut: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChoiceLayout {
    pub cells: Vec<Cell>,
    pub rows: usize,
}

/// Flows answers into rows `max_w` wide. Each cell is `arrow` + label wide,
/// with `gap` between cells. An answer wider than a whole row gets its own
/// row and is cut to fit.
pub fn flow(labels: &[&str], max_w: f32, gap: f32, arrow: f32, width: &dyn Fn(&str) -> f32) -> ChoiceLayout {
    let mut cells: Vec<Cell> = Vec::new();
    let (mut row, mut x) = (0, 0.0);
    for label in labels {
        let (label, cut) = cut_to_fit(label, max_w - arrow, width);
        let w = arrow + width(&label);
        let row_has_cells = cells.last().is_some_and(|c| c.row == row);
        if row_has_cells && x + gap + w > max_w {
            row += 1;
            x = 0.0;
        } else if row_has_cells {
            x += gap;
        }
        cells.push(Cell { row, x, w, label, cut });
        x += w;
    }
    let rows = cells.last().map_or(0, |c| c.row + 1);
    ChoiceLayout { cells, rows }
}

/// Cursor movement among flowed answers; everything wraps.
pub fn choice_move(layout: &ChoiceLayout, index: usize, nav: Nav) -> usize {
    let n = layout.cells.len();
    if n == 0 {
        return 0;
    }
    let here = &layout.cells[index.min(n - 1)];
    let center = |c: &Cell| c.x + c.w * 0.5;
    let to_row = |row: usize| {
        layout
            .cells
            .iter()
            .enumerate()
            .filter(|(_, c)| c.row == row)
            .min_by(|(_, a), (_, b)| (center(a) - center(here)).abs().total_cmp(&(center(b) - center(here)).abs()))
            .map_or(index, |(i, _)| i)
    };
    match nav {
        Nav::Right => (index + 1) % n,
        Nav::Left => (index + n - 1) % n,
        Nav::Down if layout.rows > 1 => to_row((here.row + 1) % layout.rows),
        Nav::Up if layout.rows > 1 => to_row((here.row + layout.rows - 1) % layout.rows),
        _ => index,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> f32 {
        s.chars().count() as f32 * 10.0
    }

    #[test]
    fn short_answers_share_a_row() {
        let l = flow(&["Yes", "No"], 300.0, 20.0, 10.0, &chars);
        assert_eq!(l.rows, 1);
        assert_eq!(l.cells[1].x, 10.0 + 30.0 + 20.0);
    }

    #[test]
    fn long_answers_wrap_and_overlong_ones_are_cut() {
        // Each 12-char answer is 130 wide; two fit in 300 (130 + 20 + 130).
        let a = "aaaaaaaaaaaa";
        let l = flow(&[a, a, a, a], 300.0, 20.0, 10.0, &chars);
        assert_eq!(l.rows, 2);
        assert_eq!(l.cells.iter().map(|c| c.row).collect::<Vec<_>>(), vec![0, 0, 1, 1]);
        let long = "x".repeat(50);
        let l = flow(&["ok", &long], 300.0, 20.0, 10.0, &chars);
        assert_eq!(l.rows, 2);
        assert!(l.cells[1].cut && l.cells[1].w <= 300.0);
    }

    #[test]
    fn moves_follow_the_flow_and_the_nearest_column() {
        // Row 0: [0][1][2], row 1: [3] (under the middle-ish) — built by hand.
        let cell = |row, x, w| Cell { row, x, w, label: String::new(), cut: false };
        let l = ChoiceLayout { cells: vec![cell(0, 0.0, 50.0), cell(0, 60.0, 50.0), cell(0, 120.0, 50.0), cell(1, 50.0, 60.0)], rows: 2 };
        assert_eq!(choice_move(&l, 2, Nav::Right), 3);
        assert_eq!(choice_move(&l, 3, Nav::Right), 0);
        assert_eq!(choice_move(&l, 0, Nav::Left), 3);
        assert_eq!(choice_move(&l, 0, Nav::Down), 3);
        assert_eq!(choice_move(&l, 3, Nav::Up), 1); // center 80 is nearest 85
        assert_eq!(choice_move(&l, 3, Nav::Down), 1); // wraps to row 0
        let one_row = flow(&["a", "b"], 300.0, 20.0, 10.0, &chars);
        assert_eq!(choice_move(&one_row, 1, Nav::Up), 1);
    }
}

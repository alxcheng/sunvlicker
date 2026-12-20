//! Drawing menus: one box at a time ("replace in place"), in one of two
//! frames: the battle menu fills the dialogue box's rect (so only one of the
//! two is on screen), the main menu is a small box fitted to its contents and
//! centered (Yume Nikki-like). Both have an optional breadcrumb header, an arrow cursor and highlight bar, greyed disabled
//! items, and scrolling with ▲/▼ marks. Spec: docs/spec/menu.md.

use macroquad::prelude::*;

use crate::ui::colors::{with_alpha, OFF_WHITE};
use crate::ui::glyphs::{draw_text_weight, measure};
use crate::ui::menu::{Menu, MenuState};
use crate::ui::text_box::line_height;

/// How the cursor and items look; shared by menus and dialogue choices.
#[derive(Debug, Clone, PartialEq)]
pub struct CursorLook {
    pub show_arrow: bool,
    pub show_bar: bool,
    pub text: Color,
    pub disabled: Color,
    pub highlight: Color,
    /// Label and arrow color on the highlight bar (disabled: at the disabled alpha).
    pub selected_text: Color,
}

impl Default for CursorLook {
    fn default() -> Self {
        Self {
            show_arrow: true,
            show_bar: true,
            text: OFF_WHITE,
            disabled: with_alpha(OFF_WHITE, 0.35),
            highlight: Color::new(0.35, 0.1, 0.45, 1.0),
            selected_text: OFF_WHITE,
        }
    }
}

impl CursorLook {
    /// Width reserved left of every label for the arrow.
    pub fn arrow_space(size: u16) -> f32 {
        (f32::from(size) * 0.6).round()
    }
}

/// Every look lever of a menu box (the font lives in `MenuView`).
#[derive(Debug, Clone, PartialEq)]
pub struct MenuStyle {
    pub font_size: u16,
    pub border_width: f32,
    /// Space between the border and the contents.
    pub padding: f32,
    /// Extra space between rows, and between grid columns.
    pub row_gap: f32,
    pub col_gap: f32,
    /// Show the breadcrumb ("Settings > Sound") above the items.
    pub show_header: bool,
    /// Show every label and title in capitals.
    pub uppercase: bool,
    pub background: Color,
    pub border: Color,
    pub header: Color,
    pub look: CursorLook,
    /// Heavier text (drawn twice, 1 px apart).
    pub bold: bool,
}

impl Default for MenuStyle {
    fn default() -> Self {
        Self {
            font_size: 24,
            border_width: 2.0,
            padding: 8.0,
            row_gap: 4.0,
            col_gap: 16.0,
            show_header: true,
            uppercase: false,
            background: BLACK,
            border: OFF_WHITE,
            header: Color::new(0.75, 0.75, 0.75, 1.0),
            look: CursorLook::default(),
            bold: false,
        }
    }
}

/// Text measurements a layout needs (from the real font, or fake in tests).
pub struct Metrics<'a> {
    pub width: &'a dyn Fn(&str) -> f32,
    pub line_height: f32,
}

/// One drawn item.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub index: usize,
    pub rect: Rect,
    /// The label as drawn (cut with ".." if it didn't fit).
    pub label: String,
    pub cut: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MenuLayout {
    pub rect: Rect,
    pub header: String,
    pub header_rect: Rect,
    pub rows: Vec<Row>,
    pub more_above: bool,
    pub more_below: bool,
    /// First grid row shown.
    pub scroll: usize,
}

/// `text` cut from the end (with "..") until `fits`.
pub fn cut_to_fit(text: &str, max_w: f32, width: &dyn Fn(&str) -> f32) -> (String, bool) {
    if width(text) <= max_w {
        return (text.to_owned(), false);
    }
    let chars: Vec<char> = text.chars().collect();
    for n in (0..chars.len()).rev() {
        let s: String = chars[..n].iter().collect::<String>() + "..";
        if width(&s) <= max_w {
            return (s, true);
        }
    }
    (String::new(), true)
}

/// The breadcrumb "A > B > C", dropping titles from the front ("..> B > C")
/// until it fits; the open menu's own title is always kept (cut if needed).
pub fn breadcrumb(titles: &[&str], max_w: f32, width: &dyn Fn(&str) -> f32) -> String {
    for skip in 0..titles.len() {
        let rest = titles[skip..].join(" > ");
        let text = if skip == 0 { rest } else { format!(".. > {rest}") };
        if width(&text) <= max_w {
            return text;
        }
    }
    cut_to_fit(titles.last().copied().unwrap_or(""), max_w, width).0
}

/// First visible row so that `cursor_row` is shown, with one row of context
/// above and below it when there's room. Clamped so the window stays full.
pub fn scroll_for(cursor_row: usize, scroll: usize, visible: usize, total: usize) -> usize {
    if total <= visible || visible == 0 {
        return 0;
    }
    let context = if visible >= 3 { 1 } else { 0 };
    let mut s = scroll;
    if cursor_row < s + context {
        s = cursor_row.saturating_sub(context);
    }
    if cursor_row + context >= s + visible {
        s = cursor_row + context + 1 - visible;
    }
    s.min(total - visible)
}

/// Where a menu box goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Frame {
    /// Always exactly this rect (the battle menu: `DIALOGUE_RECT`).
    Fixed(Rect),
    /// Fitted to the open menu's contents and centered on `center` (the main
    /// menu). Never wider than `max_width`; more than `max_rows` rows scroll.
    /// At least `min_width` wide.
    Centered { center: Vec2, min_width: f32, max_width: f32, max_rows: usize },
}

/// Space kept at the right for the ▲/▼ marks when a fitted menu scrolls.
fn mark_space(size: u16) -> f32 {
    (f32::from(size) * 0.4).round() + 6.0
}

/// Lays out the open menu in its frame.
pub fn layout(menu: &Menu, titles: &[&str], cursor: usize, scroll: usize, style: &MenuStyle, frame: &Frame, m: &Metrics) -> MenuLayout {
    let case = |t: &str| if style.uppercase { t.to_uppercase() } else { t.to_owned() };
    let owned: Vec<String> = titles.iter().map(|t| case(t)).collect();
    let titles: Vec<&str> = owned.iter().map(String::as_str).collect();
    let titles = titles.as_slice();
    let edge = style.border_width + style.padding;
    let arrow = CursorLook::arrow_space(style.font_size);
    let cols = menu.cols();
    let total_rows = menu.rows();
    let row_h = m.line_height + style.row_gap;
    let header_h = if style.show_header { row_h + style.row_gap } else { 0.0 };
    let (rect, inner_w, visible) = match *frame {
        Frame::Fixed(rect) => {
            let list_h = rect.h - 2.0 * edge - header_h;
            // Rows that fit: n rows take n·row_h − row_gap.
            let fit = (((list_h + style.row_gap) / row_h).floor() as usize).max(1);
            (rect, (rect.w - 2.0 * edge).max(1.0), total_rows.min(fit))
        }
        Frame::Centered { center, min_width, max_width, max_rows } => {
            let visible = total_rows.min(max_rows.max(1));
            let widest = menu.items.iter().map(|i| (m.width)(&case(&i.label))).fold(0.0, f32::max);
            let mut content_w = cols as f32 * (arrow + widest) + (cols - 1) as f32 * style.col_gap;
            if visible < total_rows {
                content_w += mark_space(style.font_size);
            }
            let header_w = if style.show_header { (m.width)(&titles.join(" > ")) } else { 0.0 };
            let inner_w = content_w.max(header_w).max(min_width - 2.0 * edge).min(max_width - 2.0 * edge).max(1.0).ceil();
            let list_h = (visible as f32 * row_h - style.row_gap).max(m.line_height);
            let (w, h) = (inner_w + 2.0 * edge, (2.0 * edge + header_h + list_h).ceil());
            ((Rect::new((center.x - w / 2.0).round(), (center.y - h / 2.0).round(), w, h)), inner_w, visible)
        }
    };
    let header = if style.show_header { breadcrumb(titles, inner_w, m.width) } else { String::new() };

    let cursor_row = cursor / cols;
    let scroll = scroll_for(cursor_row, scroll, visible, total_rows);
    let col_w = (inner_w - (cols - 1) as f32 * style.col_gap) / cols as f32;
    let list_top = rect.y + edge + header_h;
    let mut rows = Vec::new();
    for r in scroll..(scroll + visible).min(total_rows) {
        for c in 0..cols {
            let index = r * cols + c;
            let Some(item) = menu.items.get(index) else { continue };
            let (label, cut) = cut_to_fit(&case(&item.label), col_w - arrow, m.width);
            let x = rect.x + edge + c as f32 * (col_w + style.col_gap);
            let y = list_top + (r - scroll) as f32 * row_h;
            rows.push(Row { index, rect: Rect::new(x, y, col_w, m.line_height), label, cut });
        }
    }
    MenuLayout {
        rect,
        header,
        header_rect: Rect::new(rect.x + edge, rect.y + edge, inner_w, if style.show_header { m.line_height } else { 0.0 }),
        rows,
        more_above: scroll > 0,
        more_below: scroll + visible < total_rows,
        scroll,
    }
}

/// Draws one option: highlight bar, arrow, label (dim if disabled).
pub fn draw_option(rect: Rect, label: &str, selected: bool, enabled: bool, look: &CursorLook, font: &Font, size: u16, bold: bool) {
    let arrow = CursorLook::arrow_space(size);
    let ascent = measure("Hl", font, size).offset_y;
    let x_height = measure("x", font, size).offset_y;
    let baseline = rect.y + ascent;
    if selected && look.show_bar {
        draw_rectangle(rect.x - 2.0, rect.y - 1.0, rect.w + 4.0, rect.h + 2.0, look.highlight);
    }
    if selected && look.show_arrow {
        let mid = baseline - x_height * 0.5 - 1.0;
        let s = arrow * 0.45;
        let x = rect.x + 2.0;
        let ink = if look.show_bar { look.selected_text } else { look.text };
        draw_triangle(vec2(x, mid - s * 0.7), vec2(x, mid + s * 0.7), vec2(x + s, mid), ink);
    }
    let color = match (selected && look.show_bar, enabled) {
        (true, true) => look.selected_text,
        (true, false) => Color { a: look.selected_text.a * look.disabled.a, ..look.selected_text },
        (false, true) => look.text,
        (false, false) => look.disabled,
    };
    draw_text_weight(label, rect.x + arrow, baseline, font, size, color, bold);
}

fn draw_mark(x: f32, y: f32, size: f32, up: bool, color: Color) {
    let (tip, base) = if up { (y - size * 0.5, y + size * 0.5) } else { (y + size * 0.5, y - size * 0.5) };
    draw_triangle(vec2(x - size * 0.6, base), vec2(x + size * 0.6, base), vec2(x, tip), color);
}

/// A menu tree on screen: style plus scroll position.
pub struct MenuView {
    pub font: Font,
    pub style: MenuStyle,
    pub frame: Frame,
    scroll: usize,
    last_path: Vec<usize>,
}

impl MenuView {
    pub fn new(font: Font, style: MenuStyle, frame: Frame) -> Self {
        Self { font, style, frame, scroll: 0, last_path: Vec::new() }
    }

    pub fn layout(&self, root: &Menu, state: &MenuState) -> MenuLayout {
        let font = &self.font;
        let size = self.style.font_size;
        let width = |s: &str| measure(s, font, size).width;
        let m = Metrics { width: &width, line_height: line_height(font, size) };
        layout(state.current(root), &state.titles(root), state.cursor, self.scroll, &self.style, &self.frame, &m)
    }

    /// Keeps the cursor in view; call after every press.
    pub fn update(&mut self, root: &Menu, state: &MenuState) {
        if state.path != self.last_path {
            self.scroll = 0;
            self.last_path = state.path.clone();
        }
        self.scroll = self.layout(root, state).scroll;
    }

    pub fn draw(&self, root: &Menu, state: &MenuState) {
        if !state.open {
            return;
        }
        let s = &self.style;
        let l = self.layout(root, state);
        let menu = state.current(root);
        draw_rectangle(l.rect.x, l.rect.y, l.rect.w, l.rect.h, s.background);
        draw_rectangle_lines(l.rect.x, l.rect.y, l.rect.w, l.rect.h, s.border_width, s.border);
        let font = &self.font;
        let ascent = measure("Hl", font, s.font_size).offset_y;
        let line_y = if s.show_header {
            draw_text_weight(&l.header, l.header_rect.x, l.header_rect.y + ascent, font, s.font_size, s.header, s.bold);
            let y = l.header_rect.y + l.header_rect.h + s.row_gap;
            draw_line(l.rect.x + s.border_width, y, l.rect.x + l.rect.w - s.border_width, y, 1.0, s.border);
            y
        } else {
            l.rect.y + s.border_width
        };
        for row in &l.rows {
            let enabled = menu.items[row.index].enabled;
            draw_option(row.rect, &row.label, row.index == state.cursor, enabled, &s.look, font, s.font_size, s.bold);
        }
        let mark = f32::from(s.font_size) * 0.4;
        let cx = l.rect.x + l.rect.w - s.border_width - s.padding - mark;
        if l.more_above {
            draw_mark(cx, line_y + mark * 0.5 + 2.0, mark, true, s.border);
        }
        if l.more_below {
            draw_mark(cx, l.rect.y + l.rect.h - s.border_width - mark * 0.5 - 1.0, mark, false, s.border);
        }
    }

    /// Developer overlay: row rects and the header area.
    pub fn draw_guides(&self, root: &Menu, state: &MenuState) {
        if !state.open {
            return;
        }
        let l = self.layout(root, state);
        draw_rectangle_lines(l.header_rect.x, l.header_rect.y, l.header_rect.w, l.header_rect.h, 1.0, SKYBLUE);
        for row in &l.rows {
            draw_rectangle_lines(row.rect.x, row.rect.y, row.rect.w, row.rect.h, 1.0, if row.cut { RED } else { GREEN });
        }
        let label = format!("scroll {}  rows {}/{}", l.scroll, l.rows.len(), state.current(root).items.len());
        draw_text(&label, l.rect.x, l.rect.y + l.rect.h + 14.0, 16.0, MAGENTA);
    }

    /// Layout rules that must always hold.
    pub fn check(&self, root: &Menu, state: &MenuState) -> Vec<String> {
        let mut problems = Vec::new();
        if !state.is_valid(root) {
            problems.push(format!("path {:?} cursor {} don't fit the tree", state.path, state.cursor));
            return problems;
        }
        if !state.open {
            return problems;
        }
        let l = self.layout(root, state);
        let screen = Rect::new(0.0, 0.0, crate::engine::screen::SIZE.x, crate::engine::screen::SIZE.y);
        if !screen.contains(l.rect.point()) || !screen.contains(l.rect.point() + l.rect.size()) {
            problems.push(format!("box {:?} goes off screen", l.rect));
        }
        let edge = self.style.border_width + self.style.padding;
        if let Some(r) = l.rows.iter().find(|r| r.rect.bottom() > l.rect.bottom() - edge + 0.5) {
            problems.push(format!("item {} spills below the box", r.index));
        }
        if !state.current(root).items.is_empty() && !l.rows.iter().any(|r| r.index == state.cursor) {
            problems.push(format!("cursor {} is scrolled out of view", state.cursor));
        }
        // Labels cut to fit the max width are intended (shown red in the guides).
        for (i, a) in l.rows.iter().enumerate() {
            for b in &l.rows[i + 1..] {
                if a.rect.overlaps(&b.rect) {
                    problems.push(format!("items {} and {} overlap", a.index, b.index));
                }
            }
        }
        problems
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::menu::Item;

    /// 20 px lines.
    fn metrics<'a>(width: &'a dyn Fn(&str) -> f32) -> Metrics<'a> {
        Metrics { width, line_height: 20.0 }
    }

    fn style() -> MenuStyle {
        MenuStyle { font_size: 20, border_width: 2.0, padding: 8.0, row_gap: 4.0, col_gap: 16.0, ..MenuStyle::default() }
    }

    /// 10 px per character.
    fn chars(s: &str) -> f32 {
        s.chars().count() as f32 * 10.0
    }

    /// Edge 10, header 28: 160 − 20 − 28 = 112 px of list, (112 + 4) / 24 → 4 rows.
    const BOX: Rect = Rect { x: 40.0, y: 410.0, w: 720.0, h: 160.0 };

    #[test]
    fn the_box_is_always_the_dialogue_rect() {
        for n in [1, 3, 40] {
            let menu = Menu::list("M", (0..n).map(|i| Item::leaf(&format!("{i}"))).collect());
            let l = layout(&menu, &["M"], 0, 0, &style(), &Frame::Fixed(BOX), &metrics(&chars));
            assert_eq!(l.rect, BOX);
            assert_eq!(l.rows.len(), n.min(4));
            assert!(l.rows.iter().all(|r| r.rect.bottom() <= BOX.bottom() - 10.0));
        }
    }

    #[test]
    fn centered_box_fits_its_content() {
        let frame = Frame::Centered { center: vec2(400.0, 300.0), min_width: 0.0, max_width: 400.0, max_rows: 3 };
        let menu = Menu::list("Bag", vec![Item::leaf("Rope"), Item::leaf("Lantern")]);
        let l = layout(&menu, &["Bag"], 0, 0, &style(), &frame, &metrics(&chars));
        // inner = arrow (12) + "Lantern" (70); edge 10 each side.
        assert_eq!(l.rect.w, 12.0 + 70.0 + 20.0);
        // header row (24) + gap (4) + 2 rows (2×24 − 4) + edges (20).
        assert_eq!(l.rect.h, 24.0 + 4.0 + 44.0 + 20.0);
        assert_eq!(l.rect.center(), vec2(400.0, 300.0));
        // Without the header it's 28 px shorter; scrolling adds room for the marks.
        let bare = MenuStyle { show_header: false, ..style() };
        assert_eq!(layout(&menu, &["Bag"], 0, 0, &bare, &frame, &metrics(&chars)).rect.h, 64.0);
        let long = Menu::list("L", (0..9).map(|i| Item::leaf(&format!("{i}"))).collect());
        let l = layout(&long, &["L"], 0, 0, &bare, &frame, &metrics(&chars));
        assert_eq!(l.rows.len(), 3);
        assert_eq!(l.rect.w, 12.0 + 10.0 + (8.0 + 6.0) + 20.0);
        let wide = Frame::Centered { center: vec2(400.0, 300.0), min_width: 240.0, max_width: 400.0, max_rows: 3 };
        assert_eq!(layout(&menu, &["Bag"], 0, 0, &style(), &wide, &metrics(&chars)).rect.w, 240.0);
    }

    #[test]
    fn rows_and_columns_are_spaced() {
        let menu = Menu::list("Bag", vec![Item::leaf("Rope"), Item::leaf("Lantern")]);
        let l = layout(&menu, &["Bag"], 0, 0, &style(), &Frame::Fixed(BOX), &metrics(&chars));
        assert_eq!(l.rows[0].rect, Rect::new(50.0, 410.0 + 10.0 + 28.0, 700.0, 20.0));
        assert_eq!(l.rows[1].rect.y - l.rows[0].rect.y, 24.0);
        let items = (0..7).map(|i| Item::leaf(&format!("i{i}"))).collect();
        let grid = Menu::grid("G", 3, items);
        let l = layout(&grid, &["G"], 0, 0, &style(), &Frame::Fixed(BOX), &metrics(&chars));
        assert_eq!(l.rows.len(), 7);
        assert!((l.rows[1].rect.x - l.rows[0].rect.x - (l.rows[0].rect.w + 16.0)).abs() < 1e-3);
        assert_eq!(l.rows[6].rect.x, l.rows[0].rect.x);
    }

    #[test]
    fn uppercase_applies_to_labels_and_header() {
        let menu = Menu::list("Bag", vec![Item::leaf("Rope")]);
        let up = MenuStyle { uppercase: true, ..style() };
        let l = layout(&menu, &["Bag"], 0, 0, &up, &Frame::Fixed(BOX), &metrics(&chars));
        assert_eq!((l.header.as_str(), l.rows[0].label.as_str()), ("BAG", "ROPE"));
    }

    #[test]
    fn long_lists_scroll_with_the_cursor() {
        assert_eq!(scroll_for(0, 0, 4, 10), 0);
        assert_eq!(scroll_for(3, 0, 4, 10), 1); // keep one row below
        assert_eq!(scroll_for(9, 0, 4, 10), 6); // clamped at the end
        assert_eq!(scroll_for(5, 6, 4, 10), 4); // one row above
        assert_eq!(scroll_for(2, 0, 4, 3), 0); // everything fits
        let items = (0..10).map(|i| Item::leaf(&format!("{i}"))).collect();
        let menu = Menu::list("L", items);
        let l = layout(&menu, &["L"], 9, 0, &style(), &Frame::Fixed(BOX), &metrics(&chars));
        assert!(l.more_above && !l.more_below);
        assert!(l.rows.iter().any(|r| r.index == 9));
    }

    #[test]
    fn long_text_is_cut_and_breadcrumb_drops_the_front() {
        let (s, cut) = cut_to_fit("abcdefghij", 60.0, &chars);
        assert_eq!((s.as_str(), cut), ("abcd..", true));
        assert_eq!(breadcrumb(&["A", "B", "C"], 100.0, &chars), "A > B > C");
        assert_eq!(breadcrumb(&["Alpha", "Beta", "C"], 100.0, &chars), ".. > C");
        let menu = Menu::list("M", vec![Item::leaf(&"x".repeat(80))]);
        let l = layout(&menu, &["M"], 0, 0, &style(), &Frame::Fixed(BOX), &metrics(&chars));
        assert!(l.rows[0].cut);
    }
}

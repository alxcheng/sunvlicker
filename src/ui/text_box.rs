//! A bordered box that types out word-wrapped, flipped text.

use macroquad::prelude::*;

use crate::ui::colors::OFF_WHITE;
use crate::ui::glyphs::{draw_text_weight, measure};

/// Font size long text is paged at: if the text doesn't fit even with
/// `FIT_TOLERANCE`, it is split into pages at this size.
const MIN_FONT_SIZE: u16 = 16;

/// How many sizes below `MIN_FONT_SIZE` a box may shrink to fit everything on
/// one page, rather than page (e.g. a poem one line too long). Ticket T001.
const FIT_TOLERANCE: u16 = 4;

/// Where dialogue appears on the game screen. Menus use the same rect, so
/// only one of the two is ever on screen.
pub const DIALOGUE_RECT: Rect = Rect { x: 40.0, y: 410.0, w: 720.0, h: 160.0 };

/// How a text box looks. Clone it to give several boxes the same style.
#[derive(Clone)]
pub struct BoxStyle {
    pub font: Font,
    /// Preferred (maximum) font size; shrinks if the text doesn't fit.
    pub font_size: u16,
    pub background: Color,
    pub border_color: Color,
    pub text_color: Color,
    pub border_width: f32,
    /// Space between the border and the text.
    pub padding: f32,
    /// Heavier text (drawn twice, 1 px apart).
    pub bold: bool,
}

impl BoxStyle {
    /// Default look: white text and border on black, size 32.
    pub fn new(font: Font) -> Self {
        Self {
            font,
            font_size: 32,
            background: BLACK,
            border_color: OFF_WHITE,
            text_color: OFF_WHITE,
            border_width: 2.0,
            padding: 8.0,
            bold: false,
        }
    }
}

/// A character the typewriter just revealed: which one, its index on the
/// page (0-based, line breaks not counted), and the page's character count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Revealed {
    pub c: char,
    pub index: usize,
    pub total: usize,
}

/// Text laid out in a box. The font size is fitted once, when the box is made.
/// The box only tracks how much text is visible; `Dialogue` decides when to step.
pub struct TextBox {
    rect: Rect,
    style: BoxStyle,
    /// Font size actually used, after shrinking to fit.
    fit_size: u16,
    /// The wrapped text, split into pages that each fit in the box.
    pages: Vec<Vec<String>>,
    /// Index of the page being shown.
    page: usize,
    /// Rows that fit in the box at `fit_size`; 0 if the box is too small for any.
    rows: usize,
    /// Number of characters currently visible on this page.
    shown: usize,
}

impl TextBox {
    /// Lays out `text` in `rect` at the largest font size (up to the style's) at
    /// which it all fits on one page, shrinking at most `FIT_TOLERANCE` sizes
    /// below `MIN_FONT_SIZE`. If it never fits, it is paged at `MIN_FONT_SIZE`.
    pub fn new(rect: Rect, style: BoxStyle, text: &str) -> Self {
        let text = text.trim_end();
        let inner = inner_rect(rect, &style);
        let layout = |size: u16| wrap(text, inner.w, |s| measure(s, &style.font, size).width);
        // 0 when not even one row fits (negative sizes saturate to 0).
        let rows = |size: u16| (inner.h / line_height(&style.font, size)).floor() as usize;

        let fits = |size: u16| layout(size).len() <= rows(size);
        let fit_size = fit_size(style.font_size, MIN_FONT_SIZE, FIT_TOLERANCE, fits)
            .unwrap_or_else(|| MIN_FONT_SIZE.min(style.font_size));
        let rows = rows(fit_size);
        let pages = paginate(layout(fit_size), rows);

        Self { rect, style, fit_size, pages, page: 0, rows, shown: 0 }
    }

    /// Layout rules that must always hold. Each broken rule is one message.
    /// Used by the probe (src/dev/probe.rs) every frame.
    pub fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let s = &self.style;
        let inner = inner_rect(self.rect, s);
        let line_height = line_height(&s.font, self.fit_size);

        if inner.w <= 0.0 || inner.h <= 0.0 {
            problems.push(format!(
                "box {:.0}x{:.0} has no room for text inside border + padding ({:.0} per side)",
                self.rect.w, self.rect.h, s.border_width + s.padding,
            ));
        } else if inner.h + 0.5 < line_height {
            problems.push(format!(
                "text area is {:.0}px tall but one row needs {:.0}px; text overflows the box",
                inner.h, line_height,
            ));
        }
        if self.fit_size > s.font_size {
            problems.push(format!("font {} is above the requested max {}", self.fit_size, s.font_size));
        }
        for (p, page) in self.pages.iter().enumerate() {
            if page.len() > self.rows {
                problems.push(format!("page {} has {} rows; box fits {}", p + 1, page.len(), self.rows));
            }
            if page.first().is_some_and(|l| l.trim().is_empty()) {
                problems.push(format!("page {} starts with a blank row", p + 1));
            }
            for line in page {
                let width = measure(line, &s.font, self.fit_size).width;
                if width > inner.w + 0.5 && line.chars().count() > 1 {
                    problems.push(format!(
                        "page {}: {line:?} is {width:.0}px wide; text area is {:.0}px",
                        p + 1,
                        inner.w,
                    ));
                }
            }
        }
        if self.shown > self.total_chars() {
            problems.push(format!("shown {} > {} chars on the page", self.shown, self.total_chars()));
        }
        problems
    }

    /// Developer overlay: text area, row baselines and measured line widths.
    pub fn draw_guides(&self) {
        let s = &self.style;
        let inner = inner_rect(self.rect, s);
        let line_height = line_height(&s.font, self.fit_size);
        let ascent = measure("Hl", &s.font, self.fit_size).offset_y;

        draw_rectangle_lines(inner.x, inner.y, inner.w, inner.h, 1.0, GREEN);
        for row in 0..self.rows {
            let top = inner.y + row as f32 * line_height;
            draw_line(inner.x, top, inner.x + inner.w, top, 1.0, Color::new(1.0, 1.0, 1.0, 0.15));
            let baseline = top + ascent;
            draw_line(inner.x, baseline, inner.x + inner.w, baseline, 1.0, Color::new(1.0, 0.2, 0.2, 0.6));
        }
        for (row, line) in self.lines().iter().enumerate() {
            let width = measure(line, &s.font, self.fit_size).width;
            let y = inner.y + row as f32 * line_height + ascent + 2.0;
            draw_line(inner.x, y, inner.x + width, y, 2.0, SKYBLUE);
        }
        let label = format!("font {}  rows {}  page {}/{}", self.fit_size, self.rows, self.page + 1, self.pages.len());
        draw_text(&label, self.rect.x + 4.0, self.rect.y + self.rect.h + 12.0, 16.0, MAGENTA);
    }

    /// Lines on the current page.
    fn lines(&self) -> &[String] {
        &self.pages[self.page]
    }

    fn total_chars(&self) -> usize {
        self.lines().iter().map(|l| l.chars().count()).sum()
    }

    /// Whether the page being shown is the last one.
    pub fn is_last_page(&self) -> bool {
        self.page + 1 >= self.pages.len()
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// Moves to the next page, hidden. Returns false if this was the last page.
    pub fn next_page(&mut self) -> bool {
        if self.page + 1 >= self.pages.len() {
            return false;
        }
        self.page += 1;
        self.shown = 0;
        true
    }

    /// Reveals one more character and returns it, or `None` if the page is
    /// already fully shown.
    pub fn step(&mut self) -> Option<Revealed> {
        let c = self.lines().iter().flat_map(|l| l.chars()).nth(self.shown)?;
        self.shown += 1;
        Some(Revealed { c, index: self.shown - 1, total: self.total_chars() })
    }

    pub fn show_all(&mut self) {
        self.shown = self.total_chars();
    }

    /// Back to the first page, with all text hidden.
    pub fn reset(&mut self) {
        self.page = 0;
        self.shown = 0;
    }

    pub fn is_done(&self) -> bool {
        self.shown >= self.total_chars()
    }

    /// One-line summary for the debug window and feedback captures.
    pub fn debug_state(&self) -> String {
        format!(
            "font {} (max {})  page {}/{}  shown {}/{}",
            self.fit_size,
            self.style.font_size,
            self.page + 1,
            self.pages.len(),
            self.shown,
            self.total_chars(),
        )
    }

    pub fn draw(&self) {
        let (r, s) = (self.rect, &self.style);
        draw_rectangle(r.x, r.y, r.w, r.h, s.background);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, s.border_width, s.border_color);

        // Each row's baseline (never drawn): row top + the font's ascent.
        let inner = inner_rect(r, s);
        let line_height = line_height(&s.font, self.fit_size);
        let ascent = measure("Hl", &s.font, self.fit_size).offset_y;

        let mut remaining = self.shown;
        for (i, line) in self.lines().iter().enumerate() {
            if remaining == 0 {
                break;
            }
            let n = line.chars().count().min(remaining);
            let end = line.char_indices().nth(n).map_or(line.len(), |(b, _)| b);
            let baseline = inner.y + i as f32 * line_height + ascent;
            draw_text_weight(&line[..end], inner.x, baseline, &s.font, self.fit_size, s.text_color, s.bold);
            remaining -= n;
        }
    }
}

/// Area inside the border and padding where text goes.
fn inner_rect(rect: Rect, style: &BoxStyle) -> Rect {
    let m = style.border_width + style.padding;
    Rect::new(rect.x + m, rect.y + m, rect.w - 2.0 * m, rect.h - 2.0 * m)
}

/// Height of one text row. Measured on tall and descending letters so flipped
/// letters hanging below the baseline still fit.
/// Distance between rows of text at `size`.
pub fn line_height(font: &Font, size: u16) -> f32 {
    measure("Hlgy", font, size).height * 1.2
}

/// Wraps `text` to `max_w`, where `width` measures a string: a new row at every
/// `\n`, then by word, breaking mid-word only if a word is wider than `max_w`.
fn wrap(text: &str, max_w: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let fits = |s: &str| width(s) <= max_w;

    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        // Splitting on ' ' (not whitespace) keeps leading spaces as indentation.
        for (i, word) in paragraph.split(' ').enumerate() {
            let candidate = if i == 0 { word.to_owned() } else { format!("{line} {word}") };
            if i == 0 || fits(&candidate) {
                line = candidate;
            } else {
                lines.push(std::mem::replace(&mut line, word.to_owned()));
            }
            // A single word wider than the box: cut it into pieces that fit.
            while !fits(&line) && line.chars().count() > 1 {
                let cut = line
                    .char_indices()
                    .skip(1)
                    .map(|(b, _)| b)
                    .take_while(|&b| fits(&line[..b]))
                    .last()
                    .unwrap_or_else(|| line.chars().next().unwrap().len_utf8());
                let rest = line.split_off(cut);
                lines.push(std::mem::replace(&mut line, rest));
            }
        }
        lines.push(line);
    }
    lines
}

/// The font size to lay text out at: the largest size from `max` down to
/// `min - tolerance` (never below 1) for which `fits(size)` holds. `min` is
/// capped at `max`, so a box asking for a small size never grows. `None` means
/// nothing fits and the caller pages at `min`.
fn fit_size(max: u16, min: u16, tolerance: u16, fits: impl Fn(u16) -> bool) -> Option<u16> {
    let floor = min.min(max).saturating_sub(tolerance).max(1);
    (floor..=max).rev().find(|&size| fits(size))
}

/// Splits `lines` into pages of at most `rows` lines. Blank lines that would
/// start a page are dropped, so no page opens with an empty gap. With 0 rows
/// nothing fits, so the result is one empty page.
fn paginate(lines: Vec<String>, rows: usize) -> Vec<Vec<String>> {
    let mut pages = vec![Vec::new()];
    if rows == 0 {
        return pages;
    }
    for line in lines {
        if pages.last().is_some_and(|p: &Vec<String>| p.len() >= rows) {
            pages.push(Vec::new());
        }
        let page = pages.last_mut().unwrap();
        if page.is_empty() && line.trim().is_empty() {
            continue;
        }
        page.push(line);
    }
    // Only blank lines followed the last full page.
    if pages.len() > 1 && pages.last().is_some_and(Vec::is_empty) {
        pages.pop();
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::{fit_size, paginate, wrap};

    #[test]
    fn fit_size_prefers_largest_then_tolerance_then_pages() {
        // Fits at the requested max.
        assert_eq!(fit_size(32, 16, 4, |_| true), Some(32));
        // First fits at 13: below the minimum but within tolerance (T001).
        assert_eq!(fit_size(32, 16, 4, |s| s <= 13), Some(13));
        // Would need 11: beyond tolerance, so the caller pages at the minimum.
        assert_eq!(fit_size(32, 16, 4, |s| s <= 11), None);
        // Requested max under the minimum: tolerance counts down from the max.
        assert_eq!(fit_size(10, 16, 4, |s| s <= 6), Some(6));
        assert_eq!(fit_size(10, 16, 4, |s| s <= 5), None);
        // Never below size 1.
        assert_eq!(fit_size(3, 16, 4, |s| s == 1), Some(1));
    }

    fn strings(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn paginates_into_pages_of_rows() {
        assert_eq!(paginate(strings(&["a", "b", "c"]), 2), [strings(&["a", "b"]), strings(&["c"])]);
    }

    #[test]
    fn pages_never_start_blank() {
        assert_eq!(paginate(strings(&["a", "b", "", "c"]), 2), [strings(&["a", "b"]), strings(&["c"])]);
        assert_eq!(paginate(strings(&["a", "b", "", ""]), 2), [strings(&["a", "b"])]);
    }

    #[test]
    fn short_text_is_one_page_and_keeps_inner_blanks() {
        assert_eq!(paginate(strings(&["a", "", "b"]), 5), [strings(&["a", "", "b"])]);
        assert_eq!(paginate(Vec::new(), 3), [Vec::<String>::new()]);
    }

    #[test]
    fn zero_rows_gives_one_empty_page() {
        assert_eq!(paginate(strings(&["a", "b"]), 0), [Vec::<String>::new()]);
    }

    /// Wraps with every character 1 unit wide.
    fn wrap_chars(text: &str, max_w: f32) -> Vec<String> {
        wrap(text, max_w, |s| s.chars().count() as f32)
    }

    #[test]
    fn newlines_start_rows_and_keep_blank_lines() {
        assert_eq!(wrap_chars("a\n\nb", 10.0), ["a", "", "b"]);
    }

    #[test]
    fn keeps_leading_indentation() {
        assert_eq!(wrap_chars("    goat-footed", 20.0), ["    goat-footed"]);
    }

    #[test]
    fn wraps_by_word() {
        assert_eq!(wrap_chars("aaa bbb ccc", 7.0), ["aaa bbb", "ccc"]);
    }

    #[test]
    fn splits_words_wider_than_the_box() {
        assert_eq!(wrap_chars("abcdefghij", 4.0), ["abcd", "efgh", "ij"]);
        assert_eq!(wrap_chars("abcdef gh", 4.0), ["abcd", "ef", "gh"]);
    }
}

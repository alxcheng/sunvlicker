//! Always-visible battle numbers: party cards beside the menu box, two
//! stacked on each side (name, HP and MP as numbers and bars) and an HP label under each
//! enemy. Previews show what an action would change ("HP 40>95").
//! Spec: docs/spec/turn_order.md (HUD).

use macroquad::prelude::*;

use crate::ui::colors::{with_alpha, OFF_WHITE};
use crate::ui::glyphs::{draw_text_weight, measure};

/// Battle numbers are drawn bold (T035: plain text looked faint).
fn draw_flipped_text(text: &str, x: f32, y: f32, font: &Font, size: u16, color: Color) {
    draw_text_weight(text, x, y, font, size, color, true);
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Card {
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub mp: i32,
    pub max_mp: i32,
    /// Whose turn it is (thick frame).
    pub active: bool,
    /// Under the target cursor (name band inverted).
    pub targeted: bool,
    /// HP / MP the highlighted action would leave.
    pub hp_to: Option<i32>,
    pub mp_to: Option<i32>,
    /// Sideways offset this frame (hit shake).
    pub shake: f32,
}

pub const FONT_SIZE: u16 = 16;
pub const GAP: f32 = 8.0;

/// Up to four cards beside `menu`, `width` wide: two stacked on the left,
/// then two on the right, filling left-top, left-bottom, right-top,
/// right-bottom (T027). Each is half the menu's height minus half a gap.
pub fn side_card_rects(n: usize, menu: Rect, width: f32) -> Vec<Rect> {
    let h = (menu.h - GAP) / 2.0;
    (0..n.min(4))
        .map(|i| {
            let x = if i < 2 { menu.x - GAP - width } else { menu.x + menu.w + GAP };
            Rect::new(x, menu.y + (i % 2) as f32 * (h + GAP), width, h)
        })
        .collect()
}

/// "HP 40/110", or "HP 40>95/110" with a preview.
pub fn stat_text(label: &str, now: i32, to: Option<i32>, max: i32) -> String {
    match to {
        Some(t) if t != now => format!("{label} {now}>{t}/{max}"),
        _ => format!("{label} {now}/{max}"),
    }
}

pub fn draw_cards(cards: &[Card], rects: &[Rect], font: &Font) {
    let size = FONT_SIZE;
    let ascent = measure("H", font, size).offset_y;
    for (c, r) in cards.iter().zip(rects) {
        let r = Rect::new(r.x + c.shake.round(), r.y, r.w, r.h);
        let line = (r.h - 6.0) / 3.0;
        let down = c.hp <= 0;
        let ink = if down { with_alpha(OFF_WHITE, 0.4) } else { OFF_WHITE };
        draw_rectangle(r.x, r.y, r.w, r.h, BLACK);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, if c.active { 6.0 } else { 2.0 }, ink);
        let name_y = r.y + 3.0;
        if c.targeted {
            draw_rectangle(r.x, r.y, r.w, line + 3.0, OFF_WHITE);
        }
        let name_ink = if c.targeted { BLACK } else { ink };
        draw_flipped_text(&c.name, r.x + 8.0, name_y + (line + ascent) / 2.0, font, size, name_ink);
        if down {
            let w = measure("DOWN", font, size).width;
            draw_flipped_text("DOWN", r.x + r.w - 8.0 - w, name_y + (line + ascent) / 2.0, font, size, ink);
        }
        for (i, (label, now, to, max)) in [("HP", c.hp, c.hp_to, c.max_hp), ("MP", c.mp, c.mp_to, c.max_mp)].into_iter().enumerate() {
            let y = name_y + line * (i + 1) as f32;
            draw_flipped_text(&stat_text(label, now, to, max), r.x + 8.0, y + (line + ascent) / 2.0, font, size, ink);
            let bar = Rect::new(r.x + r.w - 8.0 - 44.0, y + line / 2.0 - 3.0, 44.0, 6.0);
            draw_bar(bar, now, to, max, ink);
        }
    }
}

/// A bar: filled to `now`; a preview outlines the part `to` adds or removes.
pub fn draw_bar(r: Rect, now: i32, to: Option<i32>, max: i32, color: Color) {
    let frac = |v: i32| if max <= 0 { 0.0 } else { (v as f32 / max as f32).clamp(0.0, 1.0) };
    draw_rectangle_lines(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, 2.0, with_alpha(color, 0.5));
    let shown = to.map_or(now, |t| t.min(now));
    draw_rectangle(r.x, r.y, r.w * frac(shown), r.h, color);
    if let Some(t) = to {
        let (a, b) = (frac(now.min(t)), frac(now.max(t)));
        if b > a {
            draw_rectangle_lines(r.x + r.w * a, r.y, r.w * (b - a), r.h, 2.0, color);
        }
    }
}

/// Size of an enemy HP label.
pub fn enemy_label_size(emphasized: bool) -> Vec2 {
    if emphasized { vec2(132.0, 34.0) } else { vec2(112.0, 28.0) }
}

/// HP numbers and a bar, centered under an enemy's feet at (`center_x`, `top`).
pub fn draw_enemy_hp(center_x: f32, top: f32, hp: i32, max: i32, emphasized: bool, font: &Font) {
    let size = if emphasized { 20 } else { FONT_SIZE };
    let s = enemy_label_size(emphasized);
    let r = Rect::new(center_x - s.x / 2.0, top, s.x, s.y);
    draw_rectangle(r.x, r.y, r.w, r.h, with_alpha(BLACK, 0.8));
    if emphasized {
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0, OFF_WHITE);
    }
    let text = format!("HP {hp}/{max}");
    let d = measure(&text, font, size);
    draw_flipped_text(&text, center_x - d.width / 2.0, r.y + 4.0 + d.offset_y, font, size, OFF_WHITE);
    draw_bar(Rect::new(r.x + 8.0, r.y + r.h - 9.0, r.w - 16.0, 5.0), hp, None, max, OFF_WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_fill_left_top_left_bottom_right_top_right_bottom() {
        let menu = Rect::new(200.0, 410.0, 400.0, 160.0);
        let r = side_card_rects(4, menu, 180.0);
        assert_eq!(r[0], Rect::new(12.0, 410.0, 180.0, 76.0));
        assert_eq!(r[1], Rect::new(12.0, 494.0, 180.0, 76.0));
        assert_eq!(r[2], Rect::new(608.0, 410.0, 180.0, 76.0));
        assert_eq!(r[3], Rect::new(608.0, 494.0, 180.0, 76.0));
    }

    #[test]
    fn stat_text_shows_previews() {
        assert_eq!(stat_text("HP", 40, None, 110), "HP 40/110");
        assert_eq!(stat_text("HP", 40, Some(95), 110), "HP 40>95/110");
        assert_eq!(stat_text("MP", 12, Some(12), 30), "MP 12/30");
    }
}

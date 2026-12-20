//! Damage numbers: each digit pops up and falls back down, one after another
//! from the left (T039), then (if `bounces` is on) hops again, smaller each
//! time, then holds and vanishes. Drawn in glyph
//! writing, one opaque color with a black outline: damage in DAMAGE_RED,
//! healing in HEAL_GREEN (T040). Spec: docs/spec/effects.md.

use macroquad::prelude::*;

use crate::ui::glyphs::{draw_flipped_text, measure};

#[derive(Debug, Clone, PartialEq)]
pub struct NumberStyle {
    pub font_size: u16,
    /// How high a digit pops, px.
    pub rise: f32,
    /// Seconds from popping up to landing back.
    pub hop: f32,
    /// Hop again after landing (off = one pop and fall).
    pub bounces: bool,
    /// Extra hops when `bounces` is on.
    pub bounce_count: u32,
    /// Each extra hop's height as a share of the one before (its time
    /// shrinks by the square root, like a falling ball).
    pub bounce: f32,
    /// Seconds between one digit's start and the next.
    pub stagger: f32,
    /// Seconds the whole number stays after the last digit has settled.
    pub hold: f32,
}

impl Default for NumberStyle {
    fn default() -> Self {
        // The user's tuned settings (T040).
        Self { font_size: 38, rise: 25.0, hop: 0.3, bounces: true, bounce_count: 2, bounce: 0.3, stagger: 0.07, hold: 0.8 }
    }
}

impl NumberStyle {
    /// Every hop: (height, seconds), the first one full size.
    fn hops(&self) -> Vec<(f32, f32)> {
        let extra = if self.bounces { self.bounce_count } else { 0 };
        let k = self.bounce.clamp(0.0, 1.0);
        (0..=extra).map(|i| (self.rise * k.powi(i as i32), self.hop * k.sqrt().powi(i as i32))).collect()
    }

    /// Seconds one digit moves.
    fn moving(&self) -> f32 {
        self.hops().iter().map(|h| h.1).sum()
    }

    /// Seconds the number `digits` long is on screen.
    pub fn duration(&self, digits: usize) -> f32 {
        digits.saturating_sub(1) as f32 * self.stagger + self.moving() + self.hold
    }
}

/// Height above its resting line of a digit `u` seconds after it starts:
/// `None` before it starts. Hops one after another: hop i is a parabola
/// `4·h·(v/d)·(1−v/d)` with height `rise·bounce^i` over `hop·√bounce^i`
/// (only hop 0 when `bounces` is off); then 0 for good.
pub fn digit_lift(u: f32, s: &NumberStyle) -> Option<f32> {
    if u < 0.0 {
        return None;
    }
    let mut v = u;
    for (h, d) in s.hops() {
        if v < d && d > 0.0 {
            return Some(4.0 * h * (v / d) * (1.0 - v / d));
        }
        v -= d;
    }
    Some(0.0)
}

/// Sliders for every lever of `s`, for debug windows.
pub fn style_ui(ui: &mut macroquad::ui::Ui, s: &mut NumberStyle) {
    use macroquad::ui::hash;
    let mut size = f32::from(s.font_size);
    ui.slider(hash!(), "number size", 12.0..48.0, &mut size);
    s.font_size = size.round() as u16;
    ui.slider(hash!(), "rise px", 0.0..60.0, &mut s.rise);
    ui.slider(hash!(), "hop s", 0.05..1.0, &mut s.hop);
    ui.checkbox(hash!(), "multiple hops", &mut s.bounces);
    let mut count = s.bounce_count as f32;
    ui.slider(hash!(), "extra hops", 1.0..5.0, &mut count);
    s.bounce_count = count.round() as u32;
    ui.slider(hash!(), "hop shrink", 0.05..0.9, &mut s.bounce);
    ui.slider(hash!(), "stagger s", 0.0..0.3, &mut s.stagger);
    ui.slider(hash!(), "hold s", 0.0..2.0, &mut s.hold);
}

/// A number (or a word, like MISS) on screen: its text, where its baseline
/// sits, color, age.
#[derive(Debug, Clone, PartialEq)]
pub struct Popup {
    pub text: String,
    pub at: Vec2,
    pub color: Color,
    pub t: f32,
}

/// Ages every popup and drops the ones whose time is up.
pub fn update_popups(popups: &mut Vec<Popup>, dt: f32, s: &NumberStyle) {
    for p in popups.iter_mut() {
        p.t += dt;
    }
    popups.retain(|p| p.t <= s.duration(p.text.chars().count()));
}

pub fn draw_popups(popups: &[Popup], s: &NumberStyle, font: &Font) {
    for p in popups {
        draw_str(&p.text, p.at.x, p.at.y, p.t, s, font, p.color);
    }
}

/// Draws `value` centered on `center_x`, resting on baseline `y`, `t`
/// seconds after it appeared. Nothing once `t` passes the duration.
pub fn draw(value: i32, center_x: f32, y: f32, t: f32, s: &NumberStyle, font: &Font, color: Color) {
    draw_str(&value.to_string(), center_x, y, t, s, font, color);
}

/// `draw` for any text: each character pops in turn.
pub fn draw_str(text: &str, center_x: f32, y: f32, t: f32, s: &NumberStyle, font: &Font, color: Color) {
    let digits: Vec<char> = text.chars().collect();
    if t < 0.0 || t > s.duration(digits.len()) {
        return;
    }
    let total = measure(text, font, s.font_size).width;
    let mut x = center_x - total / 2.0;
    let mut buf = [0u8; 4];
    for (i, c) in digits.iter().enumerate() {
        let d = c.encode_utf8(&mut buf);
        let w = measure(d, font, s.font_size).width;
        if let Some(lift) = digit_lift(t - i as f32 * s.stagger, s) {
            let (dx, dy) = (x.round(), (y - lift).round());
            for (ox, oy) in [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0), (-2.0, -2.0), (2.0, 2.0), (-2.0, 2.0), (2.0, -2.0)] {
                draw_flipped_text(d, dx + ox, dy + oy, font, s.font_size, BLACK);
            }
            draw_flipped_text(d, dx, dy, font, s.font_size, color);
            draw_flipped_text(d, dx + 1.0, dy, font, s.font_size, color);
        }
        x += w;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_pop_up_and_fall_once_in_turn() {
        let s = NumberStyle { bounces: false, ..NumberStyle::default() };
        assert_eq!(digit_lift(-0.01, &s), None);
        assert_eq!(digit_lift(0.0, &s), Some(0.0));
        assert!((digit_lift(s.hop / 2.0, &s).unwrap() - s.rise).abs() < 1e-3, "peak");
        assert!(digit_lift(s.hop, &s).unwrap().abs() < 1e-3, "lands");
        // Bounces off: down for good after landing.
        for k in 1..20 {
            assert_eq!(digit_lift(s.hop + k as f32 * 0.02, &s), Some(0.0));
        }
        // Bounces on: two more hops, each 0.3 as high and √0.3 as long.
        let b = NumberStyle { bounces: true, bounce_count: 2, bounce: 0.3, ..NumberStyle::default() };
        let d1 = b.hop * b.bounce.sqrt();
        let d2 = d1 * b.bounce.sqrt();
        assert!((digit_lift(b.hop + d1 / 2.0, &b).unwrap() - b.rise * 0.3).abs() < 1e-3);
        assert!((digit_lift(b.hop + d1 + d2 / 2.0, &b).unwrap() - b.rise * 0.09).abs() < 1e-3);
        assert_eq!(digit_lift(b.hop + d1 + d2 + 0.01, &b), Some(0.0));
        assert!((b.duration(1) - (b.hop + d1 + d2 + b.hold)).abs() < 1e-5);
        // The second digit starts `stagger` later: still waiting at t = 0.03.
        assert_eq!(digit_lift(0.03 - s.stagger, &s), None);
        assert!((s.duration(3) - (2.0 * s.stagger + s.hop + s.hold)).abs() < 1e-5);
    }
}

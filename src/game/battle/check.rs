//! Success checks: an action can hand the dialogue box (where the menu is)
//! to a minigame that decides how well it went. The attack-timing bar is the
//! first; Specials' own minigames plug in here later.
//! Spec: docs/spec/turn_order.md (Checks).

use macroquad::prelude::*;

use crate::engine::input::Input;
use crate::ui::colors::{OFF_WHITE, TIMING_ORANGE, TIMING_RED};
use crate::ui::glyphs::{draw_text_weight, measure};

/// Which minigame an action asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckKind {
    /// Attack: stop a sweeping cursor on the bar.
    AttackTiming,
}

/// A minigame that owns the dialogue box until it has a result.
pub trait Check {
    fn update(&mut self, dt: f32, input: &Input);
    fn draw(&self, rect: Rect, font: &Font);
    /// The damage multiplier, once finished: 0 = miss, 2 = critical.
    fn result(&self) -> Option<f32>;
    /// Probe only: stop as if confirm were pressed at `x` (0..1 along).
    fn probe_stop(&mut self, _x: f32) {}
}

/// The attack bar's zones and pace, as shares of its width and seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct TimingBar {
    /// The red sliver in the middle: double damage.
    pub crit: f32,
    /// The orange zone around it (sliver included): 1× at the sliver's edge
    /// down to 0.5× at its own edge.
    pub hit: f32,
    /// Seconds for the cursor to cross the bar.
    pub sweep: f32,
    /// Seconds the stopped cursor stays shown before the result counts.
    pub linger: f32,
}

impl Default for TimingBar {
    fn default() -> Self {
        Self { crit: 0.025, hit: 0.2, sweep: 1.0, linger: 0.5 }
    }
}

/// Damage multiplier for stopping at `x` (0..1, the bar's left to right):
/// 2 inside the red sliver, 1 → 0.5 across the orange zone, 0 elsewhere.
pub fn timing_multiplier(x: f32, bar: &TimingBar) -> f32 {
    // A hair of tolerance so the zones' exact edges count as inside.
    const EPS: f32 = 1e-5;
    let d = (x - 0.5).abs();
    let (c, h) = (bar.crit / 2.0, bar.hit / 2.0);
    if d <= c + EPS {
        2.0
    } else if d <= h + EPS && h > c {
        (1.0 - 0.5 * (d - c) / (h - c)).max(0.5)
    } else {
        0.0
    }
}

/// A word for a result: CRITICAL, HIT or MISS.
pub fn verdict(multiplier: f32) -> &'static str {
    if multiplier >= 2.0 {
        "CRITICAL"
    } else if multiplier > 0.0 {
        "HIT"
    } else {
        "MISS"
    }
}

/// The attack bar: the cursor sweeps left to right once; confirm stops it.
/// Reaching the right end without a press is a miss.
#[derive(Debug, Default)]
pub struct AttackTiming {
    pub bar: TimingBar,
    t: f32,
    stopped: Option<f32>,
    since_stop: f32,
}

impl AttackTiming {
    fn cursor(&self) -> f32 {
        self.stopped.unwrap_or((self.t / self.bar.sweep.max(0.01)).min(1.0))
    }
}

impl Check for AttackTiming {
    fn update(&mut self, dt: f32, input: &Input) {
        if self.stopped.is_some() {
            self.since_stop += dt;
            return;
        }
        self.t += dt;
        let x = self.cursor();
        if input.advance || x >= 1.0 {
            self.stopped = Some(x);
        }
    }

    fn draw(&self, rect: Rect, font: &Font) {
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, BLACK);
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 4.0, OFF_WHITE);
        let size = 22;
        let center_text = |text: &str, y: f32| {
            let w = measure(text, font, size).width;
            draw_text_weight(text, rect.x + (rect.w - w) / 2.0, y, font, size, OFF_WHITE, true);
        };
        center_text("STRIKE!  PRESS CONFIRM IN THE RED", rect.y + 34.0);
        let bar = Rect::new(rect.x + 24.0, rect.y + 56.0, rect.w - 48.0, 40.0);
        let zone = |share: f32, color: Color| {
            let w = (bar.w * share).round().max(2.0);
            draw_rectangle((bar.x + (bar.w - w) / 2.0).round(), bar.y, w, bar.h, color);
        };
        zone(self.bar.hit, TIMING_ORANGE);
        zone(self.bar.crit, TIMING_RED);
        draw_rectangle_lines(bar.x - 4.0, bar.y - 4.0, bar.w + 8.0, bar.h + 8.0, 4.0, OFF_WHITE);
        let x = (bar.x + bar.w * self.cursor()).round();
        draw_rectangle(x - 3.0, bar.y - 10.0, 6.0, bar.h + 20.0, OFF_WHITE);
        draw_rectangle_lines(x - 4.0, bar.y - 11.0, 8.0, bar.h + 22.0, 2.0, BLACK);
        if let Some(stop) = self.stopped {
            center_text(verdict(timing_multiplier(stop, &self.bar)), bar.y + bar.h + 34.0);
        }
    }

    fn result(&self) -> Option<f32> {
        match self.stopped {
            Some(x) if self.since_stop >= self.bar.linger => Some(timing_multiplier(x, &self.bar)),
            _ => None,
        }
    }

    fn probe_stop(&mut self, x: f32) {
        self.stopped = Some(x.clamp(0.0, 1.0));
    }
}

/// A new check of this kind.
pub fn start(kind: CheckKind) -> Box<dyn Check> {
    match kind {
        CheckKind::AttackTiming => Box::new(AttackTiming::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_doubles_orange_falls_to_half_rest_misses() {
        let b = TimingBar::default();
        assert_eq!(timing_multiplier(0.5, &b), 2.0);
        assert_eq!(timing_multiplier(0.5 + 0.0125, &b), 2.0);
        assert!((timing_multiplier(0.5 + 0.0127, &b) - 1.0).abs() < 2e-3, "just outside red ≈ 1×");
        assert!((timing_multiplier(0.6, &b) - 0.5).abs() < 1e-5, "orange edge = 0.5×");
        assert!((timing_multiplier(0.4, &b) - 0.5).abs() < 1e-5);
        let mid = 0.5 + (0.0125 + 0.1) / 2.0;
        assert!((timing_multiplier(mid, &b) - 0.75).abs() < 1e-3);
        assert_eq!(timing_multiplier(0.61, &b), 0.0);
        assert_eq!(timing_multiplier(0.0, &b), 0.0);
        assert_eq!(timing_multiplier(1.0, &b), 0.0);
        assert_eq!([verdict(2.0), verdict(0.6), verdict(0.0)], ["CRITICAL", "HIT", "MISS"]);
    }

    #[test]
    fn cursor_sweeps_stops_and_lingers() {
        let press = Input { advance: true, ..Input::default() };
        let idle = Input::default();
        let mut c = AttackTiming::default();
        for _ in 0..30 {
            c.update(1.0 / 60.0, &idle);
        }
        assert!((c.cursor() - 0.5).abs() < 1e-3);
        c.update(0.0, &press);
        assert_eq!(c.result(), None, "lingers first");
        c.update(0.6, &idle);
        assert_eq!(c.result(), Some(2.0));
        // No press: it runs off the end and misses.
        let mut c = AttackTiming::default();
        for _ in 0..70 {
            c.update(1.0 / 60.0, &idle);
        }
        c.update(0.6, &idle);
        assert_eq!(c.result(), Some(0.0));
    }
}

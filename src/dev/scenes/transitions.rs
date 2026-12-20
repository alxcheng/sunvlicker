//! Feature scene: retro screen transitions between two demo screens (an
//! overworld and a battle). Space plays, Up/Down picks a preset, O shows an
//! overview of every preset mid-transition.

use macroquad::prelude::*;
use macroquad::ui::{hash, Ui};

use super::transition_presets::{presets, Preset};
use crate::dlog;
use crate::engine::input::Input;
use crate::engine::screen::SIZE;
use crate::scene::{ProbeStep, Scene};
use crate::ui::glyphs::{draw_flipped_text, measure};
use crate::ui::text_box::{BoxStyle, TextBox};
use crate::ui::transition::{self, covered_count, phase_at, Phase, Style, Transition};

/// Pause between plays in auto-play.
const AUTO_PAUSE: f32 = 0.8;
/// Moments shown in the overview, as fractions of each preset's duration.
const OVERVIEW_MOMENTS: [f32; 3] = [0.25, 0.5, 0.75];

pub fn build() -> Box<dyn Scene> {
    let font = get_default_font();
    let a = demo_target();
    let b = demo_target();
    draw_overworld(&a, &font);
    draw_battle(&b, &font);
    let presets = presets();
    let params = presets[0].params.clone();
    Box::new(TransitionsScene {
        presets,
        selected: 0,
        transition: Transition::new(params),
        a,
        b,
        on_b: false,
        overview: false,
        autoplay: false,
        auto_timer: 0.0,
        freeze: false,
        scrub: 0.5,
    })
}

struct TransitionsScene {
    presets: Vec<Preset>,
    selected: usize,
    /// Its params are the levers being edited.
    transition: Transition,
    a: RenderTarget,
    b: RenderTarget,
    /// Which demo screen is showing when idle (the next play goes to the other).
    on_b: bool,
    overview: bool,
    autoplay: bool,
    auto_timer: f32,
    /// Hold the transition at `scrub` (fraction of its duration).
    freeze: bool,
    scrub: f32,
}

impl TransitionsScene {
    fn preset(&self) -> &Preset {
        &self.presets[self.selected]
    }

    fn select(&mut self, index: usize) {
        self.selected = index % self.presets.len();
        self.transition = Transition::new(self.preset().params.clone());
        dlog!("transitions: preset {}", self.preset().name);
    }

    fn play(&mut self) {
        if self.transition.is_running() {
            return;
        }
        self.freeze = false;
        self.transition.start();
        dlog!("transitions: play {} ({})", self.preset().name, if self.on_b { "B -> A" } else { "A -> B" });
    }

    /// (old, new) screens for the next or current play.
    fn screens(&self) -> (&Texture2D, &Texture2D) {
        if self.on_b { (&self.b.texture, &self.a.texture) } else { (&self.a.texture, &self.b.texture) }
    }

    fn draw_overview(&self) {
        draw_rectangle(0.0, 0.0, SIZE.x, SIZE.y, Color::new(0.08, 0.08, 0.12, 1.0));
        draw_text("OVERVIEW  each preset at 25% / 50% / 75%   (O: back)", 12.0, 18.0, 18.0, LIGHTGRAY);
        let (cols, rows) = (3, 5);
        let (cell_w, cell_h) = ((SIZE.x - 8.0) / cols as f32, (SIZE.y - 28.0) / rows as f32);
        let thumb_w = (cell_w - 16.0) / 3.0;
        let thumb = vec2(thumb_w, thumb_w * 0.75);
        let (from, to) = (&self.a.texture, &self.b.texture);
        for (i, preset) in self.presets.iter().enumerate() {
            let (c, r) = (i % cols, i / cols);
            let x = 8.0 + c as f32 * cell_w;
            let y = 28.0 + r as f32 * cell_h;
            let color = if i == self.selected { YELLOW } else { WHITE };
            draw_text(&format!("{} {}", i + 1, preset.name), x, y + 12.0, 16.0, color);
            for (k, m) in OVERVIEW_MOMENTS.iter().enumerate() {
                let dest = Rect::new(x + k as f32 * (thumb.x + 4.0), y + 18.0, thumb.x, thumb.y);
                let phase = phase_at(&preset.params, m * preset.params.duration());
                transition::draw(&preset.params, phase, from, to, dest);
                draw_rectangle_lines(dest.x, dest.y, dest.w, dest.h, 1.0, DARKGRAY);
            }
        }
    }
}

impl Scene for TransitionsScene {
    fn update(&mut self, dt: f32, input: &Input) {
        if is_key_pressed(KeyCode::Down) {
            self.select(self.selected + 1);
        }
        if is_key_pressed(KeyCode::Up) {
            self.select(self.selected + self.presets.len() - 1);
        }
        if is_key_pressed(KeyCode::O) {
            self.overview = !self.overview;
        }
        if input.advance {
            self.play();
        }

        if self.freeze {
            let d = self.transition.params.duration();
            self.transition.set_elapsed(Some(self.scrub * d));
            return;
        }
        let was_running = self.transition.is_running();
        self.transition.update(dt);
        if was_running && !self.transition.is_running() {
            self.on_b = !self.on_b;
            self.transition.set_elapsed(None);
            self.auto_timer = 0.0;
        }
        if self.autoplay && !self.transition.is_running() {
            self.auto_timer += dt;
            if self.auto_timer >= AUTO_PAUSE {
                // Play each preset there and back, then move on.
                if !self.on_b {
                    self.select(self.selected + 1);
                }
                self.play();
            }
        }
    }

    fn draw(&self) {
        if self.overview {
            self.draw_overview();
            return;
        }
        let (from, to) = self.screens();
        let full = Rect::new(0.0, 0.0, SIZE.x, SIZE.y);
        match self.transition.phase() {
            Some(phase) => transition::draw(&self.transition.params, phase, from, to, full),
            None => transition::draw(&self.transition.params, Phase::Out(0.0), from, to, full),
        }
        let state = match self.transition.phase() {
            Some(p) => format!("{p:?}{}", if p.swapped() { ", swapped" } else { "" }),
            None => "idle".to_owned(),
        };
        let label = format!("{} {}  [{state}]   Space: play  Up/Down: preset  O: overview", self.selected + 1, self.preset().name);
        draw_rectangle(0.0, SIZE.y - 22.0, SIZE.x, 22.0, Color::new(0.0, 0.0, 0.0, 0.7));
        draw_text(&label, 8.0, SIZE.y - 6.0, 18.0, YELLOW);
    }

    /// Phases stay consistent, and every mask style starts empty and ends fully covered.
    fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let p = &self.transition.params;
        for (style, which) in [(p.out_style, "out"), (p.in_style, "in")] {
            if !style.is_mask() {
                continue;
            }
            if let Some((empty, total)) = covered_count(p, style, 0.0, false) {
                let (full, _) = covered_count(p, style, 1.0, false).unwrap_or((0, 0));
                if empty != 0 || full != total {
                    problems.push(format!("{which} {style:?}: covers {empty}/{total} at start and {full}/{total} at end"));
                }
            }
        }
        if let Some(e) = self.transition.elapsed() {
            if !(0.0..=p.duration() + 1.0).contains(&e) {
                problems.push(format!("elapsed {e:.3} outside 0..{:.3}", p.duration()));
            }
            if let Some(Phase::Out(t) | Phase::In(t)) = self.transition.phase() {
                if !(0.0..1.0).contains(&t) {
                    problems.push(format!("phase progress {t} outside 0..1"));
                }
            }
        }
        problems
    }

    fn probe_command(&mut self, command: &str) {
        match command.split_once(' ') {
            Some(("preset", n)) => {
                if let Some(i) = self.presets.iter().position(|p| p.name == n) {
                    self.select(i);
                }
            }
            _ => match command {
                "overview" => self.overview = true,
                "normal" => self.overview = false,
                "play" => self.play(),
                _ => dlog!("transitions: unknown probe command {command}"),
            },
        }
    }

    /// The overview sheet, then several presets captured mid-transition.
    fn probe_script(&self) -> Vec<ProbeStep> {
        let mut steps = vec![
            ProbeStep::Wait(1),
            ProbeStep::command("overview"),
            ProbeStep::Wait(1),
            ProbeStep::capture("overview"),
            ProbeStep::command("normal"),
        ];
        for name in ["Dissolve (direct)", "Cut to black", "Iris", "Pokémon bars", "SNES mosaic", "Doom melt", "Zelda push", "Battle flash"] {
            let Some(p) = self.presets.iter().find(|p| p.name == name) else { continue };
            let frames = (p.params.duration() * 60.0) as u32;
            let slug: String = name.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
            steps.push(ProbeStep::command(format!("preset {name}")));
            steps.push(ProbeStep::command("play"));
            steps.push(ProbeStep::Wait(frames / 4));
            steps.push(ProbeStep::capture(format!("{slug}-25")));
            steps.push(ProbeStep::Wait(frames / 2));
            steps.push(ProbeStep::capture(format!("{slug}-75")));
            steps.push(ProbeStep::Wait(frames / 4 + 2));
        }
        steps
    }

    fn debug_ui(&mut self, ui: &mut Ui) {
        let names: Vec<&str> = self.presets.iter().map(|p| p.name).collect();
        let mut selected = self.selected;
        ui.combo_box(hash!(), "preset", &names, &mut selected);
        if selected != self.selected {
            self.select(selected);
        }
        ui.label(None, self.preset().hint);
        if ui.button(None, "Play (Space)") {
            self.play();
        }
        ui.same_line(0.0);
        if ui.button(None, "Reset levers") {
            self.transition.params = self.preset().params.clone();
        }
        ui.same_line(0.0);
        if ui.button(None, "Log as code") {
            dlog!("transitions: {} =\n{:#?}", self.preset().name, self.transition.params);
        }
        ui.checkbox(hash!(), "overview (O)", &mut self.overview);
        ui.checkbox(hash!(), "auto-play all presets", &mut self.autoplay);
        let was_frozen = self.freeze;
        ui.checkbox(hash!(), "freeze at scrub position", &mut self.freeze);
        ui.slider(hash!(), "scrub", 0.0..1.0, &mut self.scrub);
        if was_frozen && !self.freeze {
            self.transition.set_elapsed(None);
        }

        ui.label(None, "-- levers --");
        let p = &mut self.transition.params;
        let styles: Vec<String> = Style::ALL.iter().map(|s| format!("{s:?}")).collect();
        let styles: Vec<&str> = styles.iter().map(String::as_str).collect();
        for (label, style) in [("out style", &mut p.out_style), ("in style", &mut p.in_style)] {
            let mut i = Style::ALL.iter().position(|s| s == style).unwrap_or(0);
            ui.combo_box(hash!("style", label), label, &styles, &mut i);
            *style = Style::ALL[i];
        }
        ui.slider(hash!(), "out time s", 0.05..2.0, &mut p.out_time);
        ui.slider(hash!(), "hold time s", 0.0..1.0, &mut p.hold_time);
        ui.slider(hash!(), "in time s", 0.05..2.0, &mut p.in_time);
        ui.slider(hash!(), "cell px", 2.0..100.0, &mut p.cell);
        p.cell = p.cell.round();
        let mut steps = f32::from(p.steps);
        ui.slider(hash!(), "steps (0 = smooth)", 0.0..24.0, &mut steps);
        p.steps = steps.round() as u8;
        let mut flashes = f32::from(p.flashes);
        ui.slider(hash!(), "flashes", 1.0..6.0, &mut flashes);
        p.flashes = flashes.round() as u8;
        let mut white = p.color == WHITE;
        ui.checkbox(hash!(), "white (else black)", &mut white);
        p.color = if white { WHITE } else { BLACK };
        let mut seed = p.seed as f32;
        ui.slider(hash!(), "seed", 1.0..50.0, &mut seed);
        p.seed = seed.round() as u32;
    }

    fn debug_state(&self) -> String {
        format!(
            "preset: {}\nshowing: {}\nphase: {:?}\n{:#?}",
            self.preset().name,
            if self.on_b { "B (battle)" } else { "A (overworld)" },
            self.transition.phase(),
            self.transition.params,
        )
    }
}

pub(super) fn demo_target() -> RenderTarget {
    let target = render_target(SIZE.x as u32, SIZE.y as u32);
    target.texture.set_filter(FilterMode::Nearest);
    target
}

/// Draws into `target` with game coordinates, then returns to the default camera.
pub(super) fn draw_into(target: &RenderTarget, draw: impl FnOnce()) {
    crate::engine::screen::draw_offscreen(target, draw);
}

/// Demo screen A: a tiny overworld town.
fn draw_overworld(target: &RenderTarget, font: &Font) {
    draw_into(target, || {
        let tile = 32.0;
        for ty in 0..(SIZE.y / tile) as i32 + 1 {
            for tx in 0..(SIZE.x / tile) as i32 {
                let grass = if (tx * 7 + ty * 3) % 5 == 0 { Color::new(0.30, 0.62, 0.30, 1.0) } else { Color::new(0.34, 0.70, 0.34, 1.0) };
                let path = tx == 12 || ty == 9;
                let c = if path { Color::new(0.80, 0.70, 0.48, 1.0) } else { grass };
                draw_rectangle(tx as f32 * tile, ty as f32 * tile, tile, tile, c);
            }
        }
        // Houses.
        for (x, y) in [(96.0, 96.0), (512.0, 96.0), (96.0, 384.0), (544.0, 400.0)] {
            draw_rectangle(x, y + 32.0, 128.0, 80.0, Color::new(0.85, 0.82, 0.75, 1.0));
            draw_triangle(vec2(x - 12.0, y + 34.0), vec2(x + 140.0, y + 34.0), vec2(x + 64.0, y - 16.0), Color::new(0.75, 0.22, 0.2, 1.0));
            draw_rectangle(x + 52.0, y + 72.0, 24.0, 40.0, Color::new(0.4, 0.25, 0.15, 1.0));
        }
        // Trees.
        for (x, y) in [(300.0, 60.0), (340.0, 500.0), (700.0, 260.0), (40.0, 280.0)] {
            draw_rectangle(x - 4.0, y + 10.0, 8.0, 18.0, Color::new(0.4, 0.25, 0.15, 1.0));
            draw_circle(x, y, 22.0, Color::new(0.15, 0.45, 0.2, 1.0));
        }
        // Player.
        draw_rectangle(392.0, 284.0, 24.0, 32.0, Color::new(0.2, 0.3, 0.85, 1.0));
        draw_rectangle(396.0, 272.0, 16.0, 14.0, Color::new(0.95, 0.8, 0.65, 1.0));
        // Sign, in the game's glyph writing.
        let label = "TOWN";
        let w = measure(label, font, 40).width;
        draw_rectangle(SIZE.x / 2.0 - w / 2.0 - 12.0, 16.0, w + 24.0, 52.0, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_flipped_text(label, SIZE.x / 2.0 - w / 2.0, 54.0, font, 40, WHITE);
    });
}

/// Demo screen B: a battle with a text box.
fn draw_battle(target: &RenderTarget, font: &Font) {
    let mut text = TextBox::new(
        Rect::new(40.0, 430.0, 720.0, 140.0),
        BoxStyle { font_size: 32, ..BoxStyle::new(font.clone()) },
        "A wild SLIME appears!",
    );
    text.show_all();
    draw_into(target, || {
        for i in 0..12 {
            let t = i as f32 / 11.0;
            draw_rectangle(0.0, i as f32 * 50.0, SIZE.x, 50.0, Color::new(0.18 + 0.2 * t, 0.1, 0.3 - 0.1 * t, 1.0));
        }
        draw_ellipse(560.0, 250.0, 160.0, 40.0, 0.0, Color::new(0.1, 0.1, 0.15, 0.8));
        draw_circle(560.0, 200.0, 70.0, Color::new(0.35, 0.8, 0.45, 1.0));
        draw_circle(535.0, 185.0, 10.0, BLACK);
        draw_circle(585.0, 185.0, 10.0, BLACK);
        draw_ellipse(220.0, 400.0, 140.0, 30.0, 0.0, Color::new(0.1, 0.1, 0.15, 0.8));
        draw_rectangle(190.0, 300.0, 60.0, 90.0, Color::new(0.2, 0.3, 0.85, 1.0));
        text.draw();
    });
}

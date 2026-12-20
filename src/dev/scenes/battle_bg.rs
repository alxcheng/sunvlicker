//! Feature scene: warped battle backgrounds (EarthBound/Giygas style).
//! Up/Down picks a preset, T toggles the battle text box, Space pauses time.

use macroquad::prelude::*;
use macroquad::ui::{hash, Ui};

use super::backdrop_presets::{presets, Preset};
use crate::dlog;
use crate::engine::input::Input;
use crate::engine::screen::SIZE;
use crate::scene::{ProbeStep, Scene};
use crate::ui::backdrop::{Backdrop, Blend, CycleMode, Distortion, Layer, Palette, Pattern, Repeat, TILE_SIZES};
use crate::ui::text_box::{BoxStyle, TextBox};

pub fn build() -> Box<dyn Scene> {
    let presets = presets();
    let params = presets[0].params.clone();
    let mut text = TextBox::new(
        Rect::new(40.0, 440.0, 720.0, 130.0),
        BoxStyle { font_size: 32, ..BoxStyle::new(get_default_font()) },
        "SOMETHING is here. It doesn't move.",
    );
    text.show_all();
    Box::new(BattleBgScene {
        backdrop: Backdrop::new(params.clone()),
        params,
        presets,
        selected: 0,
        layer: 0,
        text,
        show_text: true,
        paused: false,
    })
}

struct BattleBgScene {
    presets: Vec<Preset>,
    selected: usize,
    backdrop: Backdrop,
    /// The levers being edited; applied to the backdrop every frame.
    params: crate::ui::backdrop::BackdropParams,
    /// Which layer the debug sliders edit.
    layer: usize,
    text: TextBox,
    show_text: bool,
    paused: bool,
}

impl BattleBgScene {
    fn preset(&self) -> &Preset {
        &self.presets[self.selected]
    }

    fn select(&mut self, index: usize) {
        self.selected = index % self.presets.len();
        self.params = self.preset().params.clone();
        self.layer = 0;
        self.backdrop = Backdrop::new(self.params.clone());
        dlog!("battle_bg: preset {}", self.preset().name);
    }
}

/// Combo box over an enum's `ALL` list, by Debug name.
fn enum_combo<T: Copy + PartialEq + std::fmt::Debug>(ui: &mut Ui, label: &str, all: &[T], value: &mut T) {
    let names: Vec<String> = all.iter().map(|v| format!("{v:?}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut i = all.iter().position(|v| v == value).unwrap_or(0);
    ui.combo_box(hash!("enum", label), label, &names, &mut i);
    *value = all[i];
}

impl Scene for BattleBgScene {
    fn update(&mut self, dt: f32, input: &Input) {
        if is_key_pressed(KeyCode::Down) {
            self.select(self.selected + 1);
        }
        if is_key_pressed(KeyCode::Up) {
            self.select(self.selected + self.presets.len() - 1);
        }
        if is_key_pressed(KeyCode::T) {
            self.show_text = !self.show_text;
        }
        if input.advance {
            self.paused = !self.paused;
        }
        self.backdrop.set_params(self.params.clone());
        self.backdrop.update(if self.paused { 0.0 } else { dt });
    }

    fn draw(&self) {
        self.backdrop.draw(Rect::new(0.0, 0.0, SIZE.x, SIZE.y));
        if self.show_text {
            self.text.draw();
        }
        let label = format!(
            "{} {}{}   Up/Down: preset  T: text  Space: {}",
            self.selected + 1,
            self.preset().name,
            if self.paused { " (paused)" } else { "" },
            if self.paused { "resume" } else { "pause" },
        );
        draw_rectangle(0.0, 0.0, SIZE.x, 22.0, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_text(&label, 8.0, 16.0, 18.0, YELLOW);
    }

    fn draw_guides(&self) {
        self.text.draw_guides();
    }

    /// One or two layers, sane levers.
    fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let layers = &self.backdrop.params().layers;
        if layers.is_empty() || layers.len() > 2 {
            problems.push(format!("{} layers (expected 1 or 2)", layers.len()));
        }
        for (i, l) in layers.iter().enumerate() {
            if l.tile < 4 {
                problems.push(format!("layer {}: tile {} too small", i + 1, l.tile));
            }
            if l.cycle_range.0 > l.cycle_range.1 {
                problems.push(format!("layer {}: cycle range {:?} is backwards", i + 1, l.cycle_range));
            }
            if l.palette.colors().len() < 2 {
                problems.push(format!("layer {}: palette needs at least 2 colors", i + 1));
            }
            if !(0.0..=1.0).contains(&l.opacity) {
                problems.push(format!("layer {}: opacity {} outside 0..1", i + 1, l.opacity));
            }
        }
        problems.extend(self.text.check());
        problems
    }

    fn probe_command(&mut self, command: &str) {
        match command.split_once(' ') {
            Some(("preset", name)) => {
                if let Some(i) = self.presets.iter().position(|p| p.name == name) {
                    self.select(i);
                }
            }
            _ => dlog!("battle_bg: unknown probe command {command}"),
        }
    }

    /// Every preset, captured at 1 s and 2 s.
    fn probe_script(&self) -> Vec<ProbeStep> {
        let mut steps = Vec::new();
        for p in &self.presets {
            let slug: String = p.name.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
            steps.push(ProbeStep::command(format!("preset {}", p.name)));
            steps.push(ProbeStep::Wait(60));
            steps.push(ProbeStep::capture(format!("{slug}-1s")));
            steps.push(ProbeStep::Wait(60));
            steps.push(ProbeStep::capture(format!("{slug}-2s")));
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
        if ui.button(None, "Reset levers") {
            self.params = self.preset().params.clone();
        }
        ui.same_line(0.0);
        if ui.button(None, "Log as code") {
            dlog!("battle_bg: {} =\n{:#?}", self.preset().name, self.params);
        }
        ui.same_line(0.0);
        if ui.button(None, if self.params.layers.len() == 2 { "Remove layer 2" } else { "Add layer 2" }) {
            if self.params.layers.len() == 2 {
                self.params.layers.pop();
                self.params.layers[0].opacity = 1.0;
            } else {
                let mut second = self.params.layers[0].clone();
                second.opacity = 0.5;
                second.pattern = Pattern::Rings;
                self.params.layers[0].opacity = 0.5;
                self.params.layers.push(second);
            }
            self.layer = 0;
        }
        ui.checkbox(hash!(), "battle text (T)", &mut self.show_text);
        ui.checkbox(hash!(), "pause time (Space)", &mut self.paused);
        ui.label(None, &format!("time {:.1} s", self.backdrop.time()));

        if self.params.layers.len() == 2 {
            let mut layer = self.layer;
            ui.combo_box(hash!(), "editing", &["layer 1", "layer 2"], &mut layer);
            self.layer = layer;
        }
        let index = self.layer.min(self.params.layers.len() - 1);
        layer_levers(ui, &mut self.params.layers[index]);
    }

    fn debug_state(&self) -> String {
        format!("preset: {}\ntime: {:.2}\n{:#?}", self.preset().name, self.backdrop.time(), self.params)
    }
}

/// Debug sliders for every lever of one backdrop layer.
pub(super) fn layer_levers(ui: &mut Ui, l: &mut Layer) {
    ui.label(None, "-- look --");
    enum_combo(ui, "pattern", &Pattern::ALL, &mut l.pattern);
    enum_combo(ui, "palette", &Palette::ALL, &mut l.palette);
    ui.label(None, &format!("  kind: {:?}, contrast {:.1}:1", l.palette.kind(), l.palette.contrast()));
    enum_combo(ui, "repeat", &Repeat::ALL, &mut l.repeat);
    ui.checkbox(hash!(), "outline (line art)", &mut l.outline);
    enum_combo(ui, "blend", &[Blend::Add, Blend::Over], &mut l.blend);
    let tiles: Vec<String> = TILE_SIZES.iter().map(|t| format!("{t} px")).collect();
    let tiles: Vec<&str> = tiles.iter().map(String::as_str).collect();
    let mut ti = TILE_SIZES.iter().position(|&t| t == l.tile).unwrap_or(2);
    ui.combo_box(hash!(), "tile", &tiles, &mut ti);
    l.tile = TILE_SIZES[ti];
    enum_combo(ui, "cycle mode", &[CycleMode::Rotate, CycleMode::PingPong], &mut l.cycle_mode);
    ui.slider(hash!(), "palette steps/s", 0.0..30.0, &mut l.cycle_speed);
    let last = (l.palette.hex().len() - 1) as f32;
    let (mut from, mut to) = (f32::from(l.cycle_range.0).min(last), f32::from(l.cycle_range.1).min(last));
    ui.slider(hash!(), "cycle from index", 0.0..last, &mut from);
    ui.slider(hash!(), "cycle to index", 0.0..last, &mut to);
    let (from, to) = (from.round() as u8, to.round() as u8);
    if (from, to) != (l.cycle_range.0.min(last as u8), l.cycle_range.1.min(last as u8)) {
        l.cycle_range = (from.min(to), from.max(to));
    }
    ui.slider(hash!(), "scroll x px/s", -60.0..60.0, &mut l.scroll.x);
    ui.slider(hash!(), "scroll y px/s", -60.0..60.0, &mut l.scroll.y);
    ui.slider(hash!(), "column slide px/s (alternating)", -30.0..30.0, &mut l.column_speed);
    ui.slider(hash!(), "column width px", 2.0..100.0, &mut l.column_width);
    ui.slider(hash!(), "opacity", 0.0..1.0, &mut l.opacity);
    
    ui.label(None, "-- warp --");
    enum_combo(ui, "distortion", &Distortion::ALL, &mut l.distortion);
    ui.slider(hash!(), "amplitude px", 0.0..60.0, &mut l.amplitude);
    ui.slider(hash!(), "frequency rad/line", 0.0..0.7, &mut l.frequency);
    ui.slider(hash!(), "speed rad/s", -12.0..12.0, &mut l.speed);
    ui.slider(hash!(), "compression", 0.3..2.0, &mut l.compression);
    ui.slider(hash!(), "amplitude accel /s", -10.0..10.0, &mut l.amplitude_accel);
    ui.slider(hash!(), "frequency accel /s", -0.05..0.05, &mut l.frequency_accel);
    ui.slider(hash!(), "compression accel /s", -0.2..0.2, &mut l.compression_accel);
    ui.slider(hash!(), "effect period s (0 = never)", 0.0..20.0, &mut l.effect_period);
}

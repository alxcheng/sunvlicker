//! Feature scene: audition retro synth sounds and typing voices, and tweak
//! every lever live. Up/Down picks a preset, P plays it, Space restarts typing.

use macroquad::prelude::*;
use macroquad::ui::{hash, Ui};

use super::sound_presets::{presets, Preset, MAX_BRIGHTNESS, MAX_PEAK, MIN_ATTACK};
use super::{advance_on_input, typing_speed_ui};
use crate::dlog;
use crate::engine::input::Input;
use crate::engine::synth::{self, SoundParams, Wave};
use crate::scene::{ProbeStep, Scene};
use crate::ui::dialogue::Dialogue;
use crate::ui::text_box::{BoxStyle, TextBox};
use crate::ui::voice::{PitchMode, Voice, VoiceParams};

const SAMPLE_TEXT: &str = "Hello there! Is this how I sound? I hope you like my voice. \
    Pick one you like, then press F11 and tell Claude which.";

const LIST_X: f32 = 16.0;
const LIST_Y: f32 = 44.0;
const ROW_H: f32 = 28.0;
const THUMB_W: f32 = 200.0;
const RIGHT_X: f32 = 252.0;
const RIGHT_W: f32 = 532.0;
const WAVE_RECT: Rect = Rect { x: RIGHT_X, y: 84.0, w: RIGHT_W, h: 150.0 };
const TEXT_RECT: Rect = Rect { x: RIGHT_X, y: 400.0, w: RIGHT_W, h: 184.0 };
/// After a lever changes, wait this long without changes before replaying.
const REPLAY_DELAY: f32 = 0.15;
/// Pause after the sample text finishes before it types again.
const LOOP_PAUSE: f32 = 1.5;

/// Measurements of one rendered sound, for drawing and rules.
struct Rendered {
    columns: Vec<(f32, f32)>,
    peak: f32,
    first: f32,
    last: f32,
    finite: bool,
    millis: f32,
    /// Share of energy above 2 kHz (harshness), see synth::brightness.
    bright: f32,
}

impl Rendered {
    fn new(p: &SoundParams, columns: usize) -> Self {
        let s = synth::render(p);
        Self {
            columns: synth::min_max_columns(&s, columns),
            peak: s.iter().fold(0.0, |m, x| m.max(x.abs())),
            first: s[0],
            last: s[s.len() - 1],
            finite: s.iter().all(|x| x.is_finite()),
            millis: p.duration() * 1000.0,
            bright: synth::brightness(&s),
        }
    }

    fn problems(&self, name: &str) -> Vec<String> {
        let mut out = Vec::new();
        if !self.finite {
            out.push(format!("{name}: has NaN/infinite samples"));
        }
        if self.peak < 0.02 {
            out.push(format!("{name}: silent (peak {:.3})", self.peak));
        }
        if self.first.abs() > 0.01 || self.last.abs() > 0.01 {
            out.push(format!("{name}: doesn't start and end at silence ({:.3} / {:.3})", self.first, self.last));
        }
        out
    }
}

pub fn build() -> Box<dyn Scene> {
    let presets = presets();
    let thumbs = presets.iter().map(|p| Rendered::new(&p.voice.sound, THUMB_W as usize)).collect();
    let style = BoxStyle { font_size: 24, ..BoxStyle::new(get_default_font()) };
    let mut scene = SoundsScene {
        thumbs,
        selected: 0,
        params: presets[0].voice.clone(),
        built: None,
        presets,
        current: None,
        player: None,
        dialogue: Dialogue::new(vec![TextBox::new(TEXT_RECT, style, SAMPLE_TEXT)]),
        replay_in: None,
        idle: 0.0,
    };
    scene.rebuild(false);
    Box::new(scene)
}

struct SoundsScene {
    presets: Vec<Preset>,
    thumbs: Vec<Rendered>,
    selected: usize,
    /// The levers being edited (starts as the selected preset's).
    params: VoiceParams,
    /// The levers the current sounds were built from.
    built: Option<VoiceParams>,
    current: Option<Rendered>,
    /// Plays the base pitch for "Play" and one-shot sounds.
    player: Option<Voice>,
    dialogue: Dialogue,
    replay_in: Option<f32>,
    /// Seconds since the sample text finished typing.
    idle: f32,
}

impl SoundsScene {
    fn preset(&self) -> &Preset {
        &self.presets[self.selected]
    }

    fn select(&mut self, index: usize) {
        self.selected = index % self.presets.len();
        self.params = self.preset().voice.clone();
        dlog!("sounds: preset {}", self.preset().name);
        self.rebuild(true);
        self.dialogue.restart();
    }

    /// Re-renders after the levers changed; optionally plays right away.
    fn rebuild(&mut self, play_now: bool) {
        let p = &self.params;
        self.current = Some(Rendered::new(&p.sound, WAVE_RECT.w as usize));
        self.player = Some(Voice::new(VoiceParams { range: 0, ..p.clone() }));
        self.dialogue.voice = self.preset().typing.then(|| Voice::new(p.clone()));
        self.built = Some(p.clone());
        if play_now {
            self.play();
        }
    }

    fn play(&mut self) {
        if let Some(player) = self.player.as_mut() {
            player.play(0);
        }
        self.replay_in = None;
    }
}

impl Scene for SoundsScene {
    fn update(&mut self, dt: f32, input: &Input) {
        // Lever changes from the debug window: rebuild now, replay once they settle.
        if self.built.as_ref() != Some(&self.params) {
            self.rebuild(false);
            self.replay_in = Some(REPLAY_DELAY);
        }
        if let Some(t) = self.replay_in.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                self.play();
            }
        }

        if is_key_pressed(KeyCode::Down) {
            self.select(self.selected + 1);
        }
        if is_key_pressed(KeyCode::Up) {
            self.select(self.selected + self.presets.len() - 1);
        }
        if is_key_pressed(KeyCode::P) {
            self.play();
        }

        self.dialogue.update(dt);
        advance_on_input(&mut self.dialogue, input);
        // Keep demonstrating: retype the sample a moment after it finishes.
        self.idle = if self.dialogue.page_done() { self.idle + dt } else { 0.0 };
        if self.idle >= LOOP_PAUSE {
            self.dialogue.restart();
            self.idle = 0.0;
        }
    }

    fn draw(&self) {
        draw_text("SOUNDS   Up/Down: preset   P: play   Space: retype", LIST_X, 24.0, 20.0, LIGHTGRAY);

        // Preset list with a mini waveform each.
        for (i, (preset, thumb)) in self.presets.iter().zip(&self.thumbs).enumerate() {
            let y = LIST_Y + i as f32 * ROW_H;
            let color = if i == self.selected { YELLOW } else { WHITE };
            let kind = match (preset.typing, preset.reference) {
                (_, true) => "  (ref)",
                (true, false) => "",
                (false, false) => "  (ui)",
            };
            draw_text(&format!("{:>2} {}{kind}", i + 1, preset.name), LIST_X, y + 11.0, 16.0, color);
            draw_waveform(&thumb.columns, Rect::new(LIST_X + 24.0, y + 14.0, THUMB_W, 11.0), color);
        }

        // Selected sound: hint, big waveform, levers.
        let preset = self.preset();
        draw_text(preset.name, RIGHT_X, 50.0, 28.0, YELLOW);
        draw_text(preset.hint, RIGHT_X, 74.0, 18.0, LIGHTGRAY);
        draw_rectangle(WAVE_RECT.x, WAVE_RECT.y, WAVE_RECT.w, WAVE_RECT.h, Color::new(0.0, 0.0, 0.0, 0.6));
        let mid = WAVE_RECT.y + WAVE_RECT.h / 2.0;
        draw_line(WAVE_RECT.x, mid, WAVE_RECT.x + WAVE_RECT.w, mid, 1.0, DARKGRAY);
        if let Some(current) = &self.current {
            draw_waveform(&current.columns, WAVE_RECT, GREEN);
            let label = format!(
                "{:.0} ms  peak {:.2}  bright {:.0}%   gentle: peak<={MAX_PEAK} bright<={:.0}% attack>={:.0}ms",
                current.millis,
                current.peak,
                current.bright * 100.0,
                MAX_BRIGHTNESS * 100.0,
                MIN_ATTACK * 1000.0,
            );
            draw_text(&label, WAVE_RECT.x + 4.0, WAVE_RECT.y + WAVE_RECT.h - 6.0, 16.0, GRAY);
        }
        for (i, line) in lever_summary(&self.params, preset.typing).iter().enumerate() {
            draw_text(line, RIGHT_X, 256.0 + i as f32 * 20.0, 18.0, WHITE);
        }

        if preset.typing {
            self.dialogue.draw();
        } else {
            draw_rectangle_lines(TEXT_RECT.x, TEXT_RECT.y, TEXT_RECT.w, TEXT_RECT.h, 2.0, GRAY);
            draw_text("UI sound: press P to play", TEXT_RECT.x + 12.0, TEXT_RECT.y + 32.0, 22.0, GRAY);
        }
    }

    fn draw_guides(&self) {
        self.dialogue.draw_guides();
    }

    /// Every preset (and the edited sound) is audible, finite, and starts and
    /// ends at silence (no clicks); plus the text box rules.
    fn check(&self) -> Vec<String> {
        let mut problems: Vec<String> =
            self.presets.iter().zip(&self.thumbs).flat_map(|(p, r)| r.problems(p.name)).collect();
        if let Some(current) = &self.current {
            problems.extend(current.problems("edited sound"));
        }
        problems.extend(self.dialogue.check());
        problems
    }

    fn probe_script(&self) -> Vec<ProbeStep> {
        vec![ProbeStep::Wait(1), ProbeStep::capture("start"), ProbeStep::Wait(60), ProbeStep::capture("typing")]
    }

    fn debug_ui(&mut self, ui: &mut Ui) {
        let names: Vec<&str> = self.presets.iter().map(|p| p.name).collect();
        let mut selected = self.selected;
        ui.combo_box(hash!(), "preset", &names, &mut selected);
        if selected != self.selected {
            self.select(selected);
        }
        if ui.button(None, "Play (P)") {
            self.play();
        }
        ui.same_line(0.0);
        if ui.button(None, "Reset levers") {
            self.params = self.preset().voice.clone();
        }
        ui.same_line(0.0);
        if ui.button(None, "Log as code") {
            dlog!("sounds: {} =\n{:#?}", self.preset().name, self.params);
        }

        ui.label(None, "-- sound --");
        let s = &mut self.params.sound;
        let waves: Vec<String> = Wave::ALL.iter().map(|w| format!("{w:?}")).collect();
        let waves: Vec<&str> = waves.iter().map(String::as_str).collect();
        let mut w = Wave::ALL.iter().position(|w| *w == s.wave).unwrap_or(0);
        ui.combo_box(hash!(), "wave", &waves, &mut w);
        s.wave = Wave::ALL[w];
        lever(ui, "freq Hz", 20.0..4000.0, &mut s.freq);
        lever(ui, "duty", 0.05..0.95, &mut s.duty);
        lever(ui, "duty sweep /s", -4.0..4.0, &mut s.duty_sweep);
        lever(ui, "attack s", 0.0..0.2, &mut s.attack);
        lever(ui, "hold s", 0.0..0.5, &mut s.hold);
        lever(ui, "release s", 0.0..0.5, &mut s.release);
        lever(ui, "punch", 0.0..2.0, &mut s.punch);
        lever(ui, "slide oct/s", -30.0..30.0, &mut s.slide);
        lever(ui, "slide accel", -200.0..200.0, &mut s.slide_accel);
        lever(ui, "vibrato semis", 0.0..4.0, &mut s.vibrato_depth);
        lever(ui, "vibrato Hz", 0.0..40.0, &mut s.vibrato_speed);
        lever(ui, "arp semis", -12.0..12.0, &mut s.arp_semitones);
        lever(ui, "arp time s", 0.0..0.3, &mut s.arp_time);
        lever(ui, "retrigger s", 0.0..0.3, &mut s.retrigger);
        lever(ui, "lowpass (1=off)", 0.01..1.0, &mut s.lowpass);
        lever(ui, "highpass (0=off)", 0.0..0.9, &mut s.highpass);
        int_lever(ui, "bits", 1..16, &mut s.bits);
        int_lever(ui, "downsample", 1..16, &mut s.downsample);
        lever(ui, "volume", 0.0..1.0, &mut s.volume);
        let mut seed = s.seed as f32;
        ui.slider(hash!(), "seed", 1.0..100.0, &mut seed);
        s.seed = seed.round() as u32;

        ui.label(None, "-- typing --");
        typing_speed_ui(ui, &mut self.dialogue);
        let p = &mut self.params;
        let mut every = p.every_n as f32;
        ui.slider(hash!(), "blip every N letters", 1.0..6.0, &mut every);
        p.every_n = every.round() as u32;
        let modes: Vec<String> = PitchMode::ALL.iter().map(|m| format!("{m:?}")).collect();
        let modes: Vec<&str> = modes.iter().map(String::as_str).collect();
        let mut m = PitchMode::ALL.iter().position(|m| *m == p.pitch).unwrap_or(0);
        ui.combo_box(hash!(), "pitch", &modes, &mut m);
        p.pitch = PitchMode::ALL[m];
        int_lever(ui, "pitch range semis", 0..12, &mut p.range);
        ui.checkbox(hash!(), "pentatonic", &mut p.pentatonic);
        ui.checkbox(hash!(), "skip punctuation", &mut p.skip_punctuation);
        ui.checkbox(hash!(), "cut previous blip", &mut p.cut_previous);
        lever(ui, "voice volume", 0.0..1.0, &mut p.volume);
    }

    fn debug_state(&self) -> String {
        format!("preset: {}\n{:#?}", self.preset().name, self.params)
    }
}

fn lever(ui: &mut Ui, label: &str, range: std::ops::Range<f32>, value: &mut f32) {
    ui.slider(hash!("lever", label), label, range, value);
}

fn int_lever(ui: &mut Ui, label: &str, range: std::ops::Range<u8>, value: &mut u8) {
    let mut v = f32::from(*value);
    ui.slider(hash!("lever", label), label, f32::from(range.start)..f32::from(range.end), &mut v);
    *value = v.round() as u8;
}

/// Min/max columns as vertical bars centered in `rect`.
fn draw_waveform(columns: &[(f32, f32)], rect: Rect, color: Color) {
    let mid = rect.y + rect.h / 2.0;
    let half = rect.h / 2.0;
    let step = rect.w / columns.len().max(1) as f32;
    for (i, &(lo, hi)) in columns.iter().enumerate() {
        let x = rect.x + i as f32 * step + 0.5;
        draw_line(x, mid - hi * half, x, mid - lo * half + 1.0, step.max(1.0), color);
    }
}

/// Human-readable lever values for the game frame.
fn lever_summary(p: &VoiceParams, typing: bool) -> Vec<String> {
    let s = &p.sound;
    let ms = |x: f32| x * 1000.0;
    let mut lines = vec![
        format!("{:?}  {:.0} Hz  duty {:.0}%  sweep {:+.1}/s", s.wave, s.freq, s.duty * 100.0, s.duty_sweep),
        format!("envelope  attack {:.1} ms  hold {:.0} ms  release {:.0} ms  punch {:.1}", ms(s.attack), ms(s.hold), ms(s.release), s.punch),
        format!("pitch  slide {:+.1} oct/s  accel {:+.0}  vibrato {:.1} st @ {:.0} Hz", s.slide, s.slide_accel, s.vibrato_depth, s.vibrato_speed),
        format!("arp {:+.0} st @ {:.0} ms  retrigger {:.0} ms", s.arp_semitones, ms(s.arp_time), ms(s.retrigger)),
        format!("lowpass {:.2}  highpass {:.2}  bits {}  downsample {}  vol {:.2}", s.lowpass, s.highpass, s.bits, s.downsample, s.volume),
    ];
    if typing {
        lines.push(format!(
            "typing: every {}  pitch {:?} ±{}{}{}{}",
            p.every_n,
            p.pitch,
            p.range,
            if p.pentatonic { "  pentatonic" } else { "" },
            if p.skip_punctuation { "  skip punct." } else { "" },
            if p.cut_previous { "  cut" } else { "" },
        ));
    }
    lines
}

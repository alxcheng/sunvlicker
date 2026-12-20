//! Screen scene: the title screen. SUNVLICKER on top, the main menu (which
//! can't be closed) under it, over an optical-illusion backdrop.
//! Arrows move, Z/Space/Enter confirm, X/Backspace back, Tab next background, W off-white / pure white.

use macroquad::prelude::*;
use macroquad::ui::{hash, Ui};

use super::battle_bg::layer_levers;
use super::menu_trees::main_menu;
use super::transitions::{demo_target, draw_into};
use crate::dlog;
use crate::engine::audio::{load_bytes, repitch_wav, Music};
use crate::engine::input::Input;
use crate::game::credits;
use crate::game::music::{TITLE_AMBIENCE_WAV, TITLE_THEME_WAV};
use crate::engine::screen::SIZE;
use crate::scene::{ProbeStep, Scene};
use crate::ui::backdrop::{luminance, Backdrop, BackdropParams, CycleMode, Distortion, Layer, Palette, Pattern};
use crate::ui::colors::OFF_WHITE_HEX;
use crate::ui::glyphs::{draw_flipped_text, measure};
use crate::ui::text_box::line_height;
use crate::ui::transition::{self, Phase, Style, Transition, TransitionParams};
use crate::ui::menu::{Event, Menu, MenuState, Nav};
use crate::ui::menu_sounds::{MenuSound, MenuSounds};
use crate::ui::menu_view::{Frame, MenuStyle, MenuView};

/// Lowercase on the title screen (T017).
const TITLE: &str = "sunvlicker";

/// A title background to try.
struct Bg {
    name: &'static str,
    layer: Layer,
}

/// The user's three references; the bulge checker is their pick (T018).
fn backgrounds() -> Vec<Bg> {
    let still = |pattern, palette, tile| Layer { pattern, palette, tile, ..Layer::default() };
    vec![
        // T022 (the user's saved settings): half brightness, a gentle
        // horizontal wave, no column slide (T019's lever stays available).
        Bg {
            name: "Bulge checker",
            layer: Layer {
                cycle_mode: CycleMode::PingPong,
                cycle_range: (0, 0),
                column_speed: 0.0,
                column_width: 12.5,
                distortion: Distortion::Horizontal,
                amplitude: 7.0,
                frequency: 0.05,
                speed: 1.0,
                opacity: 0.5,
                ..still(Pattern::Bulge, Palette::Frost, 100)
            },
        },
        Bg { name: "Scintillating grid", layer: still(Pattern::Scintillating, Palette::Mono, 50) },
        Bg { name: "Checker", layer: still(Pattern::Checker, Palette::Mono, 20) },
    ]
}

/// Which white every white on the screen uses (T018).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Whites {
    /// Frost's pale blue-white (e2eef8): background, title, menu.
    OffWhite,
    /// Pure white (ffffff): the background switches to Mono.
    Pure,
}

impl Whites {
    fn hex(self) -> u32 {
        match self {
            Whites::OffWhite => OFF_WHITE_HEX,
            Whites::Pure => 0xffffff,
        }
    }

    fn palette(self) -> Palette {
        match self {
            Whites::OffWhite => Palette::Frost,
            Whites::Pure => Palette::Mono,
        }
    }
}

/// Title levers.
#[derive(Debug, Clone, PartialEq)]
struct TitleStyle {
    size: u16,
    /// Baseline y of the title.
    y: f32,
    /// Use the background palette's lightest color (T017: match its white).
    match_background: bool,
    /// Used when not matching the background.
    color: Color,
    /// A dark outline so the title reads over a busy background. The menu
    /// border is the same width (T020).
    outline: f32,
    outline_color: Color,
}

impl Default for TitleStyle {
    fn default() -> Self {
        Self { size: 90, y: 200.0, match_background: true, color: WHITE, outline: 5.0, outline_color: BLACK }
    }
}

const MENU_FRAME: Frame = Frame::Centered { center: Vec2::new(400.0, 370.0), min_width: 260.0, max_width: 420.0, max_rows: 6 };

/// The screen dissolves in from black when it opens: Bayer dither, 1 px
/// dots, 16 steps, 1 s after 0.4 s of black (user-approved, T023).
fn intro_params() -> TransitionParams {
    TransitionParams {
        out_style: Style::Dissolve,
        in_style: Style::Dissolve,
        out_time: 0.0,
        hold_time: 0.4,
        in_time: 1.0,
        cell: 1.0,
        steps: 16,
        ..TransitionParams::default()
    }
}

/// The ambience is played an octave down (user: "pitch it down 50%").
const AMBIENCE_PITCH: f32 = 0.5;

/// The office room tone at `pitch` × speed.
fn ambience(pitch: f32, volume: f32) -> Music {
    Music::new(load_bytes(&repitch_wav(TITLE_AMBIENCE_WAV, pitch)).expect("title ambience WAV"), volume)
}

/// Space kept between the credits panel and the screen edges.
const CREDITS_MARGIN: f32 = 16.0;

/// Greedy word wrap: words joined by spaces while the line fits `max_w`;
/// a single word wider than that gets a line of its own.
fn wrap_words(text: &str, max_w: f32, width: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        let candidate = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if line.is_empty() || width(&candidate) <= max_w {
            line = candidate;
        } else {
            out.push(std::mem::replace(&mut line, word.to_owned()));
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

pub fn build() -> Box<dyn Scene> {
    let font = get_default_font();
    let bgs = backgrounds();
    let backdrop = Backdrop::new(BackdropParams { layers: vec![bgs[0].layer.clone()] });
    // T017: capitals; the selection is a white bar with black letters.
    let mut style = MenuStyle { show_header: false, uppercase: true, ..MenuStyle::default() };
    style.look.highlight = WHITE;
    style.look.selected_text = BLACK;
    let mut scene = TitleScene {
        layer: bgs[0].layer.clone(),
        bgs,
        bg: 0,
        backdrop,
        root: main_menu(),
        state: MenuState::unclosable(),
        view: MenuView::new(font.clone(), style, MENU_FRAME),
        title: TitleStyle::default(),
        whites: Whites::OffWhite,
        font,
        sounds: MenuSounds::new(),
        last: String::new(),
        music: Music::new(load_bytes(TITLE_THEME_WAV).expect("title theme WAV"), 0.5),
        ambience: ambience(AMBIENCE_PITCH, 0.35),
        ambience_pitch: AMBIENCE_PITCH,
        credits: false,
        credits_page: 0,
        intro: Transition::new(intro_params()),
        intro_frame: demo_target(),
        black: Texture2D::from_image(&Image::gen_image_color(SIZE.x as u16, SIZE.y as u16, BLACK)),
    };
    scene.intro.start();
    scene.music.play();
    scene.ambience.play();
    scene.view.style.border_width = scene.title.outline;
    scene.apply_whites();
    scene.view.update(&scene.root, &scene.state);
    Box::new(scene)
}

struct TitleScene {
    bgs: Vec<Bg>,
    bg: usize,
    /// The background levers being edited.
    layer: Layer,
    backdrop: Backdrop,
    root: Menu,
    state: MenuState,
    view: MenuView,
    title: TitleStyle,
    whites: Whites,
    font: Font,
    sounds: MenuSounds,
    /// The last thing chosen (shown in the developer bar).
    last: String,
    /// The title theme, looping; stops when the scene is dropped.
    music: Music,
    /// Office room tone, looping under the theme.
    ambience: Music,
    /// Playback speed of the ambience (0.5 = an octave down).
    ambience_pitch: f32,
    /// The credits panel is showing instead of the menu.
    credits: bool,
    /// Which page of the credits is showing.
    credits_page: usize,
    /// Dissolve in from black when the screen opens.
    intro: Transition,
    /// The screen rendered off-screen while the intro runs (the "to" side).
    intro_frame: RenderTarget,
    /// The "from" side: plain black.
    black: Texture2D,
}

impl TitleScene {
    fn select_bg(&mut self, i: usize) {
        self.bg = i % self.bgs.len();
        self.layer = self.bgs[self.bg].layer.clone();
        self.apply_whites();
        self.backdrop = Backdrop::new(BackdropParams { layers: vec![self.layer.clone()] });
        dlog!("title: background {}", self.bgs[self.bg].name);
    }

    /// Puts the chosen white everywhere: background palette, menu border,
    /// text, bar and greyed text (the title follows the palette's lightest).
    fn apply_whites(&mut self) {
        let h = self.whites.hex();
        let white = Color::from_rgba((h >> 16) as u8, (h >> 8) as u8, h as u8, 255);
        self.layer.palette = self.whites.palette();
        let s = &mut self.view.style;
        s.border = white;
        s.look.text = white;
        s.look.highlight = white;
        s.look.disabled = Color { a: 0.35, ..white };
    }

    fn handle(&mut self, input: &Input) {
        let Some(nav) = Nav::from_input(input) else { return };
        if self.credits {
            // Confirm turns the page (closing after the last), Back closes,
            // Left/Right turn pages.
            let pages = self.credits_pages().len();
            match nav {
                Nav::Confirm if self.credits_page + 1 < pages => {
                    self.credits_page += 1;
                    self.sounds.play(MenuSound::Confirm);
                }
                Nav::Confirm | Nav::Back => {
                    self.credits = false;
                    self.sounds.play(MenuSound::Back);
                }
                Nav::Right if self.credits_page + 1 < pages => {
                    self.credits_page += 1;
                    self.sounds.play(MenuSound::Move);
                }
                Nav::Left if self.credits_page > 0 => {
                    self.credits_page -= 1;
                    self.sounds.play(MenuSound::Move);
                }
                _ => {}
            }
            return;
        }
        let event = self.state.press(&self.root, nav);
        self.view.update(&self.root, &self.state);
        let sound = match event {
            Event::Moved => Some(MenuSound::Move),
            Event::Opened | Event::Chose(_) => Some(MenuSound::Confirm),
            Event::Back | Event::Closed => Some(MenuSound::Back),
            Event::Blocked => Some(MenuSound::Error),
            Event::Nothing => None,
        };
        if let Some(s) = sound {
            self.sounds.play(s);
        }
        if let Event::Chose(id) = event {
            dlog!("title: chose {id}");
            self.credits = id == "Credits";
            self.credits_page = 0;
            self.last = id;
        }
    }

    /// The title's fill: the background's lightest color, or the set color.
    fn title_color(&self) -> Color {
        if !self.title.match_background {
            return self.title.color;
        }
        let lightest = self.layer.palette.hex().iter().copied().max_by(|a, b| luminance(*a).total_cmp(&luminance(*b))).unwrap_or(0xffffff);
        Color::from_rgba((lightest >> 16) as u8, (lightest >> 8) as u8, lightest as u8, 255)
    }

    /// The credits split into pages that fit the screen: each credit's lines
    /// wrapped at word breaks to fit the width, whole credits packed into
    /// pages (blank line between), and "N/M" closing every page when there
    /// is more than one.
    fn credits_pages(&self) -> Vec<Vec<String>> {
        let s = &self.view.style;
        let font = &self.view.font;
        let lh = line_height(font, s.font_size);
        let edge = s.border_width + s.padding * 2.0;
        let max_w = SIZE.x - 2.0 * CREDITS_MARGIN - 2.0 * edge;
        let fits = ((SIZE.y - CREDITS_MARGIN - self.credits_top() - 2.0 * edge) / lh).floor() as usize;
        let width = |t: &str| measure(t, font, s.font_size).width;
        let mut blocks: Vec<Vec<String>> = vec![Vec::new()];
        for l in credits::lines() {
            let l = if s.uppercase { l.to_uppercase() } else { l };
            if l.is_empty() {
                blocks.push(Vec::new());
            } else {
                blocks.last_mut().unwrap().extend(wrap_words(&l, max_w, &width));
            }
        }
        // Room for the blank line and "N/M" at the bottom.
        let room = fits.saturating_sub(2).max(1);
        let mut pages: Vec<Vec<String>> = vec![Vec::new()];
        for b in blocks {
            let page = pages.last_mut().unwrap();
            let need = b.len() + usize::from(!page.is_empty());
            if !page.is_empty() && page.len() + need > room {
                pages.push(b);
            } else {
                if !page.is_empty() {
                    page.push(String::new());
                }
                page.extend(b);
            }
        }
        let n = pages.len();
        if n > 1 {
            for (i, p) in pages.iter_mut().enumerate() {
                p.push(String::new());
                p.push(format!("{}/{n}", i + 1));
            }
        }
        pages
    }

    /// Highest the credits panel may reach: under the title.
    fn credits_top(&self) -> f32 {
        self.title_rect().bottom() + CREDITS_MARGIN
    }

    /// The credits panel: its box and each line's baseline, centered on the
    /// menu's center (kept on screen and under the title), in the menu's style (capitals, border,
    /// padding). Shows the current page.
    fn credits_layout(&self) -> (Rect, Vec<(String, f32, f32)>) {
        let s = &self.view.style;
        let font = &self.view.font;
        let lh = line_height(font, s.font_size);
        let pages = self.credits_pages();
        let lines: Vec<String> = pages.get(self.credits_page).or(pages.last()).cloned().unwrap_or_default();
        let widths: Vec<f32> = lines.iter().map(|l| measure(l, font, s.font_size).width).collect();
        let edge = s.border_width + s.padding * 2.0;
        let w = (widths.iter().copied().fold(0.0, f32::max) + 2.0 * edge).ceil();
        let h = (lines.len() as f32 * lh + 2.0 * edge).ceil();
        let center = match self.view.frame {
            Frame::Centered { center, .. } => center,
            Frame::Fixed(r) => r.center(),
        };
        let x = (center.x - w / 2.0).clamp(CREDITS_MARGIN, (SIZE.x - CREDITS_MARGIN - w).max(CREDITS_MARGIN));
        let top = self.credits_top();
        let y = (center.y - h / 2.0).clamp(top, (SIZE.y - CREDITS_MARGIN - h).max(top));
        let rect = Rect::new(x.round(), y.round(), w, h);
        let ascent = measure("Hl", font, s.font_size).offset_y;
        let placed = lines
            .into_iter()
            .zip(widths)
            .enumerate()
            .map(|(i, (l, lw))| (l, (rect.x + (w - lw) / 2.0).round(), rect.y + edge + i as f32 * lh + ascent))
            .collect();
        (rect, placed)
    }

    fn draw_credits(&self) {
        let s = &self.view.style;
        let (r, lines) = self.credits_layout();
        draw_rectangle(r.x, r.y, r.w, r.h, s.background);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, s.border_width, s.border);
        for (text, x, y) in lines {
            draw_flipped_text(&text, x, y, &self.view.font, s.font_size, s.look.text);
        }
    }

    /// The title's box: (x, top, width, height), centered horizontally.
    fn title_rect(&self) -> Rect {
        let d = measure(TITLE, &self.font, self.title.size);
        Rect::new(((SIZE.x - d.width) / 2.0).round(), self.title.y - d.offset_y, d.width, d.height)
    }

    /// The whole screen: background, title, then the menu or the credits.
    fn draw_screen(&self) {
        self.backdrop.draw(Rect::new(0.0, 0.0, SIZE.x, SIZE.y));
        let t = &self.title;
        let x = self.title_rect().x;
        // A solid outline: the letters stamped at every whole-pixel offset
        // within `outline` px (a round brush).
        let o = t.outline.round() as i32;
        for dy in -o..=o {
            for dx in -o..=o {
                if (dx, dy) != (0, 0) && dx * dx + dy * dy <= o * o + o {
                    draw_flipped_text(TITLE, x + dx as f32, t.y + dy as f32, &self.font, t.size, t.outline_color);
                }
            }
        }
        draw_flipped_text(TITLE, x, t.y, &self.font, t.size, self.title_color());
        if self.credits {
            self.draw_credits();
        } else {
            self.view.draw(&self.root, &self.state);
        }
    }
}

impl Scene for TitleScene {
    fn update(&mut self, dt: f32, input: &Input) {
        if is_key_pressed(KeyCode::Tab) {
            self.select_bg(self.bg + 1);
        }
        if is_key_pressed(KeyCode::I) {
            self.intro.start();
        }
        if is_key_pressed(KeyCode::W) {
            self.whites = if self.whites == Whites::OffWhite { Whites::Pure } else { Whites::OffWhite };
            self.apply_whites();
        }
        if self.intro.is_running() {
            // Confirm skips the intro; nothing else reaches the menu yet.
            if input.advance {
                self.intro.set_elapsed(Some(self.intro.params.duration()));
            }
        } else {
            self.handle(input);
        }
        self.intro.update(dt);
        self.backdrop.set_params(BackdropParams { layers: vec![self.layer.clone()] });
        self.backdrop.update(dt);
        if self.intro.is_running() {
            draw_into(&self.intro_frame, || self.draw_screen());
        }
    }

    fn draw(&self) {
        match self.intro.phase() {
            Some(phase) if phase != Phase::Done => {
                let full = Rect::new(0.0, 0.0, SIZE.x, SIZE.y);
                transition::draw(&self.intro.params, phase, &self.black, &self.intro_frame.texture, full);
            }
            _ => self.draw_screen(),
        }
        // Developer text (not game text).
        draw_rectangle(0.0, 0.0, SIZE.x, 22.0, Color::new(0.0, 0.0, 0.0, 0.7));
        let bar = format!(
            "{} ({:?})   arrows  Z/Space ok  X/Bksp back  Tab background  W whites  I replay intro{}",
            self.bgs[self.bg].name,
            self.whites,
            if self.last.is_empty() { String::new() } else { format!("   chose: {}", self.last) }
        );
        draw_text(&bar, 8.0, 16.0, 16.0, YELLOW);
    }

    fn draw_guides(&self) {
        let r = self.title_rect();
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, SKYBLUE);
        if self.credits {
            let (r, _) = self.credits_layout();
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, GREEN);
        } else {
            self.view.draw_guides(&self.root, &self.state);
        }
    }

    fn check(&self) -> Vec<String> {
        let mut problems = self.view.check(&self.root, &self.state);
        if !self.state.open {
            problems.push("the title menu closed".to_owned());
        }
        // T022: every white on screen is the same white.
        let h = self.whites.hex();
        let white = Color::from_rgba((h >> 16) as u8, (h >> 8) as u8, h as u8, 255);
        let s = &self.view.style;
        for (name, c) in [("menu border", s.border), ("menu text", s.look.text), ("selection bar", s.look.highlight), ("title", self.title_color())] {
            if c != white {
                problems.push(format!("{name} is {c:?}, not the white {h:06x}"));
            }
        }
        let title = self.title_rect();
        let menu = if self.credits { self.credits_layout().0 } else { self.view.layout(&self.root, &self.state).rect };
        if menu.x < 0.0 || menu.y < 22.0 || menu.right() > SIZE.x || menu.bottom() > SIZE.y {
            problems.push(format!("{} {menu:?} goes off screen", if self.credits { "credits" } else { "menu" }));
        }
        if title.overlaps(&menu) {
            problems.push(format!("title {title:?} overlaps the menu {menu:?}"));
        }
        if title.x < 0.0 || title.right() > SIZE.x || title.y < 22.0 {
            problems.push(format!("title {title:?} goes off screen"));
        }
        problems
    }

    fn probe_command(&mut self, command: &str) {
        match command.split_once(' ') {
            Some(("bg", name)) => match self.bgs.iter().position(|b| b.name == name) {
                Some(i) => self.select_bg(i),
                None => dlog!("title: no background {name}"),
            },
            Some(("key", name)) => match Input::named(name) {
                Some(input) => self.handle(&input),
                None => dlog!("title: no key {name}"),
            },
            Some(("whites", w)) => {
                self.whites = if w == "pure" { Whites::Pure } else { Whites::OffWhite };
                self.apply_whites();
            }
            _ => dlog!("title: unknown probe command {command}"),
        }
    }

    fn probe_script(&self) -> Vec<ProbeStep> {
        let mut s = Vec::new();
        // The intro: 0.4 s black, then 1 s of dissolve. Mid-dissolve, then done.
        s.push(ProbeStep::Wait(24 + 30));
        s.push(ProbeStep::capture("intro-mid"));
        s.push(ProbeStep::Wait(40));
        for b in &self.bgs {
            let slug: String = b.name.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
            s.push(ProbeStep::command(format!("bg {}", b.name)));
            s.push(ProbeStep::Wait(2));
            s.push(ProbeStep::capture(slug));
        }
        // T018: the bulge checker with pure white everywhere.
        s.push(ProbeStep::command("bg Bulge checker"));
        s.push(ProbeStep::command("whites pure"));
        s.push(ProbeStep::Wait(2));
        s.push(ProbeStep::capture("bulge-pure-white"));
        s.push(ProbeStep::command("whites off"));
        // The saved look in motion (the wave travels).
        s.push(ProbeStep::command("bg Bulge checker"));
        s.push(ProbeStep::Wait(180));
        s.push(ProbeStep::capture("bulge-3s"));
        // Back at the root does nothing; Settings resizes the box (at least min width).
        for k in ["back", "down", "down", "confirm"] {
            s.push(ProbeStep::command(format!("key {k}")));
        }
        s.push(ProbeStep::Wait(1));
        s.push(ProbeStep::capture("settings"));
        // Back to the top, then Credits (5th item), then Back closes it.
        for k in ["back", "down", "down", "confirm"] {
            s.push(ProbeStep::command(format!("key {k}")));
        }
        s.push(ProbeStep::Wait(1));
        s.push(ProbeStep::capture("credits"));
        // Confirm turns to the next page.
        s.push(ProbeStep::command("key confirm"));
        s.push(ProbeStep::Wait(1));
        s.push(ProbeStep::capture("credits-page-2"));
        s.push(ProbeStep::command("key back"));
        s.push(ProbeStep::Wait(1));
        s.push(ProbeStep::capture("credits-closed"));
        s
    }

    fn debug_ui(&mut self, ui: &mut Ui) {
        let names: Vec<&str> = self.bgs.iter().map(|b| b.name).collect();
        let mut bg = self.bg;
        ui.combo_box(hash!(), "background", &names, &mut bg);
        if bg != self.bg {
            self.select_bg(bg);
        }
        let mut pure = self.whites == Whites::Pure;
        ui.checkbox(hash!(), "pure white (W); off = off-white e2eef8", &mut pure);
        let whites = if pure { Whites::Pure } else { Whites::OffWhite };
        if whites != self.whites {
            self.whites = whites;
            self.apply_whites();
        }
        let mut volume = self.music.volume();
        ui.slider(hash!(), "music volume", 0.0..1.0, &mut volume);
        self.music.set_volume(volume);
        if ui.button(None, if self.music.is_playing() { "Stop music" } else { "Play music" }) {
            if self.music.is_playing() {
                self.music.stop();
            } else {
                self.music.play();
            }
        }
        let mut volume = self.ambience.volume();
        ui.slider(hash!(), "ambience volume", 0.0..1.0, &mut volume);
        self.ambience.set_volume(volume);
        ui.slider(hash!(), "ambience pitch (x speed)", 0.25..1.0, &mut self.ambience_pitch);
        ui.same_line(0.0);
        if ui.button(None, "Apply pitch") {
            self.ambience = ambience(self.ambience_pitch, volume);
            self.ambience.play();
            dlog!("title: ambience pitch {:.2}", self.ambience_pitch);
        }
        if ui.button(None, if self.ambience.is_playing() { "Stop ambience" } else { "Play ambience" }) {
            if self.ambience.is_playing() {
                self.ambience.stop();
            } else {
                self.ambience.play();
            }
        }
        ui.same_line(0.0);
        if ui.button(None, "Log as code") {
            dlog!("title: {:#?}\nmenu frame = {:?}\n{:#?}\nbackground =\n{:#?}", self.title, self.view.frame, self.view.style, self.layer);
        }

        ui.label(None, "-- intro: dissolve in (I replays) --");
        let p = &mut self.intro.params;
        ui.slider(hash!(), "black before s", 0.0..2.0, &mut p.hold_time);
        ui.slider(hash!(), "dissolve s", 0.1..5.0, &mut p.in_time);
        ui.slider(hash!(), "dot size px", 1.0..16.0, &mut p.cell);
        let mut steps = f32::from(p.steps);
        ui.slider(hash!(), "steps (0 = smooth)", 0.0..16.0, &mut steps);
        p.steps = steps.round() as u8;
        if ui.button(None, "Replay intro") {
            self.intro.start();
        }

        ui.label(None, "-- title --");
        let mut size = f32::from(self.title.size);
        ui.slider(hash!(), "title size", 24.0..140.0, &mut size);
        self.title.size = size.round() as u16;
        ui.slider(hash!(), "title baseline y", 60.0..400.0, &mut self.title.y);
        ui.slider(hash!(), "outline + menu border px", 0.0..10.0, &mut self.title.outline);
        self.view.style.border_width = self.title.outline.round();
        ui.checkbox(hash!(), "title = background's white", &mut self.title.match_background);
        let s = &mut self.view.style;
        ui.checkbox(hash!(), "menu in capitals", &mut s.uppercase);
        let mut dark = s.look.selected_text.r < 0.5;
        ui.checkbox(hash!(), "black letters on the bar", &mut dark);
        s.look.selected_text = if dark { BLACK } else { WHITE };

        ui.label(None, "-- menu --");
        if let Frame::Centered { center, min_width, max_width, max_rows } = &mut self.view.frame {
            ui.slider(hash!(), "menu center y", 200.0..560.0, &mut center.y);
            ui.slider(hash!(), "menu min width", 0.0..600.0, min_width);
            ui.slider(hash!(), "menu max width", 120.0..780.0, max_width);
            let mut rows = *max_rows as f32;
            ui.slider(hash!(), "menu max rows", 1.0..12.0, &mut rows);
            *max_rows = rows.round() as usize;
        }
        let s = &mut self.view.style;
        ui.checkbox(hash!(), "breadcrumb header", &mut s.show_header);
        let mut fs = f32::from(s.font_size);
        ui.slider(hash!(), "menu font size", 12.0..48.0, &mut fs);
        s.font_size = fs.round() as u16;
        ui.slider(hash!(), "padding", 0.0..32.0, &mut s.padding);
        ui.slider(hash!(), "row gap", 0.0..24.0, &mut s.row_gap);
        ui.slider(hash!(), "blip volume", 0.0..1.0, &mut self.sounds.volume);

        ui.label(None, "-- background --");
        layer_levers(ui, &mut self.layer);
        self.view.update(&self.root, &self.state);
    }

    fn debug_state(&self) -> String {
        format!(
            "intro: {:?} {:?}\nbackground: {}  whites: {:?}\npath {:?}  cursor {}  memory {:?}\n{:#?}\nframe: {:?}\n{:#?}\n{:#?}",
            self.intro.phase(), self.intro.params, self.bgs[self.bg].name, self.whites, self.state.path, self.state.cursor, self.state.memory, self.title, self.view.frame, self.view.style, self.layer
        )
    }
}

#[cfg(test)]
mod tests {
    use super::wrap_words;

    #[test]
    fn wrap_words_keeps_lines_within_width() {
        let w = |t: &str| t.len() as f32;
        assert_eq!(wrap_words("aa bb cc dd", 5.0, &w), vec!["aa bb", "cc dd"]);
        assert_eq!(wrap_words("toolongword x", 5.0, &w), vec!["toolongword", "x"]);
        assert_eq!(wrap_words("one", 10.0, &w), vec!["one"]);
    }
}

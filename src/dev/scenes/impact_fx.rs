//! Feature scene: the 47 impact effects (bdragon1727's pack, cut by
//! tools/cut_fx.py), each drawn as one opaque color. A grid plays them all on
//! a loop; arrows pick one; confirm plays it big on a black stand-in enemy,
//! with the hit shake, warp and punch sound, the way a battle hit looks,
//! and a damage number whose digits pop up and fall one by one (T039).

use macroquad::prelude::*;
use macroquad::ui::{hash, Ui};

use super::backdrop_presets::presets;
use crate::engine::input::Input;
use crate::engine::screen::SIZE;
use crate::game::effects::{HIT_IMPACT, IMPACTS, IMPACT_FRAME_W};
use crate::game::enemies::STAND_INS;
use crate::scene::{ProbeStep, Scene};
use crate::ui::backdrop::Backdrop;
use crate::ui::battle_sounds::{BattleSound, BattleSounds};
use crate::ui::colors::{DAMAGE_RED, OFF_WHITE};
use crate::ui::damage_numbers::{self, NumberStyle};
use crate::ui::effect::FrameAnim;
use crate::ui::glyphs::draw_flipped_text;
use crate::ui::sprite::{burst_strength, draw_shadow, draw_sprite, shake_offset, Hit, Look, ShadowStyle, Sprite};

/// Grid: columns, cell size, top-left.
const COLS: usize = 12;
const CELL: f32 = 40.0;
/// Tall enough for the 64 px strips.
const CELL_H: f32 = 74.0;
const GRID: Vec2 = vec2(8.0, 40.0);
/// Where the stand-in enemy stands (right side).
const FEET: Vec2 = vec2(650.0, 420.0);

pub fn build() -> Box<dyn Scene> {
    let preset = presets().into_iter().find(|p| p.name == "Giygas").map(|p| p.params);
    Box::new(ImpactFxScene {
        anims: IMPACTS.iter().map(|png| FrameAnim::from_png(png, IMPACT_FRAME_W)).collect(),
        backdrop: preset.map(Backdrop::new),
        enemy: Sprite::from_png(STAND_INS[0].png, &Look::default()).expect("stand-in PNG"),
        sounds: BattleSounds::new(),
        selected: HIT_IMPACT,
        time: 0.0,
        played: None,
        fps: 12.0,
        scale: 3.0,
        number: NumberStyle::default(),
        damage: 20,
        white: true,
        hit: Hit::default(),
        font: get_default_font(),
    })
}

struct ImpactFxScene {
    anims: Vec<FrameAnim>,
    backdrop: Option<Backdrop>,
    enemy: Sprite,
    sounds: BattleSounds,
    selected: usize,
    time: f32,
    /// Seconds since confirm played the selected effect on the enemy.
    played: Option<f32>,
    fps: f32,
    /// Screen pixels per effect pixel on the enemy.
    scale: f32,
    /// OFF_WHITE, or black.
    white: bool,
    hit: Hit,
    font: Font,
    number: NumberStyle,
    /// The damage number shown on play.
    damage: i32,
}

impl ImpactFxScene {
    fn color(&self) -> Color {
        if self.white { OFF_WHITE } else { BLACK }
    }

    fn cell(i: usize) -> Rect {
        Rect::new(GRID.x + (i % COLS) as f32 * CELL, GRID.y + (i / COLS) as f32 * CELL_H, CELL, CELL_H)
    }

    fn play(&mut self) {
        self.played = Some(0.0);
        self.sounds.play(BattleSound::Hit);
    }

    fn enemy_center(&self) -> Vec2 {
        FEET - vec2(0.0, self.enemy.screen_size().y / 2.0)
    }
}

impl Scene for ImpactFxScene {
    fn update(&mut self, dt: f32, input: &Input) {
        if let Some(b) = self.backdrop.as_mut() {
            b.update(dt);
        }
        self.time += dt;
        if let Some(t) = self.played.as_mut() {
            *t += dt;
        }
        let n = self.anims.len();
        if input.left {
            self.selected = (self.selected + n - 1) % n;
        }
        if input.right {
            self.selected = (self.selected + 1) % n;
        }
        if input.up {
            self.selected = (self.selected + n - COLS.min(n)) % n;
        }
        if input.down {
            self.selected = (self.selected + COLS) % n;
        }
        if input.advance {
            self.play();
        }
    }

    fn draw(&self) {
        match &self.backdrop {
            Some(b) => b.draw(Rect::new(0.0, 0.0, SIZE.x, SIZE.y)),
            None => clear_background(BLACK),
        }
        let font = &self.font;
        draw_flipped_text(&format!("IMPACT {:02} OF {}  (ARROWS PICK, CONFIRM PLAYS)", self.selected, self.anims.len()), 12.0, 26.0, font, 18, OFF_WHITE);
        // The grid: every effect looping, 1 px per pixel, with a pause between loops.
        for (i, a) in self.anims.iter().enumerate() {
            let r = Self::cell(i);
            draw_rectangle(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, Color::new(0.0, 0.0, 0.0, 0.55));
            if i == self.selected {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, OFF_WHITE);
            }
            let cycle = a.duration(self.fps) + 0.3;
            let center = vec2(r.x + r.w / 2.0, r.y + 6.0 + a.frame.y / 2.0);
            a.draw_at(self.time % cycle, self.fps, center, 1.0, self.color());
            draw_flipped_text(&format!("{i:02}"), r.x + 4.0, r.y + r.h - 4.0, font, 12, OFF_WHITE);
        }
        // The selected one on a stand-in, the way a battle hit plays it.
        let hit_t = self.played.unwrap_or(f32::MAX);
        let dx = shake_offset(&self.hit, hit_t);
        let warp = (burst_strength(&self.hit, hit_t) > 0.0)
            .then(|| (self.hit.burst.distortion, self.hit.burst.wave(hit_t, burst_strength(&self.hit, hit_t), self.enemy.pixel())));
        draw_shadow(&self.enemy, FEET + vec2(dx, 0.0), &ShadowStyle::default(), 1.0);
        draw_sprite(&self.enemy, FEET, dx, warp);
        if let Some(t) = self.played {
            self.anims[self.selected].draw_at(t, self.fps, self.enemy_center(), self.scale, self.color());
            // The number rests a little above the sprite's middle.
            let c = self.enemy_center();
            damage_numbers::draw(self.damage, c.x, c.y - 40.0, t, &self.number, &self.font, DAMAGE_RED);
        }
    }

    fn debug_ui(&mut self, ui: &mut Ui) {
        ui.label(None, &format!("impact {:02}", self.selected));
        let mut pick = self.selected as f32;
        ui.slider(hash!(), "impact", 0.0..(self.anims.len() - 1) as f32, &mut pick);
        self.selected = (pick.round() as usize).min(self.anims.len() - 1);
        ui.slider(hash!(), "fps", 4.0..30.0, &mut self.fps);
        self.fps = self.fps.round();
        ui.slider(hash!(), "scale", 1.0..8.0, &mut self.scale);
        self.scale = self.scale.round();
        ui.checkbox(hash!(), "white (off = black)", &mut self.white);
        ui.label(None, "damage number");
        let mut dmg = self.damage as f32;
        ui.slider(hash!(), "value", 0.0..9999.0, &mut dmg);
        self.damage = dmg.round() as i32;
        for (label, v) in [("20", 20), ("7", 7), ("136", 136), ("1024", 1024)] {
            if ui.button(None, label) {
                self.damage = v;
            }
        }
        damage_numbers::style_ui(ui, &mut self.number);
        if ui.button(None, "Play on enemy") {
            self.play();
        }
    }

    fn debug_state(&self) -> String {
        format!("selected {} fps {} scale {} white {} played {:?} damage {} number {:?}", self.selected, self.fps, self.scale, self.white, self.played, self.damage, self.number)
    }

    fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        for i in 0..self.anims.len() {
            let r = Self::cell(i);
            if r.right() > SIZE.x || r.bottom() > SIZE.y {
                problems.push(format!("grid cell {i} is off screen"));
            }
            if self.anims[i].frame.y + 6.0 > r.h {
                problems.push(format!("impact {i} is taller than its grid cell"));
            }
        }
        if !self.anims[self.selected].frame.cmpgt(Vec2::ZERO).all() {
            problems.push("selected effect has no size".into());
        }
        problems
    }

    fn probe_command(&mut self, command: &str) {
        match command.split_once(' ') {
            Some(("select", n)) => self.selected = n.parse().unwrap_or(0),
            Some(("damage", n)) => self.damage = n.parse().unwrap_or(0),
            _ if command == "play" => self.play(),
            _ if command == "black" => self.white = false,
            _ => {}
        }
    }

    fn probe_script(&self) -> Vec<ProbeStep> {
        let c = |s: &str| ProbeStep::Command(s.into());
        vec![
            ProbeStep::Wait(6),
            ProbeStep::capture("grid"),
            c("select 42"),
            c("damage 136"),
            c("play"),
            ProbeStep::Wait(4),
            ProbeStep::capture("hit-42-first-digit-rising"),
            ProbeStep::Wait(8),
            ProbeStep::capture("hit-42-digits-in-turn"),
            ProbeStep::Wait(30),
            ProbeStep::capture("number-settled"),
            c("select 28"),
            c("black"),
            c("play"),
            ProbeStep::Wait(8),
            ProbeStep::capture("tall-28-black"),
        ]
    }
}

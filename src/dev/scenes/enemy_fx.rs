//! Feature scene: stand-in enemies (figures cut out of old paintings),
//! pixelated, with opaque shadows, in a battle mock-up: hit shake, warps and a
//! dissolving death. Left/Right target, Up/Down change the target's enemy,
//! H hit, K kill, R revive, Tab line-up,
//! 1-3 enemy count.

use macroquad::prelude::*;
use macroquad::ui::{hash, Ui};

use super::backdrop_presets::{presets, Preset};
use crate::dlog;
use crate::engine::input::Input;
use crate::engine::screen::SIZE;
use crate::game::enemies::STAND_INS;
use crate::scene::{ProbeStep, Scene};
use crate::ui::backdrop::{Backdrop, Distortion};
use crate::ui::colors::OFF_WHITE;
use crate::ui::sprite::{burst_strength, death_progress, draw_shadow, draw_sprite, idle_default, shake_offset, Death, Hit, Look, ShadowStyle, Sprite, Warp};
use crate::ui::text_box::{BoxStyle, TextBox, DIALOGUE_RECT};

/// Where the enemies stand.
const FLOOR_Y: f32 = 370.0;
/// Space kept at the screen's sides when the line-up is wider than the screen.
const SIDE: f32 = 16.0;

struct Enemy {
    art: usize,
    sprite: Sprite,
    /// Seconds since the last hit.
    hit: Option<f32>,
    /// Seconds since dying started.
    death: Option<f32>,
}

impl Enemy {
    fn new(art: usize, look: &Look) -> Self {
        let sprite = Sprite::from_png(STAND_INS[art].png, look).expect("stand-in PNG");
        Self { art, sprite, hit: None, death: None }
    }

    fn name(&self) -> &'static str {
        STAND_INS[self.art].name
    }

    fn gone(&self, death: &Death) -> bool {
        self.death.is_some_and(|t| t >= death.duration)
    }
}

pub fn build() -> Box<dyn Scene> {
    let presets = presets();
    // Giygas: dark red with light swirls; shadows and silhouettes stay readable.
    let preset = presets.iter().position(|p| p.name == "Giygas").unwrap_or(0);
    let backdrop = Backdrop::new(presets[preset].params.clone());
    let mut scene = EnemyFxScene {
        presets,
        preset,
        backdrop,
        show_backdrop: true,
        slots: [0, 1, 2],
        count: 3,
        enemies: Vec::new(),
        target: 0,
        hit: Hit::default(),
        death: Death::default(),
        idle: idle_default(),
        shadow: ShadowStyle::default(),
        look: Look::default(),
        time: 0.0,
        text: text_box("Something stands in the way."),
    };
    scene.rebuild();
    Box::new(scene)
}

fn text_box(line: &str) -> TextBox {
    let mut t = TextBox::new(DIALOGUE_RECT, BoxStyle { font_size: 28, ..BoxStyle::new(get_default_font()) }, line);
    t.show_all();
    t
}

struct EnemyFxScene {
    presets: Vec<Preset>,
    preset: usize,
    backdrop: Backdrop,
    show_backdrop: bool,
    /// Which stand-in stands in each of the three places (Up/Down change the
    /// target's, Tab moves every one along, the debug window picks any).
    slots: [usize; 3],
    count: usize,
    enemies: Vec<Enemy>,
    target: usize,
    hit: Hit,
    death: Death,
    idle: Warp,
    shadow: ShadowStyle,
    look: Look,
    time: f32,
    text: TextBox,
}

impl EnemyFxScene {
    fn rebuild(&mut self) {
        let n = STAND_INS.len();
        self.enemies = self.slots[..self.count].iter().map(|&art| Enemy::new(art % n, &self.look)).collect();
        self.target = self.target.min(self.count - 1);
        let names: Vec<&str> = self.enemies.iter().map(Enemy::name).collect();
        dlog!("enemy_fx: line-up {names:?}");
        self.text = text_box("Something stands in the way.");
    }

    /// Feet position of enemy `i`: see `line_up`.
    fn feet(&self, i: usize) -> Vec2 {
        let widths: Vec<f32> = self.enemies.iter().map(|e| e.sprite.screen_size().x).collect();
        vec2(line_up(&widths)[i], FLOOR_Y)
    }

    fn say(&mut self, line: String) {
        self.text = text_box(&line);
    }

    fn hit_target(&mut self) {
        let Some(e) = self.enemies.get_mut(self.target) else { return };
        if e.death.is_none() {
            e.hit = Some(0.0);
            let line = format!("{} flinches.", e.name().to_uppercase());
            self.say(line);
        }
    }

    fn kill_target(&mut self) {
        let Some(e) = self.enemies.get_mut(self.target) else { return };
        if e.death.is_none() {
            e.death = Some(0.0);
            let line = format!("{} comes apart.", e.name().to_uppercase());
            self.say(line);
        }
    }

    fn revive(&mut self) {
        self.rebuild();
    }

    /// Puts the next (or previous) stand-in in the target's place.
    fn swap_target(&mut self, step: isize) {
        let n = STAND_INS.len() as isize;
        let slot = &mut self.slots[self.target];
        *slot = (*slot as isize + step).rem_euclid(n) as usize;
        self.rebuild();
    }

    fn set_look(&mut self, look: Look) {
        self.look = look;
        for e in &mut self.enemies {
            e.sprite.set_look(&self.look);
        }
    }

    fn move_target(&mut self, step: isize) {
        let n = self.enemies.len() as isize;
        self.target = (self.target as isize + step).rem_euclid(n) as usize;
    }
}

impl Scene for EnemyFxScene {
    fn update(&mut self, dt: f32, input: &Input) {
        self.time += dt;
        if input.left {
            self.move_target(-1);
        }
        if input.right {
            self.move_target(1);
        }
        if is_key_pressed(KeyCode::H) {
            self.hit_target();
        }
        if is_key_pressed(KeyCode::K) {
            self.kill_target();
        }
        if is_key_pressed(KeyCode::R) {
            self.revive();
        }
        if is_key_pressed(KeyCode::Tab) {
            self.slots = self.slots.map(|a| (a + 1) % STAND_INS.len());
            self.rebuild();
        }
        if input.up || input.down {
            self.swap_target(if input.down { 1 } else { -1 });
        }
        for (key, n) in [(KeyCode::Key1, 1), (KeyCode::Key2, 2), (KeyCode::Key3, 3)] {
            if is_key_pressed(key) {
                self.count = n;
                self.rebuild();
            }
        }
        let death = self.death.clone();
        for e in &mut self.enemies {
            if let Some(t) = e.hit.as_mut() {
                *t += dt;
            }
            if let Some(t) = e.death.as_mut() {
                *t += dt;
                e.sprite.set_dissolve(death_progress(&death, *t));
            }
        }
        self.backdrop.update(dt);
    }

    fn draw(&self) {
        if self.show_backdrop {
            self.backdrop.draw(Rect::new(0.0, 0.0, SIZE.x, SIZE.y));
        } else {
            clear_background(Color::new(0.25, 0.25, 0.27, 1.0));
        }
        for (i, e) in self.enemies.iter().enumerate() {
            if e.gone(&self.death) {
                continue;
            }
            let feet = self.feet(i);
            let hit_t = e.hit.unwrap_or(f32::MAX);
            let dx = shake_offset(&self.hit, hit_t);
            // One warp at a time: death beats the hit burst, which beats idle sway.
            let warp = match e.death {
                Some(t) => {
                    let p = death_progress(&self.death, t);
                    Some((self.death.warp.distortion, self.death.warp.wave(t, p, e.sprite.pixel())))
                }
                None if burst_strength(&self.hit, hit_t) > 0.0 => {
                    Some((self.hit.burst.distortion, self.hit.burst.wave(hit_t, burst_strength(&self.hit, hit_t), e.sprite.pixel())))
                }
                None if self.idle.amplitude > 0.0 => Some((self.idle.distortion, self.idle.wave(self.time, 1.0, e.sprite.pixel()))),
                None => None,
            };
            let fade = e.death.map_or(1.0, |t| 1.0 - death_progress(&self.death, t));
            draw_shadow(&e.sprite, feet + vec2(dx, 0.0), &self.shadow, fade);
            draw_sprite(&e.sprite, feet, dx, warp);
            if i == self.target {
                // Target marker: a small off-white ▼ above the head.
                let top = feet.y - e.sprite.screen_size().y - 14.0;
                draw_triangle(vec2(feet.x - 7.0, top - 8.0), vec2(feet.x + 7.0, top - 8.0), vec2(feet.x, top), OFF_WHITE);
            }
        }
        self.text.draw();
        // Developer text (not game text).
        draw_rectangle(0.0, 0.0, SIZE.x, 22.0, Color::new(0.0, 0.0, 0.0, 0.7));
        let names: Vec<&str> = self.enemies.iter().map(Enemy::name).collect();
        let bar = format!("{names:?}   L/R target  U/D enemy  H hit  K kill  R revive  Tab line-up  1-3 count");
        draw_text(&bar, 8.0, 16.0, 16.0, YELLOW);
    }

    fn draw_guides(&self) {
        draw_line(0.0, FLOOR_Y, SIZE.x, FLOOR_Y, 1.0, GREEN);
        for (i, e) in self.enemies.iter().enumerate() {
            let (feet, size) = (self.feet(i), e.sprite.screen_size());
            draw_rectangle_lines(feet.x - size.x / 2.0, feet.y - size.y, size.x, size.y, 1.0, SKYBLUE);
        }
        self.text.draw_guides();
    }

    fn check(&self) -> Vec<String> {
        let mut problems = self.text.check();
        for (i, e) in self.enemies.iter().enumerate() {
            let (feet, size) = (self.feet(i), e.sprite.screen_size());
            if feet.x - size.x / 2.0 - self.hit.shake < 0.0 || feet.x + size.x / 2.0 + self.hit.shake > SIZE.x || feet.y - size.y < 22.0 {
                problems.push(format!("{} goes off screen", e.name()));
            }
            if e.gone(&self.death) && e.sprite.visible_pixels() > 0 {
                problems.push(format!("{} is dead but {} pixels still show", e.name(), e.sprite.visible_pixels()));
            }
        }
        if self.hit.duration <= 0.0 || self.death.duration <= 0.0 {
            problems.push("effect durations must be > 0".to_owned());
        }
        problems
    }

    fn probe_command(&mut self, command: &str) {
        let (word, arg) = command.split_once(' ').unwrap_or((command, ""));
        let n = arg.parse::<usize>().unwrap_or(0);
        match word {
            "hit" => self.hit_target(),
            "kill" => self.kill_target(),
            "revive" => self.revive(),
            "target" => self.target = n.min(self.enemies.len().saturating_sub(1)),
            "count" => {
                self.count = n.clamp(1, 3);
                self.rebuild();
            }
            "bg" => match self.presets.iter().position(|p| p.name == arg) {
                Some(i) => {
                    self.preset = i;
                    self.backdrop = Backdrop::new(self.presets[i].params.clone());
                }
                None => dlog!("enemy_fx: no background {arg}"),
            },
            "pixel" => self.set_look(Look { pixel: n.max(1) as u32, ..self.look.clone() }),
            "silhouette" => self.set_look(Look { silhouette: arg == "on", ..self.look.clone() }),
            "lineup" => {
                self.slots = [0, 1, 2].map(|i| (n + i) % STAND_INS.len());
                self.rebuild();
            }
            _ => dlog!("enemy_fx: unknown probe command {command}"),
        }
    }

    fn probe_script(&self) -> Vec<ProbeStep> {
        let mut s = vec![ProbeStep::Wait(2), ProbeStep::capture("idle-three")];
        s.push(ProbeStep::command("target 1"));
        s.push(ProbeStep::command("hit"));
        s.push(ProbeStep::Wait(4));
        s.push(ProbeStep::capture("hit-shake"));
        s.push(ProbeStep::Wait(30));
        s.push(ProbeStep::command("kill"));
        s.push(ProbeStep::Wait(36));
        s.push(ProbeStep::capture("death-mid"));
        s.push(ProbeStep::Wait(50));
        s.push(ProbeStep::capture("dead"));
        s.push(ProbeStep::command("lineup 3"));
        s.push(ProbeStep::command("count 3"));
        s.push(ProbeStep::Wait(1));
        s.push(ProbeStep::capture("lineup-death-dragon-gashadokuro"));
        s.push(ProbeStep::command("pixel 1"));
        s.push(ProbeStep::Wait(1));
        s.push(ProbeStep::capture("pixel-1"));
        s.push(ProbeStep::command("pixel 6"));
        s.push(ProbeStep::Wait(1));
        s.push(ProbeStep::capture("pixel-6"));
        s.push(ProbeStep::command("pixel 3"));
        s.push(ProbeStep::command("silhouette off"));
        s.push(ProbeStep::Wait(1));
        s.push(ProbeStep::capture("color"));
        s.push(ProbeStep::command("silhouette on"));
        s.push(ProbeStep::command("count 1"));
        for (i, art) in STAND_INS.iter().enumerate() {
            s.push(ProbeStep::command(format!("lineup {i}")));
            s.push(ProbeStep::Wait(1));
            s.push(ProbeStep::capture(format!("alone-{}", art.name.to_lowercase())));
        }
        s
    }

    fn debug_ui(&mut self, ui: &mut Ui) {
        let names: Vec<&str> = self.presets.iter().map(|p| p.name).collect();
        let mut preset = self.preset;
        ui.combo_box(hash!(), "battle background", &names, &mut preset);
        if preset != self.preset {
            self.preset = preset;
            self.backdrop = Backdrop::new(self.presets[preset].params.clone());
        }
        ui.checkbox(hash!(), "show background", &mut self.show_backdrop);
        let art_names: Vec<&str> = STAND_INS.iter().map(|a| a.name).collect();
        let mut slots = self.slots;
        for (i, slot) in slots.iter_mut().enumerate().take(self.count) {
            ui.combo_box(hash!("slot", i), &format!("enemy {}", i + 1), &art_names, slot);
        }
        if slots != self.slots {
            self.slots = slots;
            self.rebuild();
        }
        if ui.button(None, "Hit (H)") {
            self.hit_target();
        }
        ui.same_line(0.0);
        if ui.button(None, "Kill (K)") {
            self.kill_target();
        }
        ui.same_line(0.0);
        if ui.button(None, "Revive (R)") {
            self.revive();
        }
        ui.same_line(0.0);
        if ui.button(None, "Log as code") {
            dlog!("enemy_fx: {:#?}\n{:#?}\nidle = {:#?}\n{:#?}\n{:#?}", self.look, self.hit, self.death, self.idle, self.shadow);
        }

        ui.label(None, "-- pixel art --");
        let mut look = self.look.clone();
        let mut pixel = look.pixel as f32;
        ui.slider(hash!(), "pixel size (screen px)", 1.0..10.0, &mut pixel);
        look.pixel = pixel.round().max(1.0) as u32;
        let mut levels = look.levels as f32;
        ui.slider(hash!(), "color levels (0 = all colors)", 0.0..8.0, &mut levels);
        look.levels = levels.round() as u32;
        ui.checkbox(hash!(), "silhouette (solid black)", &mut look.silhouette);
        if look != self.look {
            self.set_look(look);
        }
        ui.label(None, "-- hit: shake --");
        ui.slider(hash!(), "shake px", 0.0..20.0, &mut self.hit.shake);
        ui.slider(hash!(), "shake hz (30 = every frame)", 2.0..30.0, &mut self.hit.hz);
        ui.slider(hash!(), "hit duration s", 0.05..1.5, &mut self.hit.duration);
        ui.label(None, "-- hit: warp burst --");
        warp_levers(ui, "burst", &mut self.hit.burst);
        ui.label(None, "-- death: warp while dissolving --");
        ui.slider(hash!(), "death duration s", 0.2..4.0, &mut self.death.duration);
        warp_levers(ui, "death", &mut self.death.warp);
        ui.label(None, "-- idle sway (amplitude 0 = off) --");
        warp_levers(ui, "idle", &mut self.idle);
        ui.label(None, "-- shadow --");
        ui.slider(hash!(), "shadow length (x height)", 0.0..0.6, &mut self.shadow.squash);
        ui.slider(hash!(), "shadow lean", -2.0..2.0, &mut self.shadow.skew);
        ui.slider(hash!(), "shadow darkness", 0.0..1.0, &mut self.shadow.alpha);
    }

    fn debug_state(&self) -> String {
        let enemies: Vec<String> =
            self.enemies.iter().map(|e| format!("{} hit {:?} death {:?} visible {}", e.name(), e.hit, e.death, e.sprite.visible_pixels())).collect();
        format!(
            "target {}  enemies {enemies:#?}\n{:#?}\n{:#?}\n{:#?}\nidle = {:#?}\n{:#?}\nbackground: {}",
            self.target, self.look, self.hit, self.death, self.idle, self.shadow, self.presets[self.preset].name
        )
    }
}

/// The backgrounds' warp levers for one sprite warp.
fn warp_levers(ui: &mut Ui, id: &str, w: &mut Warp) {
    let names: Vec<String> = Distortion::ALL.iter().map(|d| format!("{d:?}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut i = Distortion::ALL.iter().position(|d| *d == w.distortion).unwrap_or(0);
    ui.combo_box(hash!(id, "distortion"), &format!("{id} distortion"), &names, &mut i);
    w.distortion = Distortion::ALL[i];
    ui.slider(hash!(id, "amp"), &format!("{id} amplitude px"), 0.0..60.0, &mut w.amplitude);
    ui.slider(hash!(id, "freq"), &format!("{id} frequency rad/row"), 0.0..1.5, &mut w.frequency);
    ui.slider(hash!(id, "speed"), &format!("{id} speed rad/s"), -80.0..80.0, &mut w.speed);
    ui.slider(hash!(id, "comp"), &format!("{id} compression"), 0.3..2.0, &mut w.compression);
}

/// Feet x of each sprite of these screen widths, left to right. Equal gaps
/// between the sprites and at both sides; when they don't fit, the outer
/// sprites keep `SIDE` px from the edges and neighbours overlap equally.
pub(super) fn line_up(widths: &[f32]) -> Vec<f32> {
    let n = widths.len();
    let total: f32 = widths.iter().sum();
    let (side, gap) = if total + 2.0 * SIDE <= SIZE.x || n < 2 {
        let g = (SIZE.x - total) / (n + 1) as f32;
        (g, g)
    } else {
        (SIDE, (SIZE.x - 2.0 * SIDE - total) / (n - 1) as f32)
    };
    let mut x = side;
    widths
        .iter()
        .map(|w| {
            let feet = x + w / 2.0;
            x += w + gap;
            feet
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_up_spaces_evenly_or_overlaps_inside_the_sides() {
        assert_eq!(line_up(&[200.0, 200.0]), vec![400.0 / 3.0 + 100.0, 800.0 / 3.0 + 300.0]);
        let wide = line_up(&[468.0, 242.0, 194.0]);
        assert_eq!(wide[0] - 234.0, SIDE);
        assert_eq!(wide[2] + 97.0, SIZE.x - SIDE);
    }
}

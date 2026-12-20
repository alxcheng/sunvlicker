//! Feature scene: action-value turn order in a front-view battle mock-up.
//! The turn strip with a preview ghost, charge markers, party cards and
//! enemy HP always on screen, menu targeting with HP/MP previews. Dummy
//! fighters and stub numbers; no real damage formula yet.
//! Design: docs/design/battle.md. Spec: docs/spec/turn_order.md.

use macroquad::prelude::*;
use macroquad::ui::{hash, Ui};

use super::backdrop_presets::presets;
use super::enemy_fx::line_up;
use crate::dlog;
use crate::engine::audio::TempoMusic;
use crate::engine::input::Input;
use crate::engine::screen::SIZE;
use crate::game::battle::check::{self, Check, CheckKind};
use crate::game::battle::hit::{hit_chance, lands};
use crate::game::battle::tempo::music_speed;
use crate::game::battle::turn_order::{wait, Charge, Plan, Side, Timeline, Turn, Who};
use crate::game::effects::{HIT_IMPACT, IMPACTS, IMPACT_FRAME_W};
use crate::game::enemies::STAND_INS;
use crate::game::music::BATTLE_THEME_WAV;
use crate::scene::{ProbeStep, Scene};
use crate::ui::backdrop::Backdrop;
use crate::ui::battle_hud::{self, Card};
use crate::ui::battle_sounds::{BattleSound, BattleSounds};
use crate::ui::colors::{DAMAGE_RED, HEAL_GREEN};
use crate::game::battle::check::verdict;
use crate::ui::damage_numbers::{self, NumberStyle, Popup};
use crate::ui::effect::FrameAnim;
use crate::ui::menu_sounds::{MenuSound, MenuSounds};
use crate::ui::colors::OFF_WHITE;
use crate::ui::menu::{Event, Item, ItemKind, Menu, MenuState, Nav};
use crate::ui::menu_view::{Frame, MenuStyle, MenuView};
use crate::ui::sprite::{burst_strength, death_progress, draw_shadow, draw_sprite, shake_offset, Death, Hit, Look, ShadowStyle, Sprite};
use crate::ui::text_box::{BoxStyle, TextBox};
use crate::ui::turn_strip::{self, Cell, CellKind, StripStyle};

/// Where enemies stand (their HP labels fit between the floor and the box).
const FLOOR_Y: f32 = 340.0;
/// Hit impact: frames per second and screen pixels per effect pixel.
const IMPACT_FPS: f32 = 12.0;
const IMPACT_SCALE: f32 = 3.0;
/// The menu and dialogue box: narrower than the field dialogue box, with the
/// party cards on both sides (T027).
const BOX: Rect = Rect { x: 200.0, y: 410.0, w: 400.0, h: 160.0 };
/// Width of a party card.
const CARD_W: f32 = 180.0;
/// A hit this big (share of max HP) breaks a charge.
const BREAK_SHARE: f32 = 0.25;
/// Stub numbers until the damage formula exists.
const ATTACK: i32 = 20;
const ENEMY_ATTACK: i32 = 14;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Effect {
    Damage(i32),
    Heal(i32),
}

struct Ability {
    name: &'static str,
    mp: i32,
    /// AV until it fires (0 = at once).
    charge: f32,
    effect: Effect,
}

/// Dummy Specials. Ability ids: 0..4 here, ENEMY_CHARGE for the enemies'.
const SPECIALS: [Ability; 4] = [
    Ability { name: "Ember", mp: 4, charge: 0.0, effect: Effect::Damage(30) },
    Ability { name: "Mend", mp: 6, charge: 60.0, effect: Effect::Heal(50) },
    Ability { name: "Wither", mp: 8, charge: 120.0, effect: Effect::Damage(60) },
    Ability { name: "Hollow Call", mp: 20, charge: 150.0, effect: Effect::Damage(45) },
];
const ENEMY_CHARGE: usize = 10;
/// Enemy names in capitals, like the party's.
const STAND_NAMES: [&str; 6] = ["OGRE", "TIGER", "LEONARD", "DEATH", "DRAGON", "GASHADOKURO"];
const ENEMY_CHARGE_AV: f32 = 140.0;
const ENEMY_CHARGE_DAMAGE: i32 = 40;

fn ability_name(id: usize) -> &'static str {
    SPECIALS.get(id).map_or("something", |a| a.name)
}

struct Fighter {
    name: &'static str,
    hp: i32,
    max_hp: i32,
    mp: i32,
    max_mp: i32,
}

struct Foe {
    stats: Fighter,
    sprite: Sprite,
    hit: Option<f32>,
    death: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Action {
    Attack,
    Special(usize),
}

enum Phase {
    /// A party member chooses from the menu.
    Command,
    /// Choosing whom an action hits.
    Target { action: Action, side: Side, cursor: usize },
    /// A minigame owns the box.
    Check { target: Who, check: Box<dyn Check> },
    /// A line of what happened; confirm moves on.
    Message,
    /// The battle ended.
    Over,
}

pub fn build() -> Box<dyn Scene> {
    let font = get_default_font();
    let all = presets();
    let preset = all.iter().position(|p| p.name == "Giygas").unwrap_or(0);
    let mut scene = TurnOrderScene {
        font: font.clone(),
        backdrop: Backdrop::new(all[preset].params.clone()),
        // Tighter rows than the default so all five commands fit the box.
        // Tighter rows so all five commands fit; borders twice as thick (T029).
        view: MenuView::new(font, MenuStyle { font_size: 22, row_gap: 1.0, padding: 6.0, border_width: 4.0, bold: true, ..MenuStyle::default() }, Frame::Fixed(BOX)),
        menu: Menu::list("", Vec::new()),
        state: MenuState::unclosable(),
        party: Vec::new(),
        party_hit: Vec::new(),
        foes: Vec::new(),
        timeline: Timeline::default(),
        now: None,
        phase: Phase::Message,
        text: text_box(""),
        strip: StripStyle::default(),
        strip_len: 8,
        show_av: false,
        force_charge: false,
        force_miss: false,
        rng: 1,
        mismatches: Vec::new(),
        falls: Vec::new(),
        overlaps: Vec::new(),
        music: TempoMusic::new(BATTLE_THEME_WAV, 0.5),
        blips: MenuSounds::new(),
        sounds: BattleSounds::new(),
        impact: FrameAnim::from_png(IMPACTS[HIT_IMPACT], IMPACT_FRAME_W),
        impact_index: HIT_IMPACT,
        popups: Vec::new(),
        number: NumberStyle::default(),
        hit: Hit::default(),
        death: Death::default(),
        shadow: ShadowStyle::default(),
    };
    scene.restart();
    let hp: Vec<(i32, i32)> = scene.party.iter().map(|f| (f.hp, f.max_hp)).collect();
    scene.music.set_target(music_speed(&hp));
    scene.music.play();
    Box::new(scene)
}

fn text_box(line: &str) -> TextBox {
    let mut t = TextBox::new(BOX, BoxStyle { font_size: 28, border_width: 4.0, bold: true, ..BoxStyle::new(get_default_font()) }, line);
    t.show_all();
    t
}

struct TurnOrderScene {
    font: Font,
    backdrop: Backdrop,
    view: MenuView,
    menu: Menu,
    state: MenuState,
    party: Vec<Fighter>,
    /// Seconds since each party member was last hit (card shake).
    party_hit: Vec<Option<f32>>,
    foes: Vec<Foe>,
    timeline: Timeline,
    /// The turn being taken.
    now: Option<Turn>,
    phase: Phase,
    text: TextBox,
    strip: StripStyle,
    strip_len: usize,
    show_av: bool,
    /// The next enemy to act starts a charge (debug / probe).
    force_charge: bool,
    /// The next enemy attack misses (debug / probe).
    force_miss: bool,
    rng: u32,
    /// Turns that came up differently from the forecast (should stay empty).
    mismatches: Vec<String>,
    /// Fighters brought to 0 HP whose fall is told (and played) after the
    /// current message (T034).
    falls: Vec<Who>,
    /// A death that started while that enemy's hit was still playing (should stay empty).
    overlaps: Vec<String>,
    /// Battle theme, looping; faster as the party loses HP (stops when dropped).
    music: TempoMusic,
    blips: MenuSounds,
    sounds: BattleSounds,
    /// Impact effect drawn over an enemy when it is hit (one opaque color).
    impact: FrameAnim,
    impact_index: usize,
    /// Damage (red) and healing (green) numbers on screen.
    popups: Vec<Popup>,
    number: NumberStyle,
    hit: Hit,
    death: Death,
    shadow: ShadowStyle,
}

impl TurnOrderScene {
    fn restart(&mut self) {
        let f = |name, hp, max_hp, mp, max_mp| Fighter { name, hp, max_hp, mp, max_mp };
        // Dummy party: names and numbers are placeholders.
        self.party = vec![f("KAI", 120, 150, 18, 30), f("MIO", 80, 90, 30, 30), f("ROU", 40, 110, 6, 10), f("ESE", 99, 99, 12, 30)];
        let party_speeds = [12.0, 10.0, 8.0, 14.0];
        self.party_hit = vec![None; self.party.len()];
        let foes = [(0, 120, 9.0), (1, 90, 11.0), (3, 150, 7.0)];
        let look = Look::default();
        self.foes = foes
            .iter()
            .map(|&(art, hp, _)| Foe {
                stats: Fighter { name: STAND_NAMES[art], hp, max_hp: hp, mp: 0, max_mp: 0 },
                sprite: Sprite::from_png(STAND_INS[art].png, &look).expect("stand-in PNG"),
                hit: None,
                death: None,
            })
            .collect();
        let mut fighters: Vec<(Who, f32)> = party_speeds.iter().enumerate().map(|(i, &s)| (Who::party(i), s)).collect();
        fighters.extend(foes.iter().enumerate().map(|(i, &(_, _, s))| (Who::enemy(i), s)));
        self.timeline = Timeline::new(&fighters);
        self.rng = 1;
        self.mismatches.clear();
        self.falls.clear();
        self.overlaps.clear();
        self.popups.clear();
        self.advance();
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng % 10000) as f32 / 10000.0
    }

    fn stats(&self, who: Who) -> &Fighter {
        match who.side {
            Side::Party => &self.party[who.slot],
            Side::Enemy => &self.foes[who.slot].stats,
        }
    }

    fn stats_mut(&mut self, who: Who) -> &mut Fighter {
        match who.side {
            Side::Party => &mut self.party[who.slot],
            Side::Enemy => &mut self.foes[who.slot].stats,
        }
    }

    fn name(&self, who: Who) -> &'static str {
        self.stats(who).name
    }

    fn alive(&self, who: Who) -> bool {
        self.timeline.unit(who).is_some_and(|u| u.alive)
    }

    fn living(&self, side: Side) -> Vec<Who> {
        self.timeline.units.iter().filter(|u| u.alive && u.who.side == side).map(|u| u.who).collect()
    }

    fn actor(&self) -> Option<Who> {
        match self.now {
            Some(Turn::Act(w)) => Some(w),
            _ => None,
        }
    }

    fn say(&mut self, line: String) {
        dlog!("turn_order: {line}");
        self.text = text_box(&line);
        self.phase = Phase::Message;
    }

    /// Takes turns until a party member has to choose, or a message shows.
    fn advance(&mut self) {
        if self.living(Side::Enemy).is_empty() {
            self.now = None;
            self.text = text_box("The way is clear.");
            self.phase = Phase::Over;
            return;
        }
        if self.living(Side::Party).is_empty() {
            self.now = None;
            self.text = text_box("Everything goes quiet.");
            self.phase = Phase::Over;
            return;
        }
        let expected = self.timeline.forecast(1).first().map(Turn::who);
        let Some(turn) = self.timeline.next() else { return };
        if expected != Some(turn.who()) {
            self.mismatches.push(format!("forecast said {expected:?}, got {:?}", turn.who()));
        }
        self.now = Some(turn);
        match turn {
            Turn::Act(who) if who.side == Side::Party => {
                self.build_menu(who);
                self.state = MenuState::unclosable();
                self.view.update(&self.menu, &self.state);
                self.phase = Phase::Command;
            }
            Turn::Act(who) => self.enemy_turn(who),
            Turn::Fire(who, c) => self.fire(who, c),
        }
    }

    fn build_menu(&mut self, who: Who) {
        let f = &self.party[who.slot];
        let specials = SPECIALS
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let marks = if a.charge <= 0.0 { "" } else if a.charge <= 60.0 { " *" } else if a.charge <= 120.0 { " **" } else { " ***" };
                let item = Item::leaf_id(&format!("{:<12}{:>2} MP{marks}", a.name, a.mp), &format!("sp{i}"));
                if a.mp > f.mp { item.disabled() } else { item }
            })
            .collect();
        let mut special = Menu::list(&format!("Special   MP {}/{}", f.mp, f.max_mp), specials);
        special.title = format!("Special   MP {}/{}", f.mp, f.max_mp);
        self.menu = Menu::list(
            f.name,
            vec![
                Item::leaf_id("Attack", "attack"),
                Item { label: "Special".to_owned(), enabled: true, kind: ItemKind::Branch(special) },
                Item::leaf_id("Defend", "defend"),
                Item::leaf_id("Evade", "evade"),
                Item::leaf_id("Item", "item"),
            ],
        );
    }

    /// The id of the highlighted menu item.
    fn hovered(&self) -> Option<String> {
        let item = self.state.current(&self.menu).items.get(self.state.cursor)?;
        match &item.kind {
            ItemKind::Leaf(id) => Some(id.clone()),
            ItemKind::Branch(_) => Some("special".to_owned()),
        }
    }

    /// The plan the highlighted (or chosen) action would set, for the ghost.
    fn preview_plan(&self) -> Option<Plan> {
        let action = match &self.phase {
            Phase::Command => match self.hovered()?.as_str() {
                "defend" => return Some(Plan::Defend),
                "evade" => return Some(Plan::Evade),
                id => match id.strip_prefix("sp").and_then(|n| n.parse::<usize>().ok()) {
                    Some(i) => Action::Special(i),
                    None => Action::Attack,
                },
            },
            Phase::Target { action, .. } => *action,
            // Attacking: the actor's next wait is a normal one.
            Phase::Check { .. } => Action::Attack,
            _ => return None,
        };
        Some(match action {
            Action::Special(i) if SPECIALS[i].charge > 0.0 => {
                Plan::Charge(Charge { ability: i, target: self.actor()?, av: SPECIALS[i].charge })
            }
            _ => Plan::Normal,
        })
    }

    fn hovered_special(&self) -> Option<usize> {
        match &self.phase {
            Phase::Command => self.hovered()?.strip_prefix("sp")?.parse().ok(),
            Phase::Target { action: Action::Special(i), .. } => Some(*i),
            _ => None,
        }
    }

    fn target(&self) -> Option<Who> {
        match &self.phase {
            Phase::Target { side, cursor, .. } => self.living(*side).get(*cursor).copied(),
            _ => None,
        }
    }

    // ---- what actions do ----

    fn choose(&mut self, id: &str) {
        let Some(actor) = self.actor() else { return };
        match id {
            "attack" => self.start_target(Action::Attack, Side::Enemy),
            "defend" => {
                self.timeline.finish(actor, Plan::Defend);
                self.say(format!("{} braces.", self.name(actor)));
            }
            "evade" => {
                self.timeline.finish(actor, Plan::Evade);
                self.say(format!("{} gets light on their feet.", self.name(actor)));
            }
            "item" => {
                self.timeline.finish(actor, Plan::Normal);
                self.say(format!("{} finds nothing in the bag.", self.name(actor)));
            }
            sp => {
                if let Some(i) = sp.strip_prefix("sp").and_then(|n| n.parse::<usize>().ok()) {
                    let side = if matches!(SPECIALS[i].effect, Effect::Heal(_)) { Side::Party } else { Side::Enemy };
                    self.start_target(Action::Special(i), side);
                }
            }
        }
    }

    fn start_target(&mut self, action: Action, side: Side) {
        // Healing starts on the actor; attacks on the first living enemy.
        let cursor = match (side, self.actor()) {
            (Side::Party, Some(a)) => self.living(side).iter().position(|w| *w == a).unwrap_or(0),
            _ => 0,
        };
        self.phase = Phase::Target { action, side, cursor };
    }

    fn confirm_target(&mut self) {
        let (Phase::Target { action, .. }, Some(target), Some(actor)) = (&self.phase, self.target(), self.actor()) else { return };
        match *action {
            Action::Attack => self.phase = Phase::Check { target, check: check::start(CheckKind::AttackTiming) },
            Action::Special(i) => {
                let a = &SPECIALS[i];
                self.party[actor.slot].mp -= a.mp;
                if a.charge > 0.0 {
                    self.timeline.finish(actor, Plan::Charge(Charge { ability: i, target, av: a.charge }));
                    self.say(format!("{} begins {}.", self.name(actor), a.name));
                } else {
                    self.timeline.finish(actor, Plan::Normal);
                    let line = self.apply(actor, target, a.effect, a.name);
                    self.say(line);
                }
            }
        }
    }

    fn finish_check(&mut self, target: Who, result: f32) {
        let Some(actor) = self.actor() else { return };
        self.timeline.finish(actor, Plan::Normal);
        // The timing bar's multiplier: 0 misses, 0.5–1 hits, 2 is critical.
        dlog!("turn_order: attack timing {result:.2} ({})", verdict(result));
        if result <= 0.0 {
            self.miss(target);
            self.say(format!("{}'s attack misses {}.", self.name(actor), self.name(target)));
            return;
        }
        let amount = (ATTACK as f32 * result).round() as i32;
        let line = self.apply(actor, target, Effect::Damage(amount), "an attack");
        self.say(if result >= 2.0 { format!("Critical! {line}") } else { line });
    }

    /// Applies an effect; returns the line describing it.
    fn apply(&mut self, from: Who, to: Who, effect: Effect, what: &str) -> String {
        let (from_name, to_name) = (self.name(from), self.name(to));
        match effect {
            Effect::Heal(n) => {
                let f = self.stats_mut(to);
                let before = f.hp;
                f.hp = (f.hp + n).min(f.max_hp);
                let healed = f.hp - before;
                self.pop(to, healed, HEAL_GREEN);
                format!("{from_name}'s {what} mends {to_name} ({healed} HP).")
            }
            Effect::Damage(n) => {
                let defending = self.timeline.unit(to).is_some_and(|u| u.defending);
                let n = if defending { n / 2 } else { n };
                let f = self.stats_mut(to);
                f.hp = (f.hp - n).max(0);
                let (hp, max) = (f.hp, f.max_hp);
                match to.side {
                    Side::Enemy => self.foes[to.slot].hit = Some(0.0),
                    Side::Party => self.party_hit[to.slot] = Some(0.0),
                }
                self.sounds.play(BattleSound::Hit);
                self.pop(to, n, DAMAGE_RED);
                let mut line = format!("{from_name}'s {what} hits {to_name} for {n}.");
                if hp == 0 {
                    // Out of the turn order now; the fall is its own message
                    // after this one, once the hit has played (T034).
                    self.timeline.kill(to);
                    self.falls.push(to);
                } else if n as f32 >= BREAK_SHARE * max as f32 && self.timeline.interrupt(to) {
                    line += " The charge breaks.";
                }
                line
            }
        }
    }

    /// "MISS" over `who`, in the plain off-white.
    fn miss(&mut self, who: Who) {
        self.pop_text(who, "MISS".into(), OFF_WHITE);
    }

    /// Shows `value` over `who`: an enemy's middle (40 px higher), or a
    /// party card's name line.
    fn pop(&mut self, who: Who, value: i32, color: Color) {
        self.pop_text(who, value.to_string(), color);
    }

    fn pop_text(&mut self, who: Who, text: String, color: Color) {
        let at = match who.side {
            Side::Enemy => {
                let f = &self.foes[who.slot];
                vec2(self.feet()[who.slot], FLOOR_Y - f.sprite.screen_size().y / 2.0 - 40.0)
            }
            Side::Party => {
                let r = battle_hud::side_card_rects(self.party.len(), BOX, CARD_W)[who.slot];
                vec2(r.x + r.w / 2.0, r.y + 28.0)
            }
        };
        self.popups.push(Popup { text, at, color, t: 0.0 });
    }

    /// "X falls." with the dust sound and, for an enemy, the death dissolve.
    fn fall(&mut self, who: Who) {
        if who.side == Side::Enemy {
            let foe = &mut self.foes[who.slot];
            if foe.hit.is_some_and(|t| t < self.hit.duration) {
                self.overlaps.push(format!("{} began dying mid-hit", foe.stats.name));
            }
            foe.death = Some(0.0);
        }
        self.sounds.play(BattleSound::Dust);
        self.say(format!("{} falls.", self.name(who)));
    }

    /// A hit or death animation is still playing.
    fn busy(&self) -> bool {
        let playing = |t: &Option<f32>, d: f32| t.is_some_and(|t| t < d);
        self.foes.iter().any(|f| playing(&f.hit, self.hit.duration) || playing(&f.death, self.death.duration))
            || self.party_hit.iter().any(|t| playing(t, self.hit.duration))
    }

    /// Probe only: jumps every playing animation to its end.
    fn settle(&mut self) {
        let (hit, death) = (self.hit.duration, self.death.duration);
        for f in &mut self.foes {
            f.hit = f.hit.map(|t| t.max(hit));
            if let Some(t) = f.death.as_mut() {
                *t = t.max(death);
                f.sprite.set_dissolve(1.0);
            }
        }
        for t in self.party_hit.iter_mut().flatten() {
            *t = t.max(hit);
        }
    }

    fn enemy_turn(&mut self, who: Who) {
        let party = self.living(Side::Party);
        let target = party[(self.rand() * party.len() as f32) as usize % party.len()];
        if self.force_charge || self.rand() < 0.2 {
            self.force_charge = false;
            self.timeline.finish(who, Plan::Charge(Charge { ability: ENEMY_CHARGE, target, av: ENEMY_CHARGE_AV }));
            self.say(format!("{} begins to gather itself.", self.name(who)));
            return;
        }
        self.timeline.finish(who, Plan::Normal);
        // Hit chance compares speeds (Evade doubles the target's): game::battle::hit.
        let speed = |w: Who, t: &Timeline| t.unit(w).map_or(1.0, |u| if u.evading { u.speed * 2.0 } else { u.speed });
        let chance = hit_chance(speed(who, &self.timeline), speed(target, &self.timeline));
        let roll = if self.force_miss { 1.0 } else { self.rand() };
        self.force_miss = false;
        dlog!("turn_order: {} → {} hit chance {chance:.2}, roll {roll:.2}", self.name(who), self.name(target));
        if !lands(roll, chance) {
            self.miss(target);
            self.say(format!("{} lunges at {} and misses.", self.name(who), self.name(target)));
        } else {
            let line = self.apply(who, target, Effect::Damage(ENEMY_ATTACK), "lunge");
            self.say(line);
        }
    }

    fn fire(&mut self, who: Who, c: Charge) {
        self.timeline.finish_fire(who);
        // A fallen target is replaced by the first living one on its side.
        let target = if self.alive(c.target) { Some(c.target) } else { self.living(c.target.side).first().copied() };
        let Some(target) = target else {
            self.say(format!("{}'s {} finds no one.", self.name(who), ability_name(c.ability)));
            return;
        };
        let (effect, name) = if c.ability == ENEMY_CHARGE {
            (Effect::Damage(ENEMY_CHARGE_DAMAGE), "gathered blow")
        } else {
            (SPECIALS[c.ability].effect, SPECIALS[c.ability].name)
        };
        let line = self.apply(who, target, effect, name);
        self.say(line);
    }

    fn interrupt_all(&mut self) {
        let charging: Vec<Who> = self.timeline.units.iter().filter(|u| u.charge.is_some()).map(|u| u.who).collect();
        for w in charging {
            self.timeline.interrupt(w);
            dlog!("turn_order: interrupted {}", self.name(w));
        }
    }

    fn press(&mut self, nav: Nav) {
        match &self.phase {
            Phase::Command => {
                let event = self.state.press(&self.menu, nav);
                match &event {
                    Event::Moved => self.blips.play(MenuSound::Move),
                    Event::Opened | Event::Chose(_) => self.blips.play(MenuSound::Confirm),
                    Event::Back | Event::Closed => self.blips.play(MenuSound::Back),
                    Event::Blocked => self.blips.play(MenuSound::Error),
                    Event::Nothing => {}
                }
                match event {
                    Event::Chose(id) => self.choose(&id),
                    _ => self.view.update(&self.menu, &self.state),
                }
            }
            Phase::Target { side, .. } => {
                let n = self.living(*side).len().max(1);
                self.blips.play(match nav {
                    Nav::Confirm => MenuSound::Confirm,
                    Nav::Back => MenuSound::Back,
                    _ => MenuSound::Move,
                });
                let Phase::Target { cursor, .. } = &mut self.phase else { return };
                match nav {
                    Nav::Left | Nav::Up => *cursor = (*cursor + n - 1) % n,
                    Nav::Right | Nav::Down => *cursor = (*cursor + 1) % n,
                    Nav::Back => self.phase = Phase::Command,
                    Nav::Confirm => self.confirm_target(),
                }
            }
            Phase::Check { .. } => {}
            Phase::Message => {
                // Wait for the hit or death on screen to finish (T034).
                if nav == Nav::Confirm && !self.busy() {
                    self.blips.play(MenuSound::Confirm);
                    if self.falls.is_empty() {
                        self.advance();
                    } else {
                        let who = self.falls.remove(0);
                        self.fall(who);
                    }
                }
            }
            Phase::Over => {
                if nav == Nav::Confirm {
                    self.restart();
                }
            }
        }
    }

    // ---- what's on screen ----

    fn feet(&self) -> Vec<f32> {
        let widths: Vec<f32> = self.foes.iter().map(|f| f.sprite.screen_size().x).collect();
        line_up(&widths)
    }

    /// The strip: NOW, then the forecast (with the highlighted action applied).
    fn cells(&self) -> Vec<Cell> {
        let n = self.strip_len.saturating_sub(1);
        let (actor, plan) = (self.actor(), self.preview_plan());
        let forecast = match (actor, plan) {
            (Some(a), Some(p)) => self.timeline.forecast_if(a, p, n),
            _ => self.timeline.forecast(n),
        };
        let target = self.target();
        let cell = |turn: Turn, now: bool| {
            let who = turn.who();
            Cell {
                label: self.name(who).to_owned(),
                kind: if who.side == Side::Party { CellKind::Party } else { CellKind::Enemy },
                charge: matches!(turn, Turn::Fire(..)),
                ghost: false,
                now,
                marked: target == Some(who),
            }
        };
        let mut cells: Vec<Cell> = self.now.iter().map(|&t| cell(t, true)).collect();
        let mut ghosted = false;
        for t in forecast {
            let mut c = cell(t, false);
            if plan.is_some() && !ghosted && Some(t.who()) == actor {
                c.ghost = true;
                ghosted = true;
            }
            cells.push(c);
        }
        cells
    }

    fn cards(&self) -> Vec<Card> {
        let actor = self.actor();
        let target = self.target();
        let special = self.hovered_special();
        self.party
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let who = Who::party(i);
                let mut card = Card {
                    name: f.name.to_owned(),
                    hp: f.hp,
                    max_hp: f.max_hp,
                    mp: f.mp,
                    max_mp: f.max_mp,
                    active: actor == Some(who),
                    shake: shake_offset(&self.hit, self.party_hit[i].unwrap_or(f32::MAX)),
                    targeted: target == Some(who),
                    ..Card::default()
                };
                if let (Some(s), true) = (special, card.active) {
                    if SPECIALS[s].mp <= f.mp {
                        card.mp_to = Some(f.mp - SPECIALS[s].mp);
                    }
                }
                if let (Some(s), true) = (special, card.targeted) {
                    if let Effect::Heal(n) = SPECIALS[s].effect {
                        card.hp_to = Some((f.hp + n).min(f.max_hp));
                    }
                }
                card
            })
            .collect()
    }

    fn label_top(&self) -> f32 {
        FLOOR_Y + 6.0
    }
}

impl Scene for TurnOrderScene {
    fn update(&mut self, dt: f32, input: &Input) {
        self.backdrop.update(dt);
        let hp: Vec<(i32, i32)> = self.party.iter().map(|f| (f.hp, f.max_hp)).collect();
        self.music.set_target(music_speed(&hp));
        self.music.update(dt);
        damage_numbers::update_popups(&mut self.popups, dt, &self.number);
        let death = self.death.clone();
        for t in self.party_hit.iter_mut().flatten() {
            *t += dt;
        }
        for f in &mut self.foes {
            if let Some(t) = f.hit.as_mut() {
                *t += dt;
            }
            if let Some(t) = f.death.as_mut() {
                *t += dt;
                f.sprite.set_dissolve(death_progress(&death, *t));
            }
        }
        if let Phase::Check { target, check } = &mut self.phase {
            check.update(dt, input);
            if let Some(r) = check.result() {
                let target = *target;
                self.blips.play(MenuSound::Confirm);
                self.finish_check(target, r);
            }
            return;
        }
        if is_key_pressed(KeyCode::R) && is_key_down(KeyCode::LeftShift) {
            self.restart();
        }
        if let Some(nav) = Nav::from_input(input) {
            self.press(nav);
        }
    }

    fn draw(&self) {
        self.backdrop.draw(Rect::new(0.0, 0.0, SIZE.x, SIZE.y));
        let feet = self.feet();
        let target = self.target();
        for (i, f) in self.foes.iter().enumerate() {
            if f.death.is_some_and(|t| t >= self.death.duration) {
                continue;
            }
            let at = vec2(feet[i], FLOOR_Y);
            // Hit: the fast shake plus a warp burst; death: warp while dissolving (enemy_fx).
            let hit_t = f.hit.unwrap_or(f32::MAX);
            let dx = shake_offset(&self.hit, hit_t);
            let fade = f.death.map_or(1.0, |t| 1.0 - death_progress(&self.death, t));
            let warp = match f.death {
                Some(t) => Some((self.death.warp.distortion, self.death.warp.wave(t, death_progress(&self.death, t), f.sprite.pixel()))),
                None if burst_strength(&self.hit, hit_t) > 0.0 => {
                    Some((self.hit.burst.distortion, self.hit.burst.wave(hit_t, burst_strength(&self.hit, hit_t), f.sprite.pixel())))
                }
                None => None,
            };
            draw_shadow(&f.sprite, at + vec2(dx, 0.0), &self.shadow, fade);
            draw_sprite(&f.sprite, at, dx, warp);
            if f.death.is_none() {
                let center = at - vec2(0.0, f.sprite.screen_size().y / 2.0);
                self.impact.draw_at(hit_t, IMPACT_FPS, center, IMPACT_SCALE, OFF_WHITE);
            }
            if f.death.is_none() {
                let emph = target == Some(Who::enemy(i));
                battle_hud::draw_enemy_hp(feet[i], self.label_top(), f.stats.hp, f.stats.max_hp, emph, &self.font);
                if emph {
                    let top = FLOOR_Y - f.sprite.screen_size().y - 10.0;
                    draw_triangle(vec2(feet[i] - 8.0, top - 10.0), vec2(feet[i] + 8.0, top - 10.0), vec2(feet[i], top), OFF_WHITE);
                }
            }
        }
        battle_hud::draw_cards(&self.cards(), &battle_hud::side_card_rects(self.party.len(), BOX, CARD_W), &self.font);
        let cells = self.cells();
        turn_strip::draw(&cells, &self.strip, &self.font);
        damage_numbers::draw_popups(&self.popups, &self.number, &self.font);
        if self.show_av {
            let units: Vec<String> = self.timeline.units.iter().map(|u| format!("{} {:.0}", self.name(u.who), u.charge.map_or(u.av, |c| c.av))).collect();
            draw_text(&units.join("  "), 8.0, turn_strip::bottom(&self.strip) + 14.0, 16.0, YELLOW);
        }
        match &self.phase {
            Phase::Command => self.view.draw(&self.menu, &self.state),
            Phase::Target { .. } => {
                // The menu stays as it is; the ▼ arrow and the emphasized HP
                // label show the target (T032).
                self.view.draw(&self.menu, &self.state);
            }
            Phase::Check { check, .. } => check.draw(BOX, &self.font),
            Phase::Message | Phase::Over => self.text.draw(),
        }
        // Developer text (not game text).
        draw_rectangle(0.0, SIZE.y - 22.0, SIZE.x, 22.0, Color::new(0.0, 0.0, 0.0, 0.7));
        draw_text("arrows/confirm/back  Shift+R restart  (debug window: speeds, AV numbers, interrupt)", 8.0, SIZE.y - 6.0, 16.0, YELLOW);
    }

    fn draw_guides(&self) {
        draw_line(0.0, FLOOR_Y, SIZE.x, FLOOR_Y, 1.0, GREEN);
        for r in battle_hud::side_card_rects(self.party.len(), BOX, CARD_W) {
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, SKYBLUE);
        }
        draw_line(0.0, turn_strip::bottom(&self.strip), SIZE.x, turn_strip::bottom(&self.strip), 1.0, SKYBLUE);
    }

    fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let n = self.cells().len();
        if turn_strip::width(n, &self.strip) > SIZE.x {
            problems.push(format!("the strip ({n} cells) is wider than the screen"));
        }
        problems.extend(self.mismatches.iter().cloned());
        problems.extend(self.overlaps.iter().cloned());
        let forecast = self.timeline.forecast(self.strip_len);
        for u in self.timeline.units.iter().filter(|u| u.charge.is_some()) {
            let fire = forecast.iter().position(|t| matches!(t, Turn::Fire(w, _) if *w == u.who));
            let act = forecast.iter().position(|t| *t == Turn::Act(u.who));
            if let (Some(a), f) = (act, fire) {
                if f.is_none_or(|f| a < f) {
                    problems.push(format!("{} is charging but has a turn before its marker", self.name(u.who)));
                }
            }
        }
        for u in &self.timeline.units {
            if u.av < 0.0 || u.charge.is_some_and(|c| c.av < 0.0) {
                problems.push(format!("{} has negative AV", self.name(u.who)));
            }
        }
        for f in self.party.iter().chain(self.foes.iter().map(|f| &f.stats)) {
            if !(0..=f.max_hp).contains(&f.hp) || !(0..=f.max_mp).contains(&f.mp) {
                problems.push(format!("{}: HP {}/{} MP {}/{} out of range", f.name, f.hp, f.max_hp, f.mp, f.max_mp));
            }
        }
        if matches!(self.phase, Phase::Command) && self.cells().iter().all(|c| !c.ghost) {
            let actor = self.actor().map(|a| self.name(a)).unwrap_or("?");
            // Only a problem if the actor's next turn is within the strip.
            if self.timeline.forecast_if(self.actor().unwrap_or(Who::party(0)), self.preview_plan().unwrap_or(Plan::Normal), self.strip_len - 1).iter().any(|t| Some(t.who()) == self.actor()) {
                problems.push(format!("no ghost cell for {actor}'s next turn"));
            }
        }
        // Layout: strip above the sprites, labels above the cards, cards above the box.
        let strip_bottom = turn_strip::bottom(&self.strip);
        for f in &self.foes {
            let top = FLOOR_Y - f.sprite.screen_size().y - 20.0;
            if top < strip_bottom {
                problems.push(format!("{} (with its target mark) reaches into the strip ({top:.0} < {strip_bottom:.0})", f.stats.name));
            }
        }
        let label_bottom = self.label_top() + battle_hud::enemy_label_size(true).y;
        if label_bottom > BOX.y {
            problems.push(format!("enemy HP labels overlap the box ({label_bottom:.0} > {})", BOX.y));
        }
        for r in battle_hud::side_card_rects(self.party.len(), BOX, CARD_W) {
            if r.x < 0.0 || r.right() > SIZE.x || r.bottom() > SIZE.y - 22.0 {
                problems.push(format!("a party card leaves the screen ({r:?})"));
            }
        }
        problems
    }

    fn probe_command(&mut self, command: &str) {
        let (word, arg) = command.split_once(' ').unwrap_or((command, ""));
        match word {
            "hover" => {
                let items = &self.state.current(&self.menu).items;
                match items.iter().position(|i| i.label.to_lowercase().starts_with(&arg.to_lowercase())) {
                    Some(i) => {
                        self.state.cursor = i;
                        self.view.update(&self.menu, &self.state);
                    }
                    None => dlog!("turn_order: no item {arg}"),
                }
            }
            "confirm" => {
                if let Phase::Check { target, .. } = &self.phase {
                    let target = *target;
                    self.finish_check(target, 1.0);
                } else {
                    if matches!(self.phase, Phase::Message) {
                        self.settle();
                    }
                    self.press(Nav::Confirm);
                }
            }
            "back" => self.press(Nav::Back),
            "target" => {
                if let Phase::Target { cursor, .. } = &mut self.phase {
                    *cursor = arg.parse().unwrap_or(0);
                }
            }
            "until-party" => {
                for _ in 0..50 {
                    if !matches!(self.phase, Phase::Message) {
                        break;
                    }
                    self.settle();
                    self.press(Nav::Confirm);
                }
            }
            "interrupt" => self.interrupt_all(),
            "force-charge" => self.force_charge = true,
            "force-miss" => self.force_miss = true,
            "strike" => {
                if let Phase::Check { check, .. } = &mut self.phase {
                    check.probe_stop(arg.parse().unwrap_or(0.5));
                }
            }
            "weaken" => {
                for f in &mut self.foes {
                    f.stats.hp = f.stats.hp.min(5);
                }
            }
            "restart" => self.restart(),
            _ => dlog!("turn_order: unknown probe command {command}"),
        }
    }

    fn probe_script(&self) -> Vec<ProbeStep> {
        let c = ProbeStep::command;
        let cap = ProbeStep::capture;
        vec![
            ProbeStep::Wait(2),
            cap("start-attack-ghost"),
            c("hover Defend"),
            ProbeStep::Wait(1),
            cap("ghost-defend"),
            c("hover Evade"),
            ProbeStep::Wait(1),
            cap("ghost-evade"),
            c("hover Special"),
            c("confirm"),
            c("hover Wither"),
            ProbeStep::Wait(1),
            cap("special-list-wither"),
            c("confirm"),
            ProbeStep::Wait(1),
            cap("target-enemy-for-wither"),
            c("confirm"),
            ProbeStep::Wait(1),
            cap("charge-marker"),
            c("until-party"),
            c("hover Special"),
            c("confirm"),
            c("hover Mend"),
            c("confirm"),
            c("target 2"),
            ProbeStep::Wait(1),
            cap("target-ally-mend"),
            c("back"),
            c("back"),
            c("interrupt"),
            ProbeStep::Wait(1),
            cap("after-interrupt"),
            c("force-charge"),
            c("hover Defend"),
            c("confirm"),
            c("until-party"),
            ProbeStep::Wait(1),
            cap("enemy-charge-telegraphed"),
            c("hover Attack"),
            c("confirm"),
            c("confirm"),
            ProbeStep::Wait(25),
            cap("attack-check-sweeping"),
            c("strike 0.5"),
            ProbeStep::Wait(1),
            cap("attack-check-critical"),
            ProbeStep::Wait(32),
            ProbeStep::Wait(4),
            cap("enemy-hit-mid"),
            ProbeStep::Wait(30),
            c("force-miss"),
            c("until-party"),
            ProbeStep::Wait(6),
            cap("enemy-missed"),
            c("weaken"),
            c("hover Attack"),
            c("confirm"),
            c("confirm"),
            c("confirm"),
            ProbeStep::Wait(12),
            cap("killing-hit-mid"),
            ProbeStep::Wait(40),
            c("confirm"),
            ProbeStep::Wait(36),
            cap("enemy-death-mid"),
        ]
    }

    fn debug_ui(&mut self, ui: &mut Ui) {
        if ui.button(None, "Restart") {
            self.restart();
        }
        ui.same_line(0.0);
        if ui.button(None, "Interrupt charges") {
            self.interrupt_all();
        }
        ui.same_line(0.0);
        if ui.button(None, "Next enemy charges") {
            self.force_charge = true;
        }
        if ui.button(None, "Next enemy attack misses") {
            self.force_miss = true;
        }
        ui.checkbox(hash!(), "AV numbers", &mut self.show_av);
        ui.label(None, "damage numbers");
        damage_numbers::style_ui(ui, &mut self.number);
        if ui.button(None, "Test numbers") {
            self.pop(Who::enemy(0), 136, DAMAGE_RED);
            self.pop(Who::party(0), 42, HEAL_GREEN);
            self.pop(Who::party(3), 7, DAMAGE_RED);
        }
        let mut pick = self.impact_index as f32;
        ui.slider(hash!(), "hit impact", 0.0..(IMPACTS.len() - 1) as f32, &mut pick);
        let pick = (pick.round() as usize).min(IMPACTS.len() - 1);
        if pick != self.impact_index {
            self.impact_index = pick;
            self.impact = FrameAnim::from_png(IMPACTS[pick], IMPACT_FRAME_W);
        }
        ui.label(None, &format!("music speed {:.2} (next seam: {:.2})", self.music.speed(), self.music.target()));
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
        let mut len = self.strip_len as f32;
        ui.slider(hash!(), "strip length", 4.0..9.0, &mut len);
        self.strip_len = len.round() as usize;
        ui.label(None, "-- speeds (wait = 10000 / speed) --");
        let names: Vec<&'static str> = self.timeline.units.iter().map(|u| self.name(u.who)).collect();
        for (i, u) in self.timeline.units.iter_mut().enumerate() {
            ui.slider(hash!("speed", i), &format!("{} speed (AV {:.0})", names[i], u.charge.map_or(u.av, |c| c.av)), 1.0..30.0, &mut u.speed);
        }
    }

    fn debug_state(&self) -> String {
        let units: Vec<String> = self
            .timeline
            .units
            .iter()
            .map(|u| {
                format!(
                    "{} spd {:.1} av {:.0} (wait {:.0}){}{}{}",
                    self.name(u.who),
                    u.speed,
                    u.av,
                    wait(u.speed),
                    u.charge.map_or(String::new(), |c| format!(" CHARGING {} av {:.0}", ability_name(c.ability), c.av)),
                    if u.defending { " defending" } else { "" },
                    if u.evading { " evading" } else { "" }
                )
            })
            .collect();
        let forecast: Vec<String> = self.cells().iter().map(|c| format!("{}{}{}", if c.now { "NOW " } else { "" }, if c.ghost { "~" } else { "" }, c.label)).collect();
        format!("now {:?}\nstrip {forecast:?}\n{}", self.now.map(|t| self.name(t.who())), units.join("\n"))
    }
}

//! Feature scene: menu trees and inline dialogue choices.
//! Arrows move, Space/Enter/Z confirm, Backspace/X back, Tab next tree,
//! M reopen a closed menu, R reset.

use std::collections::VecDeque;

use macroquad::prelude::*;
use macroquad::ui::{hash, Ui};

use super::menu_trees::{trees, Demo, Kind, Tree};
use crate::dlog;
use crate::engine::input::Input;
use crate::engine::screen::SIZE;
use crate::scene::{ProbeStep, Scene};
use crate::ui::conversation::{ConvEvent, Conversation};
use crate::ui::menu::{Event, Menu, MenuState, Nav};
use crate::ui::menu_sounds::{MenuSound, MenuSounds};
use crate::ui::menu_view::{Frame, MenuStyle, MenuView};
use crate::ui::text_box::{BoxStyle, DIALOGUE_RECT};

/// The main menu's box: centered on the screen, fitted to its contents.
const MAIN_FRAME: Frame = Frame::Centered { center: Vec2::new(400.0, 300.0), min_width: 0.0, max_width: 360.0, max_rows: 6 };

fn frame_for(kind: Kind) -> Frame {
    match kind {
        Kind::Battle => Frame::Fixed(DIALOGUE_RECT),
        Kind::Main => MAIN_FRAME,
    }
}

pub fn build() -> Box<dyn Scene> {
    let font = get_default_font();
    let view = MenuView::new(font.clone(), MenuStyle::default(), frame_for(Kind::Battle));
    let mut scene = MenusScene {
        trees: trees(),
        selected: 0,
        state: MenuState::new(),
        view,
        kind: Kind::Battle,
        other_style: MenuStyle::default(),
        other_frame: MAIN_FRAME,
        talk: None,
        sounds: MenuSounds::new(),
        log: VecDeque::new(),
    };
    scene.select(0);
    Box::new(scene)
}

struct MenusScene {
    trees: Vec<Tree>,
    selected: usize,
    state: MenuState,
    /// Shows whichever kind of menu the selected tree is.
    view: MenuView,
    kind: Kind,
    /// The style and frame of the kind not on screen (each kind keeps its own levers).
    other_style: MenuStyle,
    other_frame: Frame,
    talk: Option<Conversation>,
    sounds: MenuSounds,
    log: VecDeque<String>,
}

impl MenusScene {
    fn tree(&self) -> &Tree {
        &self.trees[self.selected]
    }

    fn menu(&self) -> Option<&Menu> {
        match &self.tree().demo {
            Demo::Menu(m) => Some(m),
            Demo::Talk(_) => None,
        }
    }

    fn select(&mut self, index: usize) {
        self.selected = index % self.trees.len();
        self.state = MenuState::new();
        let kind = self.trees[self.selected].kind;
        if kind != self.kind {
            std::mem::swap(&mut self.view.style, &mut self.other_style);
            std::mem::swap(&mut self.view.frame, &mut self.other_frame);
            self.kind = kind;
        }
        self.talk = match &self.trees[self.selected].demo {
            Demo::Talk(nodes) => {
                let style = BoxStyle { font_size: 28, ..BoxStyle::new(self.view.font.clone()) };
                Some(Conversation::new(nodes.clone(), DIALOGUE_RECT, style, self.view.style.look.clone()))
            }
            Demo::Menu(_) => None,
        };
        self.refresh_view();
        self.note(format!("tree: {}", self.tree().name));
    }

    fn refresh_view(&mut self) {
        if let Demo::Menu(m) = &self.trees[self.selected].demo {
            self.view.update(m, &self.state);
        }
    }

    fn note(&mut self, text: String) {
        dlog!("menus: {text}");
        self.log.push_front(text);
        self.log.truncate(10);
    }

    fn handle(&mut self, input: &Input) {
        let Some(nav) = Nav::from_input(input) else { return };
        if let Some(talk) = self.talk.as_mut() {
            let event = talk.press(nav);
            let sound = match event {
                ConvEvent::Moved => Some(MenuSound::Move),
                ConvEvent::Chose(_) => Some(MenuSound::Confirm),
                ConvEvent::Blocked => Some(MenuSound::Error),
                ConvEvent::Ended => Some(MenuSound::Back),
                _ => None,
            };
            if let Some(s) = sound {
                self.sounds.play(s);
            }
            if event != ConvEvent::Nothing {
                self.note(format!("{event:?} -> node {:?}", self.talk.as_ref().and_then(Conversation::current)));
            }
            return;
        }
        let Demo::Menu(root) = &self.trees[self.selected].demo else { return };
        let event = self.state.press(root, nav);
        self.view.update(root, &self.state);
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
        if event != Event::Nothing && event != Event::Moved {
            self.note(format!("{event:?}"));
        }
    }

    fn reopen(&mut self) {
        if let Some(talk) = self.talk.as_mut() {
            talk.go(0);
        } else {
            self.state.reopen();
        }
        self.refresh_view();
    }
}

impl Scene for MenusScene {
    fn update(&mut self, dt: f32, input: &Input) {
        if is_key_pressed(KeyCode::Tab) {
            self.select(self.selected + 1);
        }
        if is_key_pressed(KeyCode::M) {
            self.reopen();
        }
        if is_key_pressed(KeyCode::R) {
            let i = self.selected;
            self.select(i);
        }
        self.handle(input);
        if let Some(talk) = self.talk.as_mut() {
            talk.look = self.view.style.look.clone();
            talk.update(dt);
        } else {
            self.refresh_view();
        }
    }

    fn draw(&self) {
        // Neutral backdrop: a dim checker so box edges are easy to judge.
        for y in 0..15 {
            for x in 0..20 {
                let c = if (x + y) % 2 == 0 { 0.13 } else { 0.16 };
                draw_rectangle(x as f32 * 40.0, y as f32 * 40.0, 40.0, 40.0, Color::new(c, c, c + 0.03, 1.0));
            }
        }
        if let Some(talk) = &self.talk {
            talk.draw();
            if talk.is_finished() {
                draw_text("(conversation over: M restarts)", 280.0, 300.0, 20.0, GRAY);
            }
        } else if let Some(m) = self.menu() {
            self.view.draw(m, &self.state);
            if !self.state.open {
                draw_text("(menu closed: M reopens)", 300.0, 300.0, 20.0, GRAY);
            }
        }
        // Developer text (not game text): help bar and event log.
        draw_rectangle(0.0, 0.0, SIZE.x, 22.0, Color::new(0.0, 0.0, 0.0, 0.7));
        let bar = format!(
            "{} {}   arrows  Z/Space ok  X/Bksp back  Tab tree  M reopen  R reset",
            self.selected + 1,
            self.tree().name
        );
        draw_text(&bar, 8.0, 16.0, 16.0, YELLOW);
        for (i, line) in self.log.iter().enumerate() {
            let a = 1.0 - i as f32 * 0.08;
            draw_text(line, 560.0, 44.0 + i as f32 * 16.0, 14.0, Color::new(0.7, 0.9, 0.7, a));
        }
    }

    fn draw_guides(&self) {
        if let Some(talk) = &self.talk {
            talk.draw_guides();
        } else if let Some(m) = self.menu() {
            self.view.draw_guides(m, &self.state);
        }
    }

    fn check(&self) -> Vec<String> {
        if let Some(talk) = &self.talk {
            talk.check()
        } else if let Some(m) = self.menu() {
            self.view.check(m, &self.state)
        } else {
            Vec::new()
        }
    }

    fn probe_command(&mut self, command: &str) {
        match command.split_once(' ') {
            Some(("tree", name)) => match self.trees.iter().position(|t| t.name == name) {
                Some(i) => self.select(i),
                None => dlog!("menus: no tree {name}"),
            },
            Some(("key", name)) => match Input::named(name) {
                Some(input) => self.handle(&input),
                None => dlog!("menus: no key {name}"),
            },
            _ if command == "reopen" => self.reopen(),
            _ => dlog!("menus: unknown probe command {command}"),
        }
    }

    fn probe_script(&self) -> Vec<ProbeStep> {
        let mut s = Vec::new();
        let keys = |s: &mut Vec<ProbeStep>, keys: &[&str]| {
            for k in keys {
                s.push(ProbeStep::command(format!("key {k}")));
            }
            s.push(ProbeStep::Wait(1));
        };
        for t in &self.trees {
            if matches!(t.demo, Demo::Menu(_)) {
                let slug: String = t.name.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
                s.push(ProbeStep::command(format!("tree {}", t.name)));
                s.push(ProbeStep::Wait(1));
                s.push(ProbeStep::capture(format!("{slug}-root")));
            }
        }
        // Main menu: resizes per level; Settings > Volume grid; Collected scrolls.
        s.push(ProbeStep::command("tree Main menu"));
        keys(&mut s, &["down", "down", "confirm"]);
        s.push(ProbeStep::capture("main-settings"));
        keys(&mut s, &["down", "confirm"]);
        s.push(ProbeStep::capture("main-volume"));
        keys(&mut s, &["back", "back", "down", "confirm", "up"]);
        s.push(ProbeStep::capture("main-collected"));
        // Commands > Carry > Lantern > Use on (breadcrumb, 4 levels).
        s.push(ProbeStep::command("tree Commands"));
        keys(&mut s, &["down", "confirm", "confirm", "confirm"]);
        s.push(ProbeStep::capture("commands-depth4"));
        // Long list: middle, then the end.
        s.push(ProbeStep::command("tree Long list"));
        keys(&mut s, &["down"; 20]);
        s.push(ProbeStep::capture("longlist-middle"));
        keys(&mut s, &["down"; 19]);
        s.push(ProbeStep::capture("longlist-end"));
        // Ragged grid after wrapping moves: right ×3 wraps the row; down from Two skips the gap.
        s.push(ProbeStep::command("tree Ragged grid"));
        keys(&mut s, &["right", "right", "right", "right", "down", "down"]);
        s.push(ProbeStep::capture("ragged-moved"));
        // Deep: all 8 levels.
        s.push(ProbeStep::command("tree Deep"));
        keys(&mut s, &["confirm"; 7]);
        s.push(ProbeStep::capture("deep-bottom"));
        // Settings: Back at the root closes.
        s.push(ProbeStep::command("tree Settings"));
        keys(&mut s, &["back"]);
        s.push(ProbeStep::capture("settings-closed"));
        // Conversation: 3 answers, then 4 long ones (wrapped), then a disabled one.
        s.push(ProbeStep::command("tree Conversation"));
        s.push(ProbeStep::Wait(120));
        s.push(ProbeStep::capture("talk-three"));
        keys(&mut s, &["confirm"]);
        s.push(ProbeStep::Wait(120));
        keys(&mut s, &["down"]);
        s.push(ProbeStep::capture("talk-wrapped"));
        keys(&mut s, &["up", "confirm"]);
        s.push(ProbeStep::Wait(120));
        s.push(ProbeStep::capture("talk-disabled"));
        s
    }

    fn debug_ui(&mut self, ui: &mut Ui) {
        let names: Vec<&str> = self.trees.iter().map(|t| t.name).collect();
        let mut selected = self.selected;
        ui.combo_box(hash!(), "tree", &names, &mut selected);
        if selected != self.selected {
            self.select(selected);
        }
        ui.label(None, self.tree().hint);
        if ui.button(None, "Reopen (M)") {
            self.reopen();
        }
        ui.same_line(0.0);
        if ui.button(None, "Reset (R)") {
            let i = self.selected;
            self.select(i);
        }
        ui.same_line(0.0);
        if ui.button(None, "Log as code") {
            dlog!("menus: {:?} MenuStyle =\n{:#?}\nframe = {:?}", self.kind, self.view.style, self.view.frame);
        }

        ui.label(None, &format!("box: {:?}", self.kind));
        if let Frame::Centered { max_width, max_rows, .. } = &mut self.view.frame {
            ui.slider(hash!(), "max width", 120.0..780.0, max_width);
            let mut rows = *max_rows as f32;
            ui.slider(hash!(), "max visible rows", 1.0..16.0, &mut rows);
            *max_rows = rows.round() as usize;
        }
        let s = &mut self.view.style;
        ui.checkbox(hash!(), "breadcrumb header", &mut s.show_header);
        ui.label(None, "-- spacing --");
        let mut size = f32::from(s.font_size);
        ui.slider(hash!(), "font size", 12.0..48.0, &mut size);
        s.font_size = size.round() as u16;
        ui.slider(hash!(), "padding", 0.0..30.0, &mut s.padding);
        ui.slider(hash!(), "row gap", 0.0..24.0, &mut s.row_gap);
        ui.slider(hash!(), "column gap", 0.0..60.0, &mut s.col_gap);
        ui.slider(hash!(), "border width", 0.0..8.0, &mut s.border_width);

        ui.label(None, "-- cursor --");
        ui.checkbox(hash!(), "arrow", &mut s.look.show_arrow);
        ui.checkbox(hash!(), "highlight bar", &mut s.look.show_bar);
        ui.slider(hash!(), "bar red", 0.0..1.0, &mut s.look.highlight.r);
        ui.slider(hash!(), "bar green", 0.0..1.0, &mut s.look.highlight.g);
        ui.slider(hash!(), "bar blue", 0.0..1.0, &mut s.look.highlight.b);

        ui.label(None, "-- sound --");
        ui.checkbox(hash!(), "blips", &mut self.sounds.enabled);
        ui.slider(hash!(), "volume", 0.0..1.0, &mut self.sounds.volume);
    }

    fn debug_state(&self) -> String {
        let nav = match &self.talk {
            Some(t) => t.debug_state(),
            None => format!(
                "path {:?}  cursor {}  open {}  memory {:?}",
                self.state.path, self.state.cursor, self.state.open, self.state.memory
            ),
        };
        format!("tree: {} ({:?} box)\n{nav}\nframe: {:?}\n{:#?}", self.tree().name, self.kind, self.view.frame, self.view.style)
    }
}

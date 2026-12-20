//! Feature scene: map generation. Walk a generated forest (Omori / Yume
//! Nikki-like, wrapping) and dungeon floors in 3/4 view with code-drawn
//! tiles; go through doors into room sub-maps, take stairwells and the
//! elevator between floors. Also an overview of the whole map and the
//! generator's stages (graph, corridors, skin).

use std::collections::HashMap;

use macroquad::prelude::*;
use macroquad::ui::{hash, Ui};

use crate::engine::input::Input;
use crate::engine::screen::{keep_opaque, SIZE};
use crate::game::world::forest::Wrap;
use crate::game::world::map::{AreaType, Kind, Map, MapId, PortalKind, Pos, Tag};
use crate::game::world::rooms::elevator_panel;
use crate::game::world::validate::{self, metrics};
use crate::game::world::world::{check_links, dungeon_seed, Params, Step, World};
use crate::scene::{ProbeStep, Scene};
use crate::ui::colors::{with_alpha, OFF_WHITE};
use crate::ui::glyphs::draw_flipped_text;
use crate::ui::map_render::{self, camera, feet_at, overview_image, DrawOptions, MapArt, WalkerSprite, CELL};
use crate::ui::map_tiles::palette;

/// Cells per second while walking.
const WALK_SPEED: f32 = 7.0;
/// Seconds to fade out / in through a portal.
const FADE_OUT: f32 = 0.15;
const FADE_IN: f32 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Walk,
    Overview,
    Stages,
}

const STAGES: [&str; 3] = ["GRAPH", "CORRIDORS / PATHS", "SKIN + PORTALS"];

pub fn build() -> Box<dyn Scene> {
    let mut s = MapgenScene {
        world: World::new(Params::default()),
        art: MapArt::new(),
        font: get_default_font(),
        view: View::Walk,
        stage: 0,
        from: (0, 0),
        t: 1.0,
        steps: 0,
        pending: None,
        fade: None,
        panel: None,
        options: DrawOptions::default(),
        minimap: true,
        overview: HashMap::new(),
        problems: Vec::new(),
        shown: None,
        time: 0.0,
        draft: None,
    };
    s.arrived();
    Box::new(s)
}

struct MapgenScene {
    world: World,
    art: MapArt,
    font: Font,
    view: View,
    stage: usize,
    /// The cell the walker is leaving, and how far along the step it is (1 = there).
    from: Pos,
    t: f32,
    /// Steps taken: with `t`, which walk frame shows.
    steps: u32,
    /// A portal stepped onto: go through once the step is shown.
    pending: Option<crate::game::world::map::Portal>,
    /// Fade through a portal: seconds in, and whether it's the fade-in half.
    fade: Option<(f32, bool)>,
    /// Elevator panel open: the floor under the cursor.
    panel: Option<i32>,
    options: DrawOptions,
    minimap: bool,
    overview: HashMap<MapId, Texture2D>,
    /// Broken generator rules for the current map (computed on arrival).
    problems: Vec<String>,
    /// The map the cached problems belong to.
    shown: Option<MapId>,
    time: f32,
    /// Generator settings being edited in the debug window, not applied yet.
    draft: Option<Params>,
}

impl MapgenScene {
    fn map(&self) -> &Map {
        self.world.map()
    }

    /// After arriving anywhere: reset the step, cache the overview and the rule check.
    fn arrived(&mut self) {
        self.from = self.world.pos;
        self.t = 1.0;
        let id = self.world.here.clone();
        if self.shown.as_ref() != Some(&id) {
            let map = self.world.map().clone();
            let mut problems = validate::check(&map);
            let mut cache = HashMap::new();
            problems.extend(check_links(&map, &self.world.params, &mut cache));
            self.problems = problems;
            self.shown = Some(id.clone());
        }
        if !self.overview.contains_key(&id) {
            let t = Texture2D::from_image(&overview_image(self.world.map()));
            t.set_filter(FilterMode::Nearest);
            self.overview.insert(id, t);
        }
    }

    fn regenerate(&mut self, params: Params) {
        let in_dungeon = !matches!(self.world.here, MapId::Forest { .. });
        self.world = World::new(params);
        self.overview.clear();
        self.shown = None;
        if in_dungeon {
            let id = MapId::Floor { seed: dungeon_seed(self.world.params.seed), floor: 0 };
            self.world.teleport(&id);
        }
        self.panel = None;
        self.pending = None;
        self.fade = None;
        self.arrived();
    }

    /// Goes through `portal` right away (no walking, no fade).
    fn jump(&mut self, portal: &crate::game::world::map::Portal) {
        self.world.go_through(portal);
        self.arrived();
    }

    /// The walker's cell position, fractional while stepping.
    fn cell_pos(&self) -> Vec2 {
        let a = vec2(self.from.0 as f32, self.from.1 as f32);
        let b = vec2(self.world.pos.0 as f32, self.world.pos.1 as f32);
        a.lerp(b, self.t.clamp(0.0, 1.0))
    }

    /// The walker's feet in map pixels (unwrapped): mid-tile (T041).
    fn feet(&self) -> Vec2 {
        feet_at(self.cell_pos())
    }

    fn cam(&self) -> Vec2 {
        let focus = self.feet() - vec2(0.0, CELL / 4.0);
        camera(self.map(), focus, SIZE)
    }

    fn walk(&mut self, dir: Pos) {
        let before = self.world.pos;
        match self.world.step(dir) {
            Step::Moved => {
                self.from = before;
                self.t = 0.0;
                self.steps += 1;
            }
            Step::Portal(p) => {
                self.from = before;
                self.t = 0.0;
                self.steps += 1;
                self.pending = Some(p);
            }
            Step::Panel => self.panel = Some(self.world.elevator_floor),
            Step::Blocked => {}
        }
    }

    fn portal_tag(&self, name: &str) -> Option<Tag> {
        let num = |s: &str| s.parse::<u16>().ok();
        Some(match name {
            "out" => Tag::Out,
            "down" => Tag::StairsDown,
            "up" => Tag::StairsUp,
            "elevator" => Tag::Elevator,
            "exit" => Tag::Exit,
            "upper" => Tag::Upper,
            "lower" => Tag::Lower,
            "ruin" => Tag::Ruin,
            "road" => Tag::Road,
            _ if name.starts_with("room") => Tag::Room(num(&name[4..])?),
            _ if name.starts_with("hollow") => Tag::Hollow(num(&name[6..])?),
            _ if name.starts_with("hole") => Tag::Hole(num(&name[4..])?),
            _ => return None,
        })
    }

    /// Stands the walker on the first cell matching `want`, scanning from the
    /// cell nearest the map's middle outward.
    fn stand_where(&mut self, want: impl Fn(&Map, Pos) -> bool) {
        let map = self.map();
        let mid = (map.w / 2, map.h / 2);
        let mut cells: Vec<Pos> = (0..map.h).flat_map(|y| (0..map.w).map(move |x| (x, y))).filter(|&p| want(map, p)).collect();
        cells.sort_by_key(|p| (p.0 - mid.0).pow(2) + (p.1 - mid.1).pow(2));
        if let Some(&p) = cells.first() {
            self.world.pos = p;
            self.world.facing = (0, 1);
            self.arrived();
        }
    }

    fn draw_walk(&self) {
        let map = self.map();
        let cam = self.cam();
        let moving = self.t < 1.0;
        // Drawn in the row it's entering when stepping down, the row it's
        // leaving when stepping up: in front of whatever it walks past.
        let row = self.cell_pos().y.ceil() as i32;
        let walker = WalkerSprite { feet: self.feet(), row, facing: self.world.facing, phase: self.steps as f32 + self.t.clamp(0.0, 1.0), moving, time: self.time };
        map_render::draw(map, &self.art, cam, Rect::new(0.0, 0.0, SIZE.x, SIZE.y), &self.options, Some(&walker));
        // Breadcrumb band.
        draw_rectangle(0.0, 0.0, SIZE.x, 30.0, with_alpha(BLACK, 0.75));
        draw_flipped_text(&self.world.breadcrumb(), 12.0, 21.0, &self.font, 18, OFF_WHITE);
        if self.minimap {
            self.draw_minimap();
        }
        if let Some(sel) = self.panel {
            self.draw_panel(sel);
        }
        if let Some((t, fade_in)) = self.fade {
            let a = if fade_in { 1.0 - t / FADE_IN } else { t / FADE_OUT };
            draw_rectangle(0.0, 0.0, SIZE.x, SIZE.y, with_alpha(BLACK, a.clamp(0.0, 1.0)));
        }
    }

    fn draw_minimap(&self) {
        let map = self.map();
        let Some(tex) = self.overview.get(&map.id) else { return };
        let px = (150.0 / map.w as f32).min(110.0 / map.h as f32).min(8.0).floor().max(1.0);
        let (w, h) = (map.w as f32 * px, map.h as f32 * px);
        let r = Rect::new(SIZE.x - w - 10.0, 38.0, w, h);
        draw_rectangle(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, BLACK);
        draw_texture_ex(tex, r.x, r.y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        draw_rectangle_lines(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 2.0, OFF_WHITE);
        let p = map.wrap(self.world.pos).unwrap_or(self.world.pos);
        if (self.time * 3.0).fract() < 0.7 {
            draw_rectangle(r.x + p.0 as f32 * px - 1.0, r.y + p.1 as f32 * px - 1.0, px + 2.0, px + 2.0, OFF_WHITE);
        }
    }

    fn draw_panel(&self, sel: i32) {
        let n = self.world.floors();
        let r = Rect::new(SIZE.x / 2.0 - 110.0, 150.0, 220.0, 40.0 + n as f32 * 30.0);
        draw_rectangle(r.x, r.y, r.w, r.h, BLACK);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0, OFF_WHITE);
        draw_flipped_text("ELEVATOR", r.x + 16.0, r.y + 26.0, &self.font, 18, OFF_WHITE);
        for f in 0..n {
            let y = r.y + 54.0 + f as f32 * 30.0;
            let here = if f == self.world.elevator_floor { " *" } else { "" };
            if f == sel {
                draw_rectangle(r.x + 8.0, y - 20.0, r.w - 16.0, 26.0, OFF_WHITE);
            }
            draw_flipped_text(&format!("FLOOR {}{here}", f + 1), r.x + 20.0, y, &self.font, 18, if f == sel { BLACK } else { OFF_WHITE });
        }
    }

    /// The overview's cell size and top-left for the current map.
    fn overview_frame(&self) -> (f32, Vec2) {
        let map = self.map();
        let px = (780.0 / map.w as f32).min(520.0 / map.h as f32).floor().max(1.0);
        let size = vec2(map.w as f32 * px, map.h as f32 * px);
        (px, vec2((SIZE.x - size.x) / 2.0, 50.0 + (530.0 - size.y) / 2.0))
    }

    fn draw_overview(&self, stage: Option<usize>) {
        let map = self.map();
        clear_background(palette(map.style).void);
        let (px, o) = self.overview_frame();
        let cell = |p: Pos| o + vec2(p.0 as f32 * px, p.1 as f32 * px);
        let dim = match stage {
            Some(0) => 0.25,
            Some(1) => 0.45,
            _ => 1.0,
        };
        if let Some(tex) = self.overview.get(&map.id) {
            draw_texture_ex(tex, o.x, o.y, Color::new(dim, dim, dim, 1.0), DrawTextureParams { dest_size: Some(vec2(map.w as f32 * px, map.h as f32 * px)), ..Default::default() });
        }
        let notes = &map.notes;
        let wrap = (if map.wrap_x { map.w } else { 0 }, if map.wrap_y { map.h } else { 0 });
        let edge_line = |a: Pos, b: Pos, color: Color, thick: f32| {
            let d = crate::game::world::shape::delta(a, b, wrap);
            let pa = cell(a) + vec2(px, px) / 2.0;
            draw_line(pa.x, pa.y, pa.x + d.0 as f32 * px, pa.y + d.1 as f32 * px, thick, color);
        };
        let hcol = crate::ui::colors::hex(0xf0902c);
        let vcol = crate::ui::colors::hex(0x3cc8ff);
        match stage {
            Some(0) => {
                for &(r, hall) in &notes.rooms {
                    let p = cell((r.x, r.y));
                    draw_rectangle_lines(p.x, p.y, r.w as f32 * px, r.h as f32 * px, if hall { 4.0 } else { 2.0 }, OFF_WHITE);
                }
                for &(c, r) in &notes.points {
                    let p = cell(c) + vec2(px, px) / 2.0;
                    draw_circle_lines(p.x, p.y, r as f32 * px, 2.0, OFF_WHITE);
                }
                for &(a, b, tree) in &notes.edges {
                    edge_line(a, b, if tree { OFF_WHITE } else { with_alpha(crate::ui::colors::DAMAGE_RED, 0.9) }, if tree { 3.0 } else { 2.0 });
                }
            }
            Some(1) => {
                for &(r, horiz) in &notes.corridors {
                    let p = cell((r.x, r.y));
                    draw_rectangle(p.x, p.y, r.w as f32 * px, r.h as f32 * px, with_alpha(if horiz { hcol } else { vcol }, 0.8));
                }
                for &(r, _) in &notes.rooms {
                    let p = cell((r.x, r.y));
                    draw_rectangle_lines(p.x, p.y, r.w as f32 * px, r.h as f32 * px, 2.0, OFF_WHITE);
                }
                if map.area == AreaType::Forest {
                    for y in 0..map.h {
                        for x in 0..map.w {
                            if map.kind((x, y)) == Kind::Path {
                                let p = cell((x, y));
                                draw_rectangle(p.x, p.y, px, px, hcol);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        if stage.is_none() || stage == Some(2) {
            for p in &map.portals {
                let c = cell(p.at) + vec2(px, px) / 2.0;
                let label = match p.kind {
                    PortalKind::Door => "D",
                    PortalKind::StairsDown => "V",
                    PortalKind::StairsUp => "A",
                    PortalKind::Elevator => "E",
                    PortalKind::Exit => "X",
                    PortalKind::Ruin => "R",
                    PortalKind::Hollow => "H",
                    PortalKind::Hole => "O",
                };
                draw_circle(c.x, c.y, (px * 0.9).max(5.0), BLACK);
                draw_circle_lines(c.x, c.y, (px * 0.9).max(5.0), 2.0, OFF_WHITE);
                draw_flipped_text(label, c.x - 4.0, c.y + 5.0, &self.font, 14, OFF_WHITE);
            }
            let me = map.wrap(self.world.pos).unwrap_or(self.world.pos);
            let c = cell(me);
            draw_rectangle(c.x - 1.0, c.y - 1.0, px + 2.0, px + 2.0, OFF_WHITE);
        }
        let title = match stage {
            Some(s) => format!("{}  STAGE {} OF 3: {}", map.name, s + 1, STAGES[s]),
            None => format!("{}  OVERVIEW  {}x{}{}", map.name, map.w, map.h, if map.wrap_x { "  WRAPS" } else { "" }),
        };
        draw_rectangle(0.0, 0.0, SIZE.x, 34.0, BLACK);
        draw_flipped_text(&title, 12.0, 24.0, &self.font, 18, OFF_WHITE);
        if stage == Some(1) && map.area == AreaType::DungeonFloor {
            draw_rectangle(12.0, 572.0, 14.0, 14.0, hcol);
            draw_flipped_text("HORIZONTAL", 32.0, 586.0, &self.font, 16, OFF_WHITE);
            draw_rectangle(150.0, 572.0, 14.0, 14.0, vcol);
            draw_flipped_text("VERTICAL", 170.0, 586.0, &self.font, 16, OFF_WHITE);
        }
    }
}

impl Scene for MapgenScene {
    fn update(&mut self, dt: f32, input: &Input) {
        self.time += dt;
        if let Some((t, fade_in)) = self.fade.as_mut() {
            *t += dt;
            if !*fade_in && *t >= FADE_OUT {
                if let Some(p) = self.pending.take() {
                    self.jump(&p);
                }
                self.fade = Some((0.0, true));
            } else if *fade_in && *t >= FADE_IN {
                self.fade = None;
            }
            return;
        }
        if self.view != View::Walk {
            if input.back {
                self.view = View::Walk;
            }
            if self.view == View::Stages {
                if input.left {
                    self.stage = (self.stage + STAGES.len() - 1) % STAGES.len();
                }
                if input.right || input.advance {
                    self.stage = (self.stage + 1) % STAGES.len();
                }
            }
            return;
        }
        if let Some(sel) = self.panel.as_mut() {
            let n = self.world.params.dungeon.floors;
            if input.up {
                *sel = (*sel + n - 1) % n;
            }
            if input.down {
                *sel = (*sel + 1) % n;
            }
            if input.advance {
                self.world.elevator_floor = *sel;
                self.panel = None;
            } else if input.back {
                self.panel = None;
            }
            return;
        }
        if self.t < 1.0 {
            self.t += dt * WALK_SPEED;
            if self.t >= 1.0 {
                self.t = 1.0;
                self.from = self.world.pos;
                if self.pending.is_some() {
                    self.fade = Some((0.0, false));
                    return;
                }
            } else {
                return;
            }
        }
        if input.back {
            self.view = View::Overview;
            return;
        }
        let dir = if input.up || input.held_up {
            Some((0, -1))
        } else if input.down || input.held_down {
            Some((0, 1))
        } else if input.left || input.held_left {
            Some((-1, 0))
        } else if input.right || input.held_right {
            Some((1, 0))
        } else {
            None
        };
        if let Some(d) = dir {
            self.walk(d);
        } else if input.advance {
            // Confirm facing the panel also opens it.
            let f = (self.world.pos.0 + self.world.facing.0, self.world.pos.1 + self.world.facing.1);
            if self.map().kind(f) == Kind::Panel {
                self.panel = Some(self.world.elevator_floor);
            }
        }
    }

    fn draw(&self) {
        keep_opaque(|| match self.view {
            View::Walk => self.draw_walk(),
            View::Overview => self.draw_overview(None),
            View::Stages => self.draw_overview(Some(self.stage)),
        });
    }

    fn debug_ui(&mut self, ui: &mut Ui) {
        ui.label(None, &self.world.breadcrumb());
        let m = metrics(self.map());
        ui.label(None, &format!("{}x{}  walkable {}  open {}  narrow {}  portals {}", self.map().w, self.map().h, m.walkable, m.open_cells, m.narrow_cells, m.portals));
        ui.label(None, &format!("maps generated so far: {}", self.world.generated()));
        if ui.button(None, "Walk") {
            self.view = View::Walk;
        }
        ui.same_line(0.0);
        if ui.button(None, "Overview") {
            self.view = View::Overview;
        }
        ui.same_line(0.0);
        if ui.button(None, "Stages") {
            self.view = View::Stages;
        }
        ui.checkbox(hash!(), "minimap", &mut self.minimap);
        ui.checkbox(hash!(), "shadows", &mut self.options.shadows);
        ui.checkbox(hash!(), "face edge lines", &mut self.options.face_edges);
        ui.checkbox(hash!(), "grid", &mut self.options.grid);

        let mut p = self.draft.clone().unwrap_or_else(|| self.world.params.clone());
        ui.separator();
        ui.label(None, &format!("seed {}", p.seed));
        let mut reseed = None;
        if ui.button(None, "seed -1") {
            reseed = Some(p.seed.saturating_sub(1));
        }
        ui.same_line(0.0);
        if ui.button(None, "seed +1") {
            reseed = Some(p.seed + 1);
        }
        ui.same_line(0.0);
        if ui.button(None, "random seed") {
            reseed = Some((get_time() * 1000.0) as u64 % 100_000);
        }
        if ui.button(None, "Go to forest") {
            let id = MapId::Forest { seed: p.seed };
            self.world.teleport(&id);
            self.arrived();
        }
        ui.same_line(0.0);
        if ui.button(None, "Go to floor 1") {
            let id = MapId::Floor { seed: dungeon_seed(p.seed), floor: 0 };
            self.world.teleport(&id);
            self.arrived();
        }
        ui.same_line(0.0);
        if ui.button(None, "Go to town") {
            let id = MapId::Town { seed: p.seed };
            self.world.teleport(&id);
            self.arrived();
        }

        ui.label(None, "forest");
        let f = &mut p.forest;
        ui.slider(hash!(), "openness (Omori..Yume Nikki)", 0.0..1.0, &mut f.openness);
        let mut clearings = f.clearings as f32;
        ui.slider(hash!(), "clearings", 2.0..10.0, &mut clearings);
        f.clearings = clearings.round() as i32;
        let mut wrap = match f.wrap {
            Wrap::None => 0,
            Wrap::X => 1,
            Wrap::Both => 2,
        };
        ui.combo_box(hash!(), "wrap", &["none", "left-right", "both"], &mut wrap);
        f.wrap = [Wrap::None, Wrap::X, Wrap::Both][wrap];
        let mut size = f.w as f32;
        ui.slider(hash!(), "forest width", 64.0..160.0, &mut size);
        f.w = size.round() as i32;
        let mut size = f.h as f32;
        ui.slider(hash!(), "forest height", 48.0..120.0, &mut size);
        f.h = size.round() as i32;

        ui.label(None, "dungeon");
        let d = &mut p.dungeon;
        let mut v = d.halls as f32;
        ui.slider(hash!(), "halls", 1.0..4.0, &mut v);
        d.halls = v.round() as i32;
        let mut v = d.rooms as f32;
        ui.slider(hash!(), "rooms", 2.0..14.0, &mut v);
        d.rooms = v.round() as i32;
        ui.slider(hash!(), "loops", 0.0..1.0, &mut d.loops);
        let mut v = d.door_every as f32;
        ui.slider(hash!(), "door every N wall cells", 3.0..20.0, &mut v);
        d.door_every = v.round() as i32;
        ui.checkbox(hash!(), "pillars", &mut d.pillars);
        let mut v = d.w as f32;
        ui.slider(hash!(), "floor width", 48.0..120.0, &mut v);
        d.w = v.round() as i32;
        let mut v = d.h as f32;
        ui.slider(hash!(), "floor height", 40.0..90.0, &mut v);
        d.h = v.round() as i32;
        // Settings changes wait for Regenerate (sliders move every frame); a new seed applies at once.
        if let Some(seed) = reseed {
            p.seed = seed;
            self.draft = None;
            self.regenerate(p);
        } else if p != self.world.params {
            if ui.button(None, "Regenerate with these settings") {
                self.draft = None;
                self.regenerate(p);
            } else {
                ui.label(None, "(settings changed: press Regenerate)");
                self.draft = Some(p);
            }
        } else {
            self.draft = None;
        }
        if !self.problems.is_empty() {
            ui.label(None, "BROKEN generator rules:");
            for pr in self.problems.iter().take(4) {
                ui.label(None, pr);
            }
        }
    }

    fn debug_state(&self) -> String {
        let map = self.map();
        format!(
            "{} | map {:?} | pos {:?} facing {:?} | view {:?} stage {} | seed {} | {:?} | generated {} | elevator at {} | problems {:?}",
            self.world.breadcrumb(),
            map.id,
            self.world.pos,
            self.world.facing,
            self.view,
            self.stage,
            self.world.params.seed,
            metrics(map),
            self.world.generated(),
            self.world.elevator_floor,
            self.problems
        )
    }

    fn check(&self) -> Vec<String> {
        let mut out = self.problems.clone();
        let map = self.map();
        if !map.walkable(self.world.pos) {
            out.push(format!("walker on {:?} at {:?}", map.kind(self.world.pos), self.world.pos));
        }
        let cam = self.cam();
        let (mw, mh) = (map.w as f32 * CELL, map.h as f32 * CELL);
        if !map.wrap_x && mw > SIZE.x && (cam.x < 0.0 || cam.x + SIZE.x > mw) {
            out.push("camera shows past the map's left/right edge".into());
        }
        if !map.wrap_y && mh > SIZE.y && (cam.y < 0.0 || cam.y + SIZE.y > mh) {
            out.push("camera shows past the map's top/bottom edge".into());
        }
        let feet = self.feet() - cam;
        if self.view == View::Walk && (feet.x < 0.0 || feet.x > SIZE.x || feet.y < 0.0 || feet.y > SIZE.y) {
            out.push("walker off screen".into());
        }
        out
    }

    fn probe_command(&mut self, command: &str) {
        let (cmd, arg) = command.split_once(' ').unwrap_or((command, ""));
        match cmd {
            "view" => {
                self.view = match arg {
                    "overview" => View::Overview,
                    "stages" => View::Stages,
                    _ => View::Walk,
                }
            }
            "stage" => {
                self.view = View::Stages;
                self.stage = arg.parse().unwrap_or(0);
            }
            "seed" => {
                let mut p = self.world.params.clone();
                p.seed = arg.parse().unwrap_or(0);
                self.regenerate(p);
            }
            "wrap" => {
                let mut p = self.world.params.clone();
                p.forest.wrap = match arg {
                    "none" => Wrap::None,
                    "both" => Wrap::Both,
                    _ => Wrap::X,
                };
                self.regenerate(p);
            }
            "openness" => {
                let mut p = self.world.params.clone();
                p.forest.openness = arg.parse().unwrap_or(0.45);
                self.regenerate(p);
            }
            "go" if arg == "store" => {
                // The first door whose room is a store.
                let doors: Vec<_> = self.map().portals.iter().filter(|q| q.kind == crate::game::world::map::PortalKind::Door).cloned().collect();
                if let Some(p) = doors.into_iter().find(|q| self.world.load(&q.to).name == "STORE") {
                    self.world.pos = p.arrive;
                    self.jump(&p);
                }
            }
            "go" => {
                if let Some(tag) = self.portal_tag(arg) {
                    if let Some(p) = self.map().portal(tag).cloned() {
                        self.world.pos = p.arrive;
                        self.jump(&p);
                    }
                }
            }
            "panel" => {
                // Stand under the panel and open it, or set the floor.
                let fh = self.map().face_h;
                let under = elevator_panel(fh);
                self.world.pos = (under.0, under.1 + 1);
                self.world.facing = (0, -1);
                self.arrived();
                match arg.parse::<i32>() {
                    Ok(f) => {
                        self.world.elevator_floor = f;
                        self.panel = None;
                    }
                    Err(_) => self.panel = Some(self.world.elevator_floor),
                }
            }
            "goto" => match arg {
                "open" => self.stand_where(|m, p| {
                    let r = validate::OPEN_RADIUS + 1;
                    m.kind(p) == Kind::Floor && (-r..=r).all(|dy| (-r..=r).all(|dx| m.walkable((p.0 + dx, p.1 + dy))))
                }),
                "hcorridor" => {
                    let rects: Vec<_> = self.map().notes.corridors.clone();
                    let rooms: Vec<_> = self.map().notes.rooms.clone();
                    self.stand_where(move |m, p| {
                        m.kind(p) == Kind::Floor
                            && rects.iter().any(|(r, h)| *h && r.contains(p))
                            && rooms.iter().all(|(r, _)| !r.grow(2, 2).contains(p))
                            && m.kind((p.0, p.1 - 1)) == Kind::WallFace
                            && (-3..=3).any(|dx| m.kind((p.0 + dx, p.1 - 1)) == Kind::Door)
                    });
                }
                // In front of a face with a door and something hung near.
                "street" => self.stand_where(|m, p| {
                    m.kind(p) == Kind::Floor
                        && m.kind((p.0, p.1 - 1)) == Kind::WallFace
                        && (-3..=3).any(|dx| m.kind((p.0 + dx, p.1 - 1)) == Kind::Door)
                        && m.objects.iter().any(|o| o.kind.hung() && (o.at.0 - p.0).abs() <= 4 && (o.at.1 - p.1).abs() <= 4)
                }),
                "vcorridor" => {
                    let rects: Vec<_> = self.map().notes.corridors.clone();
                    let rooms: Vec<_> = self.map().notes.rooms.clone();
                    self.stand_where(move |m, p| {
                        m.kind(p) == Kind::Floor
                            && rects.iter().any(|(r, h)| !*h && r.contains(p) && r.h >= 8)
                            && rooms.iter().all(|(r, _)| !r.grow(1, 3).contains(p))
                            && m.kind((p.0 - 1, p.1)) == Kind::WallTop
                            && (m.kind((p.0 + 1, p.1)) == Kind::WallTop || m.kind((p.0 + 2, p.1)) == Kind::WallTop)
                    });
                }
                "under" => self.stand_where(|m, p| m.kind(p) == Kind::Under && m.kind((p.0 - 1, p.1)) == Kind::Under && m.kind((p.0 + 1, p.1)) == Kind::Under),
                // Under a tree's head: open ground with trees below it.
                "undertree" => self.stand_where(|m, p| m.walkable(p) && m.kind(p) != Kind::Door && (-1..=1).all(|dx| m.kind((p.0 + dx, p.1 + 1)) == Kind::Tree)),
                "ruin" => {
                    if let Some(o) = self.map().objects.iter().find(|o| o.kind == crate::game::world::map::ObjectKind::Ruin).copied() {
                        self.world.pos = (o.at.0 + 1, o.at.1);
                        self.world.facing = (0, 1);
                        self.arrived();
                    }
                }
                // Behind an object: a walkable cell its picture covers.
                "behind" => self.stand_where(|m, p| {
                    m.walkable(p) && m.objects.iter().any(|o| p.0 >= o.at.0 && p.0 < o.at.0 + o.w && p.1 >= o.at.1 && p.1 < o.at.1 + o.h)
                }),
                "seam" => self.stand_where(|m, p| p.0 == 0 && m.kind(p) != Kind::Door && m.walkable(p) && m.walkable((-1, p.1)) && m.walkable((1, p.1))),
                _ => {}
            },
            "walk" => {
                // "walk left 3": steps, each shown fully.
                let mut parts = arg.split(' ');
                let dir = match parts.next() {
                    Some("up") => (0, -1),
                    Some("down") => (0, 1),
                    Some("left") => (-1, 0),
                    _ => (1, 0),
                };
                for _ in 0..parts.next().and_then(|n| n.parse().ok()).unwrap_or(1) {
                    self.walk(dir);
                    self.t = 1.0;
                    self.from = self.world.pos;
                }
            }
            "midstep" => {
                // Freeze halfway through a step to the right (for the capture).
                let before = self.world.pos;
                if self.world.step((1, 0)) == Step::Moved {
                    self.from = before;
                    self.t = 0.5;
                }
            }
            _ => {}
        }
    }

    fn probe_script(&self) -> Vec<ProbeStep> {
        // "@name" captures; anything else is a command. Each is followed by
        // two frames so the capture shows what the command did.
        let script = [
            "@forest-hub", "view overview", "@forest-overview", "stage 0", "@forest-stage-graph", "stage 1", "@forest-stage-paths",
            "view walk", "goto open", "@forest-clearing", "goto behind", "@forest-behind-stump", "goto undertree", "@forest-under-tree", "goto ruin", "@forest-behind-ruin",
            "view walk",
            "wrap x", "goto seam", "@forest-seam", "wrap none",
            "go hollow0", "@hollow-tree-room", "go out", "go hole0", "@burrow", "go out",
            "go ruin", "@floor1-arrive", "view overview", "@floor1-overview", "stage 0", "@floor1-stage-graph",
            "stage 1", "@floor1-stage-corridors", "stage 2", "@floor1-stage-skin", "view walk",
            "goto open", "@floor1-hall", "goto under", "@floor1-under-wall", "goto behind", "@floor1-behind-statue", "goto hcorridor", "@floor1-horizontal-corridor", "goto vcorridor", "@floor1-vertical-corridor",
            "go room0", "@room0", "go out", "go room1", "@room1", "go out", "go room2", "@room2", "go out",
            "go down", "@stairwell", "go lower", "@floor2-arrive",
            "go elevator", "@elevator", "panel", "@elevator-panel", "panel 3", "go out", "@floor4-from-elevator",
            "midstep", "@mid-step",
            "seed 2", "view overview", "@seed2-floor1-overview",
            "go exit", "@seed2-forest",
            "seed 0", "go road", "view walk", "@town-arrive", "view overview", "@town-overview", "view walk", "goto open", "@town-plaza",
            "goto street", "@town-street", "go store", "@town-store", "go out", "go room1", "@town-room", "go out", "go road", "@forest-road",
            "openness 0", "@forest-openness-0-omori", "openness 1", "@forest-openness-1-yume-nikki",
            "view walk", "goto open", "@forest-openness-1-walk",
        ];
        let mut steps = vec![ProbeStep::Wait(2)];
        for line in script {
            match line.strip_prefix('@') {
                Some(name) => steps.push(ProbeStep::capture(name)),
                None => {
                    steps.push(ProbeStep::command(line));
                    // A half-step must stay frozen for its capture.
                    steps.push(ProbeStep::Wait(if line == "midstep" { 1 } else { 2 }));
                }
            }
        }
        steps
    }
}

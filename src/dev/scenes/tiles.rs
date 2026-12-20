//! Feature scene: the art cut from the downloaded tilesets, after recoloring.
//! One page per thing: each style's atlas (dungeon, forest, town, store) (cut slots painted over the
//! code-drawn ones), each style's props with every variant, and the walker's
//! walk and idle sheets with it walking in place in all four directions.
//! Left/right turn pages. Sources: CREDITS.md; rects: src/ui/cut_tiles.rs.

use macroquad::prelude::*;
use macroquad::ui::{hash, Ui};

use crate::engine::input::Input;
use crate::game::world::map::Style;
use crate::scene::{ProbeStep, Scene};
use crate::ui::colors::OFF_WHITE;
use crate::ui::cut_tiles::{prop_sheet, prop_sources, walker_ramp};
use crate::ui::glyphs::draw_flipped_text;
use crate::ui::map_render::{MapArt, WalkerSprite, CELL};
use crate::ui::map_tiles::{atlas_image, palette};
use crate::ui::tile_art::{self, Blit, Sheet, SHEETS};

const STYLES: [Style; 4] = [Style::Dungeon, Style::Forest, Style::Town, Style::Store];
const PAGES: [&str; 9] = [
    "DUNGEON TILES", "DUNGEON PROPS", "FOREST TILES", "FOREST PROPS", "TOWN TILES", "TOWN PROPS", "STORE TILES", "STORE PROPS", "WALKER",
];
const ZOOM: f32 = 2.0;

pub fn build() -> Box<dyn Scene> {
    let tex = |img: &Image| {
        let t = Texture2D::from_image(img);
        t.set_filter(FilterMode::Nearest);
        t
    };
    let ramp = walker_ramp();
    let whole = |s: Sheet| {
        let p = tile_art::pixels(s);
        tex(&tile_art::image(tile_art::piece(s, 0, 0, p.w as i32, p.h as i32), &ramp, Blit::default()))
    };
    Box::new(TilesScene {
        atlases: STYLES.map(|s| tex(&atlas_image(s))),
        props: STYLES.map(|s| tex(&prop_sheet(s).0)),
        walk: whole(Sheet::WalkerWalk),
        idle: whole(Sheet::WalkerIdle),
        art: MapArt::new(),
        page: 0,
        time: 0.0,
        font: get_default_font(),
    })
}

struct TilesScene {
    atlases: [Texture2D; 4],
    props: [Texture2D; 4],
    walk: Texture2D,
    idle: Texture2D,
    art: MapArt,
    page: usize,
    time: f32,
    font: Font,
}

fn draw_zoomed(t: &Texture2D, at: Vec2, zoom: f32, bg: Color) {
    let size = vec2(t.width(), t.height()) * zoom;
    draw_rectangle(at.x - 2.0, at.y - 2.0, size.x + 4.0, size.y + 4.0, bg);
    draw_texture_ex(t, at.x, at.y, WHITE, DrawTextureParams { dest_size: Some(size), ..Default::default() });
}

impl Scene for TilesScene {
    fn update(&mut self, dt: f32, input: &Input) {
        self.time += dt;
        let n = PAGES.len();
        if input.right {
            self.page = (self.page + 1) % n;
        }
        if input.left {
            self.page = (self.page + n - 1) % n;
        }
    }

    fn draw(&self) {
        clear_background(Color::new(0.06, 0.06, 0.08, 1.0));
        draw_flipped_text(&format!("{}  ({} OF {})", PAGES[self.page], self.page + 1, PAGES.len()), 12.0, 26.0, &self.font, 18, OFF_WHITE);
        let at = vec2(16.0, 48.0);
        match self.page {
            p if p < 8 && p % 2 == 0 => {
                let i = self.page / 2;
                let style = STYLES[i];
                draw_zoomed(&self.atlases[i], at, ZOOM * 1.5, palette(style).void);
                // Slot numbers along the top edge of each row.
                let step = 16.0 * ZOOM * 1.5;
                for s in 0..crate::ui::map_tiles::slot::COUNT {
                    let p = at + vec2((s % 16) as f32 * step, (s / 16) as f32 * step);
                    draw_text(&s.to_string(), p.x + 1.0, p.y + 9.0, 12.0, Color::new(1.0, 0.3, 1.0, 0.9));
                }
            }
            p if p < 8 => {
                let i = self.page / 2;
                draw_zoomed(&self.props[i], at, ZOOM, palette(STYLES[i]).floor);
            }
            _ => {
                draw_zoomed(&self.walk, at, ZOOM, Color::new(0.16, 0.16, 0.2, 1.0));
                draw_zoomed(&self.idle, at + vec2(self.walk.width() * ZOOM + 24.0, 0.0), ZOOM, Color::new(0.16, 0.16, 0.2, 1.0));
                // Walking in place, then standing, in each direction, on a grid of cells.
                let y = 520.0;
                for (k, facing) in [(0, 1), (1, 0), (0, -1), (-1, 0)].into_iter().enumerate() {
                    for (j, moving) in [true, false].into_iter().enumerate() {
                        let x = 80.0 + (k * 2 + j) as f32 * 84.0;
                        draw_rectangle_lines(x - CELL / 2.0, y - CELL * 2.0 + 10.0 * 2.0, CELL, CELL * 2.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.2));
                        let w = WalkerSprite { feet: vec2(x, y), row: 0, facing, phase: self.time * 3.5, moving, time: self.time };
                        crate::ui::map_render::draw_walker(&self.art, vec2(x, y), &w);
                    }
                }
            }
        }
    }

    fn debug_ui(&mut self, ui: &mut Ui) {
        ui.label(None, "Pages: left / right");
        for (i, name) in PAGES.iter().enumerate() {
            if ui.button(None, *name) {
                self.page = i;
            }
        }
        ui.separator();
        ui.label(None, &format!("{} sheets bundled", SHEETS.len()));
        for style in STYLES {
            ui.label(None, &format!("{style:?} props:"));
            for (kind, v) in prop_sources(style) {
                ui.label(None, &format!("  {kind:?} x{}: {:?} {},{} {}x{}", v.len(), v[0].sheet, v[0].x, v[0].y, v[0].w, v[0].h));
            }
        }
        let _ = hash!();
    }

    fn debug_state(&self) -> String {
        format!("page {} {}", self.page, PAGES[self.page])
    }

    fn probe_command(&mut self, command: &str) {
        if let Some(n) = command.strip_prefix("page ") {
            self.page = n.parse().unwrap_or(0) % PAGES.len();
        }
    }

    fn probe_script(&self) -> Vec<ProbeStep> {
        let mut steps = vec![ProbeStep::Wait(2)];
        for (i, name) in PAGES.iter().enumerate() {
            steps.push(ProbeStep::command(format!("page {i}")));
            steps.push(ProbeStep::Wait(10));
            steps.push(ProbeStep::capture(name.to_lowercase().replace(' ', "-")));
        }
        steps
    }
}

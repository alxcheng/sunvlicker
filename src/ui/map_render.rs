//! Draws a map in 3/4 view from the code-drawn tile atlases: tiles, face
//! shadows, objects, portal signs, the walker, plus a flat overview image.
//! Spec: docs/spec/world.md (Drawing).

use std::collections::HashMap;

use macroquad::prelude::*;

use crate::game::world::map::{Kind, Map, ObjectKind, Pos, Style};
use crate::ui::colors::{with_alpha, OFF_WHITE};
use crate::ui::cut_tiles::{prop_sheet, walker_ramp};
use crate::ui::map_tiles::{atlas_image, palette, slot, Palette, COLS, TILE};
use crate::ui::map_visual::{self, Art, Over};
use crate::ui::tile_art::{self, Blit, Sheet};

/// Screen pixels per art pixel (the sprites' pixel size).
pub const SCALE: f32 = 2.0;
/// Screen pixels per cell.
pub const CELL: f32 = TILE as f32 * SCALE;

const STYLES: [Style; 6] = [Style::Dungeon, Style::Forest, Style::Town, Style::Store, Style::Hollow, Style::Burrow];

/// The atlases, prop sheets and walker, built once.
pub struct MapArt {
    atlases: HashMap<Style, Texture2D>,
    props: HashMap<Style, (Texture2D, HashMap<ObjectKind, Vec<Rect>>)>,
    walker: WalkerArt,
}

/// The walker's sheets (Eris Esra's 16x32 template), recolored.
struct WalkerArt {
    walk: Texture2D,
    idle: Texture2D,
}

fn nearest(img: &Image) -> Texture2D {
    let t = Texture2D::from_image(img);
    t.set_filter(FilterMode::Nearest);
    t
}

impl MapArt {
    pub fn new() -> Self {
        let atlases = STYLES.iter().map(|&s| (s, nearest(&atlas_image(s)))).collect();
        let props = STYLES
            .iter()
            .map(|&s| {
                let (img, rects) = prop_sheet(s);
                (s, (nearest(&img), rects))
            })
            .collect();
        let ramp = walker_ramp();
        let whole = |sheet| {
            let p = tile_art::pixels(sheet);
            tile_art::image(tile_art::piece(sheet, 0, 0, p.w as i32, p.h as i32), &ramp, Blit::default())
        };
        let walker = WalkerArt { walk: nearest(&whole(Sheet::WalkerWalk)), idle: nearest(&whole(Sheet::WalkerIdle)) };
        Self { atlases, props, walker }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DrawOptions {
    /// Shadows under faces and beside walls.
    pub shadows: bool,
    /// Dark side lines where a wall face ends.
    pub face_edges: bool,
    /// Grid lines over every cell (debug).
    pub grid: bool,
}

impl Default for DrawOptions {
    fn default() -> Self {
        Self { shadows: true, face_edges: true, grid: false }
    }
}

/// Top-left of the view in map pixels, keeping `focus` (map pixels) centred.
/// Along an axis that doesn't wrap, a map wider than the view stays inside
/// it and a narrower one is centred.
pub fn camera(map: &Map, focus: Vec2, view: Vec2) -> Vec2 {
    let axis = |wraps: bool, size: f32, f: f32, v: f32| {
        let c = if wraps {
            f - v / 2.0
        } else if size <= v {
            -(v - size) / 2.0
        } else {
            (f - v / 2.0).clamp(0.0, size - v)
        };
        (c / SCALE).round() * SCALE
    };
    vec2(axis(map.wrap_x, map.w as f32 * CELL, focus.x, view.x), axis(map.wrap_y, map.h as f32 * CELL, focus.y, view.y))
}

/// The walker, as the map drawing needs it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WalkerSprite {
    /// Feet in map pixels (unwrapped).
    pub feet: Vec2,
    /// The row it counts as standing in, for drawing order.
    pub row: i32,
    pub facing: Pos,
    /// Cells walked so far (fractional): picks the walk frame.
    pub phase: f32,
    pub moving: bool,
    /// Seconds, for the idle frames.
    pub time: f32,
}

/// Feet sit this many art pixels below the top of the walker's cell: about
/// the middle of the tile (T041).
pub const FEET_Y: f32 = 10.0;

/// The walker's feet (map pixels) at cell position `cell` (fractional while stepping).
pub fn feet_at(cell: Vec2) -> Vec2 {
    vec2(cell.x * CELL + CELL / 2.0, cell.y * CELL + FEET_Y * SCALE)
}

/// Draws the map into `view` (screen rect) with its top-left at map pixel
/// `cam`, with the walker in its place among trees, objects and walls. What
/// to draw comes from `map_visual`; this only draws it.
pub fn draw(map: &Map, art: &MapArt, cam: Vec2, view: Rect, opt: &DrawOptions, walker: Option<&WalkerSprite>) {
    let pal = palette(map.style);
    let tex = &art.atlases[&map.style];
    draw_rectangle(view.x, view.y, view.w, view.h, pal.void);
    let (x0, y0) = ((cam.x / CELL).floor() as i32, (cam.y / CELL).floor() as i32);
    let (x1, y1) = (((cam.x + view.w) / CELL).ceil() as i32, ((cam.y + view.h) / CELL).ceil() as i32);
    let at = |x: i32, y: i32| vec2(view.x + x as f32 * CELL - cam.x, view.y + y as f32 * CELL - cam.y);
    let draw_art = |a: Art, p: Vec2| match a {
        Art::Tile(s) => {
            let src = Rect::new((s % COLS) as f32 * TILE as f32, (s / COLS) as f32 * TILE as f32, TILE as f32, TILE as f32);
            draw_texture_ex(tex, p.x, p.y, WHITE, DrawTextureParams { dest_size: Some(vec2(CELL, CELL)), source: Some(src), ..Default::default() });
        }
        Art::Quarters { base, v } => {
            let h = TILE as f32 / 2.0;
            for (i, (qx, qy)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
                let s = base + v[i];
                let src = Rect::new((s % COLS) as f32 * TILE as f32 + qx as f32 * h, (s / COLS) as f32 * TILE as f32 + qy as f32 * h, h, h);
                let d = vec2(p.x + qx as f32 * CELL / 2.0, p.y + qy as f32 * CELL / 2.0);
                draw_texture_ex(tex, d.x, d.y, WHITE, DrawTextureParams { dest_size: Some(vec2(CELL / 2.0, CELL / 2.0)), source: Some(src), ..Default::default() });
            }
        }
    };

    for y in y0..y1 {
        for x in x0..x1 {
            let p = at(x, y);
            let c = map_visual::cell(map, x, y);
            for &a in &c.layers {
                draw_art(a, p);
            }
            if let Some(down) = c.stair_sign {
                stair_sign(vec2(p.x + CELL / 2.0, p.y + 1.0 * SCALE), down, &pal);
            }
            if c.dark > 0.0 {
                draw_rectangle(p.x, p.y, CELL, CELL, with_alpha(BLACK, c.dark));
            }
            if opt.face_edges {
                let line = with_alpha(pal.face_base, 0.9);
                if c.edge_left {
                    draw_rectangle(p.x, p.y, SCALE, CELL, line);
                }
                if c.edge_right {
                    draw_rectangle(p.x + CELL - SCALE, p.y, SCALE, CELL, line);
                }
            }
            if opt.shadows {
                if c.shadow_top {
                    draw_rectangle(p.x, p.y, CELL, 4.0 * SCALE, with_alpha(BLACK, pal.shadow));
                    draw_rectangle(p.x, p.y + 4.0 * SCALE, CELL, 2.0 * SCALE, with_alpha(BLACK, pal.shadow * 0.4));
                }
                if c.shadow_left {
                    draw_rectangle(p.x, p.y, 3.0 * SCALE, CELL, with_alpha(BLACK, pal.shadow * 0.6));
                }
            }
            if opt.grid {
                draw_rectangle_lines(p.x, p.y, CELL, CELL, 1.0, with_alpha(OFF_WHITE, 0.15));
            }
        }
    }

    // Decals (hung pictures, floor marks): flat, under everything else.
    for o in map.objects.iter().filter(|o| o.kind.decal()) {
        let p = at(o.at.0, o.at.1);
        draw_prop(art, map.style, o.kind, o.at, Rect::new(p.x, p.y, o.w as f32 * CELL, o.h as f32 * CELL), &pal);
    }

    // Row order: trees, wall-edge rows and objects with the walker (keys
    // from `map_visual::overlays`; the walker's is 2·row).
    let mut walker_left = walker;
    let draw_walker_now = |w: &WalkerSprite| draw_walker(art, w.feet - cam + vec2(view.x, view.y), w);
    for (key, over) in map_visual::overlays(map, x0, y0, x1, y1) {
        if let Some(w) = walker_left.filter(|w| 2 * w.row < key) {
            draw_walker_now(w);
            walker_left = None;
        }
        match over {
            Over::Under((x, y)) => draw_art(map_visual::under_top(map, x, y), at(x, y)),
            Over::Tree { at: (x, y), alt } => {
                draw_art(Art::Tile(slot::TREE_HEAD), at(x, y - 1));
                draw_art(Art::Tile(if alt { slot::TRUNK_ALT } else { slot::TRUNK }), at(x, y));
            }
            Over::Object(o, (x, y)) => {
                let p = at(x, y);
                draw_prop(art, map.style, o.kind, o.at, Rect::new(p.x, p.y, o.w as f32 * CELL, o.h as f32 * CELL), &pal);
            }
        }
    }
    if let Some(w) = walker_left {
        draw_walker_now(w);
    }
}

/// ▼ (down) or ▲ (up) over a stairwell door, centred on `top`.
fn stair_sign(top: Vec2, down: bool, pal: &Palette) {
    let (w, h) = (6.0 * SCALE, 3.0 * SCALE);
    let (a, b, c) = if down {
        (vec2(top.x - w / 2.0, top.y), vec2(top.x + w / 2.0, top.y), vec2(top.x, top.y + h))
    } else {
        (vec2(top.x - w / 2.0, top.y + h), vec2(top.x + w / 2.0, top.y + h), vec2(top.x, top.y))
    };
    draw_triangle(a, b, c, pal.accent);
}

/// A 3/4 box: a lighter top `top_h` art px tall over a darker front.
fn block(r: Rect, top_h: f32, top: Color, face: Color, line: Color) {
    draw_rectangle(r.x, r.y, r.w, r.h, face);
    draw_rectangle(r.x, r.y, r.w, top_h * SCALE, top);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, SCALE, line);
    draw_rectangle(r.x, r.y + top_h * SCALE, r.w, SCALE, line);
}

/// Draws one object over its cells `r` (screen px). Tall things rise above their cells.
pub fn draw_object(kind: ObjectKind, r: Rect, p: &Palette) {
    let s = SCALE;
    let shadow = |w: f32| draw_ellipse(r.x + r.w / 2.0, r.bottom() - 2.0 * s, w / 2.0, 3.0 * s, 0.0, with_alpha(BLACK, 0.4));
    match kind {
        ObjectKind::Statue => {
            shadow(r.w);
            block(Rect::new(r.x + 3.0 * s, r.y + r.h - 12.0 * s, r.w - 6.0 * s, 10.0 * s), 3.0, p.object_top, p.object_face, p.object_line);
            // The figure: a narrow body and a head, rising a cell above.
            let cx = r.x + r.w / 2.0;
            let body = Rect::new(cx - 5.0 * s, r.y - 8.0 * s, 10.0 * s, r.h - 12.0 * s + 8.0 * s);
            draw_rectangle(body.x, body.y, body.w, body.h, p.object_face);
            draw_rectangle(body.x, body.y, 3.0 * s, body.h, p.object_top);
            draw_rectangle_lines(body.x, body.y, body.w, body.h, s, p.object_line);
            draw_rectangle(cx - 4.0 * s, r.y - 16.0 * s, 8.0 * s, 8.0 * s, p.object_top);
            draw_rectangle_lines(cx - 4.0 * s, r.y - 16.0 * s, 8.0 * s, 8.0 * s, s, p.object_line);
            draw_rectangle(cx - 2.0 * s, r.y - 13.0 * s, 4.0 * s, s, p.dark);
        }
        ObjectKind::Altar => {
            block(Rect::new(r.x + s, r.y + 2.0 * s, r.w - 2.0 * s, r.h - 3.0 * s), 6.0, p.object_top, p.object_face, p.object_line);
            draw_rectangle(r.x + r.w / 2.0 - 3.0 * s, r.y + 2.0 * s, 6.0 * s, r.h - 3.0 * s, p.accent);
        }
        ObjectKind::Crate => {
            let b = Rect::new(r.x + 2.0 * s, r.y + 2.0 * s, r.w - 4.0 * s, r.h - 3.0 * s);
            block(b, 5.0, p.trunk, p.door, p.object_line);
            draw_line(b.x, b.y + 5.0 * s, b.right(), b.bottom(), s, p.object_line);
            draw_line(b.right(), b.y + 5.0 * s, b.x, b.bottom(), s, p.object_line);
        }
        ObjectKind::Barrel => {
            let b = Rect::new(r.x + 3.0 * s, r.y + 1.0 * s, r.w - 6.0 * s, r.h - 2.0 * s);
            draw_rectangle(b.x, b.y, b.w, b.h, p.door);
            draw_ellipse(b.x + b.w / 2.0, b.y + 2.0 * s, b.w / 2.0, 2.0 * s, 0.0, p.trunk);
            for y in [5.0, 11.0] {
                draw_rectangle(b.x, b.y + y * s, b.w, s, p.object_line);
            }
            draw_rectangle_lines(b.x, b.y, b.w, b.h, s, p.object_line);
        }
        ObjectKind::Desk => {
            block(Rect::new(r.x + s, r.y + 3.0 * s, r.w - 2.0 * s, 7.0 * s), 4.0, p.trunk, p.door, p.object_line);
            for x in [r.x + 2.0 * s, r.right() - 4.0 * s] {
                draw_rectangle(x, r.y + 10.0 * s, 2.0 * s, 5.0 * s, p.object_line);
            }
            draw_rectangle(r.x + 6.0 * s, r.y + 4.0 * s, 5.0 * s, 2.0 * s, OFF_WHITE);
        }
        ObjectKind::Shelf => {
            // Against the wall: rises over the face above.
            let b = Rect::new(r.x + s, r.y - 12.0 * s, r.w - 2.0 * s, r.h + 11.0 * s);
            block(b, 2.0, p.trunk, p.door, p.object_line);
            for (i, y) in [4.0, 11.0, 18.0].into_iter().enumerate() {
                draw_rectangle(b.x + s, b.y + y * s, b.w - 2.0 * s, s, p.object_line);
                let colors = [p.accent, p.face_lip, p.water_line];
                for k in 0..4 {
                    draw_rectangle(b.x + (3.0 + k as f32 * 6.0) * s, b.y + (y - 4.0) * s, 3.0 * s, 4.0 * s, colors[(i + k) % 3]);
                }
            }
        }
        ObjectKind::Bed => {
            block(Rect::new(r.x + s, r.y + s, r.w - 2.0 * s, r.h - 2.0 * s), 3.0, p.trunk, p.door, p.object_line);
            draw_rectangle(r.x + 3.0 * s, r.y + 4.0 * s, r.w - 6.0 * s, 5.0 * s, OFF_WHITE);
            draw_rectangle(r.x + 3.0 * s, r.y + 11.0 * s, r.w - 6.0 * s, r.h - 15.0 * s, p.water_line);
        }
        ObjectKind::Pew => {
            block(Rect::new(r.x, r.y + 2.0 * s, r.w, 5.0 * s), 2.0, p.trunk, p.door, p.object_line);
            block(Rect::new(r.x, r.y + 8.0 * s, r.w, 5.0 * s), 3.0, p.trunk, p.door, p.object_line);
        }
        ObjectKind::Stump => {
            shadow(r.w);
            let b = Rect::new(r.x + 2.0 * s, r.y + 4.0 * s, r.w - 4.0 * s, r.h - 6.0 * s);
            draw_rectangle(b.x, b.y + 6.0 * s, b.w, b.h - 6.0 * s, p.trunk);
            for x in (0..(b.w / s) as i32).step_by(5) {
                draw_rectangle(b.x + x as f32 * s, b.y + 8.0 * s, s, b.h - 8.0 * s, p.trunk_dark);
            }
            draw_ellipse(b.x + b.w / 2.0, b.y + 6.0 * s, b.w / 2.0, 6.0 * s, 0.0, p.object_top);
            draw_ellipse_lines(b.x + b.w / 2.0, b.y + 6.0 * s, b.w / 2.0 - 4.0 * s, 3.5 * s, 0.0, s, p.trunk);
            draw_ellipse_lines(b.x + b.w / 2.0, b.y + 6.0 * s, b.w / 4.0, 1.5 * s, 0.0, s, p.trunk);
        }
        ObjectKind::Stone => {
            shadow(r.w);
            let b = Rect::new(r.x + 4.0 * s, r.y - 2.0 * s, r.w - 8.0 * s, r.h);
            draw_rectangle(b.x, b.y, b.w, b.h, p.object_face);
            draw_rectangle(b.x, b.y, b.w, 4.0 * s, p.object_top);
            draw_rectangle_lines(b.x, b.y, b.w, b.h, s, p.object_line);
            draw_rectangle(b.x + 3.0 * s, b.y + 10.0 * s, 2.0 * s, 6.0 * s, p.accent);
        }
        ObjectKind::Ruin => {
            // A stone gatehouse: top course, block face, a dark doorway at the bottom middle.
            let b = Rect::new(r.x, r.y - 4.0 * s, r.w, r.h + 4.0 * s);
            draw_rectangle(b.x, b.y, b.w, b.h, p.object_face);
            draw_rectangle(b.x, b.y, b.w, 10.0 * s, p.object_top);
            for row in 0..((b.h / s - 10.0) / 6.0) as i32 {
                let y = b.y + (10.0 + row as f32 * 6.0) * s;
                draw_rectangle(b.x, y, b.w, s, p.object_line);
                let off = if row % 2 == 0 { 0.0 } else { 6.0 };
                let mut x = b.x + off * s;
                while x < b.right() {
                    draw_rectangle(x, y, s, 6.0 * s, p.object_line);
                    x += 12.0 * s;
                }
            }
            draw_rectangle_lines(b.x, b.y, b.w, b.h, s, p.object_line);
            let door = Rect::new(r.x + r.w / 2.0 - 7.0 * s, r.bottom() - CELL - 6.0 * s, 14.0 * s, CELL + 6.0 * s);
            draw_rectangle(door.x - s, door.y - s, door.w + 2.0 * s, door.h + s, p.object_line);
            draw_rectangle(door.x, door.y, door.w, door.h, p.dark);
            draw_circle(door.x + door.w / 2.0, door.y, door.w / 2.0, p.dark);
            // Moss.
            for (x, y) in [(3.0, 2.0), (20.0, 4.0), (60.0, 1.0), (70.0, 6.0)] {
                if x * s < b.w {
                    draw_rectangle(b.x + x * s, b.y + y * s, 5.0 * s, 2.0 * s, p.canopy_light);
                }
            }
        }
        ObjectKind::HollowTree => {
            shadow(r.w);
            let cx = r.x + r.w / 2.0;
            // Trunk over the bottom two cells, a hollow at the bottom middle.
            let trunk = Rect::new(r.x + 6.0 * s, r.y + CELL - 2.0 * s, r.w - 12.0 * s, r.h - CELL + 2.0 * s);
            draw_rectangle(trunk.x, trunk.y, trunk.w, trunk.h, p.trunk);
            draw_rectangle(trunk.x, trunk.y, 3.0 * s, trunk.h, p.trunk_dark);
            draw_rectangle(trunk.right() - 3.0 * s, trunk.y, 3.0 * s, trunk.h, p.trunk_dark);
            draw_rectangle(trunk.x - 4.0 * s, r.bottom() - 3.0 * s, trunk.w + 8.0 * s, 3.0 * s, p.trunk);
            draw_ellipse(cx, r.bottom() - 8.0 * s, 6.0 * s, 9.0 * s, 0.0, p.dark);
            // Crown: a heap of canopy blobs, rising over the top.
            for (dx, dy, rad) in [(0.0, -6.0, 18.0), (-14.0, 2.0, 13.0), (14.0, 2.0, 13.0), (0.0, 8.0, 12.0)] {
                draw_circle(cx + dx * s, r.y + (dy + 10.0) * s, rad * s, p.canopy_dark);
                draw_circle(cx + dx * s, r.y + (dy + 9.0) * s, (rad - 1.5) * s, p.canopy);
                draw_circle(cx + (dx - 4.0) * s, r.y + (dy + 6.0) * s, (rad / 3.0) * s, p.canopy_light);
            }
        }
        _ => block(r, 4.0, p.object_top, p.object_face, p.object_line),
    }
}

/// The walker: a pale placeholder figure standing on cell-bottom-centre `feet`.
/// The walker at `feet` (screen px): a 32 × 32 frame of Eris Esra's 16x32
/// template at `SCALE`, its bottom row on the feet line, centered. Rows:
/// facing down 0, right 2 (left is it mirrored), up 4. Walking shows walk
/// frame `floor(phase·2) mod 4`; standing, idle frame `floor(time·4) mod 4`.
pub fn draw_walker(art: &MapArt, feet: Vec2, w: &WalkerSprite) {
    let s = SCALE;
    draw_ellipse(feet.x, feet.y - s, 6.0 * s, 2.0 * s, 0.0, with_alpha(BLACK, 0.45));
    let (row, flip) = match w.facing {
        (0, -1) => (4, false),
        (1, 0) => (2, false),
        (-1, 0) => (2, true),
        _ => (0, false),
    };
    let (tex, frame) = if w.moving {
        (&art.walker.walk, w.phase.floor().rem_euclid(4.0) as i32)
    } else {
        (&art.walker.idle, (w.time * 4.0).floor().rem_euclid(4.0) as i32)
    };
    let src = Rect::new(frame as f32 * 32.0, row as f32 * 32.0, 32.0, 32.0);
    draw_texture_ex(
        tex,
        feet.x - 16.0 * s,
        feet.y - 31.0 * s,
        WHITE,
        DrawTextureParams { dest_size: Some(vec2(32.0 * s, 32.0 * s)), source: Some(src), flip_x: flip, ..Default::default() },
    );
}

/// Which variant an object at `at` shows, out of `n`.
pub fn variant(at: Pos, n: usize) -> usize {
    let h = (at.0 as u32).wrapping_mul(73_856_093) ^ (at.1 as u32).wrapping_mul(19_349_663);
    ((h ^ (h >> 13)) % n.max(1) as u32) as usize
}

/// An object: its cut sprite when the style has one, else the drawn
/// stand-in. Sprites stand bottom-aligned on the object's cells, centered
/// across them; decals are centered both ways.
pub fn draw_prop(art: &MapArt, style: Style, kind: ObjectKind, at: Pos, r: Rect, p: &Palette) {
    if let Some(src) = art.props.get(&style).and_then(|(t, rects)| rects.get(&kind).map(|v| (t, v[variant(at, v.len())]))) {
        let (tex, src) = src;
        let (w, h) = (src.w * SCALE, src.h * SCALE);
        let x = (r.x + (r.w - w) / 2.0).round();
        let y = if kind.decal() { (r.y + (r.h - h) / 2.0).round() } else { r.bottom() - h };
        if !kind.decal() {
            draw_ellipse(r.x + r.w / 2.0, r.bottom() - 2.0 * SCALE, w.min(r.w) / 2.0, 3.0 * SCALE, 0.0, with_alpha(BLACK, 0.35));
        }
        draw_texture_ex(tex, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(src), ..Default::default() });
        return;
    }
    draw_object(kind, r, p);
}

/// One pixel per cell, flat colors: for the overview and the minimap.
pub fn overview_image(map: &Map) -> Image {
    let p = palette(map.style);
    let mut img = Image::gen_image_color(map.w as u16, map.h as u16, p.void);
    for y in 0..map.h {
        for x in 0..map.w {
            let c = map.get((x, y));
            let col = match c.kind {
                Kind::Void => p.void,
                Kind::Floor => {
                    if map.style == Style::Dungeon && c.tone >= 4 {
                        p.face_lip
                    } else if map.style == Style::Dungeon && c.tone == 2 {
                        p.object_face
                    } else {
                        p.floor_fleck
                    }
                }
                Kind::Path => p.path_fleck,
                Kind::Stairs => p.stairs,
                Kind::WallTop | Kind::Under => p.top,
                Kind::WallFace | Kind::Panel => p.face_line,
                Kind::Tree => p.canopy_dark,
                Kind::Water => p.water_line,
                Kind::Object => p.object_top,
                Kind::Door | Kind::Hole => p.accent,
            };
            img.set_pixel(x as u32, y as u32, col);
        }
    }
    img
}

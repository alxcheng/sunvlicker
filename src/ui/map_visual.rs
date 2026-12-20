//! Generation data → visual data (T056). The generator says what each cell
//! *is* (floor of some tone, path, water, tree, wall, door…). This module
//! decides what is *drawn*:
//! - per cell, a stack of ground layers: a base tile, then autotile quarters
//!   that blend one ground into another (paths, water, lush grass, wall tops)
//! - the things drawn in row order with the walker: trees (two cells tall,
//!   head over the cell above), wall-edge rows, objects
//!
//! `map_render` only draws what this returns. Spec: docs/spec/world.md (Visual layer).

use crate::game::world::map::{AreaType, Cell, Kind, Map, Object, PortalKind, Pos, Style};
use crate::game::world::rooms::STAIR_DEPTH;
use crate::ui::map_tiles::{quarter_variant, slot};

/// One piece of atlas art for a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Art {
    /// A whole atlas slot.
    Tile(u16),
    /// Four 8 × 8 quarters (top-left, top-right, bottom-left, bottom-right),
    /// each from slot `base + v[i]`, the same quarter of that slot.
    Quarters { base: u16, v: [u16; 4] },
}

/// Everything drawn for one cell before the row-ordered things.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CellArt {
    /// Bottom to top.
    pub layers: Vec<Art>,
    /// A ▼ (true) or ▲ (false) sign over a stairwell door's top.
    pub stair_sign: Option<bool>,
    /// Darkening, 0..1 (stairwell depth).
    pub dark: f32,
    /// Dark lines where a face ends on the left / right.
    pub edge_left: bool,
    pub edge_right: bool,
    /// Shadow under a face above; shadow from a wall on the left.
    pub shadow_top: bool,
    pub shadow_left: bool,
}

/// A thing drawn in row order with the walker. Positions are unwrapped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Over {
    /// A walk-under row's wall top.
    Under(Pos),
    /// A tree: its stump on `at`, its head on the cell above. Drawn over the
    /// walker when the walker is in the row above (walking under the head).
    Tree { at: Pos, alt: bool },
    /// A standing object (not a decal), drawn at `at`.
    Object(Object, Pos),
}

/// Upright wall pieces: faces, the panel, doors in faces. They pick face
/// tiles, get end lines, and shade the ground under them.
pub fn face_like(k: Kind) -> bool {
    matches!(k, Kind::WallFace | Kind::Panel | Kind::Door)
}

/// Wall masses that shade the ground to their right. (Trees are props now
/// and shade nothing.)
pub fn massive(k: Kind) -> bool {
    matches!(k, Kind::WallTop | Kind::Under | Kind::WallFace | Kind::Panel)
}

/// Styles whose floor tone 4 is a lush-grass patch blended in with the
/// LUSH autotile, rather than a tile of its own.
pub fn lush_patches(style: Style) -> bool {
    style == Style::Forest
}

fn floor_tone(map: &Map, c: Cell) -> u16 {
    if map.area == AreaType::Stairwell {
        3
    } else {
        c.tone.min(5) as u16
    }
}

/// Autotile quarters at (x, y) for a mass whose cells satisfy `same`.
fn quarters(map: &Map, x: i32, y: i32, base: u16, same: &dyn Fn(&Map, Pos) -> bool) -> Art {
    let mut v = [0u16; 4];
    for (i, (qx, qy)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
        let (sx, sy) = (qx * 2 - 1, qy * 2 - 1);
        v[i] = quarter_variant(same(map, (x, y + sy)), same(map, (x + sx, y)), same(map, (x + sx, y + sy)));
    }
    Art::Quarters { base, v }
}

fn lush(map: &Map, p: Pos) -> bool {
    let c = map.get(map.wrap(p).unwrap_or(p));
    matches!(c.kind, Kind::Floor | Kind::Object) && c.tone == 4
}

/// What to draw for cell (x, y) (unwrapped; folded by the map).
pub fn cell(map: &Map, x: i32, y: i32) -> CellArt {
    let mut out = CellArt::default();
    let Some(wp) = map.wrap((x, y)) else { return out };
    let c = map.get(wp);
    let portal = || map.portals.iter().find(|p| p.at == wp).map(|p| p.kind);
    let layers = &mut out.layers;
    match c.kind {
        Kind::Void => {}
        Kind::Floor | Kind::Object => {
            let tone = floor_tone(map, c);
            layers.push(Art::Tile(slot::FLOOR + tone));
            if tone == 4 && lush_patches(map.style) {
                layers.push(quarters(map, x, y, slot::LUSH, &lush));
            }
        }
        Kind::Stairs => layers.push(Art::Tile(slot::STAIRS)),
        Kind::Hole => layers.push(Art::Tile(slot::HOLE)),
        Kind::Panel => layers.push(Art::Tile(slot::PANEL)),
        Kind::Path => {
            layers.push(Art::Tile(slot::FLOOR));
            layers.push(quarters(map, x, y, slot::PATH, &|m, p| matches!(m.kind(p), Kind::Path | Kind::Door | Kind::Hole)));
        }
        Kind::Water => {
            layers.push(Art::Tile(slot::FLOOR));
            layers.push(quarters(map, x, y, slot::WATER, &|m, p| m.kind(p) == Kind::Water));
        }
        Kind::WallTop => {
            layers.push(Art::Tile(slot::FLOOR + 3));
            layers.push(under_top(map, x, y));
        }
        // Floor now; its wall top is drawn over the walker later.
        Kind::Under => layers.push(Art::Tile(slot::FLOOR + floor_tone(map, map.get(map.wrap((x, y - 1)).unwrap_or(wp))))),
        // Plain ground under a tree; the tree itself is an `Over`.
        Kind::Tree => layers.push(Art::Tile(slot::FLOOR)),
        Kind::WallFace => {
            let below = map.kind((x, y + 1));
            let door_above = if below == Kind::Door { map.wrap((x, y + 1)).and_then(|b| map.portals.iter().find(|p| p.at == b)).map(|p| p.kind) } else { None };
            let s = match door_above {
                Some(PortalKind::Door) => slot::DOOR_TOP,
                Some(PortalKind::StairsDown | PortalKind::StairsUp) => slot::DOORWAY_TOP,
                Some(PortalKind::Elevator) => slot::LIFT_TOP,
                _ => match (!face_like(map.kind((x, y - 1))), !face_like(below)) {
                    (true, true) => slot::FACE_SINGLE,
                    (true, false) => slot::FACE_TOP,
                    (false, true) => slot::FACE_BOTTOM,
                    _ => slot::FACE_MID,
                },
            };
            layers.push(Art::Tile(s));
            if let Some(k @ (PortalKind::StairsDown | PortalKind::StairsUp)) = door_above {
                out.stair_sign = Some(k == PortalKind::StairsDown);
            }
        }
        Kind::Door => layers.push(Art::Tile(match portal() {
            Some(PortalKind::Door) => slot::DOOR_BOTTOM,
            Some(PortalKind::StairsDown | PortalKind::StairsUp) => slot::DOORWAY_BOTTOM,
            Some(PortalKind::Elevator) => slot::LIFT_BOTTOM,
            Some(PortalKind::Exit) => slot::EXIT,
            _ => slot::FLOOR,
        })),
    }
    if map.area == AreaType::Stairwell && matches!(c.kind, Kind::Floor | Kind::Stairs) {
        out.dark = c.tone as f32 / STAIR_DEPTH as f32 * 0.7;
    }
    if face_like(c.kind) {
        out.edge_left = !face_like(map.kind((x - 1, y)));
        out.edge_right = !face_like(map.kind((x + 1, y)));
    }
    if (c.kind.walkable() || c.kind == Kind::Object) && c.kind != Kind::Door && c.kind != Kind::Under {
        out.shadow_top = face_like(map.kind((x, y - 1)));
        out.shadow_left = massive(map.kind((x - 1, y)));
    }
    out
}

/// The wall top drawn over the walker on an Under cell.
pub fn under_top(map: &Map, x: i32, y: i32) -> Art {
    quarters(map, x, y, slot::WALL_TOP, &|m, p| m.kind(p).top() || m.kind(p) == Kind::Void)
}

/// The row-ordered things for cells x0..x1 × y0..y1 (unwrapped), each with
/// its sort key: `2·row + 1` for a thing whose bottom is in `row` (the
/// walker uses `2·row`, so in its own row it is covered).
pub fn overlays(map: &Map, x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, Over)> {
    let mut out = Vec::new();
    // One extra row below: a tree there has its head in view.
    for y in y0..=y1 {
        for x in x0..x1 {
            let Some(wp) = map.wrap((x, y)) else { continue };
            match map.kind(wp) {
                Kind::Under if y < y1 => out.push((2 * y + 1, Over::Under((x, y)))),
                Kind::Tree => out.push((2 * y + 1, Over::Tree { at: (x, y), alt: (wp.0 / 2 + wp.1) % 3 == 0 })),
                _ => {}
            }
        }
    }
    for o in map.objects.iter().filter(|o| !o.kind.decal()) {
        for kx in if map.wrap_x { -1..=1 } else { 0..=0 } {
            for ky in if map.wrap_y { -1..=1 } else { 0..=0 } {
                let at = (o.at.0 + kx * map.w, o.at.1 + ky * map.h);
                let seen = at.0 < x1 + 1 && at.0 + o.w > x0 - 1 && at.1 < y1 + 2 && at.1 + o.h > y0 - 1;
                if seen {
                    out.push((2 * (at.1 + o.h - 1) + 1, Over::Object(*o, at)));
                }
            }
        }
    }
    out.sort_by_key(|l| l.0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::world::map::MapId;
    use crate::game::world::world::{generate, Params};

    #[test]
    fn every_tree_is_a_two_cell_prop_over_plain_ground() {
        let p = Params::default();
        let m = generate(&MapId::Forest { seed: 3 }, &p);
        let over = overlays(&m, 0, 0, m.w, m.h);
        let trees = m.cells.iter().filter(|c| c.kind == Kind::Tree).count();
        let drawn = over.iter().filter(|(_, o)| matches!(o, Over::Tree { at, .. } if at.1 < m.h)).count();
        assert_eq!(trees, drawn);
        // Under a tree: only the plain floor tile.
        let t = (0..m.h).flat_map(|y| (0..m.w).map(move |x| (x, y))).find(|&q| m.kind(q) == Kind::Tree).expect("a tree");
        assert_eq!(cell(&m, t.0, t.1).layers, vec![Art::Tile(slot::FLOOR)]);
        // A tree's key is above the walker's in the row over it: its head covers the walker there.
        let (key, _) = over.iter().find(|(_, o)| matches!(o, Over::Tree { at, .. } if *at == t)).expect("drawn");
        assert!(*key > 2 * (t.1 - 1));
    }

    #[test]
    fn lush_grass_blends_with_autotile_quarters() {
        let p = Params::default();
        let m = generate(&MapId::Forest { seed: 3 }, &p);
        let lushes: Vec<CellArt> = (0..m.h).flat_map(|y| (0..m.w).map(move |x| (x, y))).filter(|&q| lush(&m, q)).map(|q| cell(&m, q.0, q.1)).collect();
        assert!(!lushes.is_empty());
        for a in &lushes {
            assert!(matches!(a.layers.as_slice(), [Art::Tile(_), Art::Quarters { base: slot::LUSH, .. }]));
        }
        // Some patch edge uses an edge variant (not all fill).
        assert!(lushes.iter().any(|a| matches!(a.layers[1], Art::Quarters { v, .. } if v.iter().any(|&q| q != 0))));
    }
}

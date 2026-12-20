//! Rules every generated map must keep. Used by unit tests (over many
//! seeds) and by the dev scene's checks. Spec: docs/spec/world.md (Rules).

use super::dungeon::walk_mask;
use super::map::{Kind, Map, PortalKind};
use super::shape;

/// Broken rules, one message each.
pub fn check(map: &Map) -> Vec<String> {
    let mut out = Vec::new();
    let fh = map.face_h;
    if !map.walkable(map.start) || map.portal_at(map.start).is_some() {
        out.push(format!("start {:?} is not plain walkable ground", map.start));
    }

    // Everything walkable can be reached from the start.
    let mask = walk_mask(map);
    let seen = shape::flood(&mask, map.start, |i| mask.open[i]);
    let lost = mask.open.iter().zip(&seen).filter(|(o, s)| **o && !**s).count();
    if lost > 0 {
        out.push(format!("{lost} walkable cells can't be reached from the start"));
    }

    for p in &map.portals {
        let k = map.kind(p.at);
        if !matches!(k, Kind::Door | Kind::Hole) {
            out.push(format!("portal {:?} at {:?} sits on {k:?}", p.tag, p.at));
        }
        let d = shape::delta(p.at, p.arrive, (if map.wrap_x { map.w } else { 0 }, if map.wrap_y { map.h } else { 0 }));
        if d.0.abs() + d.1.abs() != 1 || !map.walkable(p.arrive) || map.portal_at(p.arrive).is_some() {
            out.push(format!("portal {:?}: arrival {:?} is not plain ground next to it", p.tag, p.arrive));
        }
        let (x, y) = p.at;
        let side = |k: Kind| map.kind((x - 1, y)) == k && map.kind((x + 1, y)) == k;
        let ok = match p.kind {
            // In a wall face: faces either side, a face (or the top) above.
            PortalKind::Door | PortalKind::StairsDown | PortalKind::StairsUp | PortalKind::Elevator => {
                side(Kind::WallFace) && map.kind((x, y - 1)) == if fh >= 2 { Kind::WallFace } else { Kind::WallTop }
            }
            // In a bottom wall: wall top either side.
            PortalKind::Exit => [x - 1, x + 1].iter().all(|&sx| map.kind((sx, y)).top() || map.kind((sx, y)) == Kind::Tree),
            PortalKind::Ruin | PortalKind::Hollow => side(Kind::Object) && map.kind((x, y - 1)) == Kind::Object,
            PortalKind::Hole => side(Kind::Floor) || side(Kind::Path),
        };
        if !ok {
            out.push(format!("portal {:?} ({:?}) at {:?} is not in the right kind of wall", p.tag, p.kind, p.at));
        }
    }

    // 3/4 view: anything walkable under a wall shows a full face, then a top;
    // under trees, a trunk row then canopy.
    let massive = |k: Kind| k.wall() || k == Kind::Door;
    let mut face_errors = 0;
    let mut thin = 0;
    for y in 0..map.h {
        for x in 0..map.w {
            let here = map.kind((x, y));
            if !here.walkable() || here == Kind::Door || here == Kind::Under {
                continue;
            }
            let up = map.kind((x, y - 1));
            if up == Kind::WallTop {
                face_errors += 1;
            }
            // (A doorway in an object, like the ruin, has the object above it instead.)
            let in_object = up == Kind::Door && map.kind((x, y - 2)) == Kind::Object;
            if matches!(up, Kind::WallFace | Kind::Panel | Kind::Door) && !in_object {
                let full = (1..=fh).all(|k| matches!(map.kind((x, y - k)), Kind::WallFace | Kind::Panel | Kind::Door));
                if !full || !map.kind((x, y - fh - 1)).top() {
                    face_errors += 1;
                }
            }
            // A wall or clump between this cell and open ground above must be
            // at least fh + 1 tall.
            if massive(up) {
                let mut len = 0;
                while massive(map.kind((x, y - 1 - len))) && len < map.h {
                    len += 1;
                }
                if len <= fh && map.walkable((x, y - 1 - len)) && map.kind((x, y - 1 - len)) != Kind::Door && map.kind((x, y - 1 - len)) != Kind::Under {
                    thin += 1;
                }
            }
        }
    }
    let bad_under = (0..map.h).flat_map(|y| (0..map.w).map(move |x| (x, y))).filter(|&(x, y)| map.kind((x, y)) == Kind::Under && !matches!(map.kind((x, y - 1)), Kind::Floor | Kind::Path | Kind::Stairs)).count();
    if bad_under > 0 {
        out.push(format!("{bad_under} walk-under cells without ground above them"));
    }
    if face_errors > 0 {
        out.push(format!("{face_errors} cells under a wall don't show a full face and top"));
    }
    if thin > 0 {
        out.push(format!("{thin} walls are too thin to show a top"));
    }
    out
}

/// Measures of a map, for tuning and tests.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Metrics {
    pub walkable: usize,
    /// Walkable cells with at least `OPEN_RADIUS` walkable (or object) cells
    /// in every direction (Chebyshev): the "big open space" measure.
    pub open_cells: usize,
    /// Walkable cells in a passage at most 2 wide on some axis.
    pub narrow_cells: usize,
    pub portals: usize,
}

pub const OPEN_RADIUS: i32 = 2;

pub fn metrics(map: &Map) -> Metrics {
    let mut m = Metrics { portals: map.portals.len(), ..Metrics::default() };
    let walk = |x: i32, y: i32| map.walkable((x, y));
    for y in 0..map.h {
        for x in 0..map.w {
            if !walk(x, y) {
                continue;
            }
            m.walkable += 1;
            let r = OPEN_RADIUS;
            // Objects (statues, furniture) stand in open space; they don't close it.
            let space = |x: i32, y: i32| walk(x, y) || map.kind((x, y)) == Kind::Object;
            if (-r..=r).all(|dy| (-r..=r).all(|dx| space(x + dx, y + dy))) {
                m.open_cells += 1;
            }
            // Width of the passage across each axis (runs capped at 3).
            let run = |dx: i32, dy: i32| {
                let mut n = 1;
                for sgn in [-1, 1] {
                    let mut k = 1;
                    while k <= 2 && walk(x + dx * k * sgn, y + dy * k * sgn) {
                        n += 1;
                        k += 1;
                    }
                }
                n
            };
            if run(1, 0).min(run(0, 1)) <= 2 {
                m.narrow_cells += 1;
            }
        }
    }
    m
}

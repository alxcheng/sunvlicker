//! Dungeon floors. Structures: halls (the big open spaces), rooms, horizontal
//! corridors (a wall face along their north side, where doors go), vertical
//! corridors (thin wall tops on both sides), and doors to sub-maps: rooms,
//! the stairwells up and down, the elevator.
//! Spec: docs/spec/world.md (Dungeon floor).

use super::map::{AreaType, CellRect, Kind, Map, MapId, ObjectKind, Portal, PortalKind, Pos, Style, Tag};
use super::rng::{derive, Rng};
use super::shape::{self, Mask};

#[derive(Debug, Clone, PartialEq)]
pub struct DungeonParams {
    pub w: i32,
    pub h: i32,
    /// Big rooms (14–22 × 9–13).
    pub halls: i32,
    /// Medium rooms (7–12 × 5–9).
    pub rooms: i32,
    /// Chance to keep each graph edge beyond the spanning tree (loops).
    pub loops: f32,
    /// One room door per this many cells of corridor wall that can take one.
    pub door_every: i32,
    pub floors: i32,
    /// Wall face height in cells.
    pub face_h: i32,
    /// Rows of pillars in halls.
    pub pillars: bool,
}

impl Default for DungeonParams {
    fn default() -> Self {
        Self { w: 72, h: 54, halls: 2, rooms: 7, loops: 0.3, door_every: 9, floors: 4, face_h: 2, pillars: true }
    }
}

/// Floor tones: rooms 0–1, corridors 2, halls 4–5 (a checker of big slabs).
pub const TONE_CORRIDOR: u8 = 2;
pub const TONE_HALL: u8 = 4;

/// Generates floor `floor` of the dungeon with seed `seed`. `root` is the
/// world seed (floor 0's exit leads to its forest).
pub fn floor(seed: u64, floor: i32, root: u64, p: &DungeonParams) -> Map {
    // A layout without room for the special doors is thrown away and redone.
    for attempt in 0..20 {
        let mut rng = Rng::new(derive(seed, 100 + floor as u64 + attempt * 1000));
        if let Some(m) = try_floor(seed, floor, root, p, &mut rng) {
            return m;
        }
    }
    panic!("no dungeon floor after 20 attempts (seed {seed}, floor {floor}, {p:?})");
}

fn try_floor(seed: u64, floor: i32, root: u64, p: &DungeonParams, rng: &mut Rng) -> Option<Map> {
    let id = MapId::Floor { seed, floor };
    let fh = p.face_h.max(1);
    let mut mask = Mask::new(p.w, p.h, false, false);
    let mut map = Map::new(id.clone(), AreaType::DungeonFloor, Style::Dungeon, p.w, p.h, Kind::WallTop);
    map.face_h = fh;
    map.name = format!("FLOOR {}", floor + 1);

    // 1. Rooms: halls first, by rejection sampling, spaced so walls between
    //    them are thick enough to show a top above every face.
    let mut rooms: Vec<(CellRect, bool)> = Vec::new();
    for (count, hall) in [(p.halls, true), (p.rooms, false)] {
        for _ in 0..count {
            for _ in 0..300 {
                let (w, h) = if hall { (rng.range(14, 22), rng.range(9, 13)) } else { (rng.range(7, 12), rng.range(5, 9)) };
                let (lo_x, hi_x) = (2, p.w - 2 - w);
                let (lo_y, hi_y) = (fh + 2, p.h - 2 - h);
                if hi_x < lo_x || hi_y < lo_y {
                    break;
                }
                let r = CellRect::new(rng.range(lo_x, hi_x), rng.range(lo_y, hi_y), w, h);
                if rooms.iter().all(|(o, _)| !r.grow(3, fh + 2).overlaps(o)) {
                    rooms.push((r, hall));
                    break;
                }
            }
        }
    }
    if rooms.len() < 3 {
        return None;
    }
    // The first hall is always one plain open space.
    let mut pillars = Vec::new();
    for (i, &(r, hall)) in rooms.iter().enumerate() {
        pillars.extend(carve_room(&mut mask, r, hall, fh, p.pillars && i > 0, rng));
    }

    // 2. Graph between room centers.
    let centers: Vec<Pos> = rooms.iter().map(|(r, _)| r.center()).collect();
    let edges = shape::graph(&centers, (0, 0), p.loops, rng);

    // 3. Corridors: straight where two rooms overlap on an axis, else L or Z
    //    shapes of horizontal and vertical pieces.
    let mut corridors: Vec<(CellRect, bool)> = Vec::new();
    for &(a, b, tree) in &edges {
        let (ra, ha) = rooms[a];
        let (rb, hb) = rooms[b];
        let wd = if tree && (ha || hb) { rng.range(2, 3) } else { 2 };
        corridor(&mut corridors, ra, rb, wd, rng);
    }
    for &(r, _) in &corridors {
        mask.fill(r.x, r.y, r.w, r.h, true);
    }

    // 4. Pillars stand; then, until nothing changes, one-cell oddities go
    //    (wall fins, dead-end nubs, one-wide gaps) and walls too thin to show
    //    a top are opened; 5. anything cut off is filled.
    for r in &pillars {
        mask.fill(r.x, r.y, r.w, r.h, false);
    }
    let pillar = |q: Pos| pillars.iter().any(|r| r.contains(q));
    let mut thin = 0;
    for _ in 0..10 {
        let tidied = shape::tidy(&mut mask, &pillar);
        let opened = shape::repair_thin(&mut mask, fh);
        thin += opened;
        if tidied + opened == 0 {
            break;
        }
    }
    let reach = shape::flood(&mask, centers[0], |i| mask.open[i]);
    for (i, r) in reach.iter().enumerate() {
        if !r {
            mask.open[i] = false;
        }
    }

    // 6. Skin, and floor texture by structure.
    shape::skin(&mut map, &mask, fh, Kind::WallTop, Kind::WallFace, Kind::Floor);
    for y in 0..p.h {
        for x in 0..p.w {
            if map.kind((x, y)) != Kind::Floor {
                continue;
            }
            let tone = match rooms.iter().find(|(r, _)| r.contains((x, y))) {
                Some((_, true)) => TONE_HALL + ((x / 2 + y / 2) % 2) as u8,
                Some((_, false)) => u8::from(rng.chance(0.12)),
                None => TONE_CORRIDOR,
            };
            map.set((x, y), super::map::Cell { kind: Kind::Floor, tone });
        }
    }

    // 7. A statue in the middle of some halls.
    for &(r, hall) in &rooms {
        let (cx, cy) = r.center();
        let at = (cx - 1, cy - 1);
        let free = (at.0 - 1..at.0 + 3).all(|x| (at.1 - 1..at.1 + 3).all(|y| map.kind((x, y)) == Kind::Floor));
        if hall && free && rng.chance(0.6) {
            map.add_object(ObjectKind::Statue, at, 2, 2);
        }
    }

    // 8. Doors in faces.
    place_doors(&mut map, &rooms, &corridors, seed, floor, root, p, rng)?;

    // 9. Now and then a picture, portrait or blank sign hung on a face.
    let mut last = (-99, -99);
    for y in 0..p.h {
        for x in 0..p.w {
            if map.kind((x, y)) != Kind::WallFace || map.kind((x, y + 1)) != Kind::Floor || (x - last.0).abs() + (y - last.1).abs() < 6 {
                continue;
            }
            if map.portals.iter().any(|q| (q.at.0 - x).abs() <= 2 && (q.at.1 - y).abs() <= fh) || !rng.chance(0.06) {
                continue;
            }
            let (k, w) = *rng.pick(&[(ObjectKind::Picture, 2), (ObjectKind::Portrait, 1), (ObjectKind::Sign, 2)]);
            if (0..w).all(|dx| map.kind((x + dx, y + 1)) == Kind::Floor) && super::rooms::hang(&mut map, k, (x, y - fh + 1), w) {
                last = (x, y);
            }
        }
    }
    shape::undersides(&mut map);

    map.notes.rooms = rooms;
    map.notes.edges = edges.iter().map(|&(a, b, t)| (centers[a], centers[b], t)).collect();
    map.notes.corridors = corridors;
    map.notes.thin_opened = thin;
    Some(map)
}

/// Opens a room's cells: a rectangle, a cross (corners cut), or an L (one
/// corner cut); halls may get rows of pillars, each one cell wide and
/// `fh + 1` tall so it shows a top above its face (returned, to stand after tidying).
fn carve_room(mask: &mut Mask, r: CellRect, hall: bool, fh: i32, pillars: bool, rng: &mut Rng) -> Vec<CellRect> {
    let mut out = Vec::new();
    mask.fill(r.x, r.y, r.w, r.h, true);
    let roll = rng.f32();
    if (hall && roll < 0.35) || (!hall && roll < 0.15 && r.w >= 9 && r.h >= 7) {
        // Cross: all four corners cut.
        let (cw, ch) = (r.w / 4, r.h / 4);
        for (x, y) in [(r.x, r.y), (r.right() - cw, r.y), (r.x, r.bottom() - ch), (r.right() - cw, r.bottom() - ch)] {
            mask.fill(x, y, cw, ch, false);
        }
    } else if !hall && roll < 0.4 {
        // L: one corner cut.
        let (cw, ch) = (r.w / 2, r.h / 2);
        let x = if rng.chance(0.5) { r.x } else { r.right() - cw };
        let y = if rng.chance(0.5) { r.y } else { r.bottom() - ch };
        mask.fill(x, y, cw, ch, false);
    }
    if hall && pillars && rng.chance(0.7) {
        // A colonnade under the top wall; a second along the bottom only if
        // at least 5 open rows stay between them.
        let mut rows = vec![r.y + 2];
        if r.h >= 2 * (fh + 1) + 8 {
            rows.push(r.bottom() - 2 - fh);
        }
        for &py in &rows {
            let mut px = r.x + 2;
            while px <= r.right() - 3 {
                out.push(CellRect::new(px, py, 1, fh + 1));
                px += 4;
            }
        }
    }
    out
}

/// Where a corridor `wd` wide may meet a room spanning `lo..hi` on an axis:
/// flush with one of its walls, or at least 2 cells in from both. Never 1 in,
/// which leaves a one-cell sliver of wall beside the opening (T047).
fn lane_ok(lo: i32, hi: i32, wd: i32, x: i32) -> bool {
    x == lo || x == hi - wd || (x >= lo + 2 && x <= hi - 2 - wd)
}

/// A random lane for every room in `spans`; None if there is none.
fn lane(spans: &[(i32, i32)], wd: i32, rng: &mut Rng) -> Option<i32> {
    let lo = spans.iter().map(|s| s.0).max()?;
    let hi = spans.iter().map(|s| s.1).min()?;
    let ok: Vec<i32> = (lo..=hi - wd).filter(|&x| spans.iter().all(|&(l, h)| lane_ok(l, h, wd, x))).collect();
    (!ok.is_empty()).then(|| *rng.pick(&ok))
}

/// Corridor pieces joining two rooms, `wd` wide. Each piece is horizontal
/// (true) or vertical; pieces overlap at their corners.
fn corridor(out: &mut Vec<(CellRect, bool)>, ra: CellRect, rb: CellRect, wd: i32, rng: &mut Rng) {
    let h = |out: &mut Vec<_>, x0: i32, x1: i32, y: i32| out.push((CellRect::new(x0.min(x1), y, (x1 - x0).abs() + wd, wd), true));
    let v = |out: &mut Vec<_>, x: i32, y0: i32, y1: i32| out.push((CellRect::new(x, y0.min(y1), wd, (y1 - y0).abs() + wd), false));
    let xs = |r: CellRect| (r.x, r.right());
    let ys = |r: CellRect| (r.y, r.bottom());
    // Straight, where the rooms share enough of an axis.
    if let Some(x) = lane(&[xs(ra), xs(rb)], wd, rng) {
        return v(out, x, ra.center().1, rb.center().1);
    }
    if let Some(y) = lane(&[ys(ra), ys(rb)], wd, rng) {
        return h(out, ra.center().0, rb.center().0, y);
    }
    let inside = |r: CellRect, rng: &mut Rng| {
        let x = lane(&[xs(r)], wd, rng).unwrap_or(r.x);
        let y = lane(&[ys(r)], wd, rng).unwrap_or(r.y);
        (x, y)
    };
    let (a, b) = (inside(ra, rng), inside(rb, rng));
    if (b.0 - a.0).abs() > 10 && rng.chance(0.3) {
        // Z: across, down, across.
        let lo = a.0.min(b.0) + 3;
        let hi = a.0.max(b.0) - 3;
        let mx = rng.range(lo, hi);
        h(out, a.0, mx, a.1);
        v(out, mx, a.1, b.1);
        h(out, mx, b.0, b.1);
    } else if rng.chance(0.5) {
        h(out, a.0, b.0, a.1);
        v(out, b.0, a.1, b.1);
    } else {
        v(out, a.0, a.1, b.1);
        h(out, a.0, b.0, b.1);
    }
}

/// A cell that can take a door: the bottom cell of a full-height face, in a
/// straight stretch of wall (faces left and right, floor in front of all three).
pub fn door_spot(map: &Map, (x, y): Pos) -> bool {
    let fh = map.face_h;
    (-1..=1).all(|dx| map.kind((x + dx, y)) == Kind::WallFace && map.kind((x + dx, y + 1)) == Kind::Floor)
        && (1..fh).all(|k| map.kind((x, y - k)) == Kind::WallFace)
        && map.kind((x, y - fh)) == Kind::WallTop
}

#[allow(clippy::too_many_arguments)]
fn place_doors(
    map: &mut Map,
    rooms: &[(CellRect, bool)],
    corridors: &[(CellRect, bool)],
    seed: u64,
    floor: i32,
    root: u64,
    p: &DungeonParams,
    rng: &mut Rng,
) -> Option<()> {
    let mut spots: Vec<Pos> = Vec::new();
    for y in 0..map.h {
        for x in 0..map.w {
            if door_spot(map, (x, y)) {
                spots.push((x, y));
            }
        }
    }
    rng.shuffle(&mut spots);
    let in_room = |s: Pos| rooms.iter().position(|(r, _)| r.contains((s.0, s.1 + 1)));
    // Corridor spots: in front of a horizontal corridor piece, outside rooms.
    let corridor_spots: Vec<Pos> = spots
        .iter()
        .copied()
        .filter(|&s| in_room(s).is_none() && corridors.iter().any(|(r, horiz)| *horiz && r.contains((s.0, s.1 + 1))))
        .collect();

    let mut chosen: Vec<(Pos, PortalKind, Tag, MapId, Tag)> = Vec::new();
    let spaced = |chosen: &[(Pos, PortalKind, Tag, MapId, Tag)], s: Pos, gap: i32| chosen.iter().all(|c| (c.0 .0 - s.0).abs().max((c.0 .1 - s.1).abs()) >= gap);

    // The way up (or out) first; the way down as far from it as possible;
    // the elevator about halfway between.
    let up = *spots.first()?;
    let (up_kind, up_tag, up_to, up_to_tag) = if floor == 0 {
        (PortalKind::StairsUp, Tag::Exit, MapId::Forest { seed: root }, Tag::Ruin)
    } else {
        (PortalKind::StairsUp, Tag::StairsUp, MapId::Stairwell { seed, upper: floor - 1 }, Tag::Lower)
    };
    chosen.push((up, up_kind, up_tag, up_to, up_to_tag));
    let mask = walk_mask(map);
    let dist = shape::distance(&mask, |i| mask.pos(i) == (up.0, up.1 + 1), true);
    let d = |s: Pos| dist[(s.1 + 1) as usize * map.w as usize + s.0 as usize];
    let far = spots.iter().copied().filter(|&s| spaced(&chosen, s, 6) && d(s) < i32::MAX).max_by_key(|&s| d(s))?;
    if floor < p.floors - 1 {
        chosen.push((far, PortalKind::StairsDown, Tag::StairsDown, MapId::Stairwell { seed, upper: floor }, Tag::Upper));
    }
    let half = d(far) / 2;
    let mid = spots.iter().copied().filter(|&s| spaced(&chosen, s, 6) && d(s) < i32::MAX).min_by_key(|&s| (d(s) - half).abs())?;
    chosen.push((mid, PortalKind::Elevator, Tag::Elevator, MapId::Elevator { seed }, Tag::Out));

    // Room doors: along horizontal corridors, then some in rooms' walls.
    let target = (corridor_spots.len() as i32 / p.door_every.max(1)).max(1);
    let mut n = 0u16;
    let room_door = |chosen: &mut Vec<_>, s: Pos, n: &mut u16| {
        let tag = Tag::Room(*n);
        chosen.push((s, PortalKind::Door, tag, MapId::Room { parent: Box::new(map.id.clone()), via: tag }, Tag::Out));
        *n += 1;
    };
    for &s in &corridor_spots {
        if (n as i32) < target && spaced(&chosen, s, 5) {
            room_door(&mut chosen, s, &mut n);
        }
    }
    for i in 0..rooms.len() {
        if rng.chance(0.5) {
            if let Some(&s) = spots.iter().find(|&&s| in_room(s) == Some(i) && spaced(&chosen, s, 5)) {
                room_door(&mut chosen, s, &mut n);
            }
        }
    }
    // At least three room doors on every floor.
    for &s in &spots {
        if n < 3 && spaced(&chosen, s, 5) {
            room_door(&mut chosen, s, &mut n);
        }
    }

    for (at, kind, tag, to, to_tag) in chosen {
        map.set_kind(at, Kind::Door);
        map.portals.push(Portal { at, arrive: (at.0, at.1 + 1), kind, tag, to, to_tag });
    }
    map.start = (up.0, up.1 + 1);
    Some(())
}

/// Walkable cells as a mask (for distances).
pub fn walk_mask(map: &Map) -> Mask {
    let mut m = Mask::new(map.w, map.h, map.wrap_x, map.wrap_y);
    for y in 0..map.h {
        for x in 0..map.w {
            m.set((x, y), map.walkable((x, y)));
        }
    }
    m
}

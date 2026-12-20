//! The town off the forest's road: a jittered grid of streets around blocks.
//! Most blocks are buildings (wall masses whose faces carry shop fronts and
//! doors into rooms); some are open plazas, a few with a flight of steps.
//! Spec: docs/spec/world.md (Town).

use super::map::{AreaType, Cell, CellRect, Kind, Map, MapId, ObjectKind, Portal, PortalKind, Pos, Style, Tag};
use super::rng::{derive, Rng};
use super::rooms;
use super::shape::{self, Mask};

#[derive(Debug, Clone, PartialEq)]
pub struct TownParams {
    pub w: i32,
    pub h: i32,
    /// Street width range.
    pub street: (i32, i32),
    /// Block size ranges.
    pub block_w: (i32, i32),
    pub block_h: (i32, i32),
    /// Chance a block is an open plaza.
    pub plazas: f32,
}

impl Default for TownParams {
    fn default() -> Self {
        Self { w: 72, h: 54, street: (3, 4), block_w: (9, 14), block_h: (8, 11), plazas: 0.25 }
    }
}

/// Floor tones: 0 paving, 1 cracked, 2 plaza checker, 3 plain, 4 lit (in
/// front of a door), 5 half lit.
pub const TONE_PLAZA: u8 = 2;
pub const TONE_LIT: u8 = 4;

pub fn town(seed: u64, p: &TownParams, fh: i32) -> Map {
    for attempt in 0..20 {
        let mut rng = Rng::new(derive(seed, 500 + attempt * 1000));
        if let Some(m) = try_town(seed, p, fh, &mut rng) {
            return m;
        }
    }
    panic!("town generation failed for seed {seed}");
}

/// Splits `lo..hi` into street, block, street, … , street: the blocks' (start, len).
fn bands(lo: i32, hi: i32, street: (i32, i32), block: (i32, i32), rng: &mut Rng) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    let mut at = lo + rng.range(street.0, street.1);
    loop {
        let len = rng.range(block.0, block.1);
        let next = at + len + street.0;
        if next > hi {
            break;
        }
        out.push((at, len));
        at += len + rng.range(street.0, street.1);
    }
    out
}

fn try_town(seed: u64, p: &TownParams, fh: i32, rng: &mut Rng) -> Option<Map> {
    let (w, h) = (p.w, p.h);
    let mut mask = Mask::new(w, h, false, false);
    // Open inside a border: 2 cells on the sides and bottom, fh + 2 on top
    // so the top row of buildings shows its faces.
    let top = fh + 2;
    mask.fill(2, top, w - 4, h - top - 2, true);

    // 1. Blocks between streets; each a building, two buildings with an
    //    alley, or a plaza.
    let cols = bands(2, w - 2, p.street, p.block_w, rng);
    let rows = bands(top, h - 2, p.street, p.block_h, rng);
    let mut plazas: Vec<CellRect> = Vec::new();
    let mut buildings: Vec<CellRect> = Vec::new();
    for &(y, bh) in &rows {
        for &(x, bw) in &cols {
            let r = CellRect::new(x, y, bw, bh);
            if rng.chance(p.plazas) {
                plazas.push(r);
            } else if bw >= 12 && rng.chance(0.4) {
                let left = rng.range(5, bw - 7);
                buildings.push(CellRect::new(x, y, left, bh));
                buildings.push(CellRect::new(x + left + 2, y, bw - left - 2, bh));
            } else {
                buildings.push(r);
            }
        }
    }
    if plazas.is_empty() || buildings.len() < 4 {
        return None;
    }
    for b in &buildings {
        mask.fill(b.x, b.y, b.w, b.h, false);
        // Some lose a corner.
        if b.w >= 7 && b.h >= 7 && rng.chance(0.3) {
            let (cw, ch) = (b.w / 2, b.h / 2 - 1);
            let cx = if rng.chance(0.5) { b.x } else { b.right() - cw };
            mask.fill(cx, b.bottom() - ch, cw, ch, true);
        }
    }

    // 2. The road out: a gap in the bottom border below a street.
    let road_x = cols.first().map(|c| c.0 - 2).unwrap_or(3).max(2);
    let road_x = cols.iter().map(|c| c.0 + c.1).find(|&x| x > w / 3).unwrap_or(road_x);
    mask.fill(road_x, h - 2, 3, 1, true);
    mask.set((road_x + 1, h - 1), true);

    // 3. Tidy, thin walls, reachability (as on dungeon floors).
    for _ in 0..10 {
        let tidied = shape::tidy(&mut mask, &|q: Pos| q.1 >= h - 2);
        let opened = shape::repair_thin(&mut mask, fh);
        if tidied + opened == 0 {
            break;
        }
    }
    let start = (road_x + 1, h - 2);
    if !mask.get(start) {
        return None;
    }
    let reach = shape::flood(&mask, start, |i| mask.open[i]);
    for (i, r) in reach.iter().enumerate() {
        if !r {
            mask.open[i] = false;
        }
    }

    // 4. Skin and floor tones.
    let mut map = Map::new(MapId::Town { seed }, AreaType::Town, Style::Town, w, h, Kind::WallTop);
    map.face_h = fh;
    map.name = "TOWN".to_owned();
    shape::skin(&mut map, &mask, fh, Kind::WallTop, Kind::WallFace, Kind::Floor);
    for y in 0..h {
        for x in 0..w {
            if map.kind((x, y)) != Kind::Floor {
                continue;
            }
            let tone = if plazas.iter().any(|r| r.contains((x, y))) {
                TONE_PLAZA
            } else if rng.chance(0.1) {
                1
            } else if rng.chance(0.05) {
                3
            } else {
                0
            };
            map.set((x, y), Cell { kind: Kind::Floor, tone });
        }
    }
    // Steps across the middle of some plazas.
    for r in &plazas {
        if r.h >= 7 && rng.chance(0.5) {
            let sy = r.y + r.h / 2 - 1;
            for x in r.x + 1..r.right() - 1 {
                for y in sy..sy + 2 {
                    if map.kind((x, y)) == Kind::Floor {
                        map.set((x, y), Cell { kind: Kind::Stairs, tone: 0 });
                    }
                }
            }
        }
    }

    // 5. The road portal back to the forest.
    let road = (road_x + 1, h - 1);
    map.set_kind(road, Kind::Door);
    map.portals.push(Portal { at: road, arrive: start, kind: PortalKind::Exit, tag: Tag::Road, to: MapId::Forest { seed }, to_tag: Tag::Road });
    map.start = start;

    // 6. Doors in faces, spaced, lit in front.
    let mut spots: Vec<Pos> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&q| super::dungeon::door_spot(&map, q)).collect();
    rng.shuffle(&mut spots);
    let want = (spots.len() / 6).clamp(4, 14);
    let mut n = 0u16;
    for s in spots {
        if n as usize >= want {
            break;
        }
        if map.portals.iter().any(|q| (q.at.0 - s.0).abs().max((q.at.1 - s.1).abs()) < 4) {
            continue;
        }
        let tag = Tag::Room(n);
        map.set_kind(s, Kind::Door);
        let arrive = (s.0, s.1 + 1);
        map.portals.push(Portal { at: s, arrive, kind: PortalKind::Door, tag, to: MapId::Room { parent: Box::new(map.id.clone()), via: tag }, to_tag: Tag::Out });
        for dx in -1..=1 {
            let q = (s.0 + dx, s.1 + 1);
            if map.kind(q) == Kind::Floor {
                map.set(q, Cell { kind: Kind::Floor, tone: if dx == 0 { TONE_LIT } else { TONE_LIT + 1 } });
            }
        }
        n += 1;
    }
    if n < 3 {
        return None;
    }

    // 7. Shop fronts, windows and signs hung on faces, away from doors.
    for _ in 0..w * h / 25 {
        let q = (rng.range(2, w - 3), rng.range(top, h - 3));
        if map.kind(q) != Kind::WallFace || map.kind((q.0, q.1 + 1)) != Kind::Floor {
            continue;
        }
        if map.portals.iter().any(|o| (o.at.0 - q.0).abs() <= 2 && (o.at.1 - q.1).abs() <= fh) {
            continue;
        }
        let (k, kw) = *rng.pick(&[(ObjectKind::Picture, 2), (ObjectKind::Portrait, 1), (ObjectKind::Sign, 1), (ObjectKind::Mirror, 2)]);
        if (0..kw).all(|dx| map.kind((q.0 + dx, q.1 + 1)) == Kind::Floor) {
            rooms::hang(&mut map, k, (q.0, q.1 - fh + 1), kw);
        }
    }

    // 8. Poles at street edges, fences along plaza edges.
    for _ in 0..w * h / 60 {
        let q = (rng.range(3, w - 4), rng.range(top, h - 4));
        let by_wall = shape::DIRS.iter().any(|d| map.kind((q.0 + d.0, q.1 + d.1)).wall());
        let kind = if plazas.iter().any(|r| r.contains(q)) { ObjectKind::Fence } else if by_wall { ObjectKind::Pole } else { continue };
        let near_door = map.portals.iter().any(|o| (o.arrive.0 - q.0).abs() + (o.arrive.1 - q.1).abs() <= 2);
        if !near_door {
            rooms::try_object(&mut map, kind, q, 1, 1, start);
        }
    }

    map.notes.rooms = buildings.into_iter().map(|b| (b, false)).chain(plazas.into_iter().map(|r| (r, true))).collect();
    shape::undersides(&mut map);
    Some(map)
}

//! Small sub-maps: rooms behind doors (and hollow trees, burrows), the
//! stairwell between two floors, and the elevator car.
//! Spec: docs/spec/world.md (Sub-maps).

use super::map::{AreaType, Cell, Kind, Map, MapId, ObjectKind, Portal, PortalKind, Pos, Style, Tag};
use super::rng::Rng;
use super::shape::{self, Mask};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomKind {
    Closet,
    Cell,
    Office,
    Chapel,
    Storeroom,
    Hollow,
    Burrow,
    Bedroom,
    Bathroom,
    Lounge,
    /// A convenience store, off the town's streets.
    Store,
}

impl RoomKind {
    pub fn name(self) -> &'static str {
        match self {
            RoomKind::Closet => "CLOSET",
            RoomKind::Cell => "CELL",
            RoomKind::Office => "OFFICE",
            RoomKind::Chapel => "CHAPEL",
            RoomKind::Storeroom => "STOREROOM",
            RoomKind::Hollow => "HOLLOW",
            RoomKind::Burrow => "BURROW",
            RoomKind::Bedroom => "BEDROOM",
            RoomKind::Bathroom => "BATHROOM",
            RoomKind::Lounge => "LOUNGE",
            RoomKind::Store => "STORE",
        }
    }

    /// Inside size ranges: (w lo, w hi, h lo, h hi).
    fn size(self) -> (i32, i32, i32, i32) {
        match self {
            RoomKind::Closet => (4, 5, 3, 4),
            RoomKind::Cell => (5, 6, 4, 5),
            RoomKind::Office => (8, 10, 6, 7),
            RoomKind::Chapel => (11, 13, 8, 10),
            RoomKind::Storeroom => (7, 9, 6, 7),
            RoomKind::Hollow => (5, 7, 4, 5),
            RoomKind::Burrow => (7, 9, 5, 6),
            RoomKind::Bedroom => (6, 8, 5, 6),
            RoomKind::Bathroom => (5, 7, 4, 5),
            RoomKind::Lounge => (8, 10, 6, 7),
            RoomKind::Store => (10, 12, 7, 8),
        }
    }
}

/// The room behind portal `via` of `parent`. Its one portal (the gap in its
/// bottom wall) leads back.
pub fn room(id: MapId, parent: &MapId, via: Tag, seed: u64, fh: i32) -> Map {
    let mut rng = Rng::new(seed);
    let (kind, style) = match via {
        Tag::Hollow(_) => (RoomKind::Hollow, Style::Hollow),
        Tag::Hole(_) => (RoomKind::Burrow, Style::Burrow),
        _ if matches!(parent, MapId::Town { .. }) => {
            if rng.chance(0.4) {
                (RoomKind::Store, Style::Store)
            } else {
                (*rng.pick(&[RoomKind::Bedroom, RoomKind::Lounge, RoomKind::Bathroom, RoomKind::Closet]), Style::Dungeon)
            }
        }
        _ => {
            let kinds = [
                RoomKind::Closet,
                RoomKind::Cell,
                RoomKind::Office,
                RoomKind::Office,
                RoomKind::Storeroom,
                RoomKind::Chapel,
                RoomKind::Bedroom,
                RoomKind::Bedroom,
                RoomKind::Bathroom,
                RoomKind::Lounge,
            ];
            (*rng.pick(&kinds), Style::Dungeon)
        }
    };
    let (wl, wh, hl, hh) = kind.size();
    let (iw, ih) = (rng.range(wl, wh), rng.range(hl, hh));
    let (w, h) = (iw + 2, fh + 1 + ih + 1);
    let top = fh + 1;
    let mut mask = Mask::new(w, h, false, false);
    mask.fill(1, top, iw, ih, true);
    // Some bigger rooms lose a top corner (an L).
    if iw >= 7 && ih >= 5 && kind != RoomKind::Chapel && rng.chance(0.3) {
        let (cw, ch) = (iw / 2, ih / 2);
        let x = if rng.chance(0.5) { 1 } else { 1 + iw - cw };
        mask.fill(x, top, cw, ch, false);
    }
    let mut map = Map::new(id, AreaType::Room, style, w, h, Kind::WallTop);
    map.face_h = fh;
    map.name = kind.name().to_owned();
    shape::skin(&mut map, &mask, fh, Kind::WallTop, Kind::WallFace, Kind::Floor);

    // The way out: a gap in the bottom wall, under an open cell.
    let door_x = if mask.get((1 + iw / 2, h - 2)) { 1 + iw / 2 } else { 1 + iw / 2 - 1 };
    let at = (door_x, h - 1);
    map.set_kind(at, Kind::Door);
    let arrive = (door_x, h - 2);
    map.portals.push(Portal { at, arrive, kind: PortalKind::Exit, tag: Tag::Out, to: parent.clone(), to_tag: via });
    map.start = arrive;

    furnish(&mut map, kind, top, iw, ih, arrive, &mut rng);
    shape::undersides(&mut map);
    map
}

/// Places a kind's furniture, keeping every floor cell reachable from `arrive`.
fn furnish(map: &mut Map, kind: RoomKind, top: i32, iw: i32, ih: i32, arrive: Pos, rng: &mut Rng) {
    let (x0, x1) = (1, iw); // inclusive inside columns
    let mut tries: Vec<(ObjectKind, Pos, i32, i32)> = Vec::new();
    let random_spot = |w: i32, h: i32, rng: &mut Rng| (rng.range(x0, x1 + 1 - w), rng.range(top, top + ih - h - 1));
    match kind {
        RoomKind::Closet => {
            tries.push((ObjectKind::Shelf, (x0, top), 2, 1));
            for _ in 0..rng.range(1, 2) {
                let p = random_spot(1, 1, rng);
                tries.push((ObjectKind::Crate, p, 1, 1));
            }
            if rng.chance(0.3) {
                let p = random_spot(1, 1, rng);
                tries.push((ObjectKind::Doll, p, 1, 1));
            }
        }
        RoomKind::Cell => {
            let x = if rng.chance(0.5) { x0 } else { x1 - 1 };
            tries.push((ObjectKind::Bed, (x, top), 2, 2));
            tries.push((ObjectKind::Toilet, (if x == x0 { x1 } else { x0 }, top), 1, 1));
            if rng.chance(0.4) {
                let p = random_spot(1, 1, rng);
                tries.push((ObjectKind::Figure, p, 1, 1));
            }
        }
        RoomKind::Office => {
            tries.push((ObjectKind::Shelf, (x0, top), 2, 1));
            tries.push((ObjectKind::Shelf, (x1 - 1, top), 2, 1));
            for _ in 0..rng.range(2, 3) {
                let p = random_spot(3, 1, rng);
                tries.push((ObjectKind::Desk, p, 3, 1));
            }
            let p = random_spot(1, 1, rng);
            tries.push((ObjectKind::Stool, p, 1, 1));
        }
        RoomKind::Bedroom => {
            let x = if rng.chance(0.5) { x0 } else { x1 - 1 };
            tries.push((ObjectKind::Bed, (x, top), 2, 2));
            tries.push((ObjectKind::Dresser, (if x == x0 { x1 } else { x0 }, top), 1, 1));
            tries.push((ObjectKind::Tv, (x0 + iw / 2 - 1, top), 2, 1));
            for _ in 0..rng.range(1, 3) {
                let p = random_spot(1, 1, rng);
                tries.push((ObjectKind::Doll, p, 1, 1));
            }
        }
        RoomKind::Bathroom => {
            tries.push((ObjectKind::Toilet, (x0, top), 1, 1));
            tries.push((ObjectKind::Tub, (x1 - 2, top), 3, 2));
            if rng.chance(0.5) {
                let p = random_spot(1, 1, rng);
                tries.push((ObjectKind::Figure, p, 1, 1));
            }
        }
        RoomKind::Store => {
            // Cold cases along the back wall, rows of shelves, a counter by the door.
            for x in x0..=x1 {
                if rng.chance(0.8) {
                    tries.push((ObjectKind::ColdCase, (x, top), 1, 1));
                }
            }
            let mut y = top + 2;
            while y < top + ih - 2 {
                let mut x = x0 + 1;
                while x + 3 <= x1 {
                    tries.push((ObjectKind::StoreShelf, (x, y), 3, 1));
                    x += 4;
                }
                y += 2;
            }
            tries.push((ObjectKind::Counter, (x0, top + ih - 2), 2, 1));
            if rng.chance(0.6) {
                let p = random_spot(1, 1, rng);
                tries.push((ObjectKind::Cat, p, 1, 1));
            }
        }
        RoomKind::Lounge => {
            for i in 0..rng.range(1, 2) {
                tries.push((ObjectKind::Tv, (x0 + 1 + i * 4, top), 2, 1));
            }
            tries.push((ObjectKind::Fridge, (x1 - 1, top), 2, 1));
            for _ in 0..rng.range(2, 3) {
                let p = random_spot(1, 1, rng);
                tries.push((ObjectKind::Stool, p, 1, 1));
            }
            if rng.chance(0.5) {
                let p = random_spot(1, 1, rng);
                tries.push((ObjectKind::Figure, p, 1, 1));
            }
        }
        RoomKind::Chapel => {
            let mid = x0 + iw / 2;
            tries.push((ObjectKind::Altar, (mid - 1, top), 3, 1));
            // Rug down the aisle.
            for y in top + 1..top + ih {
                if map.kind((mid, y)) == Kind::Floor {
                    map.set_kind((mid, y), Kind::Path);
                }
            }
            let mut y = top + 2;
            while y < top + ih - 2 {
                tries.push((ObjectKind::Pew, (mid - 4, y), 3, 1));
                tries.push((ObjectKind::Pew, (mid + 2, y), 3, 1));
                y += 2;
            }
        }
        RoomKind::Storeroom => {
            for _ in 0..rng.range(5, 8) {
                let k = if rng.chance(0.5) { ObjectKind::Crate } else { ObjectKind::Barrel };
                let p = random_spot(1, 1, rng);
                tries.push((k, p, 1, 1));
            }
        }
        RoomKind::Hollow => {
            let p = random_spot(1, 1, rng);
            tries.push((ObjectKind::Stump, p, 1, 1));
        }
        RoomKind::Burrow => {
            for _ in 0..2 {
                let p = random_spot(1, 1, rng);
                tries.push((ObjectKind::Stone, p, 1, 1));
            }
        }
    }
    for (k, at, w, h) in tries {
        try_object(map, k, at, w, h, arrive);
    }
    if map.style == Style::Dungeon {
        // A pentagram on the floor of some chapels and lounges.
        if matches!(kind, RoomKind::Chapel | RoomKind::Lounge) && rng.chance(0.5) {
            let mid = x0 + iw / 2;
            mark(map, ObjectKind::Pentagram, (mid - 1, top + ih / 2 - 1), 2, 2, arrive);
        }
        // Things hung on the back wall.
        let hung: &[(ObjectKind, i32)] = match kind {
            RoomKind::Bathroom => &[(ObjectKind::Mirror, 1)],
            RoomKind::Bedroom => &[(ObjectKind::Portrait, 1), (ObjectKind::Picture, 2)],
            RoomKind::Chapel => &[(ObjectKind::Portrait, 1), (ObjectKind::Portrait, 1), (ObjectKind::Sign, 2)],
            _ => &[(ObjectKind::Picture, 2), (ObjectKind::Portrait, 1), (ObjectKind::Sign, 2)],
        };
        for &(k, w) in hung {
            for _ in 0..6 {
                let x = rng.range(x0, x1 + 1 - w);
                if hang(map, k, (x, top - map.face_h), w) {
                    break;
                }
            }
        }
    }
}

/// A flat mark on the floor (blocks nothing), if its cells are Floor or Path
/// and clear of `arrive`.
pub fn mark(map: &mut Map, kind: ObjectKind, at: Pos, w: i32, h: i32, arrive: Pos) -> bool {
    let ok = (at.1..at.1 + h).all(|y| (at.0..at.0 + w).all(|x| matches!(map.kind((x, y)), Kind::Floor | Kind::Path) && (x, y) != arrive));
    let free = map.objects.iter().all(|o| o.at.0 + o.w <= at.0 || at.0 + w <= o.at.0 || o.at.1 + o.h <= at.1 || at.1 + h <= o.at.1);
    if ok && free {
        map.add_object(kind, at, w, h);
    }
    ok && free
}

/// Hangs `kind` (`w` cells wide) on a wall face whose top is row `at.1`:
/// every cell of the `face_h` rows must be WallFace, and nothing hung there.
pub fn hang(map: &mut Map, kind: ObjectKind, at: Pos, w: i32) -> bool {
    let h = map.face_h;
    let ok = (at.1..at.1 + h).all(|y| (at.0..at.0 + w).all(|x| map.kind((x, y)) == Kind::WallFace));
    let free = map.objects.iter().filter(|o| o.kind.hung()).all(|o| o.at.1 != at.1 || o.at.0 + o.w < at.0 || at.0 + w < o.at.0);
    if ok && free {
        map.add_object(kind, at, w, h);
    }
    ok && free
}

/// Adds the object if all its cells are floor, it keeps clear of the
/// arrival cell, and every walkable cell stays reachable. Returns whether it was placed.
pub fn try_object(map: &mut Map, kind: ObjectKind, at: Pos, w: i32, h: i32, arrive: Pos) -> bool {
    let cells: Vec<Pos> = (at.1..at.1 + h).flat_map(|y| (at.0..at.0 + w).map(move |x| (x, y))).collect();
    if cells.iter().any(|&c| map.kind(c) != Kind::Floor || (c.0 - arrive.0).abs() + (c.1 - arrive.1).abs() <= 1) {
        return false;
    }
    let saved: Vec<Cell> = cells.iter().map(|&c| map.get(c)).collect();
    map.add_object(kind, at, w, h);
    if all_reachable(map, arrive) {
        return true;
    }
    for (c, s) in cells.iter().zip(saved) {
        map.set(*c, s);
    }
    map.objects.pop();
    false
}

/// Every walkable cell can be reached from `from`.
pub fn all_reachable(map: &Map, from: Pos) -> bool {
    let mask = super::dungeon::walk_mask(map);
    let seen = shape::flood(&mask, from, |i| mask.open[i]);
    mask.open.iter().zip(&seen).all(|(&o, &s)| !o || s)
}

/// Deepest stairwell tone (the lower landing).
pub const STAIR_DEPTH: u8 = 14;

/// Stairs between floor `upper` and `upper + 1`: a small switchback (T046).
/// From the upper door (top left) the first flight goes down the left side
/// to a landing; the second comes back up the right side, deeper, to the
/// lower door (top right). `tone` is depth: 0 at the upper door,
/// `STAIR_DEPTH` at the lower.
pub fn stairwell(id: MapId, seed: u64, upper: i32, fh: i32) -> Map {
    const FLIGHT: i32 = 6;
    let (w, h) = (10, fh + 2 * 2 + FLIGHT + 2);
    let mut mask = Mask::new(w, h, false, false);
    let landing = fh + 1;
    let flight = (fh + 3, fh + 2 + FLIGHT); // inclusive rows
    let mid = flight.1 + 1;
    // Left side x 1–3, divider x 4–5, right side x 6–8.
    mask.fill(1, landing, 3, 2, true);
    mask.fill(6, landing, 3, 2, true);
    mask.fill(1, flight.0, 3, FLIGHT, true);
    mask.fill(6, flight.0, 3, FLIGHT, true);
    mask.fill(1, mid, 8, 2, true);
    let mut map = Map::new(id, AreaType::Stairwell, Style::Dungeon, w, h, Kind::WallTop);
    map.face_h = fh;
    map.name = format!("STAIRS {}>{}", upper + 1, upper + 2);
    shape::skin(&mut map, &mask, fh, Kind::WallTop, Kind::WallFace, Kind::Floor);
    let f = FLIGHT as u8;
    for y in 0..h {
        for x in 0..w {
            if !mask.get((x, y)) {
                continue;
            }
            let left = x <= 3;
            let (kind, tone) = if y < flight.0 {
                (Kind::Floor, if left { 0 } else { STAIR_DEPTH })
            } else if y <= flight.1 {
                let t = if left { 1 + (y - flight.0) as u8 } else { f + 2 + (flight.1 - y) as u8 };
                (Kind::Stairs, t)
            } else {
                (Kind::Floor, f + 1)
            };
            map.set((x, y), Cell { kind, tone });
        }
    }
    let up_at = (2, fh);
    let down_at = (7, fh);
    map.set_kind(up_at, Kind::Door);
    map.set_kind(down_at, Kind::Door);
    map.portals.push(Portal {
        at: up_at,
        arrive: (2, landing),
        kind: PortalKind::StairsUp,
        tag: Tag::Upper,
        to: MapId::Floor { seed, floor: upper },
        to_tag: Tag::StairsDown,
    });
    map.portals.push(Portal {
        at: down_at,
        arrive: (7, landing),
        kind: PortalKind::StairsDown,
        tag: Tag::Lower,
        to: MapId::Floor { seed, floor: upper + 1 },
        to_tag: Tag::StairsUp,
    });
    map.start = (2, landing);
    shape::undersides(&mut map);
    map
}

/// Where the elevator's floor panel is (in the face, right of the middle).
pub fn elevator_panel(fh: i32) -> Pos {
    (5, fh)
}

/// The elevator car: 5 × 3 inside, a floor panel in the back wall, doors in
/// the bottom wall. The doors lead to whichever floor the panel is set to
/// (the world fills that in; `to` here names floor 0).
pub fn elevator(id: MapId, seed: u64, fh: i32) -> Map {
    let (w, h) = (7, fh + 5);
    let mut mask = Mask::new(w, h, false, false);
    mask.fill(1, fh + 1, 5, 3, true);
    let mut map = Map::new(id, AreaType::Elevator, Style::Dungeon, w, h, Kind::WallTop);
    map.face_h = fh;
    map.name = "ELEVATOR".to_owned();
    shape::skin(&mut map, &mask, fh, Kind::WallTop, Kind::WallFace, Kind::Floor);
    map.set_kind(elevator_panel(fh), Kind::Panel);
    let at = (3, h - 1);
    map.set_kind(at, Kind::Door);
    map.portals.push(Portal {
        at,
        arrive: (3, h - 2),
        kind: PortalKind::Exit,
        tag: Tag::Out,
        to: MapId::Floor { seed, floor: 0 },
        to_tag: Tag::Elevator,
    });
    map.start = (3, h - 2);
    shape::undersides(&mut map);
    map
}

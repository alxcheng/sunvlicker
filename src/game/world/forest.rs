//! Forests, after Omori's Vast Forest and Yume Nikki's Forest World: a hub,
//! clearings (the big open spaces) joined by winding paths, tree clumps that
//! act as walls, standalone trees, ponds, and portal spots (the ruin into the
//! dungeon, hollow trees, holes). Paths come first; trees fill what's left.
//! The map can wrap left↔right (or both ways), Yume Nikki style.
//! Spec: docs/spec/world.md (Forest).

use std::f32::consts::PI;

use super::map::{AreaType, Cell, Kind, Map, MapId, ObjectKind, Portal, PortalKind, Pos, Style, Tag};
use super::rng::{derive, fbm, value_noise, Rng};
use super::shape::{self, delta, dist2, Mask};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wrap {
    None,
    /// Left and right edges join (Yume Nikki's Forest World).
    X,
    Both,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForestParams {
    pub w: i32,
    pub h: i32,
    pub wrap: Wrap,
    /// 0 = dense woods with paths cut through (Omori); 1 = open ground with
    /// clumps and lone trees (Yume Nikki).
    pub openness: f32,
    /// Clearings besides the hub (the first 1–2 are big).
    pub clearings: i32,
    pub hollows: i32,
    pub holes: i32,
}

impl Default for ForestParams {
    fn default() -> Self {
        Self { w: 96, h: 72, wrap: Wrap::None, openness: 0.45, clearings: 6, hollows: 2, holes: 2 }
    }
}

/// Grass tones: 0–3 plain variants, 4 dark grass, 5 flowers.
pub const TONE_DARK: u8 = 4;
pub const TONE_FLOWERS: u8 = 5;

pub fn forest(seed: u64, dungeon_seed: u64, p: &ForestParams) -> Map {
    for attempt in 0..20 {
        let mut rng = Rng::new(derive(seed, 7 + attempt * 1000));
        if let Some(m) = try_forest(seed, dungeon_seed, p, &mut rng) {
            return m;
        }
    }
    panic!("no forest after 20 attempts (seed {seed}, {p:?})");
}

fn try_forest(seed: u64, dungeon_seed: u64, p: &ForestParams, rng: &mut Rng) -> Option<Map> {
    let (w, h) = (p.w, p.h);
    let (wx, wy) = match p.wrap {
        Wrap::None => (false, false),
        Wrap::X => (true, false),
        Wrap::Both => (true, true),
    };
    let wrap = (if wx { w } else { 0 }, if wy { h } else { 0 });
    let noise_seed = rng.next_u64();

    // 1. Points of interest: the hub in the middle, then clearings spaced apart.
    let hub = (w / 2, h / 2);
    let mut points: Vec<(Pos, i32)> = vec![(hub, 6)];
    let big = if p.clearings >= 4 { 2 } else { 1 };
    for i in 0..p.clearings {
        let r = if i < big { rng.range(7, 9) } else { rng.range(3, 5) };
        let (mx, my) = (if wx { 0 } else { r + 4 }, if wy { 0 } else { r + 4 });
        for _ in 0..200 {
            let c = (rng.range(mx, w - 1 - mx), rng.range(my, h - 1 - my));
            if points.iter().all(|&(o, ro)| dist2(c, o, wrap) >= ((r + ro + 7) as i64).pow(2)) {
                points.push((c, r));
                break;
            }
        }
    }
    if points.len() < 4 {
        return None;
    }

    // 2. Paths along a graph of the points (spanning tree plus some loops).
    let centers: Vec<Pos> = points.iter().map(|q| q.0).collect();
    let edges = shape::graph(&centers, wrap, 0.3, rng);
    let mut path = Mask::new(w, h, wx, wy);
    for &(a, b, tree) in &edges {
        carve_path(&mut path, centers[a], delta(centers[a], centers[b], wrap), if tree { 1.0 } else { 0.7 }, rng);
    }
    // On a wrapping axis, one path always crosses the seam: from the point
    // nearest the far edge round to the point nearest the near edge.
    let mut seams = Vec::new();
    if wx {
        let (lo, hi) = (min_by(&centers, |c| c.0), min_by(&centers, |c| -c.0));
        seams.push((hi, (centers[lo].0 + w - centers[hi].0, centers[lo].1 - centers[hi].1)));
    }
    if wy {
        let (lo, hi) = (min_by(&centers, |c| c.1), min_by(&centers, |c| -c.1));
        seams.push((hi, (centers[lo].0 - centers[hi].0, centers[lo].1 + h - centers[hi].1)));
    }
    for &(from, d) in &seams {
        carve_path(&mut path, centers[from], d, 1.0, rng);
    }

    // 3. Clearings: noisy circles. Paths and clearings (plus a cell around
    //    paths) stay open whatever the trees do.
    let mut forced = Mask::new(w, h, wx, wy);
    for (i, &(c, r)) in points.iter().enumerate() {
        let s = noise_seed ^ (i as u64 + 1) * 0x9e37;
        for dy in -r - 3..=r + 3 {
            for dx in -r - 3..=r + 3 {
                let ang = (dy as f32).atan2(dx as f32) + PI;
                let rr = r as f32 * (0.8 + 0.45 * value_noise(s, ang * 2.0, 0.0, 1.0, (0, 0)));
                if ((dx * dx + dy * dy) as f32) <= rr * rr {
                    forced.set((c.0 + dx, c.1 + dy), true);
                }
            }
        }
    }
    for i in 0..path.open.len() {
        if path.open[i] {
            let q = path.pos(i);
            for d in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                forced.set((q.0 + d.0, q.1 + d.1), true);
            }
        }
    }

    // 4. Tree density: noise, denser away from paths and clearings.
    let near = shape::distance(&forced, |i| forced.open[i], false);
    let threshold = 0.40 + p.openness.clamp(0.0, 1.0) * 0.35;
    let mut open = Mask::new(w, h, wx, wy);
    for i in 0..open.open.len() {
        let q = open.pos(i);
        let n = fbm(noise_seed.wrapping_add(1), q.0 as f32, q.1 as f32, 9.0, 3, wrap);
        let far = (near[i] as f32 / 5.0).min(1.0) * 0.15;
        open.open[i] = forced.open[i] || n + far < threshold;
    }

    // 5. Smooth into clumps (cellular automaton, 3 passes; forced cells stay open).
    for _ in 0..3 {
        let before = open.clone();
        for i in 0..open.open.len() {
            if forced.open[i] {
                continue;
            }
            let q = open.pos(i);
            let solid = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|&(dx, dy)| !before.get((q.0 + dx, q.1 + dy))).count();
            open.open[i] = solid < 5;
        }
    }

    // 6. Standalone trees on open ground, away from paths.
    let tries = ((w * h) as f32 / 30.0 * (0.3 + p.openness)) as i32;
    for _ in 0..tries {
        let (tw, th) = *rng.pick(&[(2, 2), (3, 2), (2, 3), (3, 3)]);
        let at = (rng.range(0, w - 1), rng.range(0, h - 1));
        let ok = (at.1 - 1..at.1 + th + 1).all(|y| {
            (at.0 - 1..at.0 + tw + 1).all(|x| open.get((x, y)) && open.index((x, y)).is_some_and(|i| near[i] >= 2))
        });
        if ok {
            open.fill(at.0, at.1, tw, th, false);
        }
    }

    // 7. A thicket border on edges that don't wrap.
    for y in 0..h {
        for x in 0..w {
            if (!wx && (x < 2 || x >= w - 2)) || (!wy && (y < 2 || y >= h - 2)) {
                open.set((x, y), false);
            }
        }
    }

    // 7b. The road to the town: a 3-wide cut up from the bottom edge (below
    //     the hub) to open ground, narrowing to one cell at the very edge.
    let road_x = (hub.0 - 1).clamp(3, w - 6);
    if !wy {
        let mut y = h - 2;
        while y > 2 {
            let hit = y < h - 3 && open.get((road_x + 1, y - 1));
            open.fill(road_x, y, 3, 1, true);
            forced.fill(road_x, y, 3, 1, true);
            path.fill(road_x, y, 3, 1, true);
            if hit {
                break;
            }
            y -= 1;
        }
        open.set((road_x + 1, h - 1), true);
        path.set((road_x + 1, h - 1), true);
    }

    // 8. Trees one cell tall can't show canopy over trunk: open them. Then
    //    join or fill anything cut off from the hub.
    let mut thin = shape::repair_thin(&mut open, 1);
    for _ in 0..30 {
        let reach = shape::flood(&open, hub, |i| open.open[i]);
        let Some(lost) = (0..open.open.len()).find(|&i| open.open[i] && !reach[i]) else { break };
        let region = shape::flood(&open, open.pos(lost), |i| open.open[i] && !reach[i]);
        let size = region.iter().filter(|&&r| r).count();
        if size < 40 {
            for (i, r) in region.iter().enumerate() {
                if *r {
                    open.open[i] = false;
                }
            }
        } else {
            // Cut a 2-wide trail from the region toward the hub until it meets reachable ground.
            let mut q = open.pos(lost);
            for _ in 0..(w + h) {
                let d = delta(q, hub, wrap);
                if d == (0, 0) {
                    break;
                }
                q = if d.0.abs() >= d.1.abs() { (q.0 + d.0.signum(), q.1) } else { (q.0, q.1 + d.1.signum()) };
                let hit = open.index(q).is_some_and(|i| reach[i]);
                open.set(q, true);
                open.set((q.0 + 1, q.1), true);
                open.set((q.0, q.1 + 1), true);
                if hit {
                    break;
                }
            }
        }
        thin += shape::repair_thin(&mut open, 1);
    }
    let reach = shape::flood(&open, hub, |i| open.open[i]);
    for (i, r) in reach.iter().enumerate() {
        if !r {
            open.open[i] = false;
        }
    }

    // 9. Skin: canopy on top, a trunk row on each clump's south edge.
    let mut map = Map::new(MapId::Forest { seed }, AreaType::Forest, Style::Forest, w, h, Kind::Tree);
    map.wrap_x = wx;
    map.wrap_y = wy;
    map.face_h = 1;
    map.name = "FOREST".to_owned();
    shape::skin(&mut map, &open, 1, Kind::Tree, Kind::Tree, Kind::Floor);
    for i in 0..open.open.len() {
        let q = open.pos(i);
        if !open.open[i] {
            continue;
        }
        if path.open[i] {
            map.set(q, Cell { kind: Kind::Path, tone: 0 });
            continue;
        }
        let dark = fbm(noise_seed.wrapping_add(2), q.0 as f32, q.1 as f32, 7.0, 2, wrap) > 0.6;
        let tone = if dark {
            TONE_DARK
        } else if rng.chance(0.02) {
            TONE_FLOWERS
        } else {
            (rng.next_u64() % 8).min(3) as u8
        };
        map.set(q, Cell { kind: Kind::Floor, tone });
    }

    // 10. Landmarks and portal spots.
    let start = (hub.0, hub.1 + 1);
    map.start = start;
    if !place(&mut map, ObjectKind::Stump, (hub.0 - 1, hub.1 - 2), 3, 2, start) {
        return None;
    }
    // Clearings by distance from the hub, farthest first.
    let mut order: Vec<usize> = (1..points.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(dist2(points[i].0, hub, wrap)));
    let mut used = Vec::new();
    // The ruin (way into the dungeon) in the farthest clearing that takes it.
    let ruin = order.iter().copied().find(|&i| {
        let (c, r) = points[i];
        let at = (c.0 - 1, c.1 - r / 2 - 1);
        doorway(&mut map, ObjectKind::Ruin, at, 3, 3, start)
    })?;
    used.push(ruin);
    let mut hollow = 0u16;
    for &i in &order {
        if hollow as i32 >= p.hollows {
            break;
        }
        if used.contains(&i) {
            continue;
        }
        let (c, r) = points[i];
        if doorway(&mut map, ObjectKind::HollowTree, (c.0 - 1, c.1 - r / 2 - 1), 3, 3, start) {
            hollow += 1;
            used.push(i);
        }
    }
    // Ponds and standing stones in the clearings left over.
    for &i in &order {
        if used.contains(&i) {
            continue;
        }
        let (c, r) = points[i];
        if r >= 5 && rng.chance(0.6) {
            pond(&mut map, (c.0 + rng.range(-2, 2), c.1 + rng.range(-1, 1)), rng.range(2, 3), start);
        } else {
            place(&mut map, ObjectKind::Stone, (c.0, c.1 - 1), 1, 2, start);
        }
    }
    // Holes on grass in clearings, with walkable ground all around.
    let mut hole = 0u16;
    for _ in 0..400 {
        if hole as i32 >= p.holes {
            break;
        }
        let (c, r) = points[rng.range(1, points.len() as i32 - 1) as usize];
        let Some(q) = map.wrap((c.0 + rng.range(-r, r), c.1 + rng.range(-r, r))) else { continue };
        let Some(arrive) = map.wrap((q.0, q.1 + 1)) else { continue };
        let around = (-1..=1).all(|dy| (-1..=1).all(|dx| map.kind((q.0 + dx, q.1 + dy)) == Kind::Floor));
        let clear = map.portals.iter().all(|o| dist2(o.at, q, wrap) > 9) && dist2(q, start, wrap) > 9;
        if around && clear {
            map.set_kind(q, Kind::Hole);
            let tag = Tag::Hole(hole);
            map.portals.push(Portal { at: q, arrive, kind: PortalKind::Hole, tag, to: room_id(seed, tag), to_tag: Tag::Out });
            hole += 1;
        }
    }

    // The road portal at the bottom edge.
    if !wy {
        let at = (road_x + 1, h - 1);
        map.set_kind(at, Kind::Door);
        map.portals.push(Portal { at, arrive: (at.0, at.1 - 1), kind: PortalKind::Exit, tag: Tag::Road, to: MapId::Town { seed }, to_tag: Tag::Road });
    }

    // Wire up the doorways placed above.
    let mut n_hollow = 0u16;
    let objects = map.objects.clone();
    for o in objects {
        let door = (o.at.0 + o.w / 2, o.at.1 + o.h - 1);
        let arrive = (door.0, door.1 + 1);
        let (kind, tag, to, to_tag) = match o.kind {
            ObjectKind::Ruin => (PortalKind::Ruin, Tag::Ruin, MapId::Floor { seed: dungeon_seed, floor: 0 }, Tag::Exit),
            ObjectKind::HollowTree => {
                let tag = Tag::Hollow(n_hollow);
                n_hollow += 1;
                (PortalKind::Hollow, tag, room_id(seed, tag), Tag::Out)
            }
            _ => continue,
        };
        let door = map.wrap(door)?;
        let arrive = map.wrap(arrive)?;
        map.set_kind(door, Kind::Door);
        map.portals.push(Portal { at: door, arrive, kind, tag, to, to_tag });
    }

    // 11. Small things: brambles and bushes against the trees, boulders in
    //     the open, pebbles on paths, a signpost by the hub, and in one far
    //     clearing a pale figure.
    let near_portal = |m: &Map, q: Pos| m.portals.iter().any(|o| dist2(o.at, q, wrap) <= 4 || dist2(o.arrive, q, wrap) <= 2);
    for _ in 0..p.w * p.h / 40 {
        let q = (rng.range(0, p.w - 1), rng.range(0, p.h - 1));
        if near_portal(&map, q) || dist2(q, start, wrap) <= 9 {
            continue;
        }
        let by_trees = shape::DIRS.iter().any(|d| map.kind((q.0 + d.0, q.1 + d.1)) == Kind::Tree);
        match map.kind(q) {
            Kind::Floor if by_trees => {
                let kind = if rng.chance(0.6) { ObjectKind::Bramble } else { ObjectKind::Bush };
                place(&mut map, kind, q, 1, 1, start);
            }
            Kind::Floor if rng.chance(0.12) => {
                place(&mut map, ObjectKind::Boulder, q, 1, 1, start);
            }
            Kind::Path if rng.chance(0.25) => map.add_object(ObjectKind::Pebbles, q, 1, 1),
            _ => {}
        }
    }
    for at in [(hub.0 + 2, hub.1), (hub.0 - 2, hub.1), (hub.0 + 2, hub.1 + 2), (hub.0 - 2, hub.1 + 2)] {
        if !near_portal(&map, at) && at != start && place(&mut map, ObjectKind::Signpost, at, 1, 1, start) {
            break;
        }
    }
    if rng.chance(0.7) {
        'clown: for &i in &order {
            let (c, _) = points[i];
            for at in [(c.0, c.1 + 1), (c.0 + 2, c.1), (c.0 - 2, c.1), (c.0, c.1 + 2)] {
                if !near_portal(&map, at) && place(&mut map, ObjectKind::Clown, at, 1, 1, start) {
                    break 'clown;
                }
            }
        }
    }

    map.notes.points = points;
    map.notes.edges = edges.iter().map(|&(a, b, t)| (centers[a], centers[b], t)).collect();
    map.notes.thin_opened = thin;
    Some(map)
}

fn room_id(seed: u64, via: Tag) -> MapId {
    MapId::Room { parent: Box::new(MapId::Forest { seed }), via }
}

/// Index of the point with the smallest `key`.
fn min_by(points: &[Pos], key: impl Fn(&Pos) -> i32) -> usize {
    (0..points.len()).min_by_key(|&i| key(&points[i])).unwrap_or(0)
}

/// A winding path from `a` by step `d` (which may run past a wrapping
/// edge): a gentle bow plus noise wobble, carved as discs of radius `r`.
fn carve_path(path: &mut Mask, a: Pos, d: Pos, r: f32, rng: &mut Rng) {
    let len = ((d.0 * d.0 + d.1 * d.1) as f32).sqrt();
    if len < 1.0 {
        return;
    }
    let perp = (-d.1 as f32 / len, d.0 as f32 / len);
    let bow = (rng.f32() * 2.0 - 1.0) * (len * 0.2).min(8.0);
    let wobble = rng.next_u64();
    let steps = (len * 2.0) as i32;
    let ri = r.ceil() as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let off = bow * (PI * t).sin() + (value_noise(wobble, t * len, 0.0, 6.0, (0, 0)) - 0.5) * 3.0;
        let x = a.0 as f32 + d.0 as f32 * t + perp.0 * off;
        let y = a.1 as f32 + d.1 as f32 * t + perp.1 * off;
        let (cx, cy) = (x.round() as i32, y.round() as i32);
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                if ((dx * dx + dy * dy) as f32) <= r * r {
                    path.set((cx + dx, cy + dy), true);
                }
            }
        }
    }
}

/// Places an object on open ground (grass or path) if everything walkable
/// stays reachable from `keep`.
fn place(map: &mut Map, kind: ObjectKind, at: Pos, w: i32, h: i32, keep: Pos) -> bool {
    let cells: Vec<Pos> = (at.1..at.1 + h).flat_map(|y| (at.0..at.0 + w).map(move |x| (x, y))).collect();
    if cells.iter().any(|&c| !matches!(map.kind(c), Kind::Floor | Kind::Path) || c == keep) {
        return false;
    }
    let saved: Vec<Cell> = cells.iter().map(|&c| map.get(c)).collect();
    let wrapped = map.wrap(at);
    let Some(at) = wrapped else { return false };
    map.add_object(kind, at, w, h);
    if super::rooms::all_reachable(map, keep) {
        return true;
    }
    for (c, s) in cells.iter().zip(saved) {
        map.set(*c, s);
    }
    map.objects.pop();
    false
}

/// An object with a doorway at its bottom middle: needs open ground in front.
fn doorway(map: &mut Map, kind: ObjectKind, at: Pos, w: i32, h: i32, keep: Pos) -> bool {
    let front = (at.0 + w / 2, at.1 + h);
    let ground = (-1..=1).all(|dx| map.kind((front.0 + dx, front.1)).walkable() && map.kind((front.0 + dx, front.1 + 1)).walkable());
    ground && place(map, kind, at, w, h, keep)
}

/// A round pond, kept only if it cuts nothing off.
fn pond(map: &mut Map, c: Pos, r: i32, keep: Pos) {
    let cells: Vec<Pos> = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy))).filter(|&(dx, dy)| dx * dx + dy * dy <= r * r + 1).map(|(dx, dy)| (c.0 + dx, c.1 + dy)).collect();
    if cells.iter().any(|&q| map.kind(q) != Kind::Floor || q == keep) {
        return;
    }
    let saved: Vec<Cell> = cells.iter().map(|&q| map.get(q)).collect();
    for &q in &cells {
        map.set(q, Cell { kind: Kind::Water, tone: 0 });
    }
    if !super::rooms::all_reachable(map, keep) {
        for (q, s) in cells.iter().zip(saved) {
            map.set(*q, s);
        }
    }
}

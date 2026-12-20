//! The world: which map you're on, where you stand, and going through
//! portals. Maps are generated on first visit from their id and cached.
//! Spec: docs/spec/world.md (World).

use std::collections::HashMap;

use super::dungeon::{self, DungeonParams};
use super::forest::{self, ForestParams};
use super::map::{AreaType, Map, MapId, Portal, PortalKind, Pos, Tag};
use super::rng::derive;
use super::rooms;
use super::town::{self, TownParams};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Params {
    /// The world seed: the forest's seed; the dungeon's comes from it.
    pub seed: u64,
    pub dungeon: DungeonParams,
    pub forest: ForestParams,
    pub town: TownParams,
}

pub fn dungeon_seed(root: u64) -> u64 {
    derive(root, 1)
}

fn tag_code(t: Tag) -> u64 {
    match t {
        Tag::Room(n) => 1000 + n as u64,
        Tag::Hollow(n) => 2000 + n as u64,
        Tag::Hole(n) => 3000 + n as u64,
        other => 10 + other_code(other),
    }
}

fn other_code(t: Tag) -> u64 {
    match t {
        Tag::Out => 0,
        Tag::StairsDown => 1,
        Tag::StairsUp => 2,
        Tag::Elevator => 3,
        Tag::Exit => 4,
        Tag::Upper => 5,
        Tag::Lower => 6,
        Tag::Ruin => 7,
        Tag::Road => 9,
        _ => 8,
    }
}

/// The seed a map is generated from.
pub fn id_seed(id: &MapId) -> u64 {
    match id {
        MapId::Forest { seed } => *seed,
        MapId::Floor { seed, floor } => derive(*seed, 100 + *floor as u64),
        MapId::Room { parent, via } => derive(id_seed(parent), tag_code(*via)),
        MapId::Stairwell { seed, upper } => derive(*seed, 200 + *upper as u64),
        MapId::Elevator { seed } => derive(*seed, 300),
        MapId::Town { seed } => derive(*seed, 400),
    }
}

/// Builds the map `id` names.
pub fn generate(id: &MapId, p: &Params) -> Map {
    let fh = p.dungeon.face_h;
    match id {
        MapId::Forest { seed } => forest::forest(*seed, dungeon_seed(*seed), &p.forest),
        MapId::Floor { seed, floor } => dungeon::floor(*seed, *floor, p.seed, &p.dungeon),
        MapId::Room { parent, via } => rooms::room(id.clone(), parent, *via, id_seed(id), fh),
        MapId::Stairwell { seed, upper } => rooms::stairwell(id.clone(), *seed, *upper, fh),
        MapId::Elevator { seed } => rooms::elevator(id.clone(), *seed, fh),
        MapId::Town { seed } => town::town(*seed, &p.town, fh),
    }
}

/// What a step did.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Blocked,
    Moved,
    /// Walked into the elevator's panel.
    Panel,
    /// Stepped onto a portal (call `go_through` once the step is shown).
    Portal(Portal),
}

pub struct World {
    pub params: Params,
    maps: HashMap<MapId, Map>,
    pub here: MapId,
    /// Where you stand. On wrapping maps this keeps counting past the edge
    /// (so walking across a seam animates smoothly); `Map::wrap` folds it.
    pub pos: Pos,
    pub facing: Pos,
    /// The floor the elevator is at.
    pub elevator_floor: i32,
}

impl World {
    pub fn new(params: Params) -> Self {
        let here = MapId::Forest { seed: params.seed };
        let mut w = Self { params, maps: HashMap::new(), here: here.clone(), pos: (0, 0), facing: (0, 1), elevator_floor: 0 };
        w.pos = w.load(&here).start;
        w
    }

    /// The map `id`, generating it on first use.
    pub fn load(&mut self, id: &MapId) -> &Map {
        if !self.maps.contains_key(id) {
            let m = generate(id, &self.params);
            self.maps.insert(id.clone(), m);
        }
        &self.maps[id]
    }

    pub fn map(&self) -> &Map {
        &self.maps[&self.here]
    }

    pub fn generated(&self) -> usize {
        self.maps.len()
    }

    /// Takes one step in direction `dir` (one of the four unit steps).
    pub fn step(&mut self, dir: Pos) -> Step {
        self.facing = dir;
        let target = (self.pos.0 + dir.0, self.pos.1 + dir.1);
        let map = self.map();
        let kind = map.kind(target);
        if kind == super::map::Kind::Panel {
            return Step::Panel;
        }
        if !kind.walkable() {
            return Step::Blocked;
        }
        let portal = map.portal_at(target).cloned();
        self.pos = target;
        match portal {
            Some(p) => Step::Portal(p),
            None => Step::Moved,
        }
    }

    /// Where a portal leads: (map, arrival cell, facing).
    pub fn destination(&mut self, portal: &Portal) -> (MapId, Pos, Pos) {
        let to = match (&self.here, portal.tag) {
            (MapId::Elevator { seed }, Tag::Out) => MapId::Floor { seed: *seed, floor: self.elevator_floor },
            _ => portal.to.clone(),
        };
        let dest = self.load(&to);
        match dest.portal(portal.to_tag) {
            Some(q) => (to, q.arrive, (q.arrive.0 - q.at.0, q.arrive.1 - q.at.1)),
            None => (to.clone(), dest.start, (0, 1)),
        }
    }

    /// Goes through `portal` to the other side.
    pub fn go_through(&mut self, portal: &Portal) {
        let (to, arrive, facing) = self.destination(portal);
        if let (MapId::Floor { floor, .. }, MapId::Elevator { .. }) = (&self.here, &to) {
            self.elevator_floor = *floor;
        }
        self.here = to;
        self.pos = arrive;
        self.facing = facing;
    }

    /// Puts you on map `id` at its start.
    pub fn teleport(&mut self, id: &MapId) {
        let start = self.load(id).start;
        self.here = id.clone();
        self.pos = start;
        self.facing = (0, 1);
    }

    pub fn floors(&self) -> i32 {
        self.params.dungeon.floors
    }

    /// "FOREST > FLOOR 2 > CLOSET".
    pub fn breadcrumb(&self) -> String {
        self.crumbs(&self.here).join(" > ")
    }

    fn crumbs(&self, id: &MapId) -> Vec<String> {
        let name = |id: &MapId| self.maps.get(id).map(|m| m.name.clone()).unwrap_or_default();
        match id {
            MapId::Forest { .. } => vec![name(id)],
            MapId::Room { parent, .. } => {
                let mut c = self.crumbs(parent);
                c.push(name(id));
                c
            }
            _ => vec!["FOREST".to_owned(), name(id)],
        }
    }
}

/// Every portal of `map` against the map it leads to: the far side has the
/// portal it names, and that portal leads back here.
pub fn check_links(map: &Map, params: &Params, cache: &mut HashMap<MapId, Map>) -> Vec<String> {
    let mut problems = Vec::new();
    for p in &map.portals {
        let dest = cache.entry(p.to.clone()).or_insert_with(|| generate(&p.to, params));
        let Some(back) = dest.portal(p.to_tag) else {
            problems.push(format!("{:?} {:?}: {:?} has no {:?}", map.id, p.tag, p.to, p.to_tag));
            continue;
        };
        let elevator_out = dest.area == AreaType::Elevator || map.area == AreaType::Elevator;
        if back.to_tag != p.tag || (!elevator_out && back.to != map.id) {
            problems.push(format!("{:?} {:?}: the way back leads to {:?} {:?}", map.id, p.tag, back.to, back.to_tag));
        }
        if map.area == AreaType::DungeonFloor && matches!(p.kind, PortalKind::Elevator) && back.kind != PortalKind::Exit {
            problems.push("elevator car has no exit".into());
        }
    }
    problems
}

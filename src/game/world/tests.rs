//! Generator tests over many seeds: every map keeps the rules, portals lead
//! back, maps come out the same for the same seed, and there's open space.

use std::collections::HashMap;

use super::forest::Wrap;
use super::map::{Kind, MapId, PortalKind, Tag};
use super::validate::{check, metrics};
use super::world::{check_links, dungeon_seed, generate, Params, Step, World};

const SEEDS: u64 = 50;

fn params(seed: u64) -> Params {
    Params { seed, ..Params::default() }
}

#[test]
fn dungeon_floors_keep_the_rules() {
    for seed in 0..SEEDS {
        let p = params(seed);
        let mut cache = HashMap::new();
        for floor in [0, 1, p.dungeon.floors - 1] {
            let id = MapId::Floor { seed: dungeon_seed(seed), floor };
            let m = generate(&id, &p);
            let problems = check(&m);
            assert!(problems.is_empty(), "seed {seed} floor {floor}: {problems:?}\n{}", m.dump());
            let links = check_links(&m, &p, &mut cache);
            assert!(links.is_empty(), "seed {seed} floor {floor}: {links:?}");
            let has = |t: Tag| m.portal(t).is_some();
            assert!(has(Tag::Elevator));
            assert_eq!(has(Tag::Exit), floor == 0);
            assert_eq!(has(Tag::StairsUp), floor > 0);
            assert_eq!(has(Tag::StairsDown), floor < p.dungeon.floors - 1);
            assert!(m.portals.iter().filter(|q| q.kind == PortalKind::Door).count() >= 3, "seed {seed}: few room doors");
            let mt = metrics(&m);
            assert!(mt.open_cells >= 60, "seed {seed} floor {floor}: only {} open cells", mt.open_cells);
            assert!(m.notes.corridors.iter().any(|c| c.1) && m.notes.corridors.iter().any(|c| !c.1), "seed {seed}: both corridor kinds");
            assert!(m.notes.edges.iter().any(|e| !e.2), "seed {seed}: no loop");
        }
    }
}

#[test]
fn sub_maps_keep_the_rules_and_lead_back() {
    for seed in 0..SEEDS {
        let p = params(seed);
        let mut cache = HashMap::new();
        let floor = generate(&MapId::Floor { seed: dungeon_seed(seed), floor: 1 }, &p);
        for portal in &floor.portals {
            let m = generate(&portal.to, &p);
            let problems = check(&m);
            assert!(problems.is_empty(), "seed {seed} {:?}: {problems:?}\n{}", portal.to, m.dump());
            let links = check_links(&m, &p, &mut cache);
            assert!(links.is_empty(), "seed {seed} {:?}: {links:?}", portal.to);
        }
    }
}

#[test]
fn forests_keep_the_rules() {
    for seed in 0..SEEDS {
        for wrap in [Wrap::X, Wrap::None, Wrap::Both] {
            let mut p = params(seed);
            p.forest.wrap = wrap;
            p.forest.openness = (seed % 5) as f32 / 4.0;
            let m = generate(&MapId::Forest { seed }, &p);
            let problems = check(&m);
            assert!(problems.is_empty(), "seed {seed} {wrap:?}: {problems:?}\n{}", m.dump());
            let mut cache = HashMap::new();
            let links = check_links(&m, &p, &mut cache);
            assert!(links.is_empty(), "seed {seed} {wrap:?}: {links:?}");
            assert!(m.portal(Tag::Ruin).is_some(), "seed {seed}: no ruin");
            let mt = metrics(&m);
            assert!(mt.open_cells >= 150, "seed {seed} {wrap:?}: only {} open cells", mt.open_cells);
            for portal in &m.portals {
                let sub = generate(&portal.to, &p);
                assert!(check(&sub).is_empty(), "seed {seed} {:?}: {:?}", portal.to, check(&sub));
            }
        }
    }
}

#[test]
fn wrapped_forest_seam_joins() {
    // Some walkable cell on the left edge steps straight across to the right edge.
    for seed in 0..SEEDS {
        let mut p = params(seed);
        p.forest.wrap = Wrap::X;
        let m = generate(&MapId::Forest { seed }, &p);
        assert!(m.wrap_x);
        let crossings = (0..m.h).filter(|&y| m.walkable((0, y)) && m.walkable((-1, y))).count();
        assert!(crossings > 0, "seed {seed}: nothing crosses the seam");
    }
}

#[test]
fn same_seed_same_map() {
    let p = params(9);
    for id in [MapId::Forest { seed: 9 }, MapId::Floor { seed: dungeon_seed(9), floor: 2 }] {
        assert_eq!(generate(&id, &p), generate(&id, &p));
    }
    let floor = generate(&MapId::Floor { seed: dungeon_seed(9), floor: 0 }, &p);
    let door = floor.portals.iter().find(|q| q.kind == PortalKind::Door).unwrap();
    assert_eq!(generate(&door.to, &p), generate(&door.to, &p));
    assert_ne!(generate(&MapId::Forest { seed: 9 }, &p).cells, generate(&MapId::Forest { seed: 10 }, &params(10)).cells);
}

/// Walks a breadth-first route on the current map to the portal tagged `tag`.
fn walk_to(world: &mut World, tag: Tag) -> Step {
    let map = world.map().clone();
    let goal = map.portal(tag).unwrap().at;
    let mask = super::dungeon::walk_mask(&map);
    let dist = super::shape::distance(&mask, |i| mask.pos(i) == goal, true);
    let wrap = |p| map.wrap(p).unwrap();
    for _ in 0..10_000 {
        let here = wrap(world.pos);
        let d = |p: (i32, i32)| map.wrap(p).map_or(i32::MAX, |q| dist[(q.1 * map.w + q.0) as usize]);
        let dir = super::shape::DIRS.into_iter().filter(|s| d((here.0 + s.0, here.1 + s.1)) < d(here)).min_by_key(|s| d((here.0 + s.0, here.1 + s.1))).expect("a way to the portal");
        match world.step(dir) {
            Step::Moved => {}
            s => return s,
        }
    }
    panic!("never reached {tag:?}");
}

#[test]
fn walking_through_the_world() {
    let mut w = World::new(params(3));
    // Forest → ruin → floor 1.
    let Step::Portal(p) = walk_to(&mut w, Tag::Ruin) else { panic!() };
    w.go_through(&p);
    assert!(matches!(w.here, MapId::Floor { floor: 0, .. }));
    assert_eq!(w.breadcrumb(), "FOREST > FLOOR 1");
    // A room and back out to the same door.
    let Step::Portal(p) = walk_to(&mut w, Tag::Room(0)) else { panic!() };
    let door = p.arrive;
    w.go_through(&p);
    assert!(matches!(w.here, MapId::Room { .. }));
    assert!(w.breadcrumb().starts_with("FOREST > FLOOR 1 > "));
    let Step::Portal(p) = walk_to(&mut w, Tag::Out) else { panic!() };
    w.go_through(&p);
    assert_eq!(w.pos, door);
    // Down the stairwell to floor 2.
    let Step::Portal(p) = walk_to(&mut w, Tag::StairsDown) else { panic!() };
    w.go_through(&p);
    assert!(matches!(w.here, MapId::Stairwell { upper: 0, .. }));
    let Step::Portal(p) = walk_to(&mut w, Tag::Lower) else { panic!() };
    w.go_through(&p);
    assert!(matches!(w.here, MapId::Floor { floor: 1, .. }));
    // The elevator from floor 2 to floor 4.
    let Step::Portal(p) = walk_to(&mut w, Tag::Elevator) else { panic!() };
    w.go_through(&p);
    assert_eq!(w.elevator_floor, 1);
    let panel = super::rooms::elevator_panel(w.map().face_h);
    w.pos = (panel.0, panel.1 + 1);
    assert_eq!(w.step((0, -1)), Step::Panel);
    w.elevator_floor = 3;
    let Step::Portal(p) = walk_to(&mut w, Tag::Out) else { panic!() };
    w.go_through(&p);
    assert!(matches!(w.here, MapId::Floor { floor: 3, .. }));
    assert_eq!(w.map().kind(w.pos), Kind::Floor);
    assert_eq!(w.pos, w.map().portal(Tag::Elevator).unwrap().arrive);
}

#[test]
fn dungeon_passages_are_at_least_two_wide_and_walls_have_an_underside() {
    for seed in 0..SEEDS {
        let p = params(seed);
        let m = generate(&MapId::Floor { seed: dungeon_seed(seed), floor: 1 }, &p);
        let floor = |q: (i32, i32)| matches!(m.kind(q), Kind::Floor | Kind::Path);
        let open = |q: (i32, i32)| m.walkable(q) || m.kind(q) == Kind::Object;
        for y in 0..m.h {
            for x in 0..m.w {
                if floor((x, y)) {
                    assert!(open((x - 1, y)) || open((x + 1, y)), "seed {seed}: 1-wide gap at {x},{y}\n{}", m.dump());
                }
            }
        }
        assert!(m.cells.iter().any(|c| c.kind == Kind::Under), "seed {seed}: no walk-under row");
    }
}

#[test]
fn towns_keep_the_rules_and_their_rooms_lead_back() {
    let mut stores = 0;
    for seed in 0..SEEDS {
        let p = params(seed);
        let mut cache = HashMap::new();
        let id = MapId::Town { seed };
        let m = generate(&id, &p);
        let problems = check(&m);
        assert!(problems.is_empty(), "seed {seed}: {problems:?}\n{}", m.dump());
        let links = check_links(&m, &p, &mut cache);
        assert!(links.is_empty(), "seed {seed}: {links:?}");
        assert!(m.portal(Tag::Road).is_some());
        let doors = m.portals.iter().filter(|q| q.kind == PortalKind::Door).count();
        assert!(doors >= 3, "seed {seed}: {doors} doors");
        let mt = metrics(&m);
        assert!(mt.open_cells >= 100, "seed {seed}: only {} open cells", mt.open_cells);
        for q in m.portals.iter().filter(|q| q.kind == PortalKind::Door) {
            let room = generate(&q.to, &p);
            assert!(check(&room).is_empty(), "seed {seed} {:?}: {:?}", q.tag, check(&room));
            stores += usize::from(room.name == "STORE");
        }
        // The forest's road leads here.
        let forest = generate(&MapId::Forest { seed }, &p);
        assert_eq!(forest.portal(Tag::Road).map(|q| q.to.clone()), Some(id));
    }
    assert!(stores > 20, "only {stores} stores");
}

#[test]
fn forests_have_trees_and_the_ruin_is_three_wide() {
    for seed in 0..SEEDS {
        let m = generate(&MapId::Forest { seed }, &params(seed));
        assert!(m.cells.iter().any(|c| c.kind == Kind::Tree), "seed {seed}: no trees");
        let ruin = m.objects.iter().find(|o| o.kind == super::map::ObjectKind::Ruin).expect("a ruin");
        assert_eq!((ruin.w, ruin.h), (3, 3));
    }
}

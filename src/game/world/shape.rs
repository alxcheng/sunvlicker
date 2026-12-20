//! Shared generator steps: an open/solid mask, the thin-wall repair, the
//! skin pass (solid → wall top / face, or canopy / trunk), reachability,
//! distances and the room graph (Gabriel graph → spanning tree → loops).
//! Spec: docs/spec/world.md (Shared steps).

use std::collections::VecDeque;

use super::map::{Kind, Map, Pos};
use super::rng::Rng;

/// Which cells are open (walkable space) before the skin pass.
#[derive(Debug, Clone, PartialEq)]
pub struct Mask {
    pub w: i32,
    pub h: i32,
    pub wrap_x: bool,
    pub wrap_y: bool,
    pub open: Vec<bool>,
}

impl Mask {
    pub fn new(w: i32, h: i32, wrap_x: bool, wrap_y: bool) -> Self {
        Self { w, h, wrap_x, wrap_y, open: vec![false; (w * h) as usize] }
    }

    pub fn index(&self, p: Pos) -> Option<usize> {
        let x = if self.wrap_x { p.0.rem_euclid(self.w) } else { p.0 };
        let y = if self.wrap_y { p.1.rem_euclid(self.h) } else { p.1 };
        (x >= 0 && x < self.w && y >= 0 && y < self.h).then(|| (y * self.w + x) as usize)
    }

    /// Off a non-wrapping edge counts as solid.
    pub fn get(&self, p: Pos) -> bool {
        self.index(p).is_some_and(|i| self.open[i])
    }

    pub fn set(&mut self, p: Pos, open: bool) {
        if let Some(i) = self.index(p) {
            self.open[i] = open;
        }
    }

    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, open: bool) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set((xx, yy), open);
            }
        }
    }

    pub fn pos(&self, i: usize) -> Pos {
        (i as i32 % self.w, i as i32 / self.w)
    }
}

pub const DIRS: [Pos; 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// Opens every vertical run of solid cells shorter than `face_h + 1` that
/// has open space directly above and below it. Such a wall would be all face
/// and no top, which doesn't read as a wall in 3/4 view. Returns cells opened.
pub fn repair_thin(mask: &mut Mask, face_h: i32) -> usize {
    let mut opened = 0;
    for x in 0..mask.w {
        let mut y = 0;
        while y < mask.h {
            if mask.get((x, y)) || !mask.get((x, y - 1)) {
                y += 1;
                continue;
            }
            // A solid run starts at y, under an open cell.
            let mut end = y;
            while end < mask.h && !mask.get((x, end)) {
                end += 1;
            }
            let len = end - y;
            if len <= face_h && mask.get((x, end)) {
                for yy in y..end {
                    mask.set((x, yy), true);
                    opened += 1;
                }
            }
            y = end;
        }
    }
    opened
}

/// Removes one-cell oddities until none are left: a solid cell with open
/// space left and right (a one-wide wall fin) is opened; an open cell with
/// solid on three sides (a dead-end nub) is closed (T047); an open cell
/// with solid left and right (a one-wide gap) gets its right neighbour
/// opened (T044). Cells `keep` names are left alone. Returns changes.
pub fn tidy(mask: &mut Mask, keep: &dyn Fn(Pos) -> bool) -> usize {
    let mut total = 0;
    for _ in 0..20 {
        let mut changed = 0;
        for y in 0..mask.h {
            for x in 0..mask.w {
                let o = |dx: i32, dy: i32| mask.get((x + dx, y + dy));
                if keep((x, y)) {
                    continue;
                }
                if !o(0, 0) && o(-1, 0) && o(1, 0) {
                    mask.set((x, y), true);
                    changed += 1;
                } else if o(0, 0) && DIRS.iter().filter(|d| !o(d.0, d.1)).count() >= 3 {
                    mask.set((x, y), false);
                    changed += 1;
                } else if o(0, 0) && !o(-1, 0) && !o(1, 0) && x + 2 < mask.w && !keep((x + 1, y)) {
                    // A one-wide gap is widened to the right (T044).
                    mask.set((x + 1, y), true);
                    changed += 1;
                }
            }
        }
        total += changed;
        if changed == 0 {
            break;
        }
    }
    total
}

/// Turns the mask into cells: open cells become `open_kind`; a solid cell
/// whose first open cell straight below is 1..=`face_h` cells down becomes
/// `face`, other solid cells `top`.
pub fn skin(map: &mut Map, mask: &Mask, face_h: i32, top: Kind, face: Kind, open_kind: Kind) {
    for y in 0..map.h {
        for x in 0..map.w {
            let kind = if mask.get((x, y)) {
                open_kind
            } else if (1..=face_h).any(|d| mask.get((x, y + d)) && (1..d).all(|e| !mask.get((x, y + e)))) {
                face
            } else {
                top
            };
            map.set_kind((x, y), kind);
        }
    }
}

/// Turns each wall top with plain ground directly above it into `Under`:
/// the row of a wall's south side you can step onto, drawn over the walker.
pub fn undersides(map: &mut Map) {
    for y in 0..map.h {
        for x in 0..map.w {
            if map.kind((x, y)) == Kind::WallTop && matches!(map.kind((x, y - 1)), Kind::Floor | Kind::Path | Kind::Stairs) {
                map.set_kind((x, y), Kind::Under);
            }
        }
    }
}

/// Every cell reachable from `start` through cells where `pass` is true
/// (4-neighbour steps, wrapping like the mask).
pub fn flood(mask: &Mask, start: Pos, pass: impl Fn(usize) -> bool) -> Vec<bool> {
    let mut seen = vec![false; mask.open.len()];
    let Some(s) = mask.index(start) else { return seen };
    if !pass(s) {
        return seen;
    }
    seen[s] = true;
    let mut queue = VecDeque::from([s]);
    while let Some(i) = queue.pop_front() {
        let p = mask.pos(i);
        for d in DIRS {
            if let Some(j) = mask.index((p.0 + d.0, p.1 + d.1)) {
                if !seen[j] && pass(j) {
                    seen[j] = true;
                    queue.push_back(j);
                }
            }
        }
    }
    seen
}

/// Steps from each cell to the nearest cell where `source` is true
/// (4-neighbour, wrapping). With `open_only`, steps only go through open cells
/// (others stay i32::MAX); without it, through anything.
pub fn distance(mask: &Mask, source: impl Fn(usize) -> bool, open_only: bool) -> Vec<i32> {
    let mut dist = vec![i32::MAX; mask.open.len()];
    let mut queue = VecDeque::new();
    for (i, d) in dist.iter_mut().enumerate() {
        if source(i) {
            *d = 0;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        let p = mask.pos(i);
        for d in DIRS {
            if let Some(j) = mask.index((p.0 + d.0, p.1 + d.1)) {
                if dist[j] == i32::MAX && (!open_only || mask.open[j]) {
                    dist[j] = dist[i] + 1;
                    queue.push_back(j);
                }
            }
        }
    }
    dist
}

/// Squared distance between two points; `wrap` = (w, h) to measure around a
/// wrapping map (0 = no wrap on that axis).
pub fn dist2(a: Pos, b: Pos, wrap: (i32, i32)) -> i64 {
    let (dx, dy) = delta(a, b, wrap);
    (dx as i64).pow(2) + (dy as i64).pow(2)
}

/// The shortest step from `a` to `b`, around the wrap if that's shorter.
pub fn delta(a: Pos, b: Pos, wrap: (i32, i32)) -> Pos {
    let short = |d: i32, w: i32| {
        if w > 0 {
            let d = d.rem_euclid(w);
            if d > w / 2 { d - w } else { d }
        } else {
            d
        }
    };
    (short(b.0 - a.0, wrap.0), short(b.1 - a.1, wrap.1))
}

/// Graph edges between points: the Gabriel graph (no third point inside the
/// circle on an edge's diameter), then a minimum spanning tree over it
/// (Kruskal), then each remaining edge kept with chance `loops`. At least one
/// extra edge is kept when any exist, so the graph has a loop. Returns
/// (a, b, in_tree).
pub fn graph(points: &[Pos], wrap: (i32, i32), loops: f32, rng: &mut Rng) -> Vec<(usize, usize, bool)> {
    let n = points.len();
    let mut edges = Vec::new();
    for a in 0..n {
        for b in a + 1..n {
            let ab = dist2(points[a], points[b], wrap);
            let blocked = (0..n).any(|c| c != a && c != b && dist2(points[a], points[c], wrap) + dist2(points[b], points[c], wrap) < ab);
            if !blocked {
                edges.push((ab, a, b));
            }
        }
    }
    edges.sort();
    let mut parent: Vec<usize> = (0..n).collect();
    fn root(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    let mut out = Vec::new();
    let mut extra = Vec::new();
    for &(_, a, b) in &edges {
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        if ra != rb {
            parent[ra] = rb;
            out.push((a, b, true));
        } else {
            extra.push((a, b));
        }
    }
    let before = out.len();
    for &(a, b) in &extra {
        if rng.chance(loops) {
            out.push((a, b, false));
        }
    }
    if out.len() == before && !extra.is_empty() && loops > 0.0 {
        let (a, b) = *rng.pick(&extra);
        out.push((a, b, false));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::world::map::{AreaType, MapId, Style};

    fn mask_from(rows: &[&str]) -> Mask {
        let mut m = Mask::new(rows[0].len() as i32, rows.len() as i32, false, false);
        for (y, r) in rows.iter().enumerate() {
            for (x, c) in r.chars().enumerate() {
                m.set((x as i32, y as i32), c == '.');
            }
        }
        m
    }

    #[test]
    fn thin_walls_open_and_thick_walls_stay() {
        let mut m = mask_from(&["#####", "..#..", "#####", "#####", ".....", "#####", "#####", "#####", "....."]);
        let opened = repair_thin(&mut m, 2);
        // Rows 2-3 (2 tall) between row 1 and row 4 in columns 0,1,3,4: opened.
        assert!(m.get((0, 2)) && m.get((0, 3)));
        // Rows 5-7 (3 tall) stay.
        assert!(!m.get((0, 5)));
        // Column 2: the run rows 1..3 is 3 tall: stays.
        assert!(!m.get((2, 2)));
        assert_eq!(opened, 8);
    }

    #[test]
    fn skin_makes_faces_under_tops() {
        let m = mask_from(&["###", "###", "###", "...", "#.#"]);
        let mut map = Map::new(MapId::Forest { seed: 0 }, AreaType::Room, Style::Dungeon, 3, 5, Kind::Void);
        skin(&mut map, &m, 2, Kind::WallTop, Kind::WallFace, Kind::Floor);
        assert_eq!(map.dump(), "###\n|||\n|||\n...\n#.#\n");
    }

    #[test]
    fn graph_is_connected_with_a_loop() {
        let pts = [(0, 0), (10, 0), (0, 10), (10, 10), (5, 5), (20, 5)];
        let mut rng = Rng::new(1);
        let g = graph(&pts, (0, 0), 0.0, &mut rng);
        assert_eq!(g.iter().filter(|e| e.2).count(), pts.len() - 1);
        let g = graph(&pts, (0, 0), 0.01, &mut rng);
        assert!(g.iter().any(|e| !e.2), "a loop is forced");
    }

    #[test]
    fn wrapped_delta_is_shortest() {
        assert_eq!(delta((1, 0), (95, 0), (96, 0)), (-2, 0));
        assert_eq!(delta((1, 0), (95, 0), (0, 0)), (94, 0));
    }
}

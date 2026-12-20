//! The map model: a grid of cells seen in 3/4 view, objects standing on it,
//! and portals to other maps. Spec: docs/spec/world.md (Map model).

/// A cell position. On wrapping maps, positions outside 0..w / 0..h wrap.
pub type Pos = (i32, i32);

/// What a cell is. Solid kinds block walking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Outside the map: solid, drawn as background.
    Void,
    /// Walkable ground: dungeon floor, room floor, forest grass.
    Floor,
    /// Walkable: a forest path, or a rug indoors.
    Path,
    /// Walkable stair steps (stairwells). `tone` = depth.
    Stairs,
    /// Solid: the top of a wall mass (seen from above).
    WallTop,
    /// Walkable: the first row of wall top on a wall's south side. It's drawn
    /// as wall top, over the walker, so you can step "under" the wall's edge
    /// and it hides your feet (T042, T045).
    Under,
    /// Solid: the south face of a wall mass, `face_h` cells tall.
    WallFace,
    /// Solid: a tree stands here. This is generation data only: how it looks
    /// (a two-cell tree whose head covers the cell above) is decided by
    /// `ui::map_visual` (T056).
    Tree,
    /// Solid: water.
    Water,
    /// Solid: under an object (see `Map::objects`).
    Object,
    /// Walkable portal: a door in a face, a bottom-wall exit, a hollow.
    Door,
    /// Walkable portal on the ground.
    Hole,
    /// Solid: the elevator's floor panel, in a face. Walk into it to use it.
    Panel,
}

impl Kind {
    pub fn walkable(self) -> bool {
        matches!(self, Kind::Floor | Kind::Path | Kind::Stairs | Kind::Door | Kind::Hole | Kind::Under)
    }

    /// Part of a wall mass (built by the skin pass), walkable underside included.
    pub fn wall(self) -> bool {
        matches!(self, Kind::WallTop | Kind::WallFace | Kind::Panel | Kind::Under)
    }

    /// Wall top, seen from above (the walk-under row included).
    pub fn top(self) -> bool {
        matches!(self, Kind::WallTop | Kind::Under)
    }

}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub kind: Kind,
    /// Look variant: floor texture, stair depth (0 = top, higher = deeper).
    pub tone: u8,
}

impl Cell {
    pub const VOID: Cell = Cell { kind: Kind::Void, tone: 0 };

    pub fn new(kind: Kind) -> Self {
        Self { kind, tone: 0 }
    }
}

/// Which family of maps a map belongs to. Each has its own structures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AreaType {
    /// Outdoors: clearings, paths, tree clumps, trees, ponds, portal spots.
    Forest,
    /// A dungeon floor: halls, rooms, horizontal and vertical corridors, doors.
    DungeonFloor,
    /// A small room behind a door (or a hollow tree, a burrow).
    Room,
    /// Stairs between two floors.
    Stairwell,
    /// The elevator car.
    Elevator,
    /// Streets, plazas and terraced blocks with shop and home doors.
    Town,
}

/// Look family: picks the palette and tile painters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Style {
    Dungeon,
    Forest,
    /// Streets and terraces (Azul art).
    Town,
    /// Inside a convenience store (7-11 art).
    Store,
    /// Inside a hollow tree.
    Hollow,
    /// An earth burrow under a hole.
    Burrow,
}

/// Identifies a portal within its map, so the map on the other side can find it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tag {
    /// A sub-map's way back out.
    Out,
    /// Dungeon floor: the n-th door to a room.
    Room(u16),
    /// Dungeon floor: the stairwell door going down / up.
    StairsDown,
    StairsUp,
    /// Dungeon floor: the elevator door.
    Elevator,
    /// Dungeon floor 0: the way out to the forest.
    Exit,
    /// Stairwell: the door to the floor above / below.
    Upper,
    Lower,
    /// Forest: the ruin leading into the dungeon.
    Ruin,
    /// Forest: the n-th hollow tree / hole.
    Hollow(u16),
    Hole(u16),
    /// Forest ↔ town: the road.
    Road,
}

/// How a portal looks (and where it may sit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortalKind {
    /// A door in a wall face, to a room.
    Door,
    /// A door in a wall face to a stairwell (▼ going down, ▲ up).
    StairsDown,
    StairsUp,
    /// Sliding doors in a wall face.
    Elevator,
    /// A gap in a bottom wall: a sub-map's way out.
    Exit,
    /// The ruin's doorway (forest).
    Ruin,
    /// A hollow in a tree's trunk.
    Hollow,
    /// A hole in the ground.
    Hole,
}

/// Which map. Every map is generated from its id alone (plus the world's
/// parameters), so sub-maps cost nothing until entered and always come back the same.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MapId {
    Forest { seed: u64 },
    Floor { seed: u64, floor: i32 },
    /// A sub-map reached through `via` (a door, hollow or hole) in `parent`.
    Room { parent: Box<MapId>, via: Tag },
    /// Between floor `upper` and `upper + 1`.
    Stairwell { seed: u64, upper: i32 },
    Elevator { seed: u64 },
    /// The town off the forest's road.
    Town { seed: u64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Portal {
    /// The trigger cell: stepping onto it goes through.
    pub at: Pos,
    /// Where you stand when you come out of this portal (next to `at`).
    pub arrive: Pos,
    pub kind: PortalKind,
    pub tag: Tag,
    /// The map on the other side and the tag of the portal you come out of.
    pub to: MapId,
    pub to_tag: Tag,
}

/// Things standing on the map, drawn as a whole (statues, furniture, stumps).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjectKind {
    Statue,
    Altar,
    Crate,
    Desk,
    Shelf,
    Bed,
    Pew,
    Barrel,
    Stump,
    Stone,
    /// The forest ruin: a stone arch with a doorway at the bottom middle.
    Ruin,
    /// A big tree with a hollow at the bottom middle.
    HollowTree,
    // Rooms (Horror House art).
    Tv,
    Fridge,
    Toilet,
    Tub,
    Dresser,
    Stool,
    Doll,
    /// A dark standing figure.
    Figure,
    // Decals: drawn flat, block nothing (`solid_rows` 0).
    /// On the floor, 2 × 2.
    Pentagram,
    /// Hung on a wall face.
    Picture,
    Portrait,
    Mirror,
    /// A blank plaque on a wall face.
    Sign,
    /// Small stones on the ground.
    Pebbles,
    // Town (Azul art).
    Fence,
    Pole,
    // Store (7-11 art).
    StoreShelf,
    ColdCase,
    Counter,
    Cat,
    // Forest (GameBoy art).
    Bramble,
    Bush,
    Boulder,
    Signpost,
    /// A pale smiling figure standing alone.
    Clown,
}

impl ObjectKind {
    /// How many of an object's rows, counted from the bottom, block walking.
    /// The rows above are only picture: you can walk behind them (T048).
    pub fn solid_rows(self, h: i32) -> i32 {
        match self {
            k if k.decal() => 0,
            ObjectKind::Stump | ObjectKind::Statue | ObjectKind::Stone => 1,
            ObjectKind::HollowTree | ObjectKind::Ruin => 2,
            ObjectKind::Bed | ObjectKind::Shelf | ObjectKind::Fridge | ObjectKind::Toilet | ObjectKind::Tv | ObjectKind::ColdCase | ObjectKind::Pole => 1,
            _ => h,
        }
        .min(h)
    }

    /// Drawn flat under everything else, blocking nothing.
    pub fn decal(self) -> bool {
        matches!(self, ObjectKind::Pentagram | ObjectKind::Picture | ObjectKind::Portrait | ObjectKind::Mirror | ObjectKind::Sign | ObjectKind::Pebbles)
    }

    /// Hung on a wall face rather than standing on the floor.
    pub fn hung(self) -> bool {
        matches!(self, ObjectKind::Picture | ObjectKind::Portrait | ObjectKind::Mirror | ObjectKind::Sign)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Object {
    pub kind: ObjectKind,
    pub at: Pos,
    pub w: i32,
    pub h: i32,
}


/// A rectangle of cells (x, y, w, h).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl CellRect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> i32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.h
    }

    pub fn center(&self) -> Pos {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    pub fn contains(&self, p: Pos) -> bool {
        p.0 >= self.x && p.0 < self.right() && p.1 >= self.y && p.1 < self.bottom()
    }

    /// Grown by `dx` on the left/right and `dy` on top/bottom.
    pub fn grow(&self, dx: i32, dy: i32) -> Self {
        Self::new(self.x - dx, self.y - dy, self.w + 2 * dx, self.h + 2 * dy)
    }

    pub fn overlaps(&self, o: &CellRect) -> bool {
        self.x < o.right() && o.x < self.right() && self.y < o.bottom() && o.y < self.bottom()
    }
}

/// What a generator built, step by step, for the dev scene's stage views.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Notes {
    /// Dungeon: placed rooms, and whether each is a hall.
    pub rooms: Vec<(CellRect, bool)>,
    /// Graph edges between room centers / forest points; true = in the spanning tree.
    pub edges: Vec<(Pos, Pos, bool)>,
    /// Dungeon corridor pieces; true = horizontal.
    pub corridors: Vec<(CellRect, bool)>,
    /// Forest: points of interest (center, radius).
    pub points: Vec<(Pos, i32)>,
    /// Cells opened because a wall between two spaces was too thin to show.
    pub thin_opened: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Map {
    pub id: MapId,
    pub area: AreaType,
    pub style: Style,
    /// Shown in the breadcrumb ("FLOOR 2", "CLOSET").
    pub name: String,
    pub w: i32,
    pub h: i32,
    pub cells: Vec<Cell>,
    pub objects: Vec<Object>,
    pub portals: Vec<Portal>,
    pub wrap_x: bool,
    pub wrap_y: bool,
    /// Wall face height in cells (trees: 1).
    pub face_h: i32,
    /// Where a new arrival with no portal stands.
    pub start: Pos,
    pub notes: Notes,
}

impl Map {
    pub fn new(id: MapId, area: AreaType, style: Style, w: i32, h: i32, fill: Kind) -> Self {
        Self {
            id,
            area,
            style,
            name: String::new(),
            w,
            h,
            cells: vec![Cell::new(fill); (w * h) as usize],
            objects: Vec::new(),
            portals: Vec::new(),
            wrap_x: false,
            wrap_y: false,
            face_h: 2,
            start: (0, 0),
            notes: Notes::default(),
        }
    }

    /// `p` wrapped onto the map, or None if it is off a non-wrapping edge.
    pub fn wrap(&self, p: Pos) -> Option<Pos> {
        let x = if self.wrap_x { p.0.rem_euclid(self.w) } else { p.0 };
        let y = if self.wrap_y { p.1.rem_euclid(self.h) } else { p.1 };
        (x >= 0 && x < self.w && y >= 0 && y < self.h).then_some((x, y))
    }

    pub fn get(&self, p: Pos) -> Cell {
        match self.wrap(p) {
            Some((x, y)) => self.cells[(y * self.w + x) as usize],
            None => Cell::VOID,
        }
    }

    pub fn kind(&self, p: Pos) -> Kind {
        self.get(p).kind
    }

    pub fn set(&mut self, p: Pos, cell: Cell) {
        if let Some((x, y)) = self.wrap(p) {
            self.cells[(y * self.w + x) as usize] = cell;
        }
    }

    pub fn set_kind(&mut self, p: Pos, kind: Kind) {
        if let Some((x, y)) = self.wrap(p) {
            self.cells[(y * self.w + x) as usize].kind = kind;
        }
    }

    pub fn walkable(&self, p: Pos) -> bool {
        self.kind(p).walkable()
    }

    /// The portal whose trigger cell is `p`.
    pub fn portal_at(&self, p: Pos) -> Option<&Portal> {
        let p = self.wrap(p)?;
        self.portals.iter().find(|q| q.at == p)
    }

    pub fn portal(&self, tag: Tag) -> Option<&Portal> {
        self.portals.iter().find(|q| q.tag == tag)
    }

    /// Places an object and marks its blocking rows (`ObjectKind::solid_rows`) solid.
    pub fn add_object(&mut self, kind: ObjectKind, at: Pos, w: i32, h: i32) {
        for y in at.1 + h - kind.solid_rows(h)..at.1 + h {
            for x in at.0..at.0 + w {
                self.set_kind((x, y), Kind::Object);
            }
        }
        self.objects.push(Object { kind, at, w, h });
    }

    /// One character per cell, for tests and debugging.
    #[cfg(test)]
    pub fn dump(&self) -> String {
        let mut s = String::new();
        for y in 0..self.h {
            for x in 0..self.w {
                s.push(match self.kind((x, y)) {
                    Kind::Void => ' ',
                    Kind::Floor => '.',
                    Kind::Path => ',',
                    Kind::Stairs => '=',
                    Kind::WallTop => '#',
                    Kind::Under => '_',
                    Kind::WallFace => '|',
                    Kind::Tree => 'T',
                    Kind::Water => '~',
                    Kind::Object => 'o',
                    Kind::Door => '+',
                    Kind::Hole => 'O',
                    Kind::Panel => 'P',
                });
            }
            s.push('\n');
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_and_edges() {
        let mut m = Map::new(MapId::Forest { seed: 0 }, AreaType::Forest, Style::Forest, 4, 3, Kind::Floor);
        assert_eq!(m.kind((-1, 0)), Kind::Void);
        m.wrap_x = true;
        m.set_kind((3, 1), Kind::Water);
        assert_eq!(m.kind((-1, 1)), Kind::Water);
        assert_eq!(m.kind((7, 1)), Kind::Water);
        assert_eq!(m.kind((0, -1)), Kind::Void, "y does not wrap");
        m.add_object(ObjectKind::Stump, (0, 0), 2, 1);
        assert!(!m.walkable((1, 0)));
        assert!(m.walkable((2, 0)));
        // A stump two rows tall blocks only its bottom row.
        m.add_object(ObjectKind::Stump, (0, 1), 2, 2);
        assert!(m.walkable((0, 1)) && !m.walkable((0, 2)));
    }
}

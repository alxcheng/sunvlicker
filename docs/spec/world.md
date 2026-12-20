# World maps

Top-down maps in 3/4 view: generated from an id, joined by portals into
sub-maps. Rust: `src/game/world/` (model and generators),
`src/ui/map_tiles.rs` and `src/ui/map_render.rs` (drawing),
`src/dev/scenes/mapgen.rs` (the dev scene). Design: `docs/design/traversal.md`.

## Randomness (`rng.rs`)

- **`mix(z)`** is SplitMix64:
  1. `z += 0x9e3779b97f4a7c15`
  2. `z = (z ^ z>>30) * 0xbf58476d1ce4e5b9`
  3. `z = (z ^ z>>27) * 0x94d049bb133111eb`
  4. return `z ^ z>>31`

  All arithmetic wraps at 64 bits.
- **`derive(seed, label)`** = `mix(seed ^ mix(label + 0x5155_4e56_4c49_434b))`.
- **`Rng`** is xorshift64\*:
  - state = `mix(seed) | 1`
  - step: `x ^= x>>12; x ^= x<<25; x ^= x>>27`, and output `x * 0x2545f4914f6cdd1d`
- **Rng helpers:**
  - `f32()` = `(out >> 40) / 2^24`
  - `range(lo, hi)` = `lo + out % (hi-lo+1)`, inclusive; `lo` if `hi <= lo`
  - `chance(p)` = `f32() < p`
  - `pick` = `range(0, n-1)`
  - `shuffle` is Fisher–Yates from the end, `j = range(0, i)`
- **Value noise** `value_noise(seed, x, y, cell, period)`:
  - Lattice point (i, j) has the value `mix(seed ^ mix(i·0x9e3779b9 ^ rotl(j·0x85ebca6b, 17))) >> 40 / 2^24`.
  - When an axis has a period > 0, its indices wrap modulo that period.
  - Values are interpolated with smoothstep `t²(3 − 2t)`.
- **`fbm(seed, x, y, cell, octaves, wrap)`** adds octaves:
  - octave `o` uses seed `seed + 7919·o`, weight `0.5^o`, and nominal cell `cell·0.5^o`
  - the sum is normalized by the total weight
  - on an axis that wraps with size `W`, the period is `max(1, round(W / cell_o))` and the cell is snapped to `W / period`, so the noise tiles exactly (y is rescaled into x's lattice)

## Map model (`map.rs`)

- A map is a `w × h` grid of **cells** `{ kind, tone }`, with `objects`, `portals`, `wrap_x`, `wrap_y`, `face_h` (the wall face height in cells), `start`, `name`, `area` and `style`.
- **Off-map positions:**
  - on a wrapping axis they fold modulo the size
  - otherwise they read as `Void`, which is solid
- **Kinds:**
  - **Walkable:** Floor, Path, Stairs, Door, Hole, Under.
  - **Under** is the first row of wall top on a wall's south side: walkable, drawn as wall top over the walker, so stepping onto it hides the walker's lower body. `shape::undersides` turns every WallTop whose cell above is Floor, Path or Stairs into Under; it runs last on dungeon floors, rooms, the stairwell and the elevator. For the skin, door and face rules Under counts as wall top.
  - **Solid:** Void, WallTop, WallFace, Tree, Water, Object, Panel.
  - **Tree** is generation data only: a tree stands in this cell and blocks it. How it looks is up to the visual layer (`map_visual`), which draws a two-cell tree whose head covers the cell above (T056).
- **`tone`** picks a floor look:
  - **dungeon:** 0–1 rooms (1 is cracked, chance 0.12), 2 corridors, 4–5 halls (a checker on `(x/2 + y/2) % 2`)
  - **forest:** 0–3 grass, 4 dark grass, 5 flowers
  - **stairwell:** depth, 0–14 (`STAIR_DEPTH`)
  - **town:** 0 paving, 1 worn paving (chance 0.1), 3 plain (0.05), 2 plaza, 4 lit (in front of a door), 5 half lit (either side of it)
- **Area types and their structures:**
  - **Forest:** hub, clearings, paths, clumps, lone trees, ponds, standing stones, ruin, hollow trees, holes.
  - **DungeonFloor:** halls, rooms, horizontal corridors, vertical corridors, doors.
  - **Room:** furniture.
  - **Stairwell:** landings, two flights.
  - **Elevator:** a panel.
  - **Town:** streets, plazas (some with steps), buildings, shop and home doors.
- **Styles** pick the palette and art: Dungeon, Forest, Town, Store, Hollow, Burrow.
- **Objects** `{ kind, at, w, h }` mark only their bottom `solid_rows` rows `Object`; the rows above are picture only, so you can walk behind them. They are drawn whole.
  - **Kinds:**
    - shared: Statue, Altar, Crate, Desk, Shelf, Bed, Pew, Barrel, Stump, Stone, Ruin, HollowTree
    - rooms: Tv, Fridge, Toilet, Tub, Dresser, Stool, Doll, Figure, Pentagram, Picture, Portrait, Mirror, Sign
    - town: Fence, Pole
    - store: StoreShelf, ColdCase, Counter, Cat
    - forest: Pebbles, Bramble, Bush, Boulder, Signpost, Clown
  - **Decals** (Pentagram, Picture, Portrait, Mirror, Sign, Pebbles) have `solid_rows` 0. They block nothing and are drawn flat, after the cells and before the row layers.
  - **Hung** decals (Picture, Portrait, Mirror, Sign) sit on WallFace cells: `rooms::hang(kind, at, w)` puts a `w × fh` object at a face whose top row is `at.y`, if every cell is WallFace and no other hung object in that row is within 1 cell of it.
  - **Floor marks:** `rooms::mark` puts a decal on Floor/Path cells, not on the arrival cell, not overlapping an object.
  - **`solid_rows`:**
    - 0: decals
    - 1: Stump, Statue, Stone, Bed, Shelf, Fridge, Toilet, Tv, ColdCase, Pole
    - 2: HollowTree, Ruin
    - everything else: its full height
- **Portals** `{ at, arrive, kind, tag, to, to_tag }`:
  - Stepping onto `at` goes through to map `to`, at the `arrive` cell of the portal tagged `to_tag` there.
  - `arrive` is next to `at`.
  - Portal kinds: Door, StairsDown, StairsUp, Elevator (in a wall face); Exit (a gap in a bottom wall); Ruin and Hollow (a doorway in an object); Hole (on the ground).

### Map ids and seeds

| Id | Seed it generates from |
|---|---|
| `Forest { seed }` | `seed` (the world seed) |
| `Floor { seed, floor }` | `derive(seed, 100 + floor)`, where `seed = derive(world, 1)`; retry `k` uses `derive(seed, 100 + floor + 1000k)` |
| `Room { parent, via }` | `derive(seed(parent), code(via))`. Codes: Room(n) 1000+n, Hollow(n) 2000+n, Hole(n) 3000+n. A town's rooms use the same codes with the town as parent |
| `Stairwell { seed, upper }` | between floor `upper` and `upper + 1` (fixed layout) |
| `Elevator { seed }` | fixed layout |
| `Town { seed }` | `derive(seed, 500 + 1000k)` for retry `k` (k < 20); the world seed, like the forest |

Forest retry `k` uses `derive(seed, 7 + 1000k)`. A map is a pure function of its id and the parameters, so a sub-map is built only when it is entered and is the same on every visit.

## Shared steps (`shape.rs`)

- **Mask:** open or solid per cell; off a non-wrapping edge counts as solid.
- **Thin-wall repair, `repair_thin(mask, fh)`:**
  - In each column, any run of solid cells that has open cells directly above and below it and is `≤ fh` long is opened.
  - Reason: a wall must be at least `fh + 1` tall to show a top above its face.
- **Skin, `skin(fh, top, face, open)`:**
  - An open cell becomes `open`.
  - A solid cell whose first open cell straight below is 1..=`fh` cells down becomes `face`.
  - Any other solid cell becomes `top`.
  - Walls use WallTop/WallFace with `fh = 2`. In the forest every solid cell is Tree (the skin is called with Tree for both top and face, `fh = 1`).
- **Flood** and **distance** are 4-neighbour BFS that wrap like the mask.
- **Graph `graph(points, wrap, loops)`:**
  1. Build the Gabriel edges: (a, b) is kept unless some c has `d²(a,c) + d²(b,c) < d²(a,b)` (distances measured around the wrap).
  2. Sort them by `(d², a, b)`.
  3. Kruskal picks the spanning tree.
  4. Each remaining edge is kept with chance `loops`.
  5. If none was kept but some exist (and `loops > 0`), one is picked at random.
- **`delta(a, b, wrap)`** is the shortest step around the wrap.

## Dungeon floor (`dungeon.rs`)

Default parameters: 72 × 54 cells, halls 2, rooms 7, loops 0.3, door_every 9, floors 4, face_h 2, pillars on.

1. **Rooms.**
   - Halls first: 14–22 wide × 9–13 tall. Then rooms: 7–12 × 5–9.
   - Each gets up to 300 tries, at `x ∈ [2, W−2−w]` and `y ∈ [fh+2, H−2−h]`.
   - A spot is rejected if the rect grown by (3, fh+2) overlaps a placed room.
   - Fewer than 3 rooms means the attempt fails.
2. **Carving each room.**
   - Open the rect, then roll `r`:
     - **Cross** (cut all four corners, `w/4 × h/4`): a hall with `r < 0.35`, or a room with `r < 0.15` that is at least 9 × 7.
     - **L** (cut one random corner, `w/2 × h/2`): a room with `r < 0.4`.
   - **Pillars:** halls other than the first, with pillars on and chance 0.7. They are put in the mask after corridors are cut (step 5) and kept out of tidying. Pillars are 1 × (fh+1) at `x = x0+2, x0+6, …` up to `x1−3`.
     - The first row is at `y0 + 2`.
     - A second row goes at `y1 − 2 − fh` only if `h ≥ 2(fh+1) + 8`.
   - The first hall is always one plain space.
3. **Graph** over the room centers (`center = (x + w/2, y + h/2)`), with `loops`.
4. **Corridors.**
   - **Width:** an edge in the spanning tree that touches a hall is 2–3 wide; any other edge is 2.
   - **Lanes:** a corridor `wd` wide may meet a room spanning `[lo, hi)` on an axis at `x = lo`, `x = hi − wd`, or `lo + 2 ≤ x ≤ hi − 2 − wd`; never one cell in, which would leave a one-cell sliver of wall. `lane(spans)` picks uniformly among the x in `[max lo, min hi − wd]` that suit every span, or none.
   - **Straight vertical**, if there is a lane for both rooms' x spans: from center-y to center-y.
   - **Straight horizontal**, likewise on y.
   - **Otherwise**, take a point `a` in A and `b` in B, each coordinate a lane for that room alone (or its x / y if none), then pick:
     - **Z**, if `|bx−ax| > 10` and chance 0.3: horizontal to `mx ∈ [min+3, max−3]`, vertical, horizontal.
     - **L**, otherwise: with chance 0.5 horizontal-then-vertical, else vertical-then-horizontal.
   - Each piece covers its span plus `wd`, so corners overlap.
   - A piece is recorded as horizontal or vertical (shown in the dev scene's stage view).
5. **Repair:** the pillars are stamped. Then, up to 10 rounds until neither changes anything: `tidy` (pillar cells left alone), then `repair_thin(fh)`. Then any open cell not reachable from room 0's center is filled.
   - **`tidy(mask, keep)`**, repeated (up to 20 passes) until a pass changes nothing, scanning rows top to bottom, left to right, skipping `keep` cells:
     - a solid cell with open left and right (a one-wide fin) is opened
     - else an open cell with at least 3 solid 4-neighbours (a dead-end nub) is closed
     - else an open cell with solid left and right (a one-wide gap) opens its right neighbour, if `x + 2 < w` and that neighbour isn't `keep`
6. **Skin** (walls), then floor tones.
7. **Statue** (2 × 2) at `center − (1, 1)` of a hall, with chance 0.6, if the 4 × 4 around it is all floor.
8. **Door spots.**
   - A door spot is a cell where, for each `dx ∈ {−1, 0, 1}`, `(x+dx, y)` is WallFace with Floor below it.
   - The `fh−1` cells above it must be WallFace, and the cell `fh` above it WallTop.
   - The spots are shuffled.
9. **Picking doors.** Spacing is the Chebyshev distance to every door already chosen.
   1. **Up:** the first spot. On floor 0 it is the Exit to the forest (tag Exit → the forest's Ruin); otherwise StairsUp → `Stairwell{floor−1}` Lower.
   2. **Down** (not on the last floor): the spot farthest by walking distance from Up's arrival, spacing ≥ 6. Tag StairsDown → `Stairwell{floor}` Upper.
   3. **Elevator:** the spot whose walking distance is nearest half of Down's, spacing ≥ 6. Tag Elevator → `Elevator` Out.
   4. **Room doors:** first, corridor spots (in front of a horizontal corridor piece, not in a room), up to `max(1, count / door_every)`, spacing ≥ 5. Then, for each room with chance 0.5, its first spot with spacing ≥ 5. Tags Room(0, 1, …) → `Room{via}` Out.
   - Finally, while there are fewer than 3 room doors, the next spot in shuffled order with spacing ≥ 5 becomes one.
   - The door cell becomes Door; arrival is the cell below it. Then `undersides` runs. `start` = Up's arrival.
   - If any special door can't be placed, the attempt fails. Up to 20 attempts.

**Hangings (dungeon floors, step 9, before `undersides`):** scanning rows top to bottom, a WallFace with Floor below gets, with chance 0.06, a picture (2 wide), portrait (1) or sign (2). Skipped when within Manhattan distance 6 of the last one, within 2 columns and `fh` rows of a portal, or when the floor below isn't Floor for its whole width.

## Town (`town.rs`)

Default parameters: 72 × 54, streets 3–4 wide, blocks 9–14 wide and 8–11 tall, plaza chance 0.25. `face_h` is the world's.

1. **Bands.** Open everything inside a border (2 cells on the sides and bottom, `fh + 2` on top). `bands(lo, hi)`: start at `lo + street`, then repeatedly take a block of random length and a street of random width, while `at + len + street_min ≤ hi`. Columns use `bands(2, w − 2)`, rows `bands(fh + 2, h − 2)`.
2. **Blocks.** Each column × row block is:
   - a plaza with chance `plazas`
   - else, if at least 12 wide and with chance 0.4, two buildings with a 2-wide alley: the left one `5..w−7` wide
   - else one building
   - At least one plaza and at least 4 buildings, or the attempt fails.
   - A building is solid. One at least 7 × 7 loses a bottom corner with chance 0.3: `w/2 × (h/2 − 1)`, left or right.
3. **Road.** `road_x` is the right edge of the first column block past `w/3`. Open `(road_x..road_x+3, h − 2)` and `(road_x + 1, h − 1)`.
4. **Clean-up:** up to 10 rounds of `tidy` (keeping the bottom 2 rows) and `repair_thin(fh)`, until neither changes anything. The start is `(road_x + 1, h − 2)` and must be open. Anything unreachable from it is filled.
5. **Skin** with WallTop / WallFace / Floor, then floor tones (see Map model). **Steps:** a plaza at least 7 tall, with chance 0.5, gets 2 rows of Stairs across the middle (`y = r.y + r.h/2 − 1`), from `r.x + 1` to `r.right() − 2`.
6. **Road portal** at `(road_x + 1, h − 1)`: Door cell, Exit kind, tag Road → `Forest{seed}` Road; arrival is the start.
7. **Doors.** Every `door_spot` (as on dungeon floors), shuffled. Take up to `clamp(spots/6, 4, 14)`, each at Chebyshev distance at least 4 from every portal. Each is a Door portal `Room(n)` → `Room{town, Room(n)}` Out, arriving one cell below. The floor under it gets tone 4, and the cells either side tone 5. Fewer than 3 doors fails the attempt.
8. **Hangings.** `w·h/25` tries at random `(2..w−3, fh+2..h−3)`. A WallFace with Floor below, not within 2 columns and `fh` rows of a portal, gets one of picture (2 wide), portrait (1), sign (1), mirror (2), if the floor under its whole width is Floor.
9. **Street things.** `w·h/60` tries at random `(3..w−4, fh+2..h−4)`. In a plaza: a fence. Else next to a wall (4-neighbour): a pole. Else nothing. Skipped within Manhattan distance 2 of a portal's arrival. Placed like room furniture.
10. `notes.rooms` holds the buildings (false) and plazas (true). Then `undersides`.

## Sub-maps (`rooms.rs`)

- **Room.**
  - **Kind:** from `via`:
    - Hollow(n) → Hollow
    - Hole(n) → Burrow
    - from a town: Store (Store style) with chance 0.4, else one of [Bedroom, Lounge, Bathroom, Closet] (Dungeon style)
    - otherwise picked from [Closet, Cell, Office, Office, Storeroom, Chapel, Bedroom, Bedroom, Bathroom, Lounge]
  - **Inside size by kind:**

    | Kind | w | h |
    |---|---|---|
    | Closet | 4–5 | 3–4 |
    | Cell | 5–6 | 4–5 |
    | Office | 8–10 | 6–7 |
    | Chapel | 11–13 | 8–10 |
    | Storeroom | 7–9 | 6–7 |
    | Bedroom | 6–8 | 5–6 |
    | Bathroom | 5–7 | 4–5 |
    | Lounge | 8–10 | 6–7 |
    | Store | 10–12 | 7–8 |
    | Hollow | 5–7 | 4–5 |
    | Burrow | 7–9 | 5–6 |

  - **Map:** `(iw+2) × (fh+1+ih+1)`, with the inside at `(1, fh+1)`.
  - **L-cut:** a non-chapel room that is at least 7 × 5 has chance 0.3 to lose its top-left or top-right `iw/2 × ih/2`.
  - **Exit:** a gap in the bottom wall at `x = 1 + iw/2` (one to the left if that cell isn't open). Tag Out → the parent's `via`.
  - **Furniture:**

    | Kind | Furniture |
    |---|---|
    | Closet | a shelf (2 × 1) at the top-left, 1–2 crates; a doll with chance 0.3 |
    | Cell | a bed (2 × 2) in a random top corner, a toilet in the other; a figure with chance 0.4 |
    | Office | two shelves (2 × 1) in the top corners, 2–3 desks (3 × 1), a stool |
    | Bedroom | a bed (2 × 2) in a random top corner, a dresser in the other, a TV (2 × 1) at the top middle (`x0 + iw/2 − 1`), 1–3 dolls |
    | Bathroom | a toilet top-left, a tub (3 × 2) top-right; a figure with chance 0.5 |
    | Lounge | 1–2 TVs (2 × 1) at `x0 + 1 + 4i` on the top row, a fridge (2 × 1) top-right, 2–3 stools; a figure with chance 0.5 |
    | Store | a cold case on each top-row cell (chance 0.8 each); shelves (3 × 1) every 4 cells from `x0 + 1` in rows from `top + 2` every 2 while `y < top + ih − 2`; a counter (2 × 1) at `(x0, top + ih − 2)`; a cat with chance 0.6 |
    | Chapel | an altar (3 × 1) at the top middle; a rug (Path) down the middle column; pews (3 × 1) at `mid−4` and `mid+2`, every 2 rows from `top+2` |
    | Storeroom | 5–8 crates or barrels |
    | Hollow | a stump |
    | Burrow | two stones |

  - An object is placed only if:
    - all its cells are Floor
    - none is within 1 step of the arrival cell
    - every walkable cell stays reachable

    Otherwise it is skipped.
  - **Dungeon-style extras** (not stores, not hollows or burrows), after the furniture:
    - Chapels and lounges: a pentagram floor mark (2 × 2) at `(x0 + iw/2 − 1, top + ih/2 − 1)` with chance 0.5.
    - Hung on the back wall (`top − fh`), each tried at up to 6 random x: bathroom a mirror (1); bedroom a portrait (1) and a picture (2); chapel two portraits (1) and a sign (2); others a picture (2), a portrait (1) and a sign (2). Widths in cells.
- **Stairwell** (10 × (fh+12)), flights `F = 6` steps:
  - **Landings:** rows fh+1 and fh+2, on the left (x 1–3) and on the right (x 6–8).
  - **Flights:** stairs at rows fh+3 to fh+2+F on both sides.
  - **Mid landing:** across x 1–8, rows fh+3+F and fh+4+F.
  - **Divider:** a wall at x 4–5 down to the last flight row.
  - **Depth (tone):**
    - left landing 0; left flight `1 + (y − (fh+3))`
    - mid landing F+1
    - right flight `F + 2 + ((fh+2+F) − y)`; right landing `STAIR_DEPTH` = 14
  - **Upper door** at (2, fh), arrival (2, fh+1): StairsUp, tag Upper → `Floor{upper}` StairsDown. `start` is that arrival.
  - **Lower door** at (7, fh), arrival (7, fh+1): StairsDown, tag Lower → `Floor{upper+1}` StairsUp.
- **Elevator** (7 × (fh+5)):
  - 5 × 3 inside.
  - The **panel** is at (5, fh), in the face.
  - The **exit** is at (3, h−1), tag Out. It leads to the floor the panel is set to (the world substitutes it), arriving at that floor's Elevator door.

## Forest (`forest.rs`)

Default parameters: 96 × 72, wrap None (X and Both are options for special maps), openness 0.45, clearings 6, hollows 2, holes 2.

1. **Points of interest.**
   - The hub is at `(w/2, h/2)` with radius 6.
   - Clearings: the first `big` (2 if clearings ≥ 4, else 1) have radius 7–9; the rest 3–5.
   - Each clearing gets up to 200 tries.
     - On an axis that doesn't wrap, it stays `r+4` from the edges.
     - It must keep `d ≥ r + r_other + 7` from every other point (measured around the wrap).
   - Fewer than 4 points means the attempt fails.
2. **Paths.**
   - Use `graph(points, wrap, 0.3)`. Each edge is a path with disc radius 1.0 (tree edge) or 0.7 (loop).
   - **Seam paths:** on each wrapping axis, one more path runs from the point nearest the far edge across the seam to the point nearest the near edge.
   - **Path shape:** from `a`, step `d`, at `2·|d|` samples of `t ∈ [0, 1]`. The center is `a + d·t + perp·off`, where:
     - `off = bow·sin(πt) + (noise(t·|d|, cell 6) − 0.5)·3`
     - `bow = (2·f32() − 1)·min(0.2·|d|, 8)`
3. **Forced-open ground:**
   - **Clearings:** noisy discs, where `(dx² + dy²) ≤ (r·(0.8 + 0.45·noise(angle·2)))²`.
   - **Paths:** each path cell plus its 4 neighbours.
4. **Density.** A cell is open if it is forced open, or if `fbm(cell 9, 3 octaves) + 0.15·min(dist_to_forced / 5, 1) < 0.40 + 0.35·openness`.
5. **Cellular automaton**, 3 passes on cells not forced open: a cell is open if fewer than 5 of its 3 × 3 block are solid.
6. **Lone trees.**
   - `(w·h / 30)·(0.3 + openness)` tries.
   - Each try stamps a solid 2 × 2, 3 × 2, 2 × 3 or 3 × 3 at a random spot, if:
     - the stamp grown by 1 is all open
     - every cell is at least 2 from forced ground
7. **Border:** thicket 2 cells deep on each edge that doesn't wrap.
   - **Road** (when y doesn't wrap): `road_x = clamp(hub.x − 1, 3, w − 6)`. From `y = h − 2` upward, open (and force open, and mark as path) the 3 cells `road_x..road_x+3` of each row, stopping after the row where `y < h − 3` and `(road_x + 1, y − 1)` is already open. Then open `(road_x + 1, h − 1)`.
8. **Clean-up.**
   1. `repair_thin(1)`.
   2. Then, up to 30 times, for an open region the hub can't reach:
      - if it is under 40 cells, fill it
      - otherwise, cut a 2-wide trail from it toward the hub (the larger axis of `delta` first) until it meets reachable ground, then repair again
   3. Finally, fill anything still unreachable.
9. **Skin** (trees, `fh = 1`).
   - Open path cells become Path.
   - Other open cells get a tone: 4 if `fbm(cell 7, 2 octaves) > 0.6`; else 5 with chance 0.02; else `min(rng % 8, 3)`.
10. **Landmarks and portal spots.**
    - The **stump** (3 × 2) at `(hub.x−1, hub.y−2)`; `start = (hub.x, hub.y+1)`.
    - Clearings are taken farthest from the hub first.
    - **Ruin:** 3 × 3 at `(c.x−1, c.y − r/2 − 1)`, in the first clearing that takes it.
    - **Hollow trees:** 3 × 3 at `(c.x−1, c.y − r/2 − 1)` in the next ones, up to `hollows`.
    - **Other clearings:**
      - With `r ≥ 5` and chance 0.6, a pond: a disc where `dx² + dy² ≤ r² + 1`, with r 2–3, offset (±2, ±1). It is kept only if it cuts nothing off.
      - Otherwise a stone (1 × 2) at `(c.x, c.y−1)`.
    - A **doorway object** (ruin or hollow tree) needs walkable ground in front of it, 3 wide and 2 deep. Its door is the bottom-middle cell: `at + (w/2, h−1)`.
    - **Holes:** up to 400 tries for `holes` holes. A hole needs:
      - grass on its 3 × 3 block
      - a squared distance over 9 from every portal and from the start

      It arrives at the cell below.
    - **Portals:**
      - Road: at `(road_x + 1, h − 1)` (a Door cell), Exit kind, arriving one cell above → `Town{seed}` Road
      - Ruin → `Floor{dungeon, 0}` Exit
      - Hollow(n) and Hole(n) → `Room{forest, via}` Out
11. **Small things.** `w·h/40` tries at random cells, skipping any within squared distance 4 of a portal, 2 of an arrival, or 9 of the start:
    - Floor beside a Tree (4-neighbour): a bramble (chance 0.6) or a bush.
    - Other Floor, chance 0.12: a boulder.
    - Path, chance 0.25: pebbles (a decal).
    - Then a **signpost** at the first of `hub + (2,0), (−2,0), (2,2), (−2,2)` that takes it.
    - With chance 0.7, a **clown**: clearings farthest first, at `c + (0,1), (2,0), (−2,0), (0,2)`, the first spot that takes it.
    - Each placed thing obeys the same rules as room furniture (Floor only, clear of the arrival, all stays reachable).

## World (`world.rs`)

- **Start:** the world starts at the forest's `start`.
- **`step(dir)`:**
  - A Panel cell returns Panel (opens the floor picker).
  - Any other solid cell returns Blocked.
  - Otherwise you move. A portal cell returns Portal.
- **Position** is unwrapped (it keeps counting past a seam); `Map::wrap` folds it.
- **`go_through(portal)`:**
  - The destination is `portal.to`. From the elevator's exit it is `Floor{elevator_floor}` instead.
  - You arrive at the destination portal tagged `to_tag`, facing away from it (`arrive − at`).
  - Entering the elevator from floor `n` sets `elevator_floor = n`.
- **Forest ↔ town:** the forest's Road portal leads to `Town{seed}` and back.
- **Breadcrumb:** the parent chain joined with " > " (e.g. `FOREST > FLOOR 1 > OFFICE`). Stairwells and the elevator show as `FOREST > <name>`.

## Rules (`validate.rs`, checked over 50 seeds by `cargo test` and live by the dev scene)

- **Reachability:**
  - The start is walkable and not a portal.
  - Every walkable cell can be reached from the start.
- **Portals:**
  - Every portal sits on Door or Hole.
  - Its arrival is plain walkable ground next to it.
  - It is in the right place:
    - face doors have WallFace on both sides and WallFace above
    - exits have wall top (WallTop or Under) or Tree on both sides
    - doorways sit in an object
    - holes have ground on both sides
- **3/4 faces:**
  - Ground under a wall shows a full `fh`-tall face, then a top.
  - No wall (wall or door cells) between two walkable cells is `≤ fh` tall. Under cells are skipped as the ground in both checks. Trees have no 3/4 rule (they are props).
  - Every Under has Floor, Path or Stairs directly above it.
  - Every forest has Tree cells, and its ruin is 3 × 3.
  - The visual layer draws one tree per Tree cell with plain floor under it, and lush grass as LUSH autotile quarters with some edge variants.
- **Links** (`check_links`): every portal's destination has the `to_tag` portal, and that portal leads back here with this portal's tag. The elevator's destination is dynamic, so its id isn't compared.
- **Tests also check:**
  - every floor has its special doors
  - at least 3 room doors
  - dungeon floors: every Floor/Path cell has a walkable or object cell left or right of it (passages at least 2 wide), and some Under exists
  - both corridor directions
  - a loop
  - open space: `open_cells` ≥ 60 per dungeon floor, ≥ 150 per forest and ≥ 100 per town, counting cells whose 5 × 5 is all walkable or object
  - towns: a Road portal, at least 3 doors, every door's room keeps the rules, and over 50 seeds more than 20 of those rooms are stores; the forest's Road leads to the town
  - the wrapped forest has a walkable seam crossing
  - the same id gives the same map

## Tiles (`map_tiles.rs`)

- **Atlas:** one per style, 16 columns of 16 × 16 art pixels, drawn on screen at 2× (32 px per cell).
- **Slots:**

  | Slots | Contents |
  |---|---|
  | 0–5 | floors by tone |
  | 6 | stairs |
  | 7 | hole |
  | 8–12 | wall top |
  | 13 | tree head (14–17 unused) |
  | 18–22 | water |
  | 23–27 | path |
  | 28 / 29 / 30 / 31 | face top (lip) / middle / bottom (base) / single |
  | 32 | tree stump |
  | 33–34 | door (top, bottom) |
  | 35–36 | doorway (stairs) |
  | 37–38 | lift |

- **Doors fill their tile:** the top tile is bricks with the lip, then the frame from row 3 down; the bottom tile is all frame. Inside the frame (x 1–14): the door is planks with dark seams at x 5 and 10 and a 2 × 2 accent handle at (12, 3) of the bottom tile; the doorway is dark with stair lines every 4 rows; the lift is two leaves split at x 7–8 with an accent light above.
  | 39 | exit |
  | 40 | panel |
  | 41 | tree stump (alternate) |
  | 42–46 | lush grass (forest tone 4 patches) |

- **Masses** (wall top, water, path, lush grass) are blob autotiles built from four 8 × 8 quarters. Each quarter looks at its vertical neighbour `v`, horizontal neighbour `h` and diagonal `d` (true = same mass) and takes its pixels from one of 5 variant tiles:

  | Neighbours | Variant |
  |---|---|
  | not `v`, not `h` | 1, outer corner |
  | `v`, not `h` | 3, side edge |
  | not `v`, `h` | 2, top/bottom edge |
  | `v`, `h`, not `d` | 4, inner corner |
  | all | 0, fill |

- **What counts as the same mass:**
  - **wall top:** WallTop, Under or Void
  - **lush grass:** Floor or Object with tone 4
  - **water:** Water
  - **path:** Path, Door or Hole
- **Faces** are bricks: a mortar line every 4 px, with joints every 8 px offset by 4 on alternate rows. The top row has a 2 px lip, the bottom row a 3 px dark base.
- **Colors** are placeholders per style, constants in `palette()`. The user picks the real ones. Each palette also has five 5-color **ramps** (dark → light): `ramp` (tiles), `ramp_prop` (objects), `ramp_canopy`, `ramp_path`, `ramp_water`.

## Cut art (`tile_art.rs`, `cut_tiles.rs`)

The downloaded tilesets (CREDITS.md, "Map art") are bundled as PNGs in `assets/tiles/` and cut at run time. The code-drawn atlas above is drawn first, then `cut_tiles::overlay` paints cut art over the slots a style has art for. Slots it doesn't cover keep the drawn version.

- **Recoloring:** for each opaque source pixel, `l = luminance` (0.299 R + 0.587 G + 0.114 B, 0–1). It is scaled over the sheet's own darkest-to-lightest opaque range: `t = (l − lo)/(hi − lo) + shift`, clamped to 0–1. The color is then lerped along the ramp's 5 stops at `t·4`. Alpha is kept hard (opaque if ≥ 128). GameBoy sprite sheets treat 101,255,0 as transparent. A blit can also skip one exact source color (`skip`) and mirror (`flip_x`).
- **8 px sheets** (GameBoy outdoor, Azul, 7-11) are used at their own pixel size, so two 8 px tiles fill one 16 px slot.
- **Blob masses** from a source 3 × 3 blob (`blob`): the 5 variants are 9-sliced from the corners, edges and center, as 8 × 8 pieces. The edge and corner pieces are taken `inset` px in from the blob's border (0 for most sheets; 4 for the 16x16 Outdoors pack, whose rims sit about 7 px in). Inner corners: when the tileset has an RPG Maker-style inner-corner block (a 32 × 32 cross with a notch at each outer corner), each quarter is the 8 × 8 at that corner, `inset` px in. Otherwise the inner corner is the fill, with the corner pixel taken from the edge color.
- **Profile walls** (`profile_tops`): the 5 wall-top variants are painted from a list of colors by distance `d` from an exposed edge, with `fill` beyond the list:
  - `d = min(dx, dy)` for the outer corner
  - `dy` for the top edge
  - `dx` for the side edge
  - `max(dx, dy)` for the inner corner
  - here `dx`, `dy` count in from the nearer side of the 16 px tile
  - **Faces** (`faces`) are flat rows: the given top rows on the lip and single slots, the given base rows on the bottom and single slots, and the middle color elsewhere.
- **Per style:**

  | Style | Sheet | Floors | Walls / masses | Other |
  |---|---|---|---|---|
  | Dungeon | Horror House | planks (16,80); tone shifts 0, 0, −0.08, 0, +0.05, −0.03; tone 1 adds a crack (147,147 9×10) at (3,3) | profile [37,138,138,37,37] fill 37 (grays); faces top [37,138], middle 110, base [90,37] | |
  | Forest | GB outdoor, 16x16 Outdoors | grass 8 px pieces (120,32), (136,32), (120,48), (136,48), all on one base green; tone 4 plain grass (112,56) (its patch is the LUSH overlay); tone 5 sparse flowers (128,56) | tree head: the GB forest-wall crowns tile (0,32 16×16); stump: its trunks tile (0,48), mirrored for the alternate; both on `ramp_canopy` with light green skipped, on a cleared slot, so the floor shows under them. Tone 4 in the atlas is plain grass (112,56); the lush patch is the LUSH autotile: the Outdoors grass blob (0,0 48×48) with its inner-corner cross (48,0 32×32), inset 4, whose fill pixels become GB plain grass shifted −0.1 and rim pixels shifted −0.2. Path: Outdoors sand blob (0,48) with cross (48,48); water: Outdoors water blob (0,96) with cross (48,96); both inset 4, on cleared slots | |
  | Town | Azul | 8 px pieces tiled: tone 0 (16,16), 1 (8,16), 2 (48,40 8×16), 3 (0,32), 4 (16,32), 5 (8,32); stairs (8,0 8×16) | profile [dark, cream, cream, dark] fill roof (Azul 42,32,41 / 224,218,182 / 124,129,108); faces from (32,0) top and (32,8) others, bottom rows 14–15 brown 90,71,62 then dark | doors: top (24,64), bottom (24,40) |
  | Store | 7-11 | all tones (0,96), tone 1 (16,96) | profile [7,24,33; 224,248,207 ×2; 7,24,33] fill dark; faces top [dark, cream], middle light, base [48,104,80, dark] | |

- **Props** (`props(style)`): each kind has one or more variant rects. They are recolored with `ramp_prop` and shelf-packed into one 256-wide texture per style. Per object, `variant(at, n)` picks one by a hash of its position: `h = (x·73856093) ^ (y·19349663)` (u32 wrapping), then `(h ^ (h >> 13)) % n`. The rects are listed in `cut_tiles.rs` and on the tiles dev scene's prop pages. Notes:
  - **Dungeon:** the sign's lettering is blanked (a 18 × 8 rect at (3,3) filled with its background), and the pentagram is the last frame of its strip, drawn in the accent color.
  - **Forest:** the clown is frame 0 of its strip.
  - **Store:** no logo, storefront or lettering is used.
- **Kinds with no art** in a style fall back to the code-drawn `draw_object`.

## Visual layer (`map_visual.rs`, T056)

Generation data (cell kinds, tones, objects) and what gets drawn are kept apart. The generators only say what each cell *is*. `map_visual` turns that into visual data, and `map_render` only draws its output:
- **`cell(map, x, y) → CellArt`:** a stack of atlas layers (a whole slot, or autotile quarters `{base, v[4]}`), plus a stair sign, a darkening amount, face end lines, and shadows. Per kind:

  | Kind | Layers |
  |---|---|
  | Floor, Object | floor tone tile; in the Forest style, tone 4 adds LUSH quarters |
  | Path | floor 0, PATH quarters (same: Path, Door, Hole) |
  | Water | floor 0, WATER quarters (same: Water) |
  | WallTop | floor 3, WALL_TOP quarters (same: WallTop, Under, Void) |
  | Under | the floor tone tile of the cell above |
  | Tree | floor 0 only: plain ground under the tree |
  | WallFace | face or door-top tile (see Drawing) |
  | Door | the portal kind's bottom tile, or EXIT, or floor 0 |
  | Stairs, Hole, Panel | their tile |

  - Shadows: a walkable or Object cell (not a Door or Under) gets a top shadow if the cell above is face-like (WallFace, Panel, Door), and a left shadow if the cell to its left is a wall mass (WallTop, Under, WallFace, Panel).
  - Face-like cells get end lines where the neighbour isn't face-like.
- **`overlays(map, x0, y0, x1, y1)`:** the things drawn in row order with the walker, sorted by key. A thing whose bottom is in row `r` has key `2r + 1`; the walker has `2·row`.
  - **Tree** (every Tree cell, rows y0..=y1, so a tree just below the view still shows its head): the TREE_HEAD tile on the cell above and the stump (TRUNK, or TRUNK_ALT where `(x/2 + y) % 3 == 0`) on its own cell. So a walker in the row above a tree is covered by its head, and in a clump each tree's head covers the stump of the tree behind it.
  - **Under:** the wall top over an Under cell.
  - **Objects** (not decals), repeated across wrapping seams, kept if they touch the cells grown by 1 (2 below).

## Drawing (`map_render.rs`)

- **Camera:** on an axis that wraps, the view centers on the walker. Otherwise the map is clamped inside the view, or centered if it is smaller. Rounded to 2 px.
- **Per cell:**
  - The layers from `map_visual::cell`, in order. Masses are drawn over a floor tile.
  - A face directly above a Door uses that door's top tile. Stair doors get a ▲/▼ sign in the accent color.
  - Stairwell floors are darkened by `tone/STAIR_DEPTH·0.7`.
  - An Under cell draws the floor tile of the cell above it; its wall top is drawn later, in row order.
  - Face ends get a 1-art-px dark line.
- **Shadows** on walkable and object cells:
  - Under a face: 4 art px at `shadow` alpha, then 2 px at 0.4 of that.
  - Beside a mass on the left: 3 art px at 0.6 of `shadow`.
- **Map drawing** goes through `screen::keep_opaque`, so shadows darken the frame instead of thinning its alpha.
- **Props:** a non-decal sprite stands bottom-aligned on its object's cells, centered across them, over a shadow ellipse (half its width up to the object's, 3 art px tall, at 0.35 black, 2 art px above the bottom). Decals are centered both ways and drawn before the row layers.
- **Row order:** after the cells, the `overlays` (trees, wall tops of Under cells, objects) and the walker are drawn sorted by key: a thing in bottom row `r` has key `2r + 1`; the walker has `2·row`. So whatever is lower on screen covers the walker, and a thing in the walker's own row covers it too. Tall objects (statue, shelf, stone, ruin, hollow tree) rise above their cells.
- **The walker:**
  - Its feet are at `(x·CELL + CELL/2, y·CELL + 10·SCALE)` for cell position (x, y) (fractional while stepping): about mid-tile.
  - Its drawing row is `ceil(y)`: while stepping down it is in the row it's entering, while stepping up the row it's leaving.
  - The camera follows a point a quarter cell above its feet.
  - **Sprite:** the Eris Esra 16x32 template (two cells tall), from a 32 × 32 frame, drawn at SCALE (64 × 64 on screen). The frame's left is `feet.x − 16·SCALE` and its top `feet.y − 31·SCALE`. A shadow ellipse (6 × 2 art px, 0.45 black) is drawn under it, 1 art px above the feet.
  - **Rows:** down 0, right 2, up 4. Left is row 2 mirrored. Diagonal rows (1, 3) are unused.
  - **Frames:** while stepping, the walk sheet at `floor(phase) mod 4`, where `phase` is steps taken plus the progress through the current step (1 frame per step, T053). Standing, the idle sheet at `floor(time·4) mod 4`.
  - Recolored with the walker ramp [08080a, 2a2a33, 6a6a7a, b8c0cc, OFF_WHITE].
- **Walking:** held arrows step at 7 cells per second, one cell at a time. A portal step finishes, then fades out (0.15 s) and in (0.2 s).
- **Overview:** one pixel per cell (`overview_image`), scaled; it also serves as the minimap.

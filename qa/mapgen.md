# mapgen: generated top-down maps

Stage: 1. Feature
Status: in QA (current FOCUS)

Run: `cargo run`

Generated maps in 3/4 view, now drawn with art cut from the tilesets you
downloaded (CREDITS.md, "Map art"). The art is recolored to each area's
palette, and the colors are still placeholders for you to pick. The question is: **do the maps feel like
places?** That means walls that read as walls, corridors that read as corridors, real
open spaces, and a sense of going *into* places. Design and sources:
`docs/design/traversal.md`. Exact rules: `docs/spec/world.md`.

## Controls
- **Arrows (hold):** walk. Stepping on a door, hole, hollow or the ruin goes through.
- **Back:** overview of the whole map (back again to return).
- **Elevator:** walk up into the panel on the back wall (or confirm facing it), then pick a floor with up/down and confirm. Walk out of the doors.
- **Debug window:**
  - views: Walk, Overview, Stages (arrows step through the generator's stages)
  - minimap, shadows, face edge lines, grid
  - seed −1 / +1 / random (applies at once); jump to the forest, floor 1 or the town
  - forest: openness (0 = Omori-like woods with paths, 1 = Yume Nikki-like open ground), clearings, wrap, size
  - dungeon: halls, rooms, loops, door spacing, pillars, size
  - settings changes wait for **Regenerate**

## The world, as generated
- **Forest** (you start at the stump in the middle):
  - it no longer wraps by default (T049); set wrap to left-right in the debug window to try the wrapping version
  - the **ruin** leads into the dungeon
  - **hollow trees** and **holes** lead to tiny rooms
  - **the road** runs down from the stump to the bottom edge and leads to the town
- **Town:** streets, plazas (some with steps), buildings with lit doors. About 4 in 10 doors are **stores**; the others are bedrooms, lounges, bathrooms and closets.
- **Dungeon, 4 floors:**
  - halls, rooms, horizontal corridors (wall face above, doors in it), vertical corridors (thin wall tops either side)
  - **doors** lead to small rooms (closet, cell, office, storeroom, chapel, bedroom, bathroom, lounge)
  - **▼ / ▲ doors** lead to a stairwell between floors
  - **the lift door** leads to the elevator

## Fixed this pass (T056), please recheck
- **Trees are props:** every tree cell gets a two-cell tree (stump in the cell, head on the cell above), with plain grass drawn under it. Walk along the top of any tree clump and the heads cover you.
- **Floor blending from the tileset:** lush grass patches, paths and ponds use the 16x16 Outdoors pack's autotiles (outer edges and inner corners), so they have ragged, rounded edges instead of squares. The patches are Game Boy grass a shade darker.
- **Under the hood:** the generator says what a cell is (tree, path, grass tone…), and a separate visual step decides what to draw.

## Fixed this pass (T051–T054), please recheck
- **T051:** you can step one row into a tree clump's top edge, and its canopy covers you. A clump looks a row taller than it blocks.
- **T052:** the ruin is 3 wide (was 5), and you can walk behind its top row.
- **T053:** the walk animation is half as fast (one frame per step).
- **T054/T055:** tree clumps are packed round trees (the Game Boy forest-wall tiles) with trunks along the front. There's no flat green fill and no slab edges. **Floor blending:** in the forest and the town, neighbouring floor tones fade into each other over a few pixels, with no hard squares. Dungeon floors stay crisp so the hall checker reads.

## New this pass: the downloaded tilesets
- **Walker:** the Eris Esra template, two cells tall, with walk and idle animations in four directions.
- **Dungeon:** Horror House floors and walls. Rooms have beds, TVs, fridges, toilets, tubs, dressers, dolls and pale figures. Pictures, portraits, mirrors and blank signs hang on the walls, and some chapels and lounges have a pentagram on the floor.
- **Forest:** GameBoy grass, tree masses and trunks; dirt paths and ponds from the 16x16 Outdoors set. Dead brambles, bushes, boulders, pebbles, a blank signpost, and sometimes a clown standing in a far clearing.
- **Town (new):** Azul streets, roofs and doors. Stores use the 7-11 set: cold cases, shelf rows, a counter, sometimes a cat. There's no logo and no lettering.
- **Not used:** Monochrome Caves and Dracula's Manor (side-view), Bountiful Bits (10 px grid) and the expression sheets. They're credited and kept for later.

## Changed in the pass before (T041–T050)
- **Depth:** things lower on screen now cover the walker. You can walk behind the stump, statues and the hollow tree's canopy, and step one row "under" the bottom edge of a wall (its top hides your legs). The walker's feet are mid-tile.
- **Doors** fill their whole tile.
- **Dungeon:** corridors are at least 2 wide; rooms are a bit bigger; one-cell slivers, nubs and gaps in walls are cleaned up.
- **Stairwell:** smaller (10 × 14), and the lower side is darker.
- **Forest:** no wrap by default.

## Check
- [ ] Walking under wall edges and behind props: does it give depth, or hide too much of the walker?
- [ ] Walls read as walls: tops vs faces, and the shadow under faces
- [ ] Horizontal vs vertical corridors look different and both read clearly
- [ ] The halls feel like big open spaces; pillars and statues help
- [ ] Going through a door into a small room feels like entering somewhere
- [ ] The stairwell reads as going down (it darkens with depth)
- [ ] The elevator: panel, picking a floor, arriving at that floor
- [ ] The forest: clumps read as walls (canopy on top, trunks at the front), clearings feel open
- [ ] Openness 0 vs 1 (Omori vs Yume Nikki). Which feels right, or somewhere between?
- [ ] With wrap set to left-right: walking across the forest seam feels seamless
- [ ] Walking speed (7 cells/s) and the fade through doors
- [ ] The walker: does the template figure fit, and does two cells tall feel right next to doors and props?
- [ ] Dungeon art: do the Horror House floors, walls and furniture read? Is anything too busy or too dark?
- [ ] Forest art: grass, canopy and paths. Is the clown unsettling in the right way?
- [ ] Town: walk down the forest road. Do streets and plazas feel like a town, and do the lit doors invite you in?
- [ ] Stores: do they read as a convenience store without the branding?
- [ ] Colors: each area's ramp is a placeholder. Pick colors per area (dungeon, forest, town, store)
- [ ] Graphics: anything else. Write tickets with whatever to change
- [ ] Map sizes: floors 72×54, forest 96×72, town 72×54. Too big, too small?

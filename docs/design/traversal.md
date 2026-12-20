# Map traversal (research, 2026-11-18)

How the player gets around the world. Nothing is decided yet; this note collects
the options so the discussion can continue from here.

## Constraints
- **Minimal art.** What exists:
  - black silhouettes cut from public-domain art (`tools/cutout_sprites.py`)
  - procedural warping backdrops (`ui::backdrop`)
  - the mirrored glyph writing
  - off-white (e2eef8) on black
  - flat one-color effects
- **The user picks colors.**
- **Tone:** odd, slightly unsettling.
- **Visibility matters:** the player should be able to see what's coming (from the battle discussion).
- **Battles are front-view** (FF IV-like, `turn_order`).

## Styles

### 1. Wireframe first-person grid crawler (recommended)
- **How:**
  - the world is a grid of cells with walls on their edges
  - you step forward or back, or turn 90°
  - the view is corridors drawn in perspective, a few cells deep
- **Art:** none. Plain lines, as in Wizardry (1981), where even enemies weren't drawn in the dungeon. Off-white lines on black, or over a slow backdrop, look eerie for very little.
- **Reuses:** backdrops (seen through or behind the walls), silhouettes (an enemy standing in a corridor), the glyph writing (signs, a map).
- **Pros:**
  - the classic pairing with front-view battles (Wizardry, Etrian Odyssey)
  - a real sense of space and of getting lost
  - maps are text grids, cheap to make
- **Cons:** needs a small renderer; turning in place can disorient (a minimap helps); outdoors reads less well than corridors.
- **Examples:** Wizardry: Proving Grounds of the Mad Overlord (1981), The Bard's Tale, Etrian Odyssey, Legend of Grimrock.
- **Pictures:**
  - [Wizardry I (Wikipedia)](https://en.wikipedia.org/wiki/Wizardry:_Proving_Grounds_of_the_Mad_Overlord): a screenshot of maze level 1, IBM PC
  - [Hardcore Gaming 101](https://www.hardcoregaming101.net/wizardry-proving-grounds-of-the-mad-overlord/)
  - Etrian Odyssey: [Giant Bomb](https://www.giantbomb.com/games/3030-14350/), [CheatCC](https://www.cheatcc.com/?p=65277)

### 2. Node / point-crawl map
- **How:** places are dots joined by lines; you pick the next node; each node is a fight, an event, a shop or a rest.
- **Art:** an icon per node type (could be glyphs).
- **Pros:**
  - the route ahead is fully visible (good for visibility)
  - very cheap, and easy to balance
- **Cons:** feels like a board game more than a place. It suits a roguelike run, or a world map linking places.
- **Examples:** Slay the Spire, FTL, Darkest Dungeon (room map), Inscryption.
- **Pictures:** [ludo.guide: map navigation](https://www.ludo.guide/guide/slay-the-spire/getting-started/map-navigation-and-events), [Slay the Spire 2 map guide](https://sts2.untapped.gg/en/guides/how-to-make-the-best-map-choices-in-slay-the-spire-2)

### 3. Backdrop locations plus text menus
- **How:** each place is a screen with a short description and a menu ("Go to: Chapel / Stair down / Back"), plus events.
- **Art:** nothing new. Each place gets its own backdrop preset (palette, distortion), so every place has its own unsettling look.
- **Reuses:** the text box, menus, backdrops, dialogue. The fastest to build.
- **Pros:** suits a writing-heavy, odd tone.
- **Cons:** no feeling of space; exploring is choosing.
- **Examples:** Fallen London (location storylets plus a travel map), Kingdom of Loathing.
- **Pictures:** [Failbetter: Fallen London](https://www.failbettergames.com/fallen-london/) (screenshot gallery)

### 4. A top-down map drawn in glyphs
- **How:** the map is a grid of characters: you, walls, enemies, items.
- **Art:** a symbol per tile, drawn in the game's own mirrored glyph writing.
- **Pros:** real exploration with zero art; enemies are easy to show on the map; the closest to FF IV's top-down movement.
- **Cons:** reads as a "roguelike"; needs care to stay readable.
- **Examples:** Rogue (1980), Caves of Qud, Cogmind.
- **Pictures:** [Rogue (Wikipedia)](https://en.wikipedia.org/wiki/Rogue_(video_game)): "@" for the player, letters for monsters

### 5. A journey line with events
- **How:** travel between places is progress along a line, with events and fights on the way.
- **Art:** one moving silhouette over a backdrop.
- **Use:** a layer between places, not a whole system.
- **Examples:** The Oregon Trail (1985), The Banner Saga.
- **Pictures:** [The Oregon Trail (1985, Wikipedia)](https://en.wikipedia.org/wiki/The_Oregon_Trail_(1985_video_game)), [Died of Dysentery: the travel screen](https://died-of-dysentery.com/stories/travel-screen.html)

## How battles start
- **Random encounters** (FF IV): classic, but invisible to the player.
- **A danger gauge** (Etrian Odyssey): a meter in the corner rises with each step and turns red when a fight is near. It fits the visibility goal.
- **Visible enemies on the map:** a silhouette in a corridor (style 1), a symbol (style 4), a node (style 2).

## First recommendation (superseded, see Decision below)
- **Style 1, the wireframe crawler, as the main way to explore:**
  - its look comes from code
  - it suits the dread-filled tone
  - it pairs naturally with front-view battles
- **Style 3 for towns and hubs:** it reuses everything that exists.
- **Encounters:** the danger gauge, for visibility.

## Open questions
- Which styles to prototype (each would be a dev scene: walk a tiny test map, no battles).
- How battles start.
- Scale: dungeons only, or a world map as well (style 2 or 5 between places)?
- Does the player draw the map (Etrian Odyssey), or is there an automap?

## Decision (2026-11-18)
- **Top-down movement**, FF IV style, in 3/4 view, with simple tiles drawn by code. The user will give feedback on the graphics; map quality matters more than art.
- **Maps are generated**, by area type. Each area type has its own structures:
  - **Dungeon floor:** halls, rooms, horizontal and vertical corridors, doors.
  - **Forest:** a hub, clearings, paths, tree clumps (the walls), lone trees, ponds, portal spots.
- **Sub-maps everywhere.** Doors in corridor walls open into small room maps. Floors connect only through a stairwell sub-map or the elevator.
- The prototype is the `mapgen` dev scene; the exact rules are in [../spec/world.md](../spec/world.md).

## Making maps (research)

### Area type → structures → sub-maps
- **Omori and Yume Nikki are built from many small RPG Maker maps** joined by "transfer" events on doors, ladders and map edges. Every interior is its own map, and each transfer is one-way, so each side has its own event. ([RPG Maker forum: one big map vs. several](https://rpgmaker.net/forums/topics/7350), [RPG Maker interiors](https://www.rpgmakerweb.com/blog/tutorial-mapping-interior))
- **Omori's Vast Forest:** a hub (the stump) with branching paths that loop back. Walking off the east side wraps to the west. Ladders and grottos lead to sub-areas. ([Vast Forest](https://omori.wiki/Vast_Forest), [Pyrefly Forest](https://omori.wiki/Pyrefly_Forest))
- **Yume Nikki's Forest World:** a large map that loops horizontally, with dense clumps of trees, lone trees, few landmarks and a lot of empty space. Writers credit the emptiness and looping for its lost, uneasy feeling. ([Forest World](https://yume.wiki/yume/Forest_World), [Press Start on Yume Nikki's space](https://press-start.gla.ac.uk/press-start/article/download/226/133), [Kritiqal](https://kritiqal.com/articles/loneliness-and-community-in-yume-nikki), [IndieHellZone](https://indiehellzone.com/2021/09/13/focused-exploration-in-lanvodis-and-yume-nikki/))

### Walls in 3/4 view
- **A wall mass shows a lighter top and, on its south side only, a face** that takes up real cells (here, 2 cells tall). The ground just south of a face gets a shadow. ([Slynyrd Pixelblog 20](https://www.slynyrd.com/blog/2019/8/27/pixelblog-20-top-down-tiles), [43](https://www.slynyrd.com/blog/2023/3/26/pixelblog-43-top-down-tiles-part-2), [35, interiors](https://www.slynyrd.com/blog/2021/11/30/pixelblog-35-top-down-interiors), [45, walls](https://www.slynyrd.com/blog/2023/7/21/pixelblog-45-bricks-walls-doors-and-more))
- **So corridors differ by direction:**
  - **A horizontal corridor** has a face along its north side, and doors go in that face.
  - **A vertical corridor** has only thin wall-top edges on both sides.
- **A wall between two spaces must be thick enough** (face height + 1 cells) to show a top above its face. Thinner walls are opened up by the generator.
- **Trees follow the same rule:** canopy on top, a row of trunks as the face.
- **Edges come from neighbours, not hand-placed tiles:** "blob" autotiles built from quarter tiles. ([Boris the Brave: Classification of Tilesets](https://www.boristhebrave.com/2021/11/14/classification-of-tilesets/), [Beyond Basic Autotiling](https://boristhebrave.com/2021/09/12/beyond-basic-autotiling))

### Dungeon layout
- **Room placement** by rejection sampling, then a Gabriel graph → minimum spanning tree → some extra edges, so the dungeon has loops rather than dead-end trees (TinyKeep's approach; loops after [Unexplored's cyclic generation](https://www.boristhebrave.com/2021/04/10/dungeon-generation-in-unexplored/)).
- **Corridors** as horizontal and vertical pieces (L and Z shapes), as in [Rooms and Mazes](https://journal.stuffwithstuff.com/2014/12/21/rooms-and-mazes).
- **Halls** give the big open spaces; pillars and statues give them scale and landmarks ([Lynch's elements in games](https://cs.wellesley.edu/~pmwh/mvmap/papers/open_world_elements/open_world_elements.html)).

### Forest layout
- **Paths first, then trees fill what's left**, leaving clearings ([LPC forest generation](https://lpc.opengameart.org/comment/79496)).
- **Noise masks** make clumps and clearings ([Foundry dev blog](https://www.paradoxinteractive.com/games/foundry/news/dev-blog-46-force-of-nature)), and **cellular automata** round them into clusters ([Godot forum](https://forum.godotengine.org/t/how-to-create-a-procedural-generated-forests/16367)). Clearings sit around paths ([Trollskog](https://www.moddb.com/news/generating-the-maps-of-trollskog)).
- **Avoid trees in lines and big uniform clumps**; keep some paths partly overgrown ([RPG Maker: Mapping Forests](https://rpgmakerweb.com/blog/mapping-forests)).
- **One lever, openness,** runs from Omori (woods with paths cut through) to Yume Nikki (open ground with clumps and lone trees).

### Ideas for later
- Wave Function Collapse trained on hand-drawn samples, for texture ([Caves of Qud, GDC 2019](https://gdcvault.com/play/1025913/Math-for-Game-Developers-Tile)).
- Hand-made room templates mixed into generated floors ([Spelunky](https://www.tinysubversions.com/spelunkyGen2/index.html)).
- Height levels inside a map (ledges, balconies).
- Caves, a third area type.

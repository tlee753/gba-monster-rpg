# CLAUDE.md

A monster-collecting RPG template for the GBA in Rust with agb 0.25. It is an original engine
inspired by the genre, not a port of pokeemerald or any other game. See README.md for the
feature list and BUILDING.md for setup.

## Layout

- `engine/` (`no_std` + alloc, no agb): the rules. Read these before changing behaviour:
  - `battle/mod.rs`: turn flow, request/act API, exp, switching, catching
  - `battle/moves.rs`: damage and effects
  - `battle/ai.rs`
  - `data.rs`: data types
  - `mon.rs`, `world.rs`, `save.rs`, `storage.rs` (PC boxes)
  - `text.rs`: English event text
- `content/`: JSON in `content/data/`. `build.rs` validates it and generates statics
  (`GAME`, `MAPS`, `START`, `CHARACTERS`, `species::*`, `items::*`, `maps::*`). Ids are file
  order (`serde_json` `preserve_order`).
- `game/`: the agb ROM.
  - `gfx.rs`: `Ctx`, layers, text, `Menu`/`choose`/`pick` (SELECT-to-swap), `scroll_list`
    (scrolling two-column list used by the bag, shop and PC), type badges, message box
  - `battle.rs`: draws engine events
  - `overworld.rs`, `menus.rs` (party, bag with pockets, team, yes/no, quantity), `summary.rs`,
    `naming.rs`, `save.rs`, `shop.rs`, `pc.rs` (deposit, box browser), `starter.rs` (new game starter choice), `tutor.rs` (Move Tutor), `learn.rs`
    (the learn-a-move screen: the new move above the four known ones, with type and category
    badges, power, accuracy, PP and `text::move_effects`; used by battles, Dev Candy and the
    Tutor; `menus::describe_move` is the one-box version)
  - `dex.rs` (scrolling species list), `card.rs` (player card), `region.rs` (the start
    menu's Map: region map, fly to visited towns)
  - `build.rs`: generates the sprite includes from `species.json` and `characters.json`
- `tools/artgen`: draws all placeholder art in `assets/`
  (`artgen <root> --preview <layout.txt> <out.png>` draws a grid of tile names, one row per
  line, to try out art without a map). `tools/emu`: headless mGBA script
  runner.

## Commands

```sh
cargo test -p engine -p content              # host tests (from repo root)
cd game && cargo build --release             # ROM ELF: game/target/thumbv4t-none-eabi/release/game
agb-gbafix game/target/thumbv4t-none-eabi/release/game -o monster-rpg.gba   # from repo root
cargo run --release -p artgen -- .           # regenerate art (from repo root)
cargo run --release -p emu -- <rom> tools/emu/scripts/<name>.txt <outdir>   # screenshots
cd game && cargo clippy && cargo fmt
```

- `game/` is excluded from the root workspace. It has its own `.cargo/config.toml` (thumbv4t
  target, build-std), so always build it from inside `game/`.
- On this machine, `tools/emu` (mgba-sys, built with cmake) fails unless `~/.gem` is stripped
  from `PATH`:
  `P=$(echo "$PATH" | tr ':' '\n' | grep -v "\.gem" | paste -sd: -); PATH="$P" cargo ...`

## Verifying changes

- Rules: add a test in `engine/src/battle/tests.rs`, which uses the tiny fixture in
  `engine/src/test_data.rs`. Content sanity checks live in `content/tests/content_test.rs`.
- UI: build the ROM and run an emu script, then look at the PNGs. The emu prints the game's
  `agb::println!` output and panics as `[gba] ...`, so check that too.
- Scripts are in `tools/emu/scripts/`: `tour`, `trainer`, `catch`, `save` (uses `restart`),
  `hello`, `map` (the region map on a new game, then the player from behind), `vram` (Summit Pass battles with menus open; start there to run it), `devitems` (move swap, Dev Candy, then Dev Orb in a wild battle), `team` (nickname
  the starter, the candy NPC, summary pages, move swap, rename), `candy` (use 13 Dev Candy at
  once, the move prompts, evolving into Infernewt, then the summary), `dexcard` (the Dex, scrolled, then the Player Card), `dexentry` (A on the starter in
  the Dex: its Info, Stats and Moves pages, the learnset scrolled; then the player from three
  sides), `devdex` (Tester Ren fills the Dex, then species pages stepped through with DOWN),
  `starter` (the starter picker on each option, Mossback taken, its summary).
  - The start menu is Team, Bag, Dex, Map, Card, Save, Close.
  - `catch`, `devitems` and `candy` were written before the bag had pockets (Medicine, then
    Orbs; LEFT/RIGHT switch), so their bag presses may need updating.
  - `catch` and `devitems` meet whichever wild monster the encounter table rolls, so they drift
    whenever `mossy_trail.json`'s table changes. Battles no longer show "A wild ... appeared!"
    or "Go, ...!" at the start, so older scripts that counted those presses also drift.
  - To test a far-off map, temporarily set `start_map`/`start_x`/`start_y` in `game.json`
    (and put it back).
  - A new game asks for the player's name, then which starter (game.json's `"starters"`,
    at `"starter_level"`; `game/src/starter.rs`), then whether to nickname it: scripts answer
    `press START` (empty name, which becomes "Robin"), `press A` twice (Cindrake, Yes),
    then `press B` (No).
  - A new game starts beside the bed in `ashbrook_home_up` ("Your Room"); the stairs lead
    down to `ashbrook_home`, where Mum heals. From the start, `hold RIGHT 40`,
    `hold DOWN 24`, `hold RIGHT 8` takes the stairs, then `hold UP 8`, `hold RIGHT 40`,
    `hold DOWN 32` walks out of the front door. The older positional scripts (`tour`, `trainer`, `catch`,
    `team`, ...) were written for the old Ashbrook and now drift: they need a walk out of
    the house and new routes to their NPCs.
  - Timing-dependent scripts drift. Spamming `press B` is a safe way to advance messages,
    because B does nothing on the battle action menu. In the overworld, though, B toggles
    running, which halves the frames per step (8 to 4) and so changes how far a `hold` goes.
  - The start menu stays open after Save.
- After a UI change, rebuild `monster-rpg.gba` at the repo root (the user keeps a copy there).

## Gotchas

- **Palettes.** Background art is included in 256-colour mode, and there is one palette per
  situation (`gfx::Palette`): `World(pin)` for each region-map pin's maps (interiors
  included; artgen writes `assets/tilesets/<pin>.png` and `<pin>_ui.png`, reduced to that
  area's colours, and game/build.rs includes them as `AREAS`), `Battle(backdrop)` (full
  ui.png and the backdrop) and `Menu` (full ui.png and the region map). `Ctx::set_palette`
  swaps them behind a blank frame. Pages that draw type badges, stat bars or the badge bar
  run inside `ctx.full_ui(|ctx| ...)`, which loads `Menu` over a world palette and restores
  it after, and must not draw the map. Area UI copies keep exact colours only for UI tiles
  drawn over the map (below 10 and 39..124). agb sorts 256-colour palettes, so each
  included module has its own UI copy (`UiLayer::src`).
  - Text is a separate 16-colour layer using bank 15 (normal) and bank 14 (selected/inverted),
    set in `Ctx::new`.
  - Bank 13 is gold text for a menu option marked for swapping, so background art must stay
    under 208 colours (artgen merges each palette down to 207).
  - In 16-colour mode agb's packer used all 16 banks for about 41 colours, which is why the
    backgrounds are 256-colour.
- **Clearing layers.** `clear_all` swaps in a new background but keeps the old one (and the
  glyph tiles of cleared text) until just before the next `frame.commit()`. Dropping a
  background at once frees its screenblock while the screen still shows it, so the next text
  drawn lands in it as garbage (this was the black box in the top-left on the summary screen).
- **Text layer.** Each `TextLayer::print` owns a tile rectangle, and printing clears any text
  overlapping it.
  - Keep menu options in separate tile rows and columns. Rows are 16px apart, and text sits at
    `ty*8` with height 12.
  - Clear a rectangle with `ctx.text.clear(rect)` and `ctx.ui.clear(rect)`. Menus clean up with
    `ctx.clear_screen()`, after which battle code calls `draw_hud` again.
- **Selection highlight.** A rounded "pill" (ui.png tiles 40–45) is drawn behind the selected
  option, whose text is reprinted with `SELECTED_PALETTE`. `PILL` in artgen must match the
  bank-14 colour 2 in `gfx.rs`.
- **Dark mode UI colours** are the `BOX`/`BAR_BG` constants in `tools/artgen`. artgen asserts
  that tileset, ui, every battle backdrop and region_map share fewer than 208 colours
  (`BACKGROUNDS` in artgen). The town tiles and backdrops brought it to about 500, so
  `reduce_background_colours` merges the least-used colours into their nearest neighbours
  (weighted by pixel count) until 207 remain, rewriting the PNGs; ui.png's colours are
  pinned so the UI never shifts. Prefer reusing shared constants (one `WOOD_*` set for
  trunks, doors, fences and signs) anyway: every merge costs a little fidelity.
- **Battle backdrops.** A map's `"backdrop"` becomes `MapData::backdrop`, and `battle::run`
  draws `gfx::backdrop(b)`: `grass` (the default), `mountain`, `snow`, `beach`, `marsh`,
  `desert`, `canyon` (Dragon's Spine, Crestholm), `dusk` (Duskwood, Gloamvale), `indoor`
  (a bright clinic-white room, for homes, centres, shops and landmarks) and
  `neon_<orange|cyan|violet|pink|red|gold|green|blue|ice>` (dark halls lit in one colour,
  matching the `neon_<accent>` rooms of the gyms and League rooms; `NEON` in
  backdrops.rs holds the accents). The new ones are drawn in
  `tools/artgen/src/backdrops.rs` (each 93–123 distinct tiles).
- **Background VRAM** holds 512 256-colour tiles (agb panics "Ran out of video RAM for tiles"
  in `tile_allocator.rs` when it runs out). Battle backdrops repeat their ground every 16 px
  so they stay under 200 distinct tiles (artgen asserts it), and `overworld::fight` unloads
  the map (`World::unload`/`reload`) for the length of a battle.
- **ui.png** is 10 tiles wide. Its tile indices are the `ui_tile` constants in `gfx.rs` and
  must match artgen. Tiles 10–36 are the player card's badge bar (three tiles per badge colour,
  then three grey), 37–38 the battle's trainer-team orbs (standing, fainted; drawn under the
  foe's box from `View::foe_team`, with 128–129 the strip's rounded ends), 50–58 an old thin exp bar, now unused. 60–68 the exp bar set into a box's bottom edge, 70–123 the two-tile-tall HP bar (no frame; text goes inside; also on the summary), 124–127 the region map's town markers (visited, unvisited, then both gold for the cursor), 128–129 the team strip's ends. From tile 130 each type has ten tiles: its badge (six) then its battle icon (2×2, a 12 px rounded square with an 8×8 symbol from `type_glyph` in artgen), coloured from `colors` in
  `types.json` (build.rs requires one per type). After the types come the summary's stat
  bars: `STAT_TIERS` (6) colours from red to green, 18 tiles each: a 4 px band over a grey
  track in the top half of a tile, then the bottom half (`STAT_TIERS` in artgen). Then 18
  tiles of the blue exp bar, laid out like the HP bar, then three move category badges
  (physical, special, status; six tiles each, `CATEGORY_COLOURS` in artgen,
  `Ctx::category_badge`), shown on the summary's Moves page.
- **Box margins.** Box edge tiles have a 2px transparent margin (where the border used to be),
  so boxes keep a gap from the screen edge and from each other.
- **agb text quirks** (worked around in `TextLayer`):
  - A one-byte string, or a one-byte last line, never renders, so every string gets a trailing
    space.
  - agb's renderer wrote a blank tile into the column just right of the text. Ours
    (`gfx::TextRenderer`) only claims tiles its pixels touch, but the shadow can still reach
    one column past the text's area, so `print_in` still redraws text that starts there.
  - `TextLayer::print_owning` prints text that owns a given tile area rather than its line
    box, for text nudged a few pixels into a row it mustn't clear (type badge names are
    raised 1px on the summary with `Ctx::type_badge_raised`).
  - Put text on whole tile rows (y a multiple of 8) when lines are 16px apart. Otherwise two
    lines share a tile row and printing one clears the other.
- **Text rendering.** `gfx::TextRenderer` replaces agb's `RegularBackgroundTextRenderer`. It
  draws the shadow (colour 2) one pixel right, down and diagonally, because agb's diagonal-only
  drop shadow left notches. Colours 3–10 of banks 15 and 14 are green, red, gold, dim, orange, cyan, lime (4x effective) and magenta (1/4x): put
  `gfx::GREEN`/`RED`/`GOLD`/`DIM` in a string to switch, and `gfx::NORMAL` to switch back.
- **Biomes** are tile sets in tileset.json (appended after `pc`): snow `*`, snow grass `%`,
  ice `I`, snowy pine `Y`, snow cliff `N`; desert scrub `x`, cactus `C` (on sand `s`); palm `p`,
  shallows `w`; red ground `r`, red scrub `k`, red cliff `K`; mud `m`, reeds `|`, bog `W`,
  dead tree `L`. Signs on them: `j` snow, `q` sand, `z` red, `n` mud. Frostline Trail and
  Rimefall are snow and ice, Cascade Path (south half) and Tidewater tropical beach, Static
  Moor marsh, Windward Cliffs desert, Dragon's Spine red rock. The new colours are the
  `SNOW`/`RED_ROCK`/`MUD`/`BOG` constants in artgen; everything else reuses existing ones.
  The PC stands on a stone slab so it suits any ground.
- **Town and interior tiles** are sci-fi (`tools/artgen/src/scifi.rs`; the old medieval
  `town.rs` now only supplies `dusk_grass`, `dusk_tall_grass`, `void`, `dock` and `hedge`).
  Map tiles are a u16 and tileset.json has about 900; layout characters past the ASCII base
  tiles are Latin, Greek, Cyrillic and CJK letters (build.rs reads layouts with `chars()`),
  so look tiles up by name. Names pick the art:
  - `<kit>_<part>`: a building. Kits are the towns (`ash` eco suburb, `pine` mining colony,
    `tide` ocean lab, `fern` greenhouse, `volt` neon port, `rime` arctic pods, `gloam`
    observatory, `sky` sandstone and copper, `crest` basalt forge, `crown` marble and gold)
    plus `center` (rose roof), `mart` (blue), `gym` (orange) and `hall` (gold). Parts:
    `cap`/`capl`/`capr` (the rounded top row, drawn over the ground: `ash_capl@grass_ground`),
    `roof`(`_l`/`_r`), `edge`(`_l`/`_r`, the fascia), `wall`(`_l`/`_r`), `window`, `door`
    and `panel` (the emblem over the door).
  - `<town>_road` (paving), `volt_walk`, `volt_tower` (Voltport's border).
  - `<room>_floor`, `_iwall`, `_iwallb`, `_iwindow`, `_iscreen`, `_iart`, `_ishelf`, `_idoor`
    for the towns' rooms and `clinic`, `mart`, `lab`, `arena` (gyms) and `league`.
  - `<object>@<tile>`: an object drawn over any tile (`lamp_green@ash_road`, `sofa@ash_floor`,
    `boat@water`, `solar@ash_roof`); `object()` in scifi.rs lists them. Signs can be
    `holosign@<ground>` (build.rs accepts an object whose name ends in `sign`).
  - `void` (black) is every interior's border. Healing Centres keep the `pc` tile.
- **Region map.** game.json's `"region_map"` lists pins in travel order (`map`, tile `x`/`y`
  in 30×16, `biome`, `town`). The world matches it: consecutive pins sit in a straight line,
  and the warps between them are on facing edges (north edge of one, south edge of the
  next), so turns happen inside maps (Cascade Path, Tidewater, Voltport, Rimefall,
  Gloamvale, Skyreach and Crestholm are corners). `region_map_matches_where_the_roads_leave_each_map`
  in content_test enforces it, so moving a pin can mean moving a map's exits. artgen draws `assets/region_map.png` from it (land near each
  pin in its biome's colour, roads joining consecutive pins, sea elsewhere; rows 16+ are sea
  for the name box), and build.rs emits `REGION_PINS` and `REGION_PIN_OF_MAP` (a map's pin
  is the one whose name is the longest prefix of its id, so gyms and League rooms need no
  pin). Moving a pin means rerunning artgen. Towns fly to `MapData::respawn` (in front of
  their healer; content_test checks it). The overworld is unloaded while the map shows.
  `Player::visited` records every map entered (set each frame in `overworld::run`).
- **Signs** need a sign tile in the map layout under them: `S` on grass or `Z` on gravel (build.rs
  accepts any tile whose name ends in `sign`). build.rs rejects a sign
  without one, because it would be invisible.
- **Summary screen.** The Info/Stats/Moves tabs run along the top beside the sprite (LEFT/RIGHT
  move between them), with the name and level (no "Lv") underneath. The HP bar is the battle
  one. The Info page has a blue exp bar of the same kind along the bottom, with the exp still
  needed inside it. The Stats page lists the six stats 12 px apart (each column printed as
  one piece with `TextLayer::print_lines`, since rows that close share tile rows), with each
  base stat as a thin bar out of 150 on the right.
- **Title screen** shows the version from `game/Cargo.toml` as major.minor (bump it there).
- **Menu memory.** `ctx.memory` remembers the start menu's last option, the last bag item
  (which also picks the pocket) and the PC box last viewed (where deposits and catches go first).
  The bag is listed sorted by name, so its memory is an item id, not a row.
- **Centring text:** measure it with `TextLayer::width`, as type badges, summary tabs and the
  name grid do.
- **OBJ priority quirk.** A sprite earlier in OAM wins over a later one whatever its priority,
  which lets map sprites show through boxes. The summary screen doesn't draw the map.
- **Sprites.** Characters are 16×16 GIFs with 10 frames, layered from grids in artgen: a
  shared round `face` (the same 12 px head from every side, two-pixel eyes, blush), then a
  `Hair` style, a three-row `Outfit` and stubby `legs`, coloured by role letters from
  `look()` (a new character name gets short hair and a shirt in colours from its name).
  Robin is `look("player")` (`Hair::Spiky`: black, brushed to one side, a shade lighter than
  the outline with highlighted tips; `Outfit::Bomber`: black jacket, white tee, jeans, black
  shoes; `portrait.png` is that sprite at 4×). Heads are round from every side: hair is
  clipped at the old square corners (`HEAD_CORNERS_*`; Spiky is drawn to fit, and long hair
  and buns keep their bottom corners). Each GIF has 10 frames: the 8 in characters.json's
  comment order, then the down and up steps on the other foot (only the legs mirrored), which
  the player alternates with; mirroring the whole sprite flipped Robin's swept hair. Characters and monsters (64×64 PNGs) are each their own `include_aseprite!`, since
  one include for all of them runs out of the 16 sprite palettes. agb names each sprite tag
  after the uppercased file stem.
- **InfiniteScrolledMap** needs several frames (about 20) after a warp. `World::draw` uses
  `show_if_done`, and the overworld loop skips input and movement until
  `partial_update_status()` is `Done`; otherwise a held direction walks the player several
  tiles into the new map while the screen is blank.

## Rules for this project

- Original content only. Don't recreate real monsters, characters, names or art from existing
  games: Cindrake was redrawn as a newt for this reason, and the rival is "Wren".
- Don't commit unless asked. The repo has had `git init` but has no commits yet.

## World

- Ashbrook → Mossy Trail → Pinecrest (Stone, Garrick) → Summit Pass → Cascade Path →
  Tidewater (Tide, Marina) → Bloom Road → Fernhollow (Bloom, Sorrel) → Static Moor → Voltport
  (Spark, Pike) → Frostline Trail → Rimefall (Frost, Neve) → Duskwood → Gloamvale (Shade,
  Morrow) → Windward Cliffs → Skyreach (Gale, Kestrel) → Dragon's Spine → Crestholm (Crest,
  Sable) → Champion's Climb → Crownhaven (map id `league`, a town you can fly to, with the
  Crest League hall) → the League (Elites Brigid, Corvin, Seraphine, Torvald, then Champion
  Wren). Gyms are `<town>_gym`, and their buildings have the orange `gym_roof` (`g`); the
  League hall in Crownhaven has the `gold_roof` (`G`).
- Directions: north from Ashbrook to Cascade Path, east to Tidewater, south through
  Fernhollow to Voltport, east to Rimefall, north to Gloamvale, east to Skyreach, north to
  Crestholm, then west along Champion's Climb into Crownhaven's east side.
- Town ground follows the biome: Pinecrest and Crownhaven are gravel and cliffs, Crestholm
  red rock (`r`, `K`, `k`, `z`).
- **Warps** can be gated: `"badges": n` and `"after": "<trainer on this map>"`, with optional
  `"locked"` lines (otherwise "You need n badges..."). The routes are open; the only
  badge check is all eight at the League hall's doors in Crownhaven (content_test checks).
- **Losing** sends the player to `MapData::respawn`: in front of the map's own healer, or
  the healer of the map named by `"respawn"`, or game.json's heal spot.
- **The League**: trainers with `"league": true`. Each room's exit opens `"after"` its trainer
  and rooms have no way back; losing on a League map clears every League flag. The
  Champion's door opens into the Trophy Room (`league_trophies`, trophies are readable
  `trophy_sign` tiles, `U`), whose `"resets_league": true` (`MapData::resets_league`) clears
  every League flag on entering, so the Elites and the Champion can be fought again; its
  door leads back out to Crownhaven.
- **Buildings you can enter.** Every town has a Healing Centre (`<town>_center`, the nurse
  behind a counter, the PC in the corner), a shop (`<town>_shop`, the clerk) and two homes
  (`<town>_house1`/`2`; Ashbrook has `ashbrook_home`, `ashbrook_house` and `ashbrook_wren`)
  with talkative residents. A door is a warp on the building's door tile (it blocks, but
  the player may step onto any warp); inside, the exit is a warp on the mat at the bottom.
  Gyms are interiors with an arena in the town's type (rocks, pools, garden, power station,
  ice, graves, wind, canyon). The League rooms are marble halls walked bottom to top.
- **Respawn and flying.** Healers stand in Healing Centres now. A map's `"respawn"` is
  followed as a chain (a route names its town, a town its centre, the shop and homes their
  town); build.rs resolves it and rejects loops. `MapData::arrival` is where flying lands:
  in front of an outdoor healer, else just outside the door that leads to the respawn map.
- Save v8 (maps capped at 256, `MapSet` of 8 words). v6 and v7 saves load with their maps
  visited but the player at `save::UNPLACED`, and `main.rs` puts them at their map's
  respawn, since every map's layout changed.
- Towns have 4–5 homes (one with an upstairs room, `<home>_up`, reached by `stairs_up`/
  `stairs_down` warps), a Healing Centre, a shop, a gym and a landmark (`ashbrook_lab`,
  `pinecrest_hq`, `tidewater_aquarium`, `fernhollow_dome`, `voltport_arcade`,
  `rimefall_station`, `gloamvale_observatory`, `skyreach_terminal`, `crestholm_forge`,
  `league_museum`), street lamps, paved squares and organised "lots" in the open ground
  (orchards, car parks, rows of containers or snowmobiles) rather than scattered props.
  The beach towns' sea reaches 13 tiles in, so a pier never shows the map's edge. The maps
  were generated by a throwaway script (round 9's `gen2.py`); the JSON is now the source.
- **Roads out** of a map (edge warps) are three lanes wide at both ends (Summit Pass to
  Cascade Path is two), and every lane is a warp onto the same lane of the other map;
  `every_lane_of_a_road_out_is_a_warp` in content_test checks it. The warp tiles are
  `exit_<n|s|w|e>@<road>` (glowing chevrons pointing out), flanked two deep by
  `gatepost@<ground>` pillars, and a `holosign` beside the road names the next map
  ("NORTH: MOSSY TRAIL") where there wasn't a sign nearby already. Widening a road means
  adding the lanes' warps on both maps.

## Known gaps / next steps

- Storage is 8 boxes of 30 (`engine::storage`) on PC tiles (`P`, the tile named `pc`; build.rs
  emits `PC_TILE`). A catch with a full team goes to a box; it is released only if every box
  is full.
- No trainer line of sight, no sound. Evolution is by level only (`"evolves": {"level", "into"}`
  in species.json), offered after battles and Dev Candy.
- Shops are NPCs with `"kind": "shop"` and `"items"`; each item needs a `price` in
  items.json. There is no selling yet. Pinecrest's shop has a blue roof (`v`, `shop_roof`).
- Only single battles: no doubles, held items or weather.
- Dev items (`Dev Orb`: capture `bonus` 255 always catches; `Dev Candy`: `level_up`) are in the
  starting bag, and Tester Juno in Ashbrook gives 10 Capture Orb, 5 Dev Orb and 100 Dev Candy every time (`"repeat": true`
  gives without a story flag). Tester Ren beside Juno (`"kind": "complete_dex"`,
  `NpcKind::CompleteDex`) marks every species seen and caught. Remove them before a real release.
- The Move Tutor in Voltport is `"kind": "move_relearner"` (`NpcKind::MoveRelearner`,
  `game/src/tutor.rs`): it offers `GameData::line_moves`, every move in the learnsets of the
  species and its earlier forms, at any level, that the monster doesn't know now.
- Save format v2 added nicknames, v3 added `Player` (name, money, badges, dex seen and
  caught sets), v4 the storage boxes and v5 `Player::visited` (a bit per map, so build.rs
  capped maps at 64; v7 raised it to 256). v6 reordered species.json and reshaped the routes, so saves before v6
  are rejected and the game starts anew. The dex doesn't use ids for its order:
  `GameData::dex_order` lists each base form followed by its whole line (content_test
  checks it), so a new stage such as Salamagma or Forestudo (the third stages of the Cindrake
  and Mossback lines) is appended to species.json without renumbering
  saves. The dex marks evolutions with an arrow. The dex stores a bit
  per species, so build.rs caps species at 256. Adding a flagged NPC or trainer before
  existing ones renumbers story flags, which breaks old saves. Maps are numbered in the
  order of game.json's `"maps"` list (ids and flags follow it; build.rs rejects a map file
  that isn't listed), so add new maps at the end. `original_maps_and_flags_keep_their_ids`
  in content_test pins the old ones. Species, moves and items are numbered by file order too:
  append new ones.

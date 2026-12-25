# gba-monster-rpg

A starting point for a monster-collecting RPG on the Game Boy Advance, written in Rust with
[agb](https://agbrs.dev). It is an original engine, not a port of any existing game: the rules,
content, art and names here are all placeholders meant to be replaced with your own.

<p>
  <img src="docs/screenshots/ashbrook.png" width="360" alt="Ashbrook, the starting town">
  <img src="docs/screenshots/battle.png" width="360" alt="A wild battle on Summit Pass">
</p>
<p>
  <img src="docs/screenshots/bag.png" width="360" alt="The bag's pockets in battle">
  <img src="docs/screenshots/summit_pass.png" width="360" alt="Summit Pass">
</p>
<p>
  <img src="docs/screenshots/shop.png" width="360" alt="The Pinecrest shop">
  <img src="docs/screenshots/pc_box.png" width="360" alt="A PC storage box">
</p>
<p>
  <img src="docs/screenshots/dex.png" width="360" alt="The Dex">
  <img src="docs/screenshots/player_card.png" width="360" alt="The player card">
</p>

What works out of the box:

- **Overworld:** tile maps bigger than the screen, walking with animation, NPCs who turn to face
  you, signs, warps between maps, and wild encounters in tall grass.
- **NPCs:** talkers, a healer, trainers who battle once, and NPCs who give items once. Story
  flags remember what has happened.
- **Battles:** one-on-one against wild monsters or trainers with up to 6 monsters each. They
  cover:
  - all 18 genre-standard types and their matchup chart, same-type bonus, critical hits,
    accuracy and priority
  - stat stages, burn/paralysis/poison/sleep, flinching
  - multi-hit, drain, recoil, healing and "stronger when low" moves
  - abilities, a simple AI, switching, items, running away and catching
  - experience, level-ups and learning moves (a "forget which move?" screen compares
    the new move with the four known ones: type, category, power, accuracy, PP and effects)
  - a move's name turns green when it's super effective (light green at 4x) and red when
    it's not very effective (magenta at 1/4x), and each throw shows its catch chance
  - in the move menu, names are coloured too: orange for no effect, green for super
    effective (light green at 4x), red for not very effective (magenta at 1/4x), cyan for a
    same-type move (when neutral)
  - evolution at a level, offered with a yes/no after a battle or Dev Candy
- **Content:** 50 original monsters, at least one of each type, 29 of which evolve (eleven
  lines have three stages, including all three starters), and 88 moves, with a strong
  never-missing attack for every type. A new game offers a choice of starter: Cindrake
  (Fire), Puddlit (Water) or Mossback (Grass/Ground). Eight
  sci-fi towns, each in its own building style (Ashbrook's solar-roofed eco homes,
  Pinecrest's mining colony, Tidewater's ocean labs, Voltport's neon towers, Rimefall's
  arctic pods, Gloamvale's twilight observatories, and so on), with four or five homes to
  walk into (some with an upstairs), a landmark building (a research lab, an aquarium, an
  arcade, a forge...), a Healing Centre, a shop and a gym themed after its type.
  They are joined by large routes in their biomes, each with a battle backdrop to match:
  from Ashbrook through Summit
  Pass, the coast, a moor, the snowline, a dark wood and the cliffs to Crestholm. Then
  Champion's Climb leads to Crownhaven and the Crest League: four Elites and the Champion, fought one after
  another (losing to any of them starts the League again).
- **Menus:** team (summary with Info/Stats/Moves tabs, rename, reorder), bag (use items;
  level-up items can be used several at once, offering each move reached on the way), a dex of every species marking the ones seen and
  caught (each evolution listed right after the species it evolves from, with an arrow; A
  opens a seen species' page with its ability, evolution, base stats and every move it
  learns), a player card (portrait, name, money, badges out of 8), a region map that flies
  you to any town already visited (the world is laid out as the map shows it: each road
  leaves a map by the edge facing the next one), save. Voltport's Move Tutor teaches a party
  member any move it or its earlier forms learn by level.
- **Progress:** trainers pay prize money (20 per level of their team), and gym leaders give
  badges. The routes are open from the start; the League lets in only trainers with all
  eight.
- **Saving:** battery save (SRAM) with a versioned, checksummed format, and Continue on the
  title screen.
- **Tests and tools:** host-side tests for the rules and the content, a headless emulator runner
  for scripted playthroughs with screenshots, and a generator for the placeholder art.

## Layout

| Path            | What it is                                                                 |
|-----------------|----------------------------------------------------------------------------|
| `engine/`       | The rules: monsters, battles, maps, save format. `no_std`, no graphics, tested on your computer. |
| `content/`      | Your game's data as JSON in `content/data/`. `build.rs` checks it and compiles it into static tables. |
| `game/`         | The GBA program: drawing, input and screens. It talks to the engine and draws its events. |
| `assets/`       | Art: map tiles, UI, battle backdrops, character and monster sprites, and the font. |
| `tools/artgen/` | Draws the placeholder art in `assets/`.                                     |
| `tools/emu/`    | Runs the ROM headless in mGBA from an input script and saves screenshots.   |

The engine never draws anything. A battle is driven by `Battle::request()`, which tells you what
input it needs (an action, a switch, a move to forget, or "it's over"). `Battle::act()` and its
siblings take that input, and `Battle::take_events()` returns what happened, in order, for the
game to animate and describe. `engine::text` turns events into English messages. That split
means you can rewrite the whole UI without touching the rules, and test the rules without a GBA.

## Building

See **[BUILDING.md](BUILDING.md)** for the full guide. In short, with Rust installed via rustup:
```sh
cargo install agb-gbafix --version 0.25.0 --locked
```

```sh
cd game && cargo build --release
agb-gbafix target/thumbv4t-none-eabi/release/game -o ../monster-rpg.gba
```

## Playing

| Button      | Overworld                     | Menus and battle       |
|-------------|-------------------------------|------------------------|
| D-pad       | walk / turn                   | move the cursor        |
| A           | talk, read signs              | choose, next message   |
| B           | toggle running                | back, next message     |
| Start       | open the menu (Team, Bag, Dex, Map, Card, Save) |      |

## Making it your own

Everything game-specific is JSON in `content/data/`. A mistake there (a misspelled move, a warp
onto a wall, a learnset out of order) fails the build with a message naming the file and entry.

- `types.json`: type names, badge colours and the type chart (multipliers 0, 0.5, 1 or 2;
  anything not listed is 1). It has the 18 standard types; append new ones at the end.
- `species.json`, `moves.json`, `abilities.json`, `items.json`: the data. The order in each
  file sets each entry's id, so append to the end once you have saves you care about.
  - A species can have `"evolves": {"level": 16, "into": "Other"}`.
  - Move effect kinds: `status`, `stat`, `flinch`, `drain`, `recoil`, `heal`, `multi_hit`,
    `high_crit`, `power_when_low`.
  - Ability effect kinds: `pinch_boost`, `contact_status`, `end_of_turn_heal`,
    `type_immunity`, `status_immunity`.
  - Item effect kinds: `heal_hp`, `cure_status`, `capture`.
- `maps/*.json`: each map is an ASCII layout using the characters in `tileset.json`, plus NPCs,
  signs, warps and an encounter table. The file name is the map's id in warps. A warp can
  need `"badges"` or a beaten trainer (`"after"`), and `"respawn"` names the map whose healer
  you wake up at after losing there (followed in a chain: a route names its town, a town its
  Healing Centre). A door is a warp on a door tile; doors block, but the player can still
  step onto a warp. `"backdrop"` picks the battle background: `grass`, `mountain`, `snow`,
  `beach`, `marsh`, `desert`, `canyon`, `dusk` or `indoor`.
- `tileset.json`: the 16×16 map tiles, in the same order as in `assets/tileset.png`, with the
  character each one uses in layouts and its collision (`walk`, `block`, `grass`).
- `characters.json`: overworld sprite names. The first one is the player.
- `game.json`: the starting map, position, team and bag, every map in id order (`"maps"`; new
  ones go at the end, since saves store map ids), where you wake up after losing if nowhere
  nearer, and the names of the 8 badges. A trainer with `"badge": "<name>"` is a gym leader
  who gives it, and one with `"league": true` is in the League.

New behaviour (a new move effect, say) goes in three places:

1. a variant in `engine/src/data.rs`
2. its rule in `engine/src/battle/moves.rs`
3. its JSON spelling in `content/build.rs`

Add a test next to the others in `engine/src/battle/tests.rs`.

### Art

`cargo run --release -p artgen -- .` (from the repo root) regenerates the placeholder art from the
content, so a new species or character gets a generic sprite automatically. To use real art,
replace the files with your own of the same size and name:

| File                                   | Format                                              |
|----------------------------------------|-----------------------------------------------------|
| `assets/tileset.png`                   | 16 px wide, one 16×16 tile per row in `tileset.json` order |
| `assets/ui.png`                        | 8×8 UI tiles; indices are listed in `game/src/gfx.rs` (`ui_tile`) |
| `assets/battle_bg.png`                 | 240×160                                             |
| `assets/characters/<name>.gif`         | 16×16, 8 frames: down, down-step, up, up-step, left, left-step, right, right-step |
| `assets/monsters/<name>_front.png`, `<name>_back.png` | 64×64, transparent background        |
| `assets/portrait.png`                  | 64×64, the player on the player card                |

Limits:

- The three background images share one 256-colour palette; keep them under 224 colours in
  total, because the top two palette banks are kept for text (normal and selected).
- Each sprite can use at most 15 colours plus transparency.
- `<name>` is the species or character name in lower case, with spaces turned into
  underscores.

### Checking the game without playing it

```sh
cargo run --release -p emu -- monster-rpg.gba tools/emu/scripts/trainer.txt screenshots/
```

Scripts are lines of:

- `wait N`
- `press KEY [N]`
- `hold KEY N`
- `restart`: power-cycles the console, keeping the save
- `shot NAME`

The scripts in `tools/emu/scripts/` cover a tour of the town, a trainer battle, catching, and
saving then continuing. Anything the game prints with `agb::println!` appears in the output, and
so does a panic.

## Not included yet

These are the natural next steps. None of them needs engine changes beyond what is described.

- Other ways to evolve (items, trading and so on): evolution is by level only.
- Trainers who spot you from a distance, and scripted cutscenes.
- Double battles, held items, weather and multi-turn moves.
- Sound and music (agb has a mixer; see its examples).
- Selling items, and more than one shop's stock per town.

## Credits and licences

- [agb](https://github.com/agbrs/agb): MPL-2.0. `tools/emu` uses agb's mGBA bindings
  (MPL-2.0); mGBA itself is MPL-2.0.
- The font is [Ark Pixel](https://github.com/TakWolf/ark-pixel-font), under the SIL Open Font
  License (`assets/font/OFL.txt`).
- Everything else here was written for this template.

## Troubleshooting

See [BUILDING.md](BUILDING.md#troubleshooting).

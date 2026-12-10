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
  - `mon.rs`, `world.rs`, `save.rs`
  - `text.rs`: English event text
- `content/`: JSON in `content/data/`. `build.rs` validates it and generates statics
  (`GAME`, `MAPS`, `START`, `CHARACTERS`, `species::*`, `items::*`, `maps::*`). Ids are file
  order (`serde_json` `preserve_order`).
- `game/`: the agb ROM.
  - `gfx.rs`: `Ctx`, layers, text, `Menu`/`choose`/`pick` (SELECT-to-swap), type badges, message box
  - `battle.rs`: draws engine events
  - `overworld.rs`, `menus.rs` (party, bag, team, yes/no), `summary.rs`, `naming.rs`, `save.rs`
  - `build.rs`: generates the sprite includes from `species.json` and `characters.json`
- `tools/artgen`: draws all placeholder art in `assets/`. `tools/emu`: headless mGBA script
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
  `hello`, `devitems` (move swap, Dev Candy, then Dev Orb in a wild battle), `team` (nickname
  the starter, the candy NPC, summary pages, move swap, rename).
  - A new game asks whether to nickname the starter: scripts answer with `press B` (No).
  - Timing-dependent scripts drift. Spamming `press B` is a safe way to advance messages,
    because B does nothing on the battle action menu.
  - The start menu stays open after Save.
- After a UI change, rebuild `monster-rpg.gba` at the repo root (the user keeps a copy there).

## Gotchas

- **Palettes.** Background art (tileset, ui, battle_bg) is included in 256-colour mode so it
  shares one palette filled from bank 0 upwards.
  - Text is a separate 16-colour layer using bank 15 (normal) and bank 14 (selected/inverted),
    set in `Ctx::new`.
  - Bank 13 is gold text for a menu option marked for swapping, so background art must stay
    under 208 colours (it's around 50).
  - In 16-colour mode agb's packer used all 16 banks for about 41 colours, which is why the
    backgrounds are 256-colour.
- **Text layer.** Each `TextLayer::print` owns a tile rectangle, and printing clears any text
  overlapping it.
  - Keep menu options in separate tile rows and columns. Rows are 16px apart, and text sits at
    `ty*8` with height 12.
  - Clear a rectangle with `ctx.text.clear(rect)` and `ctx.ui.clear(rect)`. Menus clean up with
    `ctx.clear_screen()`, after which battle code calls `draw_hud` again.
- **Selection highlight.** A rounded "pill" (ui.png tiles 40–45) is drawn behind the selected
  option, whose text is reprinted with `SELECTED_PALETTE`. `PILL` in artgen must match the
  bank-14 colour 2 in `gfx.rs`.
- **Dark mode UI colours** are the `BOX`/`BOX_EDGE`/`BAR_BG` constants in `tools/artgen`.
- **ui.png** is 10 tiles wide. Its tile indices are the `ui_tile` constants in `gfx.rs` and
  must match artgen. Type badges start at tile 60, six per type, coloured from `colors` in
  `types.json` (build.rs requires one per type).
- **Box margins.** Box edge tiles have a 2px transparent margin (where the border used to be),
  so boxes keep a gap from the screen edge and from each other.
- **agb text quirks** (worked around in `TextLayer`):
  - A one-byte string, or a one-byte last line, never renders, so every string gets a trailing
    space.
  - The renderer writes a blank tile into the column just right of the text. `print_in`
    redraws any text that starts in that column.
  - Put text on whole tile rows (y a multiple of 8) when lines are 16px apart. Otherwise two
    lines share a tile row and printing one clears the other.
- **Signs** need an `S` (sign) tile in the map layout under them. build.rs rejects a sign
  without one, because it would be invisible.
- **Menu memory.** `ctx.memory` remembers the start menu's last option and the last bag item.
  The bag is listed sorted by name, so its memory is an item id, not a row.
- **Centring text:** measure it with `TextLayer::width`, as type badges, summary tabs and the
  name grid do.
- **OBJ priority quirk.** A sprite earlier in OAM wins over a later one whatever its priority,
  which lets map sprites show through boxes. The summary screen doesn't draw the map.
- **Sprites.** Characters are 16×16 GIFs with 8 frames; monsters are 64×64 PNGs. agb names each
  sprite tag after the uppercased file stem.
- **InfiniteScrolledMap** needs several frames after a warp. `World::draw` uses `show_if_done`.

## Rules for this project

- Original content only. Don't recreate real monsters, characters, names or art from existing
  games: Cindrake was redrawn as a newt for this reason, and the rival is "Wren".
- Don't commit unless asked. The repo has had `git init` but has no commits yet.

## Known gaps / next steps

- No storage past 6 monsters (a catch is released when the team is full).
- No evolution, no trainer line of sight, no sound.
- The bag lists only 6 items, with no scrolling.
- Only single battles: no doubles, held items or weather.
- Dev items (`Dev Orb`: capture `bonus` 255 always catches; `Dev Candy`: `level_up`) are in the
  starting bag, and Tester Juno in Ashbrook gives 100 Dev Candy every time (`"repeat": true`
  gives without a story flag). Remove them before a real release.
- Save format v2 added nicknames; v1 saves still load. Adding a flagged NPC or trainer before
  existing ones renumbers story flags, which breaks old saves.

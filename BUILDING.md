# Building the game

This guide goes from a fresh machine to a `.gba` file you can play. The game needs only Rust; the
optional tools at the end need a little more.

## 1. Install Rust

Install Rust with [rustup](https://rustup.rs):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

That's all for the toolchain. `rust-toolchain.toml` asks for nightly Rust with the `rust-src`
component, and rustup installs both the first time you run `cargo` in this repository. Nightly
is needed because the game builds Rust's core library from source for the GBA's processor.

You don't need devkitPro, devkitARM or a separate linker: [agb](https://agbrs.dev) brings its own
linker script and startup code.

## 2. Build the game

```sh
cd game
cargo build --release
```

The result is an ELF file at `game/target/thumbv4t-none-eabi/release/game`. The first build takes
a few minutes because it compiles Rust's core library for the GBA. Later builds take seconds.

A debug build (`cargo build` without `--release`) also works. It is still optimised, so it runs
at full speed, but it is larger.

## 3. Make a .gba file

The ELF file runs in mGBA as it is. Flash carts and most other emulators need a `.gba` file,
which `agb-gbafix` makes. Install it once, at the same version as agb:

```sh
cargo install agb-gbafix --version 0.25.0 --locked
```

Then, from the repository root:

```sh
agb-gbafix game/target/thumbv4t-none-eabi/release/game -o monster-rpg.gba
```

`.gitignore` excludes `.gba` files, so builds don't end up in commits.

## 4. Play it

Open `monster-rpg.gba`, or the ELF file, in [mGBA](https://mgba.io). On macOS you can drop
either file onto mGBA.app.

If `mgba-qt` is on your `PATH`, `cargo run --release` inside `game/` builds and launches the game
in one step, with the game's debug output printed to the terminal.

Saving uses battery-backed SRAM. Emulators keep it in a `.sav` file next to the ROM.

## Building after changing things

- **Content** (`content/data/*.json`): just rebuild the game. The build checks the data and stops
  with a message naming the file and entry if something is wrong (an unknown move, a warp onto a
  wall).
- **Art** (`assets/`): rebuild the game. To regenerate the placeholder art from the content
  (useful after adding a species or character), run this from the repository root, then rebuild:

  ```sh
  cargo run --release -p artgen -- .
  ```

## Tests and tools (optional)

These run on your computer, not the GBA, and are built from the repository root.

Rules and content tests:

```sh
cargo test -p engine -p content
```

The headless emulator runner (`tools/emu`) builds mGBA from source, so it also needs **CMake**
and a **C compiler**:

- macOS: `brew install cmake` plus the Xcode command line tools
- Debian/Ubuntu: `apt install cmake build-essential`

With those installed, `cargo test` with no arguments builds everything. To play a scripted run
and save screenshots (it takes the `.gba` file made by `agb-gbafix`):

```sh
cargo run --release -p emu -- monster-rpg.gba tools/emu/scripts/trainer.txt screenshots/
```

See the README for the script commands.

## Troubleshooting

- **`error: the 'cargo' binary ... is not applicable to the 'nightly' toolchain`, or a missing
  `rust-src`:** run `rustup toolchain install nightly --component rust-src`.
- **The game doesn't build from the repository root:** that's expected. The root workspace
  holds only the host-side crates. Build the game from inside `game/`, where
  `.cargo/config.toml` sets the GBA target.
- **The mGBA build in `tools/emu` fails in its documentation step:** a Ruby gem on your `PATH`
  (such as kramdown) is probably being picked up. Build with that directory removed from `PATH`.
- **`agb-gbafix: command not found`:** `~/.cargo/bin` isn't on your `PATH`. Restart the shell
  after installing rustup, or add it yourself.

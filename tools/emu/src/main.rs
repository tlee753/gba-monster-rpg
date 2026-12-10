//! Headless mGBA runner for checking the game without playing it by hand.
//!
//! Usage: `cargo run --release -- <rom.gba> <script.txt> <output-dir>` (make the .gba with
//! `agb-gbafix`).
//!
//! Script lines (blank lines and `#` comments ignored):
//!   wait N          run N frames with no buttons held
//!   press KEY [N]   hold KEY for N frames (default 2), then release for 6 frames
//!   hold KEY N      hold KEY for N frames
//!   shot NAME       save the current screen as NAME.png
//!   restart         power-cycle the console, keeping the battery save
//! Keys: A B Select Start Right Left Up Down R L
//!
//! Anything the game prints with `agb::println!` is echoed to stdout.

use std::{fs, path::Path};

use image::{Rgba, RgbaImage};
use mgba::{LogLevel, Logger, MCore, MemoryBacked, Shared};

type Result<T> = std::result::Result<T, String>;

static LOGGER: Logger = Logger::new(log);

fn log(category: &str, level: LogLevel, message: String) {
    if category == "GBA Debug" || matches!(level, LogLevel::Fatal | LogLevel::Error) {
        println!("[gba] {message}");
    }
}

fn key_bit(name: &str) -> Result<u32> {
    Ok(match name.to_ascii_lowercase().as_str() {
        "a" => 1 << 0,
        "b" => 1 << 1,
        "select" => 1 << 2,
        "start" => 1 << 3,
        "right" => 1 << 4,
        "left" => 1 << 5,
        "up" => 1 << 6,
        "down" => 1 << 7,
        "r" => 1 << 8,
        "l" => 1 << 9,
        other => return Err(format!("unknown key {other}")),
    })
}

fn screenshot(core: &mut MCore, path: &Path) -> Result<()> {
    let buffer = core.video_buffer();
    let mut image = RgbaImage::new(240, 160);
    for (i, pixel) in buffer.iter().enumerate().take(240 * 160) {
        let mut rgba = pixel.to_le_bytes();
        rgba[3] = 255;
        image.put_pixel((i % 240) as u32, (i / 240) as u32, Rgba(rgba));
    }
    // Scale 3x so screenshots are easy to look at.
    image::imageops::resize(&image, 720, 480, image::imageops::FilterType::Nearest)
        .save(path)
        .map_err(|e| format!("saving {}: {e}", path.display()))
}

fn run_frames(core: &mut MCore, keys: u32, frames: u32) {
    core.set_keys(keys);
    for _ in 0..frames {
        core.frame();
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let [_, rom, script, out] = args.as_slice() else {
        return Err("usage: emu <rom.gba> <script> <output-dir>".into());
    };
    let out = Path::new(out);
    fs::create_dir_all(out).map_err(|e| format!("creating {}: {e}", out.display()))?;

    mgba::set_global_default_logger(&LOGGER);
    let rom = fs::read(rom).map_err(|e| format!("reading {rom}: {e}"))?;
    // Battery save memory, kept across `restart` (32 KiB of erased SRAM to begin with).
    let save = Shared::new(MemoryBacked::new(vec![0xFF; 0x8000]));
    let boot = || -> Result<MCore> {
        let mut core = MCore::new().ok_or("could not create mGBA core")?;
        core.load_rom(MemoryBacked::new(rom.clone()));
        core.load_save(save.clone());
        Ok(core)
    };
    let mut core = boot()?;

    let script = fs::read_to_string(script).map_err(|e| format!("reading {script}: {e}"))?;
    for (n, line) in script.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let number = |i: usize, default: u32| -> Result<u32> {
            parts.get(i).map_or(Ok(default), |s| {
                s.parse().map_err(|_| format!("line {}: bad number", n + 1))
            })
        };
        match parts[0] {
            "wait" => run_frames(&mut core, 0, number(1, 1)?),
            "press" => {
                run_frames(
                    &mut core,
                    key_bit(parts.get(1).copied().unwrap_or(""))?,
                    number(2, 2)?,
                );
                run_frames(&mut core, 0, 6);
            }
            "hold" => run_frames(
                &mut core,
                key_bit(parts.get(1).copied().unwrap_or(""))?,
                number(2, 1)?,
            ),
            // Power off and on again, keeping the save.
            "restart" => core = boot()?,
            "shot" => {
                let name = parts.get(1).ok_or("shot needs a name")?;
                screenshot(&mut core, &out.join(format!("{name}.png")))?;
                println!("saved {name}.png");
            }
            other => return Err(format!("line {}: unknown command {other}", n + 1)),
        }
    }
    Ok(())
}

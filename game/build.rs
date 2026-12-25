//! Generates the sprite includes from content/data, so adding a species or a character only
//! needs its JSON entry and its art files (see tools/artgen for the expected names and sizes).

use std::{fmt::Write as _, fs, path::Path};

fn names(path: &Path, key: Option<&str>) -> Vec<String> {
    println!("cargo:rerun-if-changed={}", path.display());
    let text = fs::read_to_string(path).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    match key {
        Some(k) => json[k]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect(),
        None => json.as_object().unwrap().keys().cloned().collect(),
    }
}

fn file_name(name: &str) -> String {
    name.to_lowercase().replace(' ', "_")
}

fn main() {
    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("..");
    let characters = names(
        &root.join("content/data/characters.json"),
        Some("characters"),
    );
    let species = names(&root.join("content/data/species.json"), None);
    println!("cargo:rerun-if-changed={}", root.join("assets").display());

    let mut out = String::new();
    // One include per character, like the species below: together they need more than the 16
    // sprite palettes.
    for c in &characters {
        let f = file_name(c);
        writeln!(
            out,
            "agb::include_aseprite!(mod char_{f}, \"../assets/characters/{f}.gif\");"
        )
        .unwrap();
    }
    writeln!(
        out,
        "pub static CHARACTERS: [&agb::display::object::Tag; {}] = [{}];",
        characters.len(),
        characters
            .iter()
            .map(|c| {
                let f = file_name(c);
                format!("&char_{f}::{}", f.to_uppercase())
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
    .unwrap();

    // One include per species: a single include packs every sprite's colours into the 16
    // sprite palettes at once, which stops fitting as species are added. agb gives each
    // sprite's palette a slot only while it's on screen, so per-species includes only need
    // room for what's shown together.
    for s in &species {
        let f = file_name(s);
        writeln!(
            out,
            "agb::include_aseprite!(mod mon_{f}, \"../assets/monsters/{f}_front.png\", \"../assets/monsters/{f}_back.png\");"
        )
        .unwrap();
    }
    for side in ["FRONT", "BACK"] {
        writeln!(
            out,
            "pub static MONSTER_{side}: [&agb::display::object::Tag; {}] = [{}];",
            species.len(),
            species
                .iter()
                .map(|s| {
                    let f = file_name(s);
                    format!("&mon_{f}::{}_{side}", f.to_uppercase())
                })
                .collect::<Vec<_>>()
                .join(", ")
        )
        .unwrap();
    }
    fs::write(
        Path::new(&std::env::var("OUT_DIR").unwrap()).join("sprites.rs"),
        out,
    )
    .unwrap();

    // One copy of the tileset per region-map pin (each town or route, with the maps whose
    // pin it is), each with a palette chosen by tools/artgen for the tiles that area uses.
    // Each include also carries ui.png, indexed into that palette.
    let game_json = root.join("content/data/game.json");
    println!("cargo:rerun-if-changed={}", game_json.display());
    let game: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&game_json).unwrap()).unwrap();
    let pins: Vec<String> = game["region_map"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["map"].as_str().unwrap().to_owned())
        .collect();
    let mut out = String::new();
    for p in &pins {
        writeln!(
            out,
            "agb::include_background_gfx!(mod area_{p}, ui => 256 deduplicate \"../assets/tilesets/{p}_ui.png\", tileset => 256 deduplicate \"../assets/tilesets/{p}.png\");"
        )
        .unwrap();
    }
    writeln!(
        out,
        "/// Per region-map pin: the UI tiles, the tileset and their palette.\npub static AREAS: [Area; {}] = [{}];",
        pins.len(),
        pins.iter()
            .map(|p| format!("Area {{ ui: &area_{p}::ui, tileset: &area_{p}::tileset, palettes: area_{p}::PALETTES }}"))
            .collect::<Vec<_>>()
            .join(", ")
    )
    .unwrap();
    fs::write(
        Path::new(&std::env::var("OUT_DIR").unwrap()).join("areas.rs"),
        out,
    )
    .unwrap();
}

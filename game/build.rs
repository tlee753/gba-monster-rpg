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
}

//! Turns `data/*.json` into Rust statics (`$OUT_DIR/content.rs`).
//!
//! Every name is resolved here, so content mistakes are build errors that say where they are.

use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

use serde_json::{Map, Value};

type Res<T> = Result<T, String>;

fn main() {
    if let Err(message) = run() {
        // Cargo shows build script panics with the message, which is what we want.
        panic!("\n\ncontent error: {message}\n\n");
    }
}

fn data_dir() -> PathBuf {
    Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("data")
}

fn read(path: &Path) -> Res<Value> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Keys of a top-level JSON object, in file order (ids are assigned in this order).
fn ordered_keys(path: &Path) -> Res<Vec<String>> {
    Ok(obj(&read(path)?, &path.display().to_string())?
        .keys()
        .cloned()
        .collect())
}

fn obj<'a>(v: &'a Value, what: &str) -> Res<&'a Map<String, Value>> {
    v.as_object()
        .ok_or_else(|| format!("{what}: expected an object"))
}

fn get<'a>(o: &'a Map<String, Value>, key: &str, what: &str) -> Res<&'a Value> {
    o.get(key)
        .ok_or_else(|| format!("{what}: missing \"{key}\""))
}

fn get_u64(o: &Map<String, Value>, key: &str, what: &str) -> Res<u64> {
    get(o, key, what)?
        .as_u64()
        .ok_or_else(|| format!("{what}: \"{key}\" must be a whole number"))
}

fn get_str<'a>(o: &'a Map<String, Value>, key: &str, what: &str) -> Res<&'a str> {
    get(o, key, what)?
        .as_str()
        .ok_or_else(|| format!("{what}: \"{key}\" must be a string"))
}

fn opt_u64(o: &Map<String, Value>, key: &str, default: u64, what: &str) -> Res<u64> {
    match o.get(key) {
        None => Ok(default),
        Some(v) => v
            .as_u64()
            .ok_or_else(|| format!("{what}: \"{key}\" must be a whole number")),
    }
}

fn lookup(names: &[String], name: &str, kind: &str, what: &str) -> Res<usize> {
    names.iter().position(|n| n == name).ok_or_else(|| {
        format!(
            "{what}: unknown {kind} \"{name}\" (known: {})",
            names.join(", ")
        )
    })
}

fn rust_str(s: &str) -> String {
    format!("{s:?}")
}

fn str_list(v: &Value, what: &str) -> Res<String> {
    let items = v
        .as_array()
        .ok_or_else(|| format!("{what}: expected a list of strings"))?
        .iter()
        .map(|l| {
            l.as_str()
                .map(rust_str)
                .ok_or_else(|| format!("{what}: expected a string"))
        })
        .collect::<Res<Vec<_>>>()?;
    Ok(format!("&[{}]", items.join(", ")))
}

fn status(name: &str, what: &str) -> Res<&'static str> {
    Ok(match name {
        "burn" => "Status::Burn",
        "paralysis" => "Status::Paralysis",
        "poison" => "Status::Poison",
        "sleep" => "Status::Sleep",
        other => {
            return Err(format!(
                "{what}: unknown status \"{other}\" (burn, paralysis, poison, sleep)"
            ));
        }
    })
}

fn stat(name: &str, what: &str) -> Res<&'static str> {
    Ok(match name {
        "atk" => "Stat::Atk",
        "def" => "Stat::Def",
        "spa" => "Stat::Spa",
        "spd" => "Stat::Spd",
        "spe" => "Stat::Spe",
        "accuracy" => "Stat::Accuracy",
        other => {
            return Err(format!(
                "{what}: unknown stat \"{other}\" (atk, def, spa, spd, spe, accuracy)"
            ));
        }
    })
}

fn facing(name: &str, what: &str) -> Res<&'static str> {
    Ok(match name {
        "up" => "Facing::Up",
        "down" => "Facing::Down",
        "left" => "Facing::Left",
        "right" => "Facing::Right",
        other => return Err(format!("{what}: unknown facing \"{other}\"")),
    })
}

struct Names {
    types: Vec<String>,
    species: Vec<String>,
    moves: Vec<String>,
    abilities: Vec<String>,
    items: Vec<String>,
    maps: Vec<String>,
    characters: Vec<String>,
    /// Gym badge names from game.json, in order (exactly 8).
    badges: Vec<String>,
}

fn run() -> Res<()> {
    let dir = data_dir();
    println!("cargo:rerun-if-changed={}", dir.display());
    for entry in fs::read_dir(dir.join("maps")).map_err(|e| e.to_string())? {
        println!(
            "cargo:rerun-if-changed={}",
            entry.map_err(|e| e.to_string())?.path().display()
        );
    }

    let types_json = read(&dir.join("types.json"))?;
    let types_obj = obj(&types_json, "types.json")?;
    let types: Vec<String> = get(types_obj, "types", "types.json")?
        .as_array()
        .ok_or("types.json: \"types\" must be a list")?
        .iter()
        .map(|t| {
            t.as_str()
                .map(str::to_owned)
                .ok_or("types.json: type names must be strings".to_owned())
        })
        .collect::<Res<_>>()?;
    // Badge colours, used by tools/artgen: one "#rrggbb" per type.
    let colors = obj(get(types_obj, "colors", "types.json")?, "types.json colors")?;
    for t in &types {
        let c = colors.get(t).and_then(Value::as_str).unwrap_or("");
        if c.len() != 7 || !c.starts_with('#') || !c[1..].chars().all(|h| h.is_ascii_hexdigit()) {
            return Err(format!(
                "types.json colors: \"{t}\" needs a colour like \"#a0b0c0\""
            ));
        }
    }

    let characters_json = read(&dir.join("characters.json"))?;
    let game_json = read(&dir.join("game.json"))?;

    // Maps are numbered in the order game.json's "maps" lists them (saves store map ids and
    // story flags, which follow this order, so new maps go at the end).
    let mut map_files: Vec<PathBuf> = Vec::new();
    for m in get(obj(&game_json, "game.json")?, "maps", "game.json")?
        .as_array()
        .ok_or("game.json: \"maps\" must be a list of map file names (without .json)")?
    {
        let m = m.as_str().ok_or("game.json: map names must be strings")?;
        let path = dir.join("maps").join(format!("{m}.json"));
        if !path.is_file() {
            return Err(format!(
                "game.json: maps lists \"{m}\" but maps/{m}.json doesn't exist"
            ));
        }
        if map_files.contains(&path) {
            return Err(format!("game.json: maps lists \"{m}\" twice"));
        }
        map_files.push(path);
    }
    for entry in fs::read_dir(dir.join("maps")).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|e| e == "json") && !map_files.contains(&path) {
            return Err(format!(
                "{}: add this map to the end of game.json's \"maps\" list",
                path.display()
            ));
        }
    }
    if map_files.len() > 256 {
        return Err("game.json: at most 256 maps (saves store a visited bit per map)".into());
    }
    let badges: Vec<String> = get(obj(&game_json, "game.json")?, "badges", "game.json")?
        .as_array()
        .ok_or("game.json: \"badges\" must be a list of 8 names")?
        .iter()
        .map(|b| {
            b.as_str()
                .map(str::to_owned)
                .ok_or("game.json: badge names must be strings".to_owned())
        })
        .collect::<Res<_>>()?;
    if badges.len() != 8 {
        return Err(format!(
            "game.json: \"badges\" needs exactly 8 names (the player card has 8 slots), not {}",
            badges.len()
        ));
    }
    let species_names = ordered_keys(&dir.join("species.json"))?;
    if species_names.len() > 256 {
        return Err("species.json: at most 256 species (the dex stores a bit per species)".into());
    }
    let names = Names {
        badges,
        types,
        species: species_names,
        moves: ordered_keys(&dir.join("moves.json"))?,
        abilities: ordered_keys(&dir.join("abilities.json"))?,
        items: ordered_keys(&dir.join("items.json"))?,
        maps: map_files
            .iter()
            .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
            .collect(),
        characters: get(
            obj(&characters_json, "characters.json")?,
            "characters",
            "characters.json",
        )?
        .as_array()
        .ok_or("characters.json: \"characters\" must be a list")?
        .iter()
        .map(|c| {
            c.as_str()
                .map(str::to_owned)
                .ok_or("characters.json: names must be strings".to_owned())
        })
        .collect::<Res<_>>()?,
    };

    let mut out = String::new();
    out.push_str("// Generated by content/build.rs from content/data. Do not edit.\n\n");
    gen_types(&mut out, &names, types_obj)?;
    gen_abilities(&mut out, &names, &read(&dir.join("abilities.json"))?)?;
    gen_moves(&mut out, &names, &read(&dir.join("moves.json"))?)?;
    gen_species(&mut out, &names, &read(&dir.join("species.json"))?)?;
    let items_json = read(&dir.join("items.json"))?;
    gen_items(&mut out, &names, &items_json)?;
    out.push_str(
        "pub static GAME: GameData = GameData {\n    types: &TYPES,\n    type_chart: &TYPE_CHART,\n    species: &SPECIES,\n    moves: &MOVES,\n    abilities: &ABILITIES,\n    items: &ITEMS,\n};\n\n",
    );
    let tileset = gen_tileset(&mut out, &read(&dir.join("tileset.json"))?)?;
    gen_maps(&mut out, &names, &tileset, &map_files, &items_json)?;
    writeln!(
        out,
        "/// Character sprite names, in sprite-index order (see characters.json).\npub static CHARACTERS: [&str; {}] = [{}];\n",
        names.characters.len(),
        names.characters.iter().map(|c| rust_str(c)).collect::<Vec<_>>().join(", ")
    )
    .unwrap();
    gen_start(&mut out, &names, &read(&dir.join("game.json"))?)?;

    let out_path = Path::new(&std::env::var("OUT_DIR").unwrap()).join("content.rs");
    fs::write(out_path, out).map_err(|e| e.to_string())
}

fn gen_types(out: &mut String, names: &Names, types_obj: &Map<String, Value>) -> Res<()> {
    let n = names.types.len();
    let mut chart = vec![4u8; n * n];
    if let Some(table) = types_obj.get("chart") {
        for (attacker, row) in obj(table, "types.json chart")? {
            let a = lookup(&names.types, attacker, "type", "types.json chart")?;
            for (defender, mult) in obj(row, "types.json chart")? {
                let d = lookup(
                    &names.types,
                    defender,
                    "type",
                    &format!("types.json chart.{attacker}"),
                )?;
                let m = mult.as_f64().ok_or_else(|| {
                    format!("types.json chart.{attacker}.{defender}: must be a number")
                })?;
                chart[a * n + d] = match m {
                    0.0 => 0,
                    0.5 => 2,
                    1.0 => 4,
                    2.0 => 8,
                    _ => {
                        return Err(format!(
                            "types.json chart.{attacker}.{defender}: use 0, 0.5, 1 or 2"
                        ));
                    }
                };
            }
        }
    }
    writeln!(out, "pub mod types {{").unwrap();
    for (i, t) in names.types.iter().enumerate() {
        writeln!(
            out,
            "    pub const {}: engine::data::TypeId = {i};",
            ident(t)
        )
        .unwrap();
    }
    writeln!(out, "}}\n").unwrap();
    writeln!(
        out,
        "pub static TYPES: [TypeData; {n}] = [{}];",
        names
            .types
            .iter()
            .map(|t| format!("TypeData {{ name: {} }}", rust_str(t)))
            .collect::<Vec<_>>()
            .join(", ")
    )
    .unwrap();
    writeln!(
        out,
        "pub static TYPE_CHART: [u8; {}] = {:?};\n",
        n * n,
        chart
    )
    .unwrap();
    Ok(())
}

fn ident(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect();
    if s.starts_with(|c: char| c.is_ascii_digit()) {
        s.insert(0, '_');
    }
    s
}

fn gen_abilities(out: &mut String, names: &Names, json: &Value) -> Res<()> {
    let abilities = obj(json, "abilities.json")?;
    let mut entries = Vec::new();
    for name in &names.abilities {
        let what = format!("abilities.json \"{name}\"");
        let a = obj(&abilities[name], &what)?;
        let effect = obj(get(a, "effect", &what)?, &what)?;
        let kind = get_str(effect, "kind", &what)?;
        let effect = match kind {
            "none" => "AbilityEffect::None".to_owned(),
            "pinch_boost" => format!(
                "AbilityEffect::PinchBoost {{ typ: {} }}",
                lookup(&names.types, get_str(effect, "type", &what)?, "type", &what)?
            ),
            "contact_status" => format!(
                "AbilityEffect::ContactStatus {{ status: {}, chance: {} }}",
                status(get_str(effect, "status", &what)?, &what)?,
                get_u64(effect, "chance", &what)?
            ),
            "end_of_turn_heal" => format!(
                "AbilityEffect::EndOfTurnHeal {{ sixteenths: {} }}",
                get_u64(effect, "sixteenths", &what)?
            ),
            "type_immunity" => format!(
                "AbilityEffect::TypeImmunity {{ typ: {} }}",
                lookup(&names.types, get_str(effect, "type", &what)?, "type", &what)?
            ),
            "status_immunity" => format!(
                "AbilityEffect::StatusImmunity {{ status: {} }}",
                status(get_str(effect, "status", &what)?, &what)?
            ),
            other => return Err(format!("{what}: unknown effect kind \"{other}\"")),
        };
        entries.push(format!(
            "    AbilityData {{ name: {}, description: {}, effect: {effect} }},",
            rust_str(name),
            rust_str(a.get("description").and_then(Value::as_str).unwrap_or(""))
        ));
    }
    writeln!(
        out,
        "pub static ABILITIES: [AbilityData; {}] = [\n{}\n];\n",
        entries.len(),
        entries.join("\n")
    )
    .unwrap();
    Ok(())
}

fn gen_moves(out: &mut String, names: &Names, json: &Value) -> Res<()> {
    let moves = obj(json, "moves.json")?;
    let mut entries = Vec::new();
    for name in &names.moves {
        let what = format!("moves.json \"{name}\"");
        let m = obj(&moves[name], &what)?;
        let typ = match m.get("type").and_then(Value::as_str) {
            Some(t) => format!("Some({})", lookup(&names.types, t, "type", &what)?),
            None => "None".to_owned(),
        };
        let category = match get_str(m, "category", &what)? {
            "physical" => "Category::Physical",
            "special" => "Category::Special",
            "status" => "Category::Status",
            other => return Err(format!("{what}: unknown category \"{other}\"")),
        };
        let target = match m.get("target").and_then(Value::as_str).unwrap_or("foe") {
            "foe" => "MoveTarget::Foe",
            "user" => "MoveTarget::User",
            other => return Err(format!("{what}: unknown target \"{other}\" (foe, user)")),
        };
        let power = opt_u64(m, "power", 0, &what)?;
        if category != "Category::Status" && power == 0 {
            return Err(format!("{what}: damaging moves need a \"power\""));
        }
        let mut effects = Vec::new();
        for (i, e) in m
            .get("effects")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let what = format!("{what} effect {}", i + 1);
            let e = obj(e, &what)?;
            effects.push(match get_str(e, "kind", &what)? {
                "status" => format!(
                    "MoveEffect::Status {{ status: {}, chance: {} }}",
                    status(get_str(e, "status", &what)?, &what)?,
                    opt_u64(e, "chance", 100, &what)?
                ),
                "stat" => format!(
                    "MoveEffect::StatChange {{ stat: {}, stages: {}, chance: {}, on_user: {} }}",
                    stat(get_str(e, "stat", &what)?, &what)?,
                    get(e, "stages", &what)?
                        .as_i64()
                        .ok_or(format!("{what}: stages must be a number"))?,
                    opt_u64(e, "chance", 100, &what)?,
                    e.get("on_user").and_then(Value::as_bool).unwrap_or(false)
                ),
                "flinch" => format!(
                    "MoveEffect::Flinch {{ chance: {} }}",
                    get_u64(e, "chance", &what)?
                ),
                "drain" => format!(
                    "MoveEffect::Drain {{ percent: {} }}",
                    get_u64(e, "percent", &what)?
                ),
                "recoil" => format!(
                    "MoveEffect::Recoil {{ percent: {} }}",
                    get_u64(e, "percent", &what)?
                ),
                "heal" => format!(
                    "MoveEffect::Heal {{ percent: {} }}",
                    get_u64(e, "percent", &what)?
                ),
                "multi_hit" => format!(
                    "MoveEffect::MultiHit {{ min: {}, max: {} }}",
                    get_u64(e, "min", &what)?,
                    get_u64(e, "max", &what)?
                ),
                "high_crit" => "MoveEffect::HighCrit".to_owned(),
                "power_when_low" => format!(
                    "MoveEffect::PowerWhenLow {{ multiplier: {} }}",
                    get_u64(e, "multiplier", &what)?
                ),
                other => return Err(format!("{what}: unknown effect kind \"{other}\"")),
            });
        }
        entries.push(format!(
            "    MoveData {{ name: {}, typ: {typ}, category: {category}, power: {power}, accuracy: {}, pp: {}, priority: {}, target: {target}, contact: {}, effects: &[{}] }},",
            rust_str(name),
            opt_u64(m, "accuracy", 100, &what)?,
            get_u64(m, "pp", &what)?,
            m.get("priority").and_then(Value::as_i64).unwrap_or(0),
            m.get("contact").and_then(Value::as_bool).unwrap_or(category == "Category::Physical"),
            effects.join(", ")
        ));
    }
    writeln!(
        out,
        "pub static MOVES: [MoveData; {}] = [\n{}\n];\n",
        entries.len(),
        entries.join("\n")
    )
    .unwrap();
    Ok(())
}

fn gen_species(out: &mut String, names: &Names, json: &Value) -> Res<()> {
    let species = obj(json, "species.json")?;
    let mut entries = Vec::new();
    for (index, name) in names.species.iter().enumerate() {
        let what = format!("species.json \"{name}\"");
        let s = obj(&species[name], &what)?;
        let types = get(s, "types", &what)?
            .as_array()
            .ok_or(format!("{what}: types must be a list"))?
            .iter()
            .map(|t| {
                lookup(&names.types, t.as_str().unwrap_or(""), "type", &what).map(|i| i.to_string())
            })
            .collect::<Res<Vec<_>>>()?;
        if types.is_empty() || types.len() > 2 {
            return Err(format!("{what}: needs one or two types"));
        }
        let base = obj(get(s, "base", &what)?, &what)?;
        let stat = |k: &str| -> Res<u64> {
            let v = get_u64(base, k, &format!("{what} base"))?;
            if v == 0 || v > 255 {
                return Err(format!("{what} base: \"{k}\" must be 1..=255"));
            }
            Ok(v)
        };
        let growth = match get_str(s, "growth", &what)? {
            "fast" => "Growth::Fast",
            "medium" => "Growth::Medium",
            "slow" => "Growth::Slow",
            other => {
                return Err(format!(
                    "{what}: unknown growth \"{other}\" (fast, medium, slow)"
                ));
            }
        };
        let mut learnset = Vec::new();
        let mut last_level = 0;
        for entry in get(s, "learnset", &what)?
            .as_array()
            .ok_or(format!("{what}: learnset must be a list"))?
        {
            let pair = entry
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or(format!("{what}: learnset entries are [level, \"Move\"]"))?;
            let level = pair[0]
                .as_u64()
                .filter(|l| (1..=100).contains(l))
                .ok_or(format!("{what}: learnset level must be 1..=100"))?;
            if level < last_level {
                return Err(format!("{what}: learnset must be in level order"));
            }
            last_level = level;
            let m = lookup(
                &names.moves,
                pair[1].as_str().unwrap_or(""),
                "move",
                &format!("{what} learnset"),
            )?;
            learnset.push(format!("({level}, {m})"));
        }
        if learnset.is_empty() || !learnset[0].starts_with("(1,") {
            return Err(format!("{what}: learnset needs at least one level-1 move"));
        }
        // "evolves": {"level": 16, "into": "Species"}
        let evolves = match s.get("evolves") {
            None => "None".to_owned(),
            Some(e) => {
                let e = obj(e, &what)?;
                let level = get_u64(e, "level", &what)?;
                if !(2..=100).contains(&level) {
                    return Err(format!("{what}: evolution level must be 2..=100"));
                }
                let into = lookup(&names.species, get_str(e, "into", &what)?, "species", &what)?;
                if into == index {
                    return Err(format!("{what}: a species can't evolve into itself"));
                }
                format!("Some(Evolution {{ level: {level}, into: {into} }})")
            }
        };
        entries.push(format!(
            "    SpeciesData {{ name: {}, types: &[{}], base: BaseStats {{ hp: {}, atk: {}, def: {}, spa: {}, spd: {}, spe: {} }}, ability: {}, catch_rate: {}, exp_yield: {}, growth: {growth}, learnset: &[{}], sprite: {index}, evolves: {evolves} }},",
            rust_str(name),
            types.join(", "),
            stat("hp")?, stat("atk")?, stat("def")?, stat("spa")?, stat("spd")?, stat("spe")?,
            lookup(&names.abilities, get_str(s, "ability", &what)?, "ability", &what)?,
            get_u64(s, "catch_rate", &what)?.clamp(1, 255),
            get_u64(s, "exp_yield", &what)?,
            learnset.join(", ")
        ));
    }
    writeln!(out, "pub mod species {{").unwrap();
    for (i, s) in names.species.iter().enumerate() {
        writeln!(
            out,
            "    pub const {}: engine::data::SpeciesId = {i};",
            ident(s)
        )
        .unwrap();
    }
    writeln!(out, "}}\n").unwrap();
    writeln!(
        out,
        "pub static SPECIES: [SpeciesData; {}] = [\n{}\n];\n",
        entries.len(),
        entries.join("\n")
    )
    .unwrap();
    Ok(())
}

fn gen_items(out: &mut String, names: &Names, json: &Value) -> Res<()> {
    let items = obj(json, "items.json")?;
    let mut entries = Vec::new();
    for name in &names.items {
        let what = format!("items.json \"{name}\"");
        let item = obj(&items[name], &what)?;
        let effect = obj(get(item, "effect", &what)?, &what)?;
        let effect = match get_str(effect, "kind", &what)? {
            "heal_hp" => format!("ItemEffect::HealHp({})", get_u64(effect, "amount", &what)?),
            "cure_status" => "ItemEffect::CureStatus".to_owned(),
            "level_up" => "ItemEffect::LevelUp".to_owned(),
            "capture" => format!(
                "ItemEffect::Capture {{ bonus: {} }}",
                get_u64(effect, "bonus", &what)?
            ),
            other => return Err(format!("{what}: unknown effect kind \"{other}\"")),
        };
        entries.push(format!(
            "    ItemData {{ name: {}, description: {}, effect: {effect}, price: {} }},",
            rust_str(name),
            rust_str(
                item.get("description")
                    .and_then(Value::as_str)
                    .unwrap_or("")
            ),
            opt_u64(item, "price", 0, &what)?
        ));
    }
    writeln!(out, "pub mod items {{").unwrap();
    for (i, s) in names.items.iter().enumerate() {
        writeln!(
            out,
            "    pub const {}: engine::data::ItemId = {i};",
            ident(s)
        )
        .unwrap();
    }
    writeln!(out, "}}\n").unwrap();
    writeln!(
        out,
        "pub static ITEMS: [ItemData; {}] = [\n{}\n];\n",
        entries.len(),
        entries.join("\n")
    )
    .unwrap();
    Ok(())
}

struct Tile {
    ch: char,
    name: String,
    collision: &'static str,
}

fn gen_tileset(out: &mut String, json: &Value) -> Res<Vec<Tile>> {
    let tiles = get(obj(json, "tileset.json")?, "tiles", "tileset.json")?
        .as_array()
        .ok_or("tileset.json: \"tiles\" must be a list")?;
    let mut result = Vec::new();
    for (i, t) in tiles.iter().enumerate() {
        let what = format!("tileset.json tile {i}");
        let t = obj(t, &what)?;
        let ch = get_str(t, "char", &what)?;
        let mut chars = ch.chars();
        let (Some(ch), None) = (chars.next(), chars.next()) else {
            return Err(format!("{what}: \"char\" must be one character"));
        };
        if result.iter().any(|r: &Tile| r.ch == ch) {
            return Err(format!("{what}: char '{ch}' is used twice"));
        }
        let collision = match get_str(t, "collision", &what)? {
            "walk" => "Collision::Walk",
            "block" => "Collision::Block",
            "grass" => "Collision::Grass",
            other => {
                return Err(format!(
                    "{what}: unknown collision \"{other}\" (walk, block, grass)"
                ));
            }
        };
        let name = get_str(t, "name", &what)?.to_owned();
        result.push(Tile {
            ch,
            name,
            collision,
        });
    }
    writeln!(out, "/// Number of 16x16 metatiles in assets/tileset.png.\npub const METATILE_COUNT: usize = {};\n", result.len()).unwrap();
    // Pressing A facing this tile opens the PC's storage boxes.
    let pc = result.iter().position(|t| t.name == "pc");
    writeln!(
        out,
        "/// The metatile of the PC (the tile named \"pc\" in tileset.json), if there is one.\npub const PC_TILE: Option<u16> = {pc:?};\n"
    )
    .unwrap();
    Ok(result)
}

fn gen_maps(
    out: &mut String,
    names: &Names,
    tileset: &[Tile],
    files: &[PathBuf],
    json_items: &Value,
) -> Res<()> {
    let mut maps = Vec::new();
    type Respawn = (Option<String>, Option<(i64, i64)>);
    let mut respawns: Vec<Respawn> = Vec::new();
    let mut flag = 0u32;
    let mut flag_comments = Vec::new();
    for (map_index, path) in files.iter().enumerate() {
        let id = &names.maps[map_index];
        let what = format!("maps/{id}.json");
        let json = read(path)?;
        let m = obj(&json, &what)?;
        let layout: Vec<&str> = get(m, "layout", &what)?
            .as_array()
            .ok_or(format!("{what}: layout must be a list of strings"))?
            .iter()
            .map(|r| {
                r.as_str()
                    .ok_or(format!("{what}: layout rows must be strings"))
            })
            .collect::<Res<_>>()?;
        let height = layout.len();
        let width = layout.first().map_or(0, |r| r.chars().count());
        if width == 0 {
            return Err(format!("{what}: empty layout"));
        }
        let mut tiles = Vec::new();
        let mut collision = Vec::new();
        for (y, row) in layout.iter().enumerate() {
            if row.chars().count() != width {
                return Err(format!("{what}: layout row {y} is not {width} wide"));
            }
            for (x, c) in row.chars().enumerate() {
                let t = tileset.iter().position(|t| t.ch == c).ok_or(format!(
                    "{what}: unknown tile '{c}' at ({x}, {y}); see tileset.json"
                ))?;
                tiles.push(t.to_string());
                collision.push(tileset[t].collision);
            }
        }
        let border_char = m.get("border").and_then(Value::as_str).unwrap_or("T");
        let border = tileset
            .iter()
            .position(|t| t.name == border_char || border_char.chars().eq(core::iter::once(t.ch)))
            .ok_or(format!("{what}: unknown border tile \"{border_char}\""))?;

        let pos = |o: &Map<String, Value>, what: &str| -> Res<(i64, i64)> {
            let x = get(o, "x", what)?
                .as_i64()
                .ok_or(format!("{what}: x must be a number"))?;
            let y = get(o, "y", what)?
                .as_i64()
                .ok_or(format!("{what}: y must be a number"))?;
            if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                return Err(format!(
                    "{what}: ({x}, {y}) is outside the {width}x{height} map"
                ));
            }
            Ok((x, y))
        };

        let mut npcs = Vec::new();
        // Trainers on this map by name, with their flags, for warps that open after them.
        let mut trainer_flags: Vec<(String, u32)> = Vec::new();
        // The tile in front of this map's first healer, if it has one.
        let mut healer: Option<(i64, i64)> = None;
        for (i, n) in m
            .get("npcs")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let what = format!("{what} npc {i}");
            let n = obj(n, &what)?;
            let (x, y) = pos(n, &what)?;
            let sprite = lookup(
                &names.characters,
                get_str(n, "character", &what)?,
                "character",
                &what,
            )?;
            // Optional: a healer needs none, since healing always says the same thing.
            let lines = str_list(n.get("lines").unwrap_or(&Value::Array(vec![])), &what)?;
            let kind = match get_str(n, "kind", &what)? {
                "talk" => "NpcKind::Talk".to_owned(),
                "complete_dex" => "NpcKind::CompleteDex".to_owned(),
                "move_relearner" => "NpcKind::MoveRelearner".to_owned(),
                "healer" => {
                    healer.get_or_insert((x, y + 1));
                    "NpcKind::Healer".to_owned()
                }
                "trainer" => {
                    let mut team = Vec::new();
                    for member in get(n, "team", &what)?
                        .as_array()
                        .ok_or(format!("{what}: team must be a list"))?
                    {
                        let member = obj(member, &what)?;
                        let species = lookup(
                            &names.species,
                            get_str(member, "species", &what)?,
                            "species",
                            &what,
                        )?;
                        let level = get_u64(member, "level", &what)?;
                        team.push(format!(
                            "TeamMember {{ species: {species}, level: {level} }}"
                        ));
                    }
                    if team.is_empty() || team.len() > 6 {
                        return Err(format!("{what}: a trainer needs 1 to 6 team members"));
                    }
                    let name = get_str(n, "name", &what)?;
                    flag_comments.push(format!("{flag}: beat {name} ({id})"));
                    trainer_flags.push((name.to_owned(), flag));
                    flag += 1;
                    let league = n.get("league").and_then(Value::as_bool).unwrap_or(false);
                    // A gym leader gives one of game.json's badges.
                    let badge = match n.get("badge").and_then(Value::as_str) {
                        Some(b) => format!("Some({})", lookup(&names.badges, b, "badge", &what)?),
                        None => "None".to_owned(),
                    };
                    format!(
                        "NpcKind::Trainer {{ name: {}, team: &[{}], defeated_lines: {}, flag: {}, badge: {badge}, league: {league} }}",
                        rust_str(name),
                        team.join(", "),
                        str_list(
                            n.get("defeated_lines").unwrap_or(&Value::Array(vec![])),
                            &what
                        )?,
                        flag - 1
                    )
                }
                "give_item" => {
                    // Either "item" (and "count", default 1) or "items": [[name, count], ...].
                    let mut gifts: Vec<(String, u64)> = Vec::new();
                    if let Some(list) = n.get("items") {
                        for g in list
                            .as_array()
                            .ok_or(format!("{what}: items must be a list of [item, count]"))?
                        {
                            let pair = g
                                .as_array()
                                .filter(|p| p.len() == 2)
                                .ok_or(format!("{what}: each of items must be [item, count]"))?;
                            let name = pair[0]
                                .as_str()
                                .ok_or(format!("{what}: item names must be strings"))?;
                            let count = pair[1]
                                .as_u64()
                                .ok_or(format!("{what}: item counts must be numbers"))?;
                            gifts.push((name.to_owned(), count));
                        }
                    } else {
                        gifts.push((
                            get_str(n, "item", &what)?.to_owned(),
                            opt_u64(n, "count", 1, &what)?,
                        ));
                    }
                    if gifts.is_empty() {
                        return Err(format!("{what}: items must not be empty"));
                    }
                    let mut items_code = Vec::new();
                    for (name, count) in &gifts {
                        if *count == 0 || *count > 255 {
                            return Err(format!("{what}: count must be 1 to 255"));
                        }
                        let item = lookup(&names.items, name, "item", &what)?;
                        items_code.push(format!("({item}, {count})"));
                    }
                    let gift_names: Vec<&str> = gifts.iter().map(|(n, _)| n.as_str()).collect();
                    // "repeat": true gives every time and uses no story flag.
                    let repeat = n.get("repeat").and_then(Value::as_bool).unwrap_or(false);
                    let flag_code = if repeat {
                        "None".to_owned()
                    } else {
                        flag_comments
                            .push(format!("{flag}: received {} ({id})", gift_names.join(", ")));
                        flag += 1;
                        format!("Some({})", flag - 1)
                    };
                    format!(
                        "NpcKind::GiveItem {{ items: &[{}], after_lines: {}, flag: {flag_code} }}",
                        items_code.join(", "),
                        str_list(n.get("after_lines").unwrap_or(&Value::Array(vec![])), &what)?,
                    )
                }
                "shop" => {
                    let mut stock = Vec::new();
                    for item in get(n, "items", &what)?
                        .as_array()
                        .ok_or(format!("{what}: items must be a list of item names"))?
                    {
                        let name = item
                            .as_str()
                            .ok_or(format!("{what}: item names must be strings"))?;
                        let id = lookup(&names.items, name, "item", &what)?;
                        let price = obj(json_items, &what)?
                            .get(name)
                            .and_then(|i| i.get("price"))
                            .and_then(Value::as_u64)
                            .unwrap_or(0);
                        if price == 0 {
                            return Err(format!(
                                "{what}: \"{name}\" has no price in items.json, so it can't be sold"
                            ));
                        }
                        stock.push(id.to_string());
                    }
                    if stock.is_empty() {
                        return Err(format!("{what}: a shop needs items to sell"));
                    }
                    format!("NpcKind::Shop {{ items: &[{}] }}", stock.join(", "))
                }
                other => {
                    return Err(format!(
                        "{what}: unknown kind \"{other}\" (talk, healer, trainer, give_item, shop)"
                    ));
                }
            };
            let facing = facing(
                n.get("facing").and_then(Value::as_str).unwrap_or("down"),
                &what,
            )?;
            npcs.push(format!(
                "NpcData {{ x: {x}, y: {y}, facing: {facing}, sprite: {sprite}, lines: {lines}, kind: {kind} }}"
            ));
        }

        let mut signs = Vec::new();
        for (i, s) in m
            .get("signs")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let what = format!("{what} sign {i}");
            let s = obj(s, &what)?;
            let (x, y) = pos(s, &what)?;
            // A sign is only seen if the map draws one there.
            let under = layout[y as usize].chars().nth(x as usize);
            if !tileset.iter().any(|t| {
                // A sign tile, or a sign object standing on another tile (`holosign@...`).
                let thing = t.name.split('@').next().unwrap_or("");
                (t.name.ends_with("sign") || thing.ends_with("sign")) && Some(t.ch) == under
            }) {
                return Err(format!(
                    "{what}: put a sign tile in the layout at ({x}, {y}) (see tileset.json)"
                ));
            }
            signs.push(format!(
                "SignData {{ x: {x}, y: {y}, lines: {} }}",
                str_list(get(s, "lines", &what)?, &what)?
            ));
        }

        let mut warps = Vec::new();
        for (i, w) in m
            .get("warps")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let what = format!("{what} warp {i}");
            let w = obj(w, &what)?;
            let (x, y) = pos(w, &what)?;
            let to = lookup(&names.maps, get_str(w, "to", &what)?, "map", &what)?;
            // Optional gates: "badges" needed, and a trainer on this map to beat ("after").
            let badges = opt_u64(w, "badges", 0, &what)?;
            if badges > 8 {
                return Err(format!("{what}: badges must be 0 to 8"));
            }
            let after = match w.get("after").and_then(Value::as_str) {
                None => "None".to_owned(),
                Some(t) => {
                    let f = trainer_flags.iter().find(|(n, _)| n == t).ok_or(format!(
                        "{what}: \"after\" names \"{t}\", who isn't a trainer on this map"
                    ))?;
                    format!("Some({})", f.1)
                }
            };
            let locked = str_list(w.get("locked").unwrap_or(&Value::Array(vec![])), &what)?;
            warps.push(format!(
                "WarpData {{ x: {x}, y: {y}, to_map: {to}, to_x: {}, to_y: {}, badges: {badges}, after: {after}, locked_lines: {locked} }}",
                get(w, "to_x", &what)?
                    .as_i64()
                    .ok_or(format!("{what}: to_x must be a number"))?,
                get(w, "to_y", &what)?
                    .as_i64()
                    .ok_or(format!("{what}: to_y must be a number"))?
            ));
        }

        let (rate, table) = match m.get("encounters") {
            None => (0, Vec::new()),
            Some(e) => {
                let what = format!("{what} encounters");
                let e = obj(e, &what)?;
                let mut table = Vec::new();
                for slot in get(e, "table", &what)?
                    .as_array()
                    .ok_or(format!("{what}: table must be a list"))?
                {
                    let slot = obj(slot, &what)?;
                    let species = lookup(
                        &names.species,
                        get_str(slot, "species", &what)?,
                        "species",
                        &what,
                    )?;
                    let (lo, hi) = (
                        get_u64(slot, "min_level", &what)?,
                        get_u64(slot, "max_level", &what)?,
                    );
                    if lo == 0 || hi < lo || hi > 100 {
                        return Err(format!(
                            "{what}: levels must satisfy 1 <= min_level <= max_level <= 100"
                        ));
                    }
                    table.push(format!(
                        "EncounterSlot {{ species: {species}, min_level: {lo}, max_level: {hi}, weight: {} }}",
                        get_u64(slot, "weight", &what)?
                    ));
                }
                (get_u64(e, "rate", &what)?.min(255), table)
            }
        };

        // The scenery behind battles here: "grass" (the default) or "mountain".
        let resets_league = m
            .get("resets_league")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let backdrop = match m.get("backdrop").and_then(Value::as_str).unwrap_or("grass") {
            "grass" => "Backdrop::Grass",
            "mountain" => "Backdrop::Mountain",
            "snow" => "Backdrop::Snow",
            "beach" => "Backdrop::Beach",
            "marsh" => "Backdrop::Marsh",
            "desert" => "Backdrop::Desert",
            "canyon" => "Backdrop::Canyon",
            "dusk" => "Backdrop::Dusk",
            "indoor" => "Backdrop::Indoor",
            "neon_orange" => "Backdrop::NeonOrange",
            "neon_cyan" => "Backdrop::NeonCyan",
            "neon_violet" => "Backdrop::NeonViolet",
            "neon_pink" => "Backdrop::NeonPink",
            "neon_red" => "Backdrop::NeonRed",
            "neon_gold" => "Backdrop::NeonGold",
            "neon_green" => "Backdrop::NeonGreen",
            "neon_blue" => "Backdrop::NeonBlue",
            "neon_ice" => "Backdrop::NeonIce",
            other => {
                return Err(format!(
                    "{what}: unknown backdrop \"{other}\" (grass, mountain, snow, beach, marsh, desert, canyon, dusk, indoor, neon_<orange|cyan|violet|pink|red|gold|green|blue|ice>)"
                ));
            }
        };
        maps.push((
            id.clone(),
            format!(
                "MapData {{ name: {}, width: {width}, height: {height}, tiles: &{:?}, border_tile: {border}, collision: &[{}], npcs: &[{}], signs: &[{}], warps: &[{}], encounter_rate: {rate}, encounters: &[{}], backdrop: {backdrop}, resets_league: {resets_league}, respawn: __RESPAWN__, arrival: __ARRIVAL__ }}",
                rust_str(get_str(m, "name", &what)?),
                tiles.iter().map(|t| t.parse::<u16>().unwrap()).collect::<Vec<_>>(),
                collision.join(", "),
                npcs.join(", "),
                signs.join(", "),
                warps.join(", "),
                table.join(", ")
            ),
            // Warp targets are checked after all maps are known.
            m.get("warps").cloned(),
            width,
            height,
            collision.iter().map(|c| *c != "Collision::Block").collect::<Vec<bool>>(),
        ));
        // Where to wake up after losing here: this map's healer, the healer of the map named
        // by "respawn", or game.json's heal spot.
        respawns.push((
            m.get("respawn").and_then(Value::as_str).map(str::to_owned),
            healer,
        ));
    }
    // A map's healer, else the healer the map named by "respawn" leads to (a route names
    // its town, and a town the building its healer is in), else game.json's heal spot.
    let resolve = |start: usize| -> Res<Option<(usize, i64, i64)>> {
        let mut at = start;
        for _ in 0..names.maps.len() {
            if let Some((x, y)) = respawns[at].1 {
                return Ok(Some((at, x, y)));
            }
            match &respawns[at].0 {
                None => return Ok(None),
                Some(name) => {
                    let id = &names.maps[at];
                    at = lookup(&names.maps, name, "map", &format!("maps/{id}.json respawn"))?;
                }
            }
        }
        Err(format!(
            "maps/{}.json: its respawns go round in a circle",
            names.maps[start]
        ))
    };
    let mut respawn_code = Vec::new();
    let mut arrival_code = Vec::new();
    for i in 0..respawns.len() {
        let spot = resolve(i)?;
        // Flying lands in front of the healer, or outside the door that leads to it.
        let arrival = match spot {
            Some((j, x, y)) if j == i => (x, y),
            Some((j, ..)) => maps[i]
                .2
                .as_ref()
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .find(|w| {
                    lookup(&names.maps, w["to"].as_str().unwrap_or(""), "map", "").ok() == Some(j)
                })
                .map_or((-1, -1), |w| {
                    (
                        w["x"].as_i64().unwrap_or(-1),
                        w["y"].as_i64().unwrap_or(-2) + 1,
                    )
                }),
            None => (-1, -1),
        };
        arrival_code.push(format!("({}, {})", arrival.0, arrival.1));
        respawn_code.push(match spot {
            Some((j, x, y)) => {
                let (w, walk) = (maps[j].3 as i64, &maps[j].5);
                if !walk.get((y * w + x) as usize).copied().unwrap_or(false) {
                    return Err(format!(
                        "maps/{}.json: the tile in front of the healer ({x}, {y}) must be walkable",
                        names.maps[j]
                    ));
                }
                format!("({j}, {x}, {y})")
            }
            None => "(START_HEAL.0, START_HEAL.1, START_HEAL.2)".to_owned(),
        });
    }
    for ((m, code), arrival) in maps.iter_mut().zip(respawn_code).zip(arrival_code) {
        m.1 =
            m.1.replace("__RESPAWN__", &code)
                .replace("__ARRIVAL__", &arrival);
    }

    // Check every warp lands on a walkable tile of its target map.
    for (id, _, warps, ..) in &maps {
        for w in warps
            .as_ref()
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let to = w["to"].as_str().unwrap_or("");
            let (tx, ty) = (
                w["to_x"].as_i64().unwrap_or(-1),
                w["to_y"].as_i64().unwrap_or(-1),
            );
            let target = maps
                .iter()
                .find(|(tid, ..)| tid == to)
                .expect("checked above");
            let (tw, th, walk) = (target.3 as i64, target.4 as i64, &target.5);
            if tx < 0 || ty < 0 || tx >= tw || ty >= th || !walk[(ty * tw + tx) as usize] {
                return Err(format!(
                    "maps/{id}.json: warp to {to} ({tx}, {ty}) lands on a blocked or outside tile"
                ));
            }
        }
    }

    writeln!(out, "pub mod maps {{").unwrap();
    for (i, (id, ..)) in maps.iter().enumerate() {
        writeln!(out, "    pub const {}: u16 = {i};", ident(id)).unwrap();
    }
    writeln!(out, "}}\n").unwrap();
    writeln!(out, "// Story flags assigned to trainers and item gifts:").unwrap();
    for c in &flag_comments {
        writeln!(out, "//   {c}").unwrap();
    }
    writeln!(out, "pub const FLAG_COUNT: u16 = {flag};\n").unwrap();
    writeln!(
        out,
        "pub static MAPS: [MapData; {}] = [\n{}\n];\n",
        maps.len(),
        maps.iter()
            .map(|(_, code, ..)| format!("    {code},"))
            .collect::<Vec<_>>()
            .join("\n")
    )
    .unwrap();
    if flag > 256 {
        return Err(format!("{flag} story flags are needed but only 256 exist"));
    }
    Ok(())
}

fn gen_start(out: &mut String, names: &Names, json: &Value) -> Res<()> {
    let what = "game.json";
    let g = obj(json, what)?;
    let map = lookup(&names.maps, get_str(g, "start_map", what)?, "map", what)?;
    let heal_map = lookup(&names.maps, get_str(g, "heal_map", what)?, "map", what)?;
    // The starters to choose from, and the level they start at.
    let mut starters = Vec::new();
    for s in get(g, "starters", what)?
        .as_array()
        .ok_or("game.json: starters must be a list of species")?
    {
        let name = s.as_str().ok_or("game.json: starters are species names")?;
        starters.push(lookup(&names.species, name, "species", what)?.to_string());
    }
    if starters.is_empty() || starters.len() > 4 {
        return Err("game.json: starters needs 1 to 4 species".into());
    }
    let starter_level = get_u64(g, "starter_level", what)?;
    if !(1..=100).contains(&starter_level) {
        return Err("game.json: starter_level must be 1 to 100".into());
    }
    let mut bag = Vec::new();
    for entry in get(g, "starting_bag", what)?
        .as_array()
        .ok_or("game.json: starting_bag must be a list")?
    {
        let pair = entry
            .as_array()
            .filter(|p| p.len() == 2)
            .ok_or("game.json: starting_bag entries are [\"Item\", count]")?;
        bag.push(format!(
            "({}, {})",
            lookup(&names.items, pair[0].as_str().unwrap_or(""), "item", what)?,
            pair[1]
                .as_u64()
                .ok_or("game.json: item counts must be numbers")?
        ));
    }
    writeln!(
        out,
        "pub static START: StartConfig = StartConfig {{ map: {map}, x: {}, y: {}, facing: {}, starters: &[{}], starter_level: {starter_level}, bag: &[{}], heal_map: {heal_map}, heal_x: {}, heal_y: {} }};",
        get_u64(g, "start_x", what)?,
        get_u64(g, "start_y", what)?,
        facing(get_str(g, "start_facing", what)?, what)?,
        starters.join(", "),
        bag.join(", "),
        get_u64(g, "heal_x", what)?,
        get_u64(g, "heal_y", what)?,
    )
    .unwrap();
    writeln!(
        out,
        "/// game.json's heal spot, where losing on a map with no nearer healer sends the player.\n#[allow(dead_code)]\nconst START_HEAL: (u16, i32, i32) = ({heal_map}, {}, {});",
        get_u64(g, "heal_x", what)?,
        get_u64(g, "heal_y", what)?,
    )
    .unwrap();
    gen_region_map(out, names, g)?;
    writeln!(
        out,
        "/// Gym badge names, in the order the player card shows them.\npub static BADGES: [&str; 8] = [{}];",
        names.badges.iter().map(|b| rust_str(b)).collect::<Vec<_>>().join(", ")
    )
    .unwrap();
    Ok(())
}

/// The region map: game.json's "region_map" pins (drawn by tools/artgen too), and for every
/// map the pin it shows as (the pin whose map name is the longest prefix of its own, so
/// "pinecrest_gym" is at "pinecrest").
fn gen_region_map(out: &mut String, names: &Names, g: &serde_json::Map<String, Value>) -> Res<()> {
    let what = "game.json region_map";
    const BIOMES: [&str; 9] = [
        "grass", "forest", "mountain", "snow", "beach", "marsh", "desert", "red", "town",
    ];
    let mut pins = Vec::new();
    let mut pin_maps = Vec::new();
    let mut taken = Vec::new();
    for (i, pin) in get(g, "region_map", "game.json")?
        .as_array()
        .ok_or("game.json: \"region_map\" must be a list of pins")?
        .iter()
        .enumerate()
    {
        let what = format!("{what} pin {i}");
        let p = obj(pin, &what)?;
        let map_name = get_str(p, "map", &what)?;
        let map = lookup(&names.maps, map_name, "map", &what)?;
        let (x, y) = (get_u64(p, "x", &what)?, get_u64(p, "y", &what)?);
        // Rows 16 and down hold the name box.
        if x >= 30 || y >= 16 {
            return Err(format!("{what}: ({x}, {y}) is off the map (30 x 16 tiles)"));
        }
        if taken.contains(&(x, y)) {
            return Err(format!("{what}: two pins at ({x}, {y})"));
        }
        taken.push((x, y));
        let biome = get_str(p, "biome", &what)?;
        if !BIOMES.contains(&biome) {
            return Err(format!(
                "{what}: unknown biome \"{biome}\" ({})",
                BIOMES.join(", ")
            ));
        }
        let town = p.get("town").and_then(Value::as_bool).unwrap_or(false);
        pins.push(format!(
            "RegionPin {{ map: {map}, x: {x}, y: {y}, town: {town} }}"
        ));
        pin_maps.push(map_name.to_owned());
    }
    if pins.len() >= 255 {
        return Err(format!("{what}: at most 254 pins"));
    }
    let of_map: Vec<String> = names
        .maps
        .iter()
        .map(|m| {
            pin_maps
                .iter()
                .enumerate()
                .filter(|(_, p)| m.starts_with(p.as_str()))
                .max_by_key(|(_, p)| p.len())
                .map_or(255, |(i, _)| i)
                .to_string()
        })
        .collect();
    writeln!(
        out,
        "/// Pins on the region map, in travel order (consecutive pins are joined by a road).\npub static REGION_PINS: &[RegionPin] = &[{}];\n/// For each map, its pin in REGION_PINS (255 for none).\npub static REGION_PIN_OF_MAP: [u8; {}] = [{}];",
        pins.join(", "),
        of_map.len(),
        of_map.join(", ")
    )
    .unwrap();
    Ok(())
}

//! A tiny hand-written game database for the engine's own tests.

use crate::data::*;

pub const NORMAL: TypeId = 0;
pub const FIRE: TypeId = 1;
pub const GRASS: TypeId = 2;
pub const GHOST: TypeId = 3;

pub const EMBERPUP: SpeciesId = 0;
pub const SPROUTLE: SpeciesId = 1;
pub const WISP: SpeciesId = 2;

pub const TACKLE: MoveId = 0;
pub const EMBER: MoveId = 1;
pub const VINE: MoveId = 2;
pub const GROWL: MoveId = 3;
pub const SLEEP_DUST: MoveId = 4;
pub const FLAME_WHEEL: MoveId = 5;
pub const DOUBLE_HIT: MoveId = 6;
pub const LEECH: MoveId = 7;

pub const NO_ABILITY: AbilityId = 0;
pub const STATIC: AbilityId = 1;
pub const REGROW: AbilityId = 2;

pub const POTION: ItemId = 0;
pub const ORB: ItemId = 1;
pub const MASTER_ORB: ItemId = 2;
pub const CANDY: ItemId = 3;

const fn base(hp: u8, atk: u8, def: u8, spa: u8, spd: u8, spe: u8) -> BaseStats {
    BaseStats {
        hp,
        atk,
        def,
        spa,
        spd,
        spe,
    }
}

const fn mv(
    name: &'static str,
    typ: TypeId,
    category: Category,
    power: u8,
    accuracy: u8,
    effects: &'static [MoveEffect],
) -> MoveData {
    MoveData {
        name,
        typ: Some(typ),
        category,
        power,
        accuracy,
        pp: 10,
        priority: 0,
        target: MoveTarget::Foe,
        contact: true,
        effects,
    }
}

pub static DATA: GameData = GameData {
    types: &[
        TypeData { name: "Normal" },
        TypeData { name: "Fire" },
        TypeData { name: "Grass" },
        TypeData { name: "Ghost" },
    ],
    #[rustfmt::skip]
    type_chart: &[
        // def: Nor Fir Gra Gho
        4, 4, 4, 0, // Normal
        4, 2, 8, 4, // Fire
        4, 2, 2, 4, // Grass
        0, 4, 4, 8, // Ghost
    ],
    species: &[
        SpeciesData {
            name: "Emberpup",
            types: &[FIRE],
            base: base(45, 60, 45, 70, 50, 70),
            ability: NO_ABILITY,
            catch_rate: 45,
            exp_yield: 60,
            growth: Growth::Medium,
            learnset: &[
                (1, TACKLE),
                (1, EMBER),
                (5, GROWL),
                (7, FLAME_WHEEL),
                (9, DOUBLE_HIT),
            ],
            sprite: 0,
            evolves: None,
        },
        SpeciesData {
            name: "Sproutle",
            types: &[GRASS],
            base: base(55, 50, 60, 55, 60, 40),
            ability: REGROW,
            catch_rate: 255,
            exp_yield: 55,
            growth: Growth::Medium,
            learnset: &[(1, TACKLE), (1, VINE), (4, SLEEP_DUST), (6, LEECH)],
            sprite: 1,
            evolves: Some(Evolution {
                level: 8,
                into: WISP,
            }),
        },
        SpeciesData {
            name: "Wisp",
            types: &[GHOST],
            base: base(40, 40, 40, 60, 60, 90),
            ability: STATIC,
            catch_rate: 3,
            exp_yield: 70,
            growth: Growth::Fast,
            learnset: &[(1, GROWL)],
            sprite: 2,
            evolves: None,
        },
    ],
    moves: &[
        mv("Tackle", NORMAL, Category::Physical, 40, 100, &[]),
        mv(
            "Ember",
            FIRE,
            Category::Special,
            40,
            100,
            &[MoveEffect::Status {
                status: Status::Burn,
                chance: 10,
            }],
        ),
        mv("Vine", GRASS, Category::Special, 45, 100, &[]),
        MoveData {
            target: MoveTarget::Foe,
            ..mv(
                "Growl",
                NORMAL,
                Category::Status,
                0,
                100,
                &[MoveEffect::StatChange {
                    stat: Stat::Atk,
                    stages: -1,
                    chance: 100,
                    on_user: false,
                }],
            )
        },
        mv(
            "Sleep Dust",
            GRASS,
            Category::Status,
            0,
            0,
            &[MoveEffect::Status {
                status: Status::Sleep,
                chance: 100,
            }],
        ),
        mv(
            "Flame Wheel",
            FIRE,
            Category::Physical,
            60,
            100,
            &[MoveEffect::PowerWhenLow { multiplier: 2 }],
        ),
        mv(
            "Double Hit",
            NORMAL,
            Category::Physical,
            20,
            100,
            &[MoveEffect::MultiHit { min: 2, max: 2 }],
        ),
        mv(
            "Leech",
            GRASS,
            Category::Special,
            50,
            100,
            &[MoveEffect::Drain { percent: 50 }],
        ),
    ],
    abilities: &[
        AbilityData {
            name: "None",
            description: "",
            effect: AbilityEffect::None,
        },
        AbilityData {
            name: "Static",
            description: "",
            effect: AbilityEffect::ContactStatus {
                status: Status::Paralysis,
                chance: 100,
            },
        },
        AbilityData {
            name: "Regrow",
            description: "",
            effect: AbilityEffect::EndOfTurnHeal { sixteenths: 1 },
        },
    ],
    items: &[
        ItemData {
            name: "Potion",
            description: "",
            effect: ItemEffect::HealHp(20),
            price: 200,
        },
        ItemData {
            name: "Orb",
            description: "",
            effect: ItemEffect::Capture { bonus: 10 },
            price: 200,
        },
        ItemData {
            name: "Master Orb",
            description: "",
            effect: ItemEffect::Capture {
                bonus: ItemEffect::ALWAYS_CATCHES,
            },
            price: 0,
        },
        ItemData {
            name: "Candy",
            description: "",
            effect: ItemEffect::LevelUp,
            price: 0,
        },
    ],
};

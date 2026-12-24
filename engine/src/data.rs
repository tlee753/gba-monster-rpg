//! The game database: types, species, moves, abilities and items.
//!
//! Content is authored as JSON in the `content` crate and compiled into `'static` tables of
//! these structs at build time, so nothing is parsed on the GBA.

use alloc::vec::Vec;

pub type TypeId = u8;
pub type SpeciesId = u16;
pub type MoveId = u16;
pub type AbilityId = u8;
pub type ItemId = u8;

/// Move id of the built-in fallback move used when every move is out of PP.
pub const STRUGGLE: MoveId = MoveId::MAX;

#[derive(Debug)]
pub struct GameData {
    pub types: &'static [TypeData],
    /// Damage multiplier in quarters, indexed `attacker_type * types.len() + defender_type`:
    /// 0 = no effect, 2 = half, 4 = normal, 8 = double.
    pub type_chart: &'static [u8],
    pub species: &'static [SpeciesData],
    pub moves: &'static [MoveData],
    pub abilities: &'static [AbilityData],
    pub items: &'static [ItemData],
}

impl GameData {
    pub fn species(&self, id: SpeciesId) -> &SpeciesData {
        &self.species[id as usize]
    }

    pub fn move_data(&self, id: MoveId) -> &MoveData {
        if id == STRUGGLE {
            &STRUGGLE_DATA
        } else {
            &self.moves[id as usize]
        }
    }

    pub fn ability(&self, id: AbilityId) -> &AbilityData {
        &self.abilities[id as usize]
    }

    pub fn item(&self, id: ItemId) -> &ItemData {
        &self.items[id as usize]
    }

    /// Effectiveness of `attack` against `defender_types`, in quarters (4 = normal).
    /// Two double-effective types give 16 (4x).
    pub fn effectiveness(&self, attack: Option<TypeId>, defender_types: &[TypeId]) -> u32 {
        let Some(attack) = attack else {
            return 4;
        };
        let n = self.types.len();
        defender_types.iter().fold(4, |acc, &def| {
            acc * self.type_chart[attack as usize * n + def as usize] as u32 / 4
        })
    }

    /// The dex's order: each species that doesn't evolve from another (in id order), followed
    /// straight away by everything it evolves into, stage by stage. Species are numbered by
    /// file order, so a new evolution can be appended without renumbering old saves.
    pub fn dex_order(&self) -> Vec<SpeciesId> {
        let n = self.species.len();
        let mut evolves_from = alloc::vec![false; n];
        for s in self.species.iter() {
            if let Some(e) = s.evolves {
                evolves_from[e.into as usize] = true;
            }
        }
        let mut order = Vec::with_capacity(n);
        for id in (0..n).filter(|&i| !evolves_from[i]) {
            let mut at = Some(id as SpeciesId);
            // A chain never revisits a species (content_test checks), but stop at n anyway.
            while let Some(s) = at.filter(|_| order.len() < n) {
                order.push(s);
                at = self.species(s).evolves.map(|e| e.into);
            }
        }
        order
    }

    /// Every move `species` or anything it evolved from learns by level, at any level, in
    /// learnset order (earlier stages first), each once. The move relearner offers these.
    pub fn line_moves(&self, species: SpeciesId) -> Vec<MoveId> {
        // The chain back to the base form, then walked forwards.
        let mut line = alloc::vec![species];
        while let Some(prev) = (0..self.species.len() as SpeciesId)
            .find(|&s| self.species(s).evolves.is_some_and(|e| e.into == line[0]))
            .filter(|p| !line.contains(p))
        {
            line.insert(0, prev);
        }
        let mut moves = Vec::new();
        for s in line {
            for &(_, m) in self.species(s).learnset {
                if !moves.contains(&m) {
                    moves.push(m);
                }
            }
        }
        moves
    }

    pub fn find_species(&self, name: &str) -> Option<SpeciesId> {
        self.species
            .iter()
            .position(|s| s.name == name)
            .map(|i| i as SpeciesId)
    }

    pub fn find_move(&self, name: &str) -> Option<MoveId> {
        self.moves
            .iter()
            .position(|m| m.name == name)
            .map(|i| i as MoveId)
    }

    pub fn find_item(&self, name: &str) -> Option<ItemId> {
        self.items
            .iter()
            .position(|m| m.name == name)
            .map(|i| i as ItemId)
    }
}

#[derive(Debug)]
pub struct TypeData {
    pub name: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseStats {
    pub hp: u8,
    pub atk: u8,
    pub def: u8,
    pub spa: u8,
    pub spd: u8,
    pub spe: u8,
}

/// How much experience each level needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Growth {
    /// 0.8 × level³
    Fast,
    /// level³
    Medium,
    /// 1.25 × level³
    Slow,
}

#[derive(Debug)]
pub struct SpeciesData {
    pub name: &'static str,
    /// One or two types.
    pub types: &'static [TypeId],
    pub base: BaseStats,
    pub ability: AbilityId,
    /// 1..=255; higher is easier to catch.
    pub catch_rate: u8,
    pub exp_yield: u16,
    pub growth: Growth,
    /// `(level, move)` pairs in level order.
    pub learnset: &'static [(u8, MoveId)],
    /// Index into the game's monster sprite table.
    pub sprite: u16,
    /// What this species evolves into, and from which level.
    pub evolves: Option<Evolution>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Evolution {
    pub level: u8,
    pub into: SpeciesId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Physical,
    Special,
    Status,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveTarget {
    Foe,
    User,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stat {
    Atk,
    Def,
    Spa,
    Spd,
    Spe,
    Accuracy,
}

impl Stat {
    pub const ALL: [Stat; 6] = [
        Stat::Atk,
        Stat::Def,
        Stat::Spa,
        Stat::Spd,
        Stat::Spe,
        Stat::Accuracy,
    ];

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    Burn,
    Paralysis,
    Poison,
    Sleep,
}

/// Something a move does besides plain damage. Add variants here to give moves new behaviour;
/// they are carried out in `battle::moves`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveEffect {
    /// Inflict a status on the target (or on the user for self-targeting moves).
    Status { status: Status, chance: u8 },
    /// Raise or lower a stat. `on_user` picks who it applies to.
    StatChange {
        stat: Stat,
        stages: i8,
        chance: u8,
        on_user: bool,
    },
    /// The target loses its turn if it hasn't moved yet.
    Flinch { chance: u8 },
    /// Heal the user by this percentage of the damage dealt.
    Drain { percent: u8 },
    /// The user takes this percentage of the damage dealt.
    Recoil { percent: u8 },
    /// Heal the user by this percentage of its max HP.
    Heal { percent: u8 },
    /// Hit between `min` and `max` times.
    MultiHit { min: u8, max: u8 },
    /// Critical hits are much more likely (1 in 8 instead of 1 in 24).
    HighCrit,
    /// Power is multiplied while the user is at half HP or less.
    PowerWhenLow { multiplier: u8 },
}

#[derive(Debug)]
pub struct MoveData {
    pub name: &'static str,
    /// `None` is typeless (always normal effectiveness, no same-type bonus).
    pub typ: Option<TypeId>,
    pub category: Category,
    pub power: u8,
    /// 1..=100, or 0 for "never misses".
    pub accuracy: u8,
    pub pp: u8,
    pub priority: i8,
    pub target: MoveTarget,
    /// Physical moves make contact (for abilities that react to contact) unless set false.
    pub contact: bool,
    pub effects: &'static [MoveEffect],
}

pub static STRUGGLE_DATA: MoveData = MoveData {
    name: "Struggle",
    typ: None,
    category: Category::Physical,
    power: 50,
    accuracy: 0,
    pp: 1,
    priority: 0,
    target: MoveTarget::Foe,
    contact: true,
    effects: &[MoveEffect::Recoil { percent: 25 }],
};

/// What an ability does. Add variants here and handle them in `battle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbilityEffect {
    None,
    /// Moves of `typ` get 1.5x power while the holder is at half HP or less.
    PinchBoost {
        typ: TypeId,
    },
    /// When hit by a contact move, may inflict `status` on the attacker.
    ContactStatus {
        status: Status,
        chance: u8,
    },
    /// Heals `sixteenths`/16 of max HP at the end of each turn.
    EndOfTurnHeal {
        sixteenths: u8,
    },
    /// Moves of `typ` have no effect on the holder.
    TypeImmunity {
        typ: TypeId,
    },
    /// The holder can't be given `status`.
    StatusImmunity {
        status: Status,
    },
}

#[derive(Debug)]
pub struct AbilityData {
    pub name: &'static str,
    pub description: &'static str,
    pub effect: AbilityEffect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemEffect {
    /// Restore up to this much HP to one party member.
    HealHp(u16),
    /// Cure any status of one party member.
    CureStatus,
    /// Throw at a wild monster to try to catch it. `bonus` is in tenths (10 = 1x);
    /// [`ItemEffect::ALWAYS_CATCHES`] never fails.
    Capture { bonus: u8 },
    /// Raise one party member by one level.
    LevelUp,
}

impl ItemEffect {
    /// A capture `bonus` that always succeeds.
    pub const ALWAYS_CATCHES: u8 = u8::MAX;
}

#[derive(Debug)]
pub struct ItemData {
    pub name: &'static str,
    pub description: &'static str,
    pub effect: ItemEffect,
    /// What a shop charges for one (0 if shops don't sell it).
    pub price: u32,
}

impl ItemData {
    /// The bag pocket the item is kept in.
    pub fn pocket(&self) -> Pocket {
        match self.effect {
            ItemEffect::Capture { .. } => Pocket::Orbs,
            _ => Pocket::Medicine,
        }
    }
}

/// The bag's pockets, in the order the bag shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pocket {
    Medicine,
    Orbs,
}

impl Pocket {
    pub const ALL: [Pocket; 2] = [Pocket::Medicine, Pocket::Orbs];

    pub fn name(self) -> &'static str {
        match self {
            Pocket::Medicine => "Medicine",
            Pocket::Orbs => "Orbs",
        }
    }
}

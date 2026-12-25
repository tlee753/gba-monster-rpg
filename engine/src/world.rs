//! Overworld rules: maps, collision, NPCs, warps, wild encounters and story flags.
//!
//! Positions are in map tiles (16x16 pixels on screen). Rendering lives in the game crate.

use crate::{
    data::{ItemId, SpeciesId},
    rng::Rng,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Facing {
    Up,
    #[default]
    Down,
    Left,
    Right,
}

impl Facing {
    pub fn delta(self) -> (i32, i32) {
        match self {
            Facing::Up => (0, -1),
            Facing::Down => (0, 1),
            Facing::Left => (-1, 0),
            Facing::Right => (1, 0),
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Facing::Up => Facing::Down,
            Facing::Down => Facing::Up,
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Collision {
    Walk,
    Block,
    /// Walkable; wild monsters may appear.
    Grass,
}

/// A story flag: a bit that stays set once set (trainer beaten, item collected...).
pub type FlagId = u16;

#[derive(Debug, Clone, Copy)]
pub struct TeamMember {
    pub species: SpeciesId,
    pub level: u8,
}

#[derive(Debug, Clone, Copy)]
pub enum NpcKind {
    Talk,
    /// Heals the party after talking.
    Healer,
    /// Battles once; `flag` is set when beaten.
    Trainer {
        name: &'static str,
        team: &'static [TeamMember],
        defeated_lines: &'static [&'static str],
        flag: FlagId,
        /// A gym leader's badge (an index into the game's badge names), given on winning.
        badge: Option<u8>,
        /// One of the League's Elites or its Champion: losing to any of them clears every
        /// League trainer's flag, so the challenge starts again.
        league: bool,
    },
    /// Gives `items` (each with a count): once if there is a `flag` (set when given), otherwise
    /// every time the player talks to them.
    GiveItem {
        items: &'static [(ItemId, u8)],
        after_lines: &'static [&'static str],
        flag: Option<FlagId>,
    },
    /// Sells `items` at their prices.
    Shop {
        items: &'static [ItemId],
    },
    /// A dev helper: marks every species seen and caught in the dex.
    CompleteDex,
    /// Teaches a party member any move it or its earlier forms learn by level
    /// ([`GameData::line_moves`](crate::data::GameData::line_moves)).
    MoveRelearner,
}

#[derive(Debug, Clone, Copy)]
pub struct NpcData {
    pub x: i32,
    pub y: i32,
    pub facing: Facing,
    /// Index into the game's character sprite table.
    pub sprite: u16,
    pub lines: &'static [&'static str],
    pub kind: NpcKind,
}

#[derive(Debug, Clone, Copy)]
pub struct SignData {
    pub x: i32,
    pub y: i32,
    pub lines: &'static [&'static str],
}

#[derive(Debug, Clone, Copy)]
pub struct WarpData {
    pub x: i32,
    pub y: i32,
    pub to_map: u16,
    pub to_x: i32,
    pub to_y: i32,
    /// Badges needed to pass.
    pub badges: u8,
    /// A story flag (a trainer on this map beaten) needed to pass.
    pub after: Option<FlagId>,
    /// Said when the warp is closed.
    pub locked_lines: &'static [&'static str],
}

impl WarpData {
    /// Whether a player with `badges` badges and these flags may pass.
    pub fn is_open(&self, badges: u32, flags: &Flags) -> bool {
        badges >= self.badges as u32 && self.after.is_none_or(|f| flags.get(f))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EncounterSlot {
    pub species: SpeciesId,
    pub min_level: u8,
    pub max_level: u8,
    pub weight: u16,
}

/// The scenery behind battles on a map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Backdrop {
    #[default]
    Grass,
    Mountain,
    Snow,
    Beach,
    Marsh,
    Desert,
    Canyon,
    Dusk,
    /// Inside a building: a bright clinic-white room.
    Indoor,
    /// Dark neon halls lit in one colour: gyms and the League.
    NeonOrange,
    NeonCyan,
    NeonViolet,
    NeonPink,
    NeonRed,
    NeonGold,
    NeonGreen,
    NeonBlue,
    NeonIce,
}

#[derive(Debug)]
pub struct MapData {
    pub name: &'static str,
    pub width: i32,
    pub height: i32,
    /// Metatile (graphics) index per tile, row by row.
    pub tiles: &'static [u16],
    /// Metatile drawn outside the map's edges.
    pub border_tile: u16,
    pub collision: &'static [Collision],
    pub npcs: &'static [NpcData],
    pub signs: &'static [SignData],
    pub warps: &'static [WarpData],
    /// Chance per step in grass, out of 256.
    pub encounter_rate: u8,
    pub encounters: &'static [EncounterSlot],
    pub backdrop: Backdrop,
    /// Entering this map clears every League trainer's flag, so the Elites and the Champion
    /// can be challenged again (the trophy room after the Champion).
    pub resets_league: bool,
    /// Where the player wakes up after losing a battle here: in front of the nearest healer.
    pub respawn: (u16, i32, i32),
    /// Where flying here lands: in front of the healer, or outside the door of the building
    /// the healer is in. `(-1, -1)` if neither is on this map.
    pub arrival: (i32, i32),
}

impl MapData {
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    pub fn tile(&self, x: i32, y: i32) -> u16 {
        if self.in_bounds(x, y) {
            self.tiles[(y * self.width + x) as usize]
        } else {
            self.border_tile
        }
    }

    pub fn collision(&self, x: i32, y: i32) -> Collision {
        if self.in_bounds(x, y) {
            self.collision[(y * self.width + x) as usize]
        } else {
            Collision::Block
        }
    }

    pub fn npc_at(&self, x: i32, y: i32) -> Option<usize> {
        self.npcs.iter().position(|n| n.x == x && n.y == y)
    }

    pub fn sign_at(&self, x: i32, y: i32) -> Option<&SignData> {
        self.signs.iter().find(|s| s.x == x && s.y == y)
    }

    pub fn warp_at(&self, x: i32, y: i32) -> Option<&WarpData> {
        self.warps.iter().find(|w| w.x == x && w.y == y)
    }

    pub fn can_walk(&self, x: i32, y: i32) -> bool {
        self.collision(x, y) != Collision::Block
            && self.npc_at(x, y).is_none()
            && self.sign_at(x, y).is_none()
    }

    /// Rolls for a wild encounter after stepping onto `(x, y)`.
    pub fn roll_encounter(&self, x: i32, y: i32, rng: &mut Rng) -> Option<(SpeciesId, u8)> {
        if self.collision(x, y) != Collision::Grass || self.encounters.is_empty() {
            return None;
        }
        if rng.below(256) >= self.encounter_rate as u32 {
            return None;
        }
        let total: u32 = self.encounters.iter().map(|s| s.weight as u32).sum();
        let mut roll = rng.below(total.max(1));
        for slot in self.encounters {
            if roll < slot.weight as u32 {
                let level = rng.range(
                    slot.min_level as u32,
                    slot.max_level.max(slot.min_level) as u32,
                );
                return Some((slot.species, level as u8));
            }
            roll -= slot.weight as u32;
        }
        None
    }
}

/// A set of species ids below 256: the dex's seen and caught lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpeciesSet(pub [u32; 8]);

impl SpeciesSet {
    pub fn contains(&self, species: SpeciesId) -> bool {
        species < 256 && self.0[(species / 32) as usize] & (1 << (species % 32)) != 0
    }

    pub fn insert(&mut self, species: SpeciesId) {
        if species < 256 {
            self.0[(species / 32) as usize] |= 1 << (species % 32);
        }
    }

    pub fn len(&self) -> u32 {
        self.0.iter().map(|w| w.count_ones()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// A set of maps, by id (at most 256): the places the player has been.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MapSet(pub [u32; 8]);

impl MapSet {
    pub fn contains(&self, map: u16) -> bool {
        map < 256 && self.0[(map / 32) as usize] & (1 << (map % 32)) != 0
    }

    pub fn insert(&mut self, map: u16) {
        if map < 256 {
            self.0[(map / 32) as usize] |= 1 << (map % 32);
        }
    }
}

/// Story flags, 256 of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Flags(pub [u32; 8]);

impl Flags {
    pub fn get(&self, flag: FlagId) -> bool {
        self.0[(flag / 32) as usize] & (1 << (flag % 32)) != 0
    }

    pub fn set(&mut self, flag: FlagId) {
        self.0[(flag / 32) as usize] |= 1 << (flag % 32);
    }

    pub fn clear(&mut self, flag: FlagId) {
        self.0[(flag / 32) as usize] &= !(1 << (flag % 32));
    }
}

/// The items the player carries: `(item, count)`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Bag(pub alloc::vec::Vec<(ItemId, u8)>);

impl Bag {
    pub fn count(&self, item: ItemId) -> u8 {
        self.0
            .iter()
            .find(|(i, _)| *i == item)
            .map_or(0, |(_, n)| *n)
    }

    pub fn add(&mut self, item: ItemId, count: u8) {
        match self.0.iter_mut().find(|(i, _)| *i == item) {
            Some((_, n)) => *n = n.saturating_add(count),
            None => self.0.push((item, count)),
        }
    }

    /// Removes one; false if there were none.
    pub fn take(&mut self, item: ItemId) -> bool {
        let Some(pos) = self.0.iter().position(|(i, n)| *i == item && *n > 0) else {
            return false;
        };
        self.0[pos].1 -= 1;
        if self.0[pos].1 == 0 {
            self.0.remove(pos);
        }
        true
    }
}

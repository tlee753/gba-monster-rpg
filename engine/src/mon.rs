//! A monster: level, experience, HP, status and moves.

use crate::data::{GameData, Growth, MoveId, SpeciesId, Status};

pub const MAX_LEVEL: u8 = 100;
pub const MAX_MOVES: usize = 4;
pub const PARTY_SIZE: usize = 6;
/// Longest nickname, in characters.
pub const NAME_LEN: usize = 10;

/// A nickname: up to [`NAME_LEN`] printable ASCII characters, stored inline so it is `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Name {
    len: u8,
    bytes: [u8; NAME_LEN],
}

impl Name {
    pub const EMPTY: Name = Name {
        len: 0,
        bytes: [0; NAME_LEN],
    };

    /// Keeps the printable ASCII characters of `s`, up to [`NAME_LEN`], trimming spaces at
    /// either end.
    pub fn new(s: &str) -> Self {
        let mut name = Self::EMPTY;
        for b in s.trim().bytes().filter(|b| (b' '..=b'~').contains(b)) {
            if name.len as usize == NAME_LEN {
                break;
            }
            name.bytes[name.len as usize] = b;
            name.len += 1;
        }
        name
    }

    pub fn as_str(&self) -> &str {
        // Only printable ASCII is ever stored.
        core::str::from_utf8(&self.bytes[..self.len as usize]).unwrap_or("")
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveSlot {
    pub id: MoveId,
    pub pp: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stats {
    pub hp: u16,
    pub atk: u16,
    pub def: u16,
    pub spa: u16,
    pub spd: u16,
    pub spe: u16,
}

/// Something that happened while gaining experience.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    LevelUp(u8),
    /// The species learns this move at the level just reached.
    NewMove(MoveId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mon {
    pub species: SpeciesId,
    /// Empty means the species name is used.
    pub nickname: Name,
    pub level: u8,
    pub exp: u32,
    pub hp: u16,
    pub status: Option<Status>,
    /// Turns of sleep left while asleep.
    pub sleep_turns: u8,
    pub moves: [Option<MoveSlot>; MAX_MOVES],
}

/// Total experience needed to reach `level`.
pub fn exp_for_level(growth: Growth, level: u8) -> u32 {
    let cube = (level as u32).pow(3);
    match growth {
        Growth::Fast => cube * 4 / 5,
        Growth::Medium => cube,
        Growth::Slow => cube * 5 / 4,
    }
}

impl Mon {
    /// A new monster at `level`, full HP, knowing the last four moves it learned by then.
    pub fn new(data: &GameData, species: SpeciesId, level: u8) -> Self {
        let sp = data.species(species);
        let mut moves = [None; MAX_MOVES];
        let known: alloc::vec::Vec<MoveId> = sp
            .learnset
            .iter()
            .filter(|(l, _)| *l <= level)
            .map(|(_, m)| *m)
            .collect();
        let start = known.len().saturating_sub(MAX_MOVES);
        for (slot, id) in moves.iter_mut().zip(&known[start..]) {
            *slot = Some(MoveSlot {
                id: *id,
                pp: data.move_data(*id).pp,
            });
        }
        let mut mon = Self {
            species,
            nickname: Name::EMPTY,
            level,
            exp: exp_for_level(sp.growth, level),
            hp: 0,
            status: None,
            sleep_turns: 0,
            moves,
        };
        mon.hp = mon.max_hp(data);
        mon
    }

    pub fn stats(&self, data: &GameData) -> Stats {
        let b = data.species(self.species).base;
        let level = self.level as u32;
        let stat = |base: u8| (2 * base as u32 * level / 100 + 5) as u16;
        Stats {
            hp: (2 * b.hp as u32 * level / 100 + level + 10) as u16,
            atk: stat(b.atk),
            def: stat(b.def),
            spa: stat(b.spa),
            spd: stat(b.spd),
            spe: stat(b.spe),
        }
    }

    pub fn max_hp(&self, data: &GameData) -> u16 {
        self.stats(data).hp
    }

    pub fn is_fainted(&self) -> bool {
        self.hp == 0
    }

    /// The nickname, or the species name if it has none.
    pub fn name<'a>(&'a self, data: &'a GameData) -> &'a str {
        if self.nickname.is_empty() {
            data.species(self.species).name
        } else {
            self.nickname.as_str()
        }
    }

    /// Swaps the moves in two slots (to reorder them; PP goes with each move).
    pub fn swap_moves(&mut self, a: usize, b: usize) {
        if a < MAX_MOVES && b < MAX_MOVES {
            self.moves.swap(a, b);
        }
    }

    /// Full HP and PP, no status.
    pub fn restore(&mut self, data: &GameData) {
        self.hp = self.max_hp(data);
        self.status = None;
        self.sleep_turns = 0;
        for slot in self.moves.iter_mut().flatten() {
            slot.pp = data.move_data(slot.id).pp;
        }
    }

    pub fn knows(&self, id: MoveId) -> bool {
        self.moves.iter().flatten().any(|m| m.id == id)
    }

    /// Puts `id` in the first empty slot; false if all four are taken.
    pub fn try_learn(&mut self, data: &GameData, id: MoveId) -> bool {
        match self.moves.iter_mut().find(|m| m.is_none()) {
            Some(slot) => {
                *slot = Some(MoveSlot {
                    id,
                    pp: data.move_data(id).pp,
                });
                true
            }
            None => false,
        }
    }

    /// Replaces the move in `slot` with `id`, returning the forgotten move.
    pub fn replace_move(&mut self, data: &GameData, slot: usize, id: MoveId) -> Option<MoveId> {
        let old = self.moves[slot].map(|m| m.id);
        self.moves[slot] = Some(MoveSlot {
            id,
            pp: data.move_data(id).pp,
        });
        old
    }

    /// Uses a healing item outside battle. Returns false, changing nothing, if it would not help.
    pub fn use_item(&mut self, data: &GameData, item: crate::data::ItemId) -> bool {
        use crate::data::ItemEffect;
        match data.item(item).effect {
            ItemEffect::HealHp(amount) => {
                let max = self.max_hp(data);
                if self.is_fainted() || self.hp >= max {
                    return false;
                }
                self.hp = (self.hp + amount).min(max);
                true
            }
            ItemEffect::CureStatus => {
                if self.status.is_none() {
                    return false;
                }
                self.status = None;
                self.sleep_turns = 0;
                true
            }
            ItemEffect::LevelUp => {
                if self.level >= MAX_LEVEL {
                    return false;
                }
                // Moves that don't fit are skipped: there is no prompt outside battle.
                for step in self.add_exp(data, self.exp_to_next_level(data)) {
                    if let Progress::NewMove(id) = step {
                        self.try_learn(data, id);
                    }
                }
                true
            }
            ItemEffect::Capture { .. } => false,
        }
    }

    /// The species this monster is ready to evolve into: its level has reached the evolution
    /// level. (Evolving is offered, so a monster can stay ready without evolving.)
    pub fn evolution(&self, data: &GameData) -> Option<SpeciesId> {
        data.species(self.species)
            .evolves
            .filter(|e| self.level >= e.level)
            .map(|e| e.into)
    }

    /// Turns this monster into `into`, keeping its level, moves, nickname and status. Gaining
    /// max HP also heals by the same amount, as a level-up does.
    pub fn evolve(&mut self, data: &GameData, into: SpeciesId) {
        let old_max = self.max_hp(data);
        self.species = into;
        let new_max = self.max_hp(data);
        if !self.is_fainted() {
            self.hp = (self.hp + new_max.saturating_sub(old_max)).min(new_max);
        }
        self.hp = self.hp.min(new_max);
        // The exp curve may differ: keep the level, starting it from the bottom.
        let growth = data.species(into).growth;
        self.exp = self.exp.max(exp_for_level(growth, self.level));
        if self.level < MAX_LEVEL {
            self.exp = self.exp.min(exp_for_level(growth, self.level + 1) - 1);
        }
    }

    /// Experience still needed for the next level, or 0 at the level cap.
    pub fn exp_to_next_level(&self, data: &GameData) -> u32 {
        if self.level >= MAX_LEVEL {
            return 0;
        }
        let growth = data.species(self.species).growth;
        exp_for_level(growth, self.level + 1).saturating_sub(self.exp)
    }

    /// Adds experience. Returns what happened, in order: each level reached, followed by the
    /// moves the species learns at that level (not yet learned; see [`Mon::try_learn`]).
    pub fn add_exp(&mut self, data: &GameData, amount: u32) -> alloc::vec::Vec<Progress> {
        let growth = data.species(self.species).growth;
        let mut progress = alloc::vec::Vec::new();
        self.exp = self.exp.saturating_add(amount);
        while self.level < MAX_LEVEL && self.exp >= exp_for_level(growth, self.level + 1) {
            let old_max = self.max_hp(data);
            self.level += 1;
            // Gaining max HP also heals by the same amount, so a level-up never hurts.
            let new_max = self.max_hp(data);
            if !self.is_fainted() {
                self.hp += new_max - old_max;
            }
            progress.push(Progress::LevelUp(self.level));
            for &(level, id) in data.species(self.species).learnset {
                if level == self.level && !self.knows(id) {
                    progress.push(Progress::NewMove(id));
                }
            }
        }
        progress
    }
}

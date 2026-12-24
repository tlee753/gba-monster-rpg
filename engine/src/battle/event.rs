//! What happened during a battle, in order, for the UI to show.
//!
//! Events carry everything needed to display them (species, HP after the change...), so a UI
//! can play them back one at a time without looking at the battle's current state.

use crate::{
    data::{AbilityId, GameData, ItemId, MoveId, SpeciesId, Stat, Status},
    mon::{Mon, Name},
};

/// 0 is the player's side, 1 the opponent's.
pub type SideId = usize;
pub const PLAYER: SideId = 0;
pub const OPPONENT: SideId = 1;

/// Which monster an event is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Who {
    pub side: SideId,
    pub species: SpeciesId,
    /// The monster's nickname; empty if it has none.
    pub nickname: Name,
}

impl Who {
    pub fn of(side: SideId, mon: &Mon) -> Self {
        Self {
            side,
            species: mon.species,
            nickname: mon.nickname,
        }
    }

    /// The nickname, or the species name.
    pub fn name<'a>(&'a self, data: &'a GameData) -> &'a str {
        if self.nickname.is_empty() {
            data.species(self.species).name
        } else {
            self.nickname.as_str()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Won,
    Lost,
    /// The player ran away.
    Escaped,
    /// The wild monster was caught; it is in [`super::Battle::caught`].
    Caught,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleEvent {
    /// A wild monster appeared.
    WildAppeared {
        who: Who,
        level: u8,
        hp: u16,
        max_hp: u16,
    },
    /// A monster was sent into battle (by the player or a trainer).
    SentOut {
        who: Who,
        party_index: usize,
        level: u8,
        /// Total experience, for the player's exp bar.
        exp: u32,
        hp: u16,
        max_hp: u16,
        status: Option<Status>,
    },
    Withdrew {
        who: Who,
    },
    MoveUsed {
        who: Who,
        move_id: MoveId,
    },
    Missed {
        who: Who,
    },
    NoEffect {
        target: Who,
    },
    /// `doubly`: both of the target's types are weak to the move (4x).
    SuperEffective {
        doubly: bool,
    },
    /// `doubly`: both of the target's types resist the move (1/4x).
    NotVeryEffective {
        doubly: bool,
    },
    CriticalHit,
    HitCount(u8),
    /// HP went down to `hp`.
    Damaged {
        who: Who,
        hp: u16,
        max_hp: u16,
    },
    /// HP went down from recoil, a status or similar.
    HurtBy {
        who: Who,
        cause: Cause,
        hp: u16,
        max_hp: u16,
    },
    Healed {
        who: Who,
        hp: u16,
        max_hp: u16,
    },
    StatusInflicted {
        who: Who,
        status: Status,
    },
    StatusCured {
        who: Who,
        status: Status,
    },
    /// The monster couldn't act this turn.
    CantMove {
        who: Who,
        reason: CantMove,
    },
    WokeUp {
        who: Who,
    },
    /// `change` is the requested change; `blocked` means the stat was already at its limit.
    StatChanged {
        who: Who,
        stat: Stat,
        change: i8,
        blocked: bool,
    },
    AbilityActivated {
        who: Who,
        ability: AbilityId,
    },
    Fainted {
        who: Who,
    },
    ExpGained {
        who: Who,
        amount: u32,
    },
    LevelUp {
        who: Who,
        level: u8,
        max_hp: u16,
        hp: u16,
    },
    LearnedMove {
        who: Who,
        move_id: MoveId,
    },
    ForgotMove {
        who: Who,
        forgot: MoveId,
        learned: MoveId,
    },
    DidNotLearn {
        who: Who,
        move_id: MoveId,
    },
    ItemUsed {
        item: ItemId,
    },
    /// The chance, in percent, that a capture attempt succeeds (shown once per throw).
    CaptureChance {
        percent: u8,
    },
    /// A capture attempt shook this many times (0..=3).
    CaptureShakes(u8),
    Caught {
        who: Who,
    },
    BrokeFree {
        who: Who,
    },
    RanAway,
    CouldNotEscape,
    Ended(Outcome),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    Recoil,
    Status(Status),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CantMove {
    Asleep,
    Paralyzed,
    Flinched,
}

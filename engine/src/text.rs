//! English text for battle events. Replace or translate as you like.

use alloc::{format, string::String};

use crate::{
    battle::{BattleEvent, CantMove, Cause, Outcome, PLAYER, Who},
    data::{GameData, MoveData, MoveEffect, MoveTarget, Stat, Status},
};

fn name(data: &GameData, who: Who) -> String {
    if who.side == PLAYER {
        String::from(who.name(data))
    } else {
        format!("Foe {}", who.name(data))
    }
}

pub fn status_name(status: Status) -> &'static str {
    match status {
        Status::Burn => "burned",
        Status::Paralysis => "paralyzed",
        Status::Poison => "poisoned",
        Status::Sleep => "asleep",
    }
}

/// Three-letter label for status badges.
pub fn status_label(status: Status) -> &'static str {
    match status {
        Status::Burn => "BRN",
        Status::Paralysis => "PAR",
        Status::Poison => "PSN",
        Status::Sleep => "SLP",
    }
}

pub fn stat_name(stat: Stat) -> &'static str {
    match stat {
        Stat::Atk => "Attack",
        Stat::Def => "Defense",
        Stat::Spa => "Sp. Atk",
        Stat::Spd => "Sp. Def",
        Stat::Spe => "Speed",
        Stat::Accuracy => "accuracy",
    }
}

/// What a move does besides its damage, in a sentence or two short enough for a line or
/// two of the screen, e.g. "30% chance to burn. Usually goes first."
pub fn move_effects(m: &MoveData) -> String {
    let mut out: alloc::vec::Vec<String> = alloc::vec::Vec::new();
    let odds = |chance: u8| {
        if chance >= 100 || chance == 0 {
            String::new()
        } else {
            format!("{chance}%: ")
        }
    };
    for e in m.effects {
        out.push(match *e {
            MoveEffect::Status { status, chance } => {
                let verb = match status {
                    Status::Burn => "burns",
                    Status::Paralysis => "paralyzes",
                    Status::Poison => "poisons",
                    Status::Sleep => "puts to sleep",
                };
                let who = if m.target == MoveTarget::User {
                    "the user"
                } else {
                    "the foe"
                };
                format!("{}{verb} {who}", odds(chance))
            }
            MoveEffect::StatChange {
                stat,
                stages,
                chance,
                on_user,
            } => {
                let verb = if stages > 0 { "raises" } else { "lowers" };
                let how = if stages.abs() >= 2 { " sharply" } else { "" };
                let who = if on_user { "user" } else { "foe" };
                format!("{}{verb} {who}'s {}{how}", odds(chance), stat_name(stat))
            }
            MoveEffect::Flinch { chance } => format!("{}makes the foe flinch", odds(chance)),
            MoveEffect::Drain { percent } => format!("heals {percent}% of damage dealt"),
            MoveEffect::Recoil { percent } => format!("{percent}% recoil damage"),
            MoveEffect::Heal { percent } => format!("heals {percent}% of max HP"),
            MoveEffect::MultiHit { min, max } => format!("hits {min}-{max} times"),
            MoveEffect::HighCrit => String::from("often lands critical hits"),
            MoveEffect::PowerWhenLow { multiplier } => {
                format!("{multiplier}x power at half HP or less")
            }
        });
    }
    if m.priority > 0 {
        out.push(String::from("usually goes first"));
    } else if m.priority < 0 {
        out.push(String::from("usually goes last"));
    }
    if out.is_empty() {
        return String::from("No added effect.");
    }
    let mut s = String::new();
    for part in out {
        let mut chars = part.chars();
        if let Some(c) = chars.next() {
            s.extend(c.to_uppercase());
            s.push_str(chars.as_str());
        }
        s.push_str(". ");
    }
    String::from(s.trim_end())
}

/// The message for an event, or `None` for events that only update the screen.
pub fn describe(data: &GameData, event: &BattleEvent) -> Option<String> {
    use BattleEvent as E;
    Some(match *event {
        E::WildAppeared { who, level, .. } => {
            format!(
                "A wild {} appeared! (Lv. {level})",
                data.species(who.species).name
            )
        }
        E::SentOut { who, .. } if who.side == PLAYER => format!("Go, {}!", who.name(data)),
        E::SentOut { who, .. } => format!("Foe sent out {}!", who.name(data)),
        E::Withdrew { who } => format!("{}, come back!", who.name(data)),
        E::MoveUsed { who, move_id } => {
            format!("{} used {}!", name(data, who), data.move_data(move_id).name)
        }
        E::Missed { who } => format!("{}'s attack missed!", name(data, who)),
        E::NoEffect { target } => format!("It had no effect on {}...", name(data, target)),
        E::SuperEffective { .. } => String::from("It's super effective!"),
        E::NotVeryEffective { .. } => String::from("It's not very effective..."),
        E::CriticalHit => String::from("A critical hit!"),
        E::HitCount(n) => format!("Hit {n} time(s)!"),
        E::Damaged { .. } => return None,
        E::HurtBy { who, cause, .. } => match cause {
            Cause::Recoil => format!("{} is hit with recoil!", name(data, who)),
            Cause::Status(Status::Burn) => format!("{} is hurt by its burn!", name(data, who)),
            Cause::Status(_) => format!("{} is hurt by poison!", name(data, who)),
        },
        E::Healed { who, .. } => format!("{} regained health!", name(data, who)),
        E::StatusInflicted { who, status } => {
            format!("{} is {}!", name(data, who), status_name(status))
        }
        E::StatusCured { who, status } => {
            format!("{} is no longer {}.", name(data, who), status_name(status))
        }
        E::CantMove { who, reason } => match reason {
            CantMove::Asleep => format!("{} is fast asleep.", name(data, who)),
            CantMove::Paralyzed => format!("{} is paralyzed! It can't move!", name(data, who)),
            CantMove::Flinched => format!("{} flinched!", name(data, who)),
        },
        E::WokeUp { who } => format!("{} woke up!", name(data, who)),
        E::StatChanged {
            who,
            stat,
            change,
            blocked,
        } => {
            let verb = match (blocked, change) {
                (true, c) if c > 0 => "won't go any higher",
                (true, _) => "won't go any lower",
                (false, 1) => "rose",
                (false, c) if c > 1 => "rose sharply",
                (false, -1) => "fell",
                (false, _) => "fell harshly",
            };
            format!("{}'s {} {verb}!", name(data, who), stat_name(stat))
        }
        E::AbilityActivated { who, ability } => {
            format!("[{}'s {}]", name(data, who), data.ability(ability).name)
        }
        E::Fainted { who } => format!("{} fainted!", name(data, who)),
        E::ExpGained { who, amount } => {
            format!("{} gained {amount} Exp. Points!", name(data, who))
        }
        E::LevelUp { who, level, .. } => format!("{} grew to Lv. {level}!", name(data, who)),
        E::LearnedMove { who, move_id } => {
            format!(
                "{} learned {}!",
                name(data, who),
                data.move_data(move_id).name
            )
        }
        E::ForgotMove {
            who,
            forgot,
            learned,
        } => format!(
            "{} forgot {} and learned {}!",
            name(data, who),
            data.move_data(forgot).name,
            data.move_data(learned).name
        ),
        E::DidNotLearn { who, move_id } => format!(
            "{} did not learn {}.",
            name(data, who),
            data.move_data(move_id).name
        ),
        E::ItemUsed { item } => format!("You used {}!", data.item(item).name),
        E::CaptureChance { percent } => format!("Catch chance: {percent}%"),
        E::CaptureShakes(_) => return None,
        E::Caught { who } => format!("Gotcha! {} was caught!", data.species(who.species).name),
        E::BrokeFree { who } => {
            format!("Oh no! {} broke free!", data.species(who.species).name)
        }
        E::RanAway => String::from("Got away safely!"),
        E::CouldNotEscape => String::from("Couldn't get away!"),
        E::Ended(Outcome::Won) => String::from("You won the battle!"),
        E::Ended(Outcome::Lost) => String::from("You have no monsters left that can fight!"),
        E::Ended(Outcome::Escaped | Outcome::Caught) => return None,
    })
}

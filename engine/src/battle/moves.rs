//! Using a move: accuracy, damage, and every [`MoveEffect`].

use super::{Battle, BattleEvent, CantMove, Cause, SideId, Who, stage_scaled};
use crate::data::{
    AbilityEffect, Category, MoveData, MoveEffect, MoveId, MoveTarget, STRUGGLE, STRUGGLE_DATA,
    Stat, Status,
};

fn other(side: SideId) -> SideId {
    1 - side
}

/// `slot` is the move slot (to spend PP), or `usize::MAX` for Struggle.
pub(super) fn use_move(b: &mut Battle, side: SideId, slot: usize, id: MoveId) {
    let who = b.who(side);
    if !can_act(b, side, who) {
        return;
    }
    if id != STRUGGLE
        && let Some(Some(m)) = b.sides[side].active_mut().moves.get_mut(slot)
    {
        m.pp = m.pp.saturating_sub(1);
    }
    b.events
        .push_back(BattleEvent::MoveUsed { who, move_id: id });

    let data = b.data;
    let mv = data.move_data(id);
    let target_side = match mv.target {
        MoveTarget::Foe => other(side),
        MoveTarget::User => side,
    };

    if mv.target == MoveTarget::Foe && mv.accuracy > 0 {
        let accuracy = stage_scaled_accuracy(
            mv.accuracy as u32,
            b.sides[side].stages[Stat::Accuracy.index()],
        );
        if b.rng.below(100) >= accuracy {
            b.events.push_back(BattleEvent::Missed { who });
            return;
        }
    }

    if mv.category == Category::Status {
        for effect in mv.effects {
            apply_secondary(b, side, target_side, *effect, true);
        }
        return;
    }
    deal_damage(b, side, target_side, mv);
}

/// Sleep, paralysis and flinching can stop a monster from acting.
fn can_act(b: &mut Battle, side: SideId, who: Who) -> bool {
    if b.sides[side].flinched {
        b.events.push_back(BattleEvent::CantMove {
            who,
            reason: CantMove::Flinched,
        });
        return false;
    }
    let mon = b.sides[side].active_mut();
    match mon.status {
        Some(Status::Sleep) => {
            if mon.sleep_turns > 0 {
                mon.sleep_turns -= 1;
                b.events.push_back(BattleEvent::CantMove {
                    who,
                    reason: CantMove::Asleep,
                });
                return false;
            }
            mon.status = None;
            b.events.push_back(BattleEvent::WokeUp { who });
        }
        Some(Status::Paralysis) if b.rng.below(4) == 0 => {
            b.events.push_back(BattleEvent::CantMove {
                who,
                reason: CantMove::Paralyzed,
            });
            return false;
        }
        _ => {}
    }
    true
}

fn stage_scaled_accuracy(accuracy: u32, stage: i8) -> u32 {
    if stage >= 0 {
        accuracy * (3 + stage as u32) / 3
    } else {
        accuracy * 3 / (3 + (-stage) as u32)
    }
}

fn deal_damage(b: &mut Battle, side: SideId, target_side: SideId, mv: &MoveData) {
    let data = b.data;
    let attacker = b.sides[side].active_mon().clone();
    let defender = b.sides[target_side].active_mon().clone();
    let target = b.who(target_side);
    let atk_species = data.species(attacker.species);
    let def_species = data.species(defender.species);

    // Type immunity from an ability.
    if let (AbilityEffect::TypeImmunity { typ }, Some(move_type)) =
        (data.ability(def_species.ability).effect, mv.typ)
        && typ == move_type
    {
        b.events.push_back(BattleEvent::AbilityActivated {
            who: target,
            ability: def_species.ability,
        });
        b.events.push_back(BattleEvent::NoEffect { target });
        return;
    }
    let effectiveness = data.effectiveness(mv.typ, def_species.types);
    if effectiveness == 0 {
        b.events.push_back(BattleEvent::NoEffect { target });
        return;
    }

    let mut power = mv.power as u32;
    let max_hp = attacker.max_hp(data);
    let low_hp = attacker.hp * 2 <= max_hp;
    for effect in mv.effects {
        if let MoveEffect::PowerWhenLow { multiplier } = effect
            && low_hp
        {
            power *= *multiplier as u32;
        }
    }
    if let (AbilityEffect::PinchBoost { typ }, Some(move_type)) =
        (data.ability(atk_species.ability).effect, mv.typ)
        && typ == move_type
        && low_hp
    {
        power = power * 3 / 2;
    }

    let hits = mv
        .effects
        .iter()
        .find_map(|e| match e {
            MoveEffect::MultiHit { min, max } => Some(b.rng.range(*min as u32, *max as u32)),
            _ => None,
        })
        .unwrap_or(1);
    let crit_odds = if mv.effects.contains(&MoveEffect::HighCrit) {
        8
    } else {
        24
    };

    let mut total = 0u32;
    let mut landed = 0u8;
    for _ in 0..hits {
        if b.sides[target_side].active_mon().is_fainted() {
            break;
        }
        let crit = b.rng.below(crit_odds) == 0;
        let damage = calc_damage(b, side, target_side, mv, power, effectiveness, crit);
        if crit {
            b.events.push_back(BattleEvent::CriticalHit);
        }
        let def = b.sides[target_side].active_mut();
        let dealt = damage.min(def.hp as u32);
        def.hp -= dealt as u16;
        let (hp, def_max) = (def.hp, def.max_hp(data));
        total += dealt;
        landed += 1;
        b.events.push_back(BattleEvent::Damaged {
            who: target,
            hp,
            max_hp: def_max,
        });
    }
    if effectiveness > 4 {
        b.events.push_back(BattleEvent::SuperEffective {
            doubly: effectiveness >= 16,
        });
    } else if effectiveness < 4 {
        b.events.push_back(BattleEvent::NotVeryEffective {
            doubly: effectiveness <= 1,
        });
    }
    if hits > 1 {
        b.events.push_back(BattleEvent::HitCount(landed));
    }
    let target_fainted = b.sides[target_side].active_mon().is_fainted();
    if target_fainted {
        b.events.push_back(BattleEvent::Fainted { who: target });
    }

    // Effects on the user that depend on the damage dealt.
    let user = b.who(side);
    for effect in mv.effects {
        match *effect {
            MoveEffect::Drain { percent } if total > 0 => {
                let m = b.sides[side].active_mut();
                let max = m.max_hp(data);
                if m.hp < max {
                    m.hp = (m.hp as u32 + (total * percent as u32 / 100).max(1)).min(max as u32)
                        as u16;
                    let hp = m.hp;
                    b.events.push_back(BattleEvent::Healed {
                        who: user,
                        hp,
                        max_hp: max,
                    });
                }
            }
            MoveEffect::Recoil { percent } if total > 0 => {
                let m = b.sides[side].active_mut();
                let max = m.max_hp(data);
                // Struggle's recoil is a share of max HP; other recoil is a share of damage.
                let base = if core::ptr::eq(mv, &STRUGGLE_DATA) {
                    max as u32
                } else {
                    total
                };
                let recoil = (base * percent as u32 / 100).max(1) as u16;
                m.hp = m.hp.saturating_sub(recoil);
                let hp = m.hp;
                b.events.push_back(BattleEvent::HurtBy {
                    who: user,
                    cause: Cause::Recoil,
                    hp,
                    max_hp: max,
                });
                if hp == 0 {
                    b.events.push_back(BattleEvent::Fainted { who: user });
                }
            }
            _ => {}
        }
    }

    // Contact abilities on the defender (e.g. may paralyze the attacker).
    if mv.contact
        && mv.category == Category::Physical
        && !b.sides[side].active_mon().is_fainted()
        && let AbilityEffect::ContactStatus { status, chance } =
            data.ability(def_species.ability).effect
        && b.rng.chance(chance)
        && b.sides[side].active_mon().status.is_none()
    {
        b.events.push_back(BattleEvent::AbilityActivated {
            who: target,
            ability: def_species.ability,
        });
        inflict_status(b, side, status);
    }

    // Secondary effects need the target to still be standing.
    if !target_fainted {
        for effect in mv.effects {
            apply_secondary(b, side, target_side, *effect, false);
        }
    }
}

fn calc_damage(
    b: &mut Battle,
    side: SideId,
    target_side: SideId,
    mv: &MoveData,
    power: u32,
    effectiveness: u32,
    crit: bool,
) -> u32 {
    let data = b.data;
    let attacker = b.sides[side].active_mon();
    let defender = b.sides[target_side].active_mon();
    let a_stats = attacker.stats(data);
    let d_stats = defender.stats(data);
    let (a_stat, a_stage, d_stat, d_stage) = match mv.category {
        Category::Physical => (a_stats.atk, Stat::Atk, d_stats.def, Stat::Def),
        _ => (a_stats.spa, Stat::Spa, d_stats.spd, Stat::Spd),
    };
    let mut a_stage = b.sides[side].stages[a_stage.index()];
    let mut d_stage = b.sides[target_side].stages[d_stage.index()];
    // Critical hits ignore the attacker's drops and the defender's boosts.
    if crit {
        a_stage = a_stage.max(0);
        d_stage = d_stage.min(0);
    }
    let attack = stage_scaled(a_stat as u32, a_stage).max(1);
    let defense = stage_scaled(d_stat as u32, d_stage).max(1);
    let level = attacker.level as u32;

    let mut damage = (2 * level / 5 + 2) * power * attack / defense / 50 + 2;
    if mv.category == Category::Physical && attacker.status == Some(Status::Burn) {
        damage /= 2;
    }
    if crit {
        damage = damage * 3 / 2;
    }
    damage = damage * b.rng.range(85, 100) / 100;
    if let Some(t) = mv.typ
        && data.species(attacker.species).types.contains(&t)
    {
        damage = damage * 3 / 2;
    }
    damage = damage * effectiveness / 4;
    damage.max(1)
}

/// Applies a move effect that isn't about damage. `certain` is true for status moves, whose
/// effects are the point of the move (failure is reported).
fn apply_secondary(
    b: &mut Battle,
    side: SideId,
    target_side: SideId,
    effect: MoveEffect,
    certain: bool,
) {
    let data = b.data;
    match effect {
        MoveEffect::Status { status, chance } => {
            if b.rng.chance(chance) {
                let applied = inflict_status(b, target_side, status);
                if !applied && certain {
                    b.events.push_back(BattleEvent::NoEffect {
                        target: b.who(target_side),
                    });
                }
            }
        }
        MoveEffect::StatChange {
            stat,
            stages,
            chance,
            on_user,
        } => {
            if b.rng.chance(chance) {
                let whose = if on_user { side } else { target_side };
                change_stat(b, whose, stat, stages);
            }
        }
        MoveEffect::Flinch { chance } => {
            if b.rng.chance(chance) {
                b.sides[target_side].flinched = true;
            }
        }
        MoveEffect::Heal { percent } => {
            let who = b.who(side);
            let m = b.sides[side].active_mut();
            let max = m.max_hp(data);
            if m.hp >= max {
                b.events.push_back(BattleEvent::NoEffect { target: who });
            } else {
                m.hp = (m.hp as u32 + max as u32 * percent as u32 / 100).min(max as u32) as u16;
                let hp = m.hp;
                b.events.push_back(BattleEvent::Healed {
                    who,
                    hp,
                    max_hp: max,
                });
            }
        }
        MoveEffect::Drain { .. }
        | MoveEffect::Recoil { .. }
        | MoveEffect::MultiHit { .. }
        | MoveEffect::HighCrit
        | MoveEffect::PowerWhenLow { .. } => {}
    }
}

/// Returns whether the status took hold.
pub(super) fn inflict_status(b: &mut Battle, side: SideId, status: Status) -> bool {
    let data = b.data;
    let who = b.who(side);
    let mon = b.sides[side].active_mon();
    if mon.is_fainted() || mon.status.is_some() {
        return false;
    }
    let ability = data.species(mon.species).ability;
    if let AbilityEffect::StatusImmunity { status: immune } = data.ability(ability).effect
        && immune == status
    {
        b.events
            .push_back(BattleEvent::AbilityActivated { who, ability });
        return false;
    }
    let sleep_turns = if status == Status::Sleep {
        b.rng.range(1, 3) as u8
    } else {
        0
    };
    let mon = b.sides[side].active_mut();
    mon.status = Some(status);
    mon.sleep_turns = sleep_turns;
    b.events
        .push_back(BattleEvent::StatusInflicted { who, status });
    true
}

fn change_stat(b: &mut Battle, side: SideId, stat: Stat, change: i8) {
    let who = b.who(side);
    let current = b.sides[side].stages[stat.index()];
    let next = (current + change).clamp(-6, 6);
    b.sides[side].stages[stat.index()] = next;
    b.events.push_back(BattleEvent::StatChanged {
        who,
        stat,
        change,
        blocked: next == current,
    });
}

//! Single battles: one monster active per side.
//!
//! The UI drives a battle by asking [`Battle::request`] what the player must decide, answering
//! with [`Battle::act`], [`Battle::switch_to`] or [`Battle::learn`], and playing back
//! [`Battle::take_events`] after each call.

mod ai;
pub mod event;
mod moves;

#[cfg(test)]
mod tests;

use alloc::{collections::VecDeque, vec::Vec};

pub use event::{BattleEvent, CantMove, Cause, OPPONENT, Outcome, PLAYER, SideId, Who};

use crate::{
    data::{AbilityEffect, GameData, ItemEffect, ItemId, MoveId, STRUGGLE, Stat, Status},
    mon::{Mon, Progress},
    rng::Rng,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleKind {
    Wild,
    Trainer,
}

/// What the player must decide next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    /// Choose a move, switch, item or run ([`Battle::act`]).
    Action,
    /// The active monster fainted: choose a replacement ([`Battle::switch_to`]).
    Switch,
    /// Party member `party_index` can learn `move_id` but knows four moves ([`Battle::learn`]).
    LearnMove {
        party_index: usize,
        move_id: MoveId,
    },
    Ended(Outcome),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Use the move in this slot.
    Move(usize),
    /// Use Struggle (only allowed when no move has PP).
    Struggle,
    Switch(usize),
    /// Use an item. Healing items apply to party member `target`; capture items ignore it.
    Item {
        item: ItemId,
        target: usize,
    },
    Run,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearnChoice {
    /// Forget the move in this slot to learn the new one.
    Forget(usize),
    Skip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleError {
    WrongRequest,
    NoSuchMove,
    NoPp,
    StruggleNotAllowed,
    CantSwitchTo,
    CantRunFromTrainer,
    CantCatchTrainerMon,
    ItemHasNoEffect,
}

/// One side of the field.
#[derive(Debug, Clone)]
pub struct Side {
    pub party: Vec<Mon>,
    pub active: usize,
    /// Stat stages, -6..=6, indexed by [`Stat::index`]. Reset on switching out.
    pub stages: [i8; 6],
    pub(crate) flinched: bool,
}

impl Side {
    fn new(party: Vec<Mon>) -> Self {
        let active = party.iter().position(|m| !m.is_fainted()).unwrap_or(0);
        Self {
            party,
            active,
            stages: [0; 6],
            flinched: false,
        }
    }

    pub fn active_mon(&self) -> &Mon {
        &self.party[self.active]
    }

    fn active_mut(&mut self) -> &mut Mon {
        &mut self.party[self.active]
    }

    fn can_fight(&self) -> bool {
        self.party.iter().any(|m| !m.is_fainted())
    }
}

pub struct Battle<'d> {
    pub(crate) data: &'d GameData,
    pub kind: BattleKind,
    pub sides: [Side; 2],
    pub(crate) rng: Rng,
    events: VecDeque<BattleEvent>,
    pending_learn: VecDeque<(usize, MoveId)>,
    needs_switch: bool,
    /// Experience for the current foe's faint has been given out.
    foe_faint_handled: bool,
    outcome: Option<Outcome>,
    run_attempts: u32,
    /// The wild monster, once caught.
    pub caught: Option<Mon>,
    /// Party members that have been in battle against the current foe (they share its exp).
    participants: Vec<bool>,
}

impl<'d> Battle<'d> {
    /// Starts a battle. `opponent` is the wild monster (one member) or the trainer's team.
    pub fn new(
        data: &'d GameData,
        kind: BattleKind,
        player_party: Vec<Mon>,
        opponent: Vec<Mon>,
        seed: u32,
    ) -> Self {
        let participants = alloc::vec![false; player_party.len()];
        let mut battle = Self {
            data,
            kind,
            sides: [Side::new(player_party), Side::new(opponent)],
            rng: Rng::new(seed),
            events: VecDeque::new(),
            pending_learn: VecDeque::new(),
            needs_switch: false,
            foe_faint_handled: false,
            outcome: None,
            run_attempts: 0,
            caught: None,
            participants,
        };
        let foe = battle.sides[OPPONENT].active_mon().clone();
        let foe_max = foe.max_hp(data);
        match kind {
            BattleKind::Wild => battle.events.push_back(BattleEvent::WildAppeared {
                who: battle.who(OPPONENT),
                level: foe.level,
                hp: foe.hp,
                max_hp: foe_max,
            }),
            BattleKind::Trainer => battle.push_sent_out(OPPONENT),
        }
        battle.push_sent_out(PLAYER);
        battle.mark_participant();
        battle
    }

    pub fn data(&self) -> &'d GameData {
        self.data
    }

    /// The player's party as it is now (HP, PP, exp and moves reflect the battle so far).
    pub fn player_party(&self) -> &[Mon] {
        &self.sides[PLAYER].party
    }

    /// Ends the battle and hands back the player's party.
    pub fn into_player_party(self) -> Vec<Mon> {
        let [player, _] = self.sides;
        player.party
    }

    pub fn take_events(&mut self) -> Vec<BattleEvent> {
        self.events.drain(..).collect()
    }

    pub fn request(&self) -> Request {
        if let Some(&(party_index, move_id)) = self.pending_learn.front() {
            return Request::LearnMove {
                party_index,
                move_id,
            };
        }
        if let Some(outcome) = self.outcome {
            return Request::Ended(outcome);
        }
        if self.needs_switch {
            return Request::Switch;
        }
        Request::Action
    }

    /// True when every move of the active monster is out of PP, so it can only Struggle.
    pub fn must_struggle(&self) -> bool {
        let mon = self.sides[PLAYER].active_mon();
        mon.moves.iter().flatten().all(|m| m.pp == 0)
    }

    pub fn act(&mut self, action: Action) -> Result<(), BattleError> {
        if self.request() != Request::Action {
            return Err(BattleError::WrongRequest);
        }
        self.validate(action)?;
        self.resolve_turn(action);
        Ok(())
    }

    /// Sends in a replacement after the active monster fainted.
    pub fn switch_to(&mut self, party_index: usize) -> Result<(), BattleError> {
        if self.request() != Request::Switch {
            return Err(BattleError::WrongRequest);
        }
        self.check_switch_target(party_index)?;
        self.needs_switch = false;
        self.switch_in(PLAYER, party_index);
        Ok(())
    }

    /// Reorders the player's active monster's moves while it is choosing an action. Takes no
    /// turn and makes no events.
    pub fn swap_moves(&mut self, a: usize, b: usize) -> Result<(), BattleError> {
        if self.request() != Request::Action {
            return Err(BattleError::WrongRequest);
        }
        if a >= crate::mon::MAX_MOVES || b >= crate::mon::MAX_MOVES {
            return Err(BattleError::NoSuchMove);
        }
        self.sides[PLAYER].active_mut().swap_moves(a, b);
        Ok(())
    }

    pub fn learn(&mut self, choice: LearnChoice) -> Result<(), BattleError> {
        let Request::LearnMove {
            party_index,
            move_id,
        } = self.request()
        else {
            return Err(BattleError::WrongRequest);
        };
        self.pending_learn.pop_front();
        let who = Who::of(PLAYER, &self.sides[PLAYER].party[party_index]);
        match choice {
            LearnChoice::Forget(slot) if slot < crate::mon::MAX_MOVES => {
                let mon = &mut self.sides[PLAYER].party[party_index];
                if let Some(forgot) = mon.replace_move(self.data, slot, move_id) {
                    self.events.push_back(BattleEvent::ForgotMove {
                        who,
                        forgot,
                        learned: move_id,
                    });
                }
            }
            _ => self
                .events
                .push_back(BattleEvent::DidNotLearn { who, move_id }),
        }
        Ok(())
    }

    fn validate(&self, action: Action) -> Result<(), BattleError> {
        let mon = self.sides[PLAYER].active_mon();
        match action {
            Action::Move(slot) => {
                let m = mon
                    .moves
                    .get(slot)
                    .copied()
                    .flatten()
                    .ok_or(BattleError::NoSuchMove)?;
                if m.pp == 0 {
                    return Err(BattleError::NoPp);
                }
            }
            Action::Struggle => {
                if !self.must_struggle() {
                    return Err(BattleError::StruggleNotAllowed);
                }
            }
            Action::Switch(index) => {
                self.check_switch_target(index)?;
            }
            Action::Run => {
                if self.kind == BattleKind::Trainer {
                    return Err(BattleError::CantRunFromTrainer);
                }
            }
            Action::Item { item, target } => match self.data.item(item).effect {
                ItemEffect::Capture { .. } => {
                    if self.kind == BattleKind::Trainer {
                        return Err(BattleError::CantCatchTrainerMon);
                    }
                }
                ItemEffect::HealHp(_) => {
                    let m = self.sides[PLAYER]
                        .party
                        .get(target)
                        .ok_or(BattleError::ItemHasNoEffect)?;
                    if m.is_fainted() || m.hp >= m.max_hp(self.data) {
                        return Err(BattleError::ItemHasNoEffect);
                    }
                }
                ItemEffect::CureStatus => {
                    let m = self.sides[PLAYER]
                        .party
                        .get(target)
                        .ok_or(BattleError::ItemHasNoEffect)?;
                    if m.is_fainted() || m.status.is_none() {
                        return Err(BattleError::ItemHasNoEffect);
                    }
                }
                ItemEffect::LevelUp => {
                    let m = self.sides[PLAYER]
                        .party
                        .get(target)
                        .ok_or(BattleError::ItemHasNoEffect)?;
                    if m.is_fainted() || m.level >= crate::mon::MAX_LEVEL {
                        return Err(BattleError::ItemHasNoEffect);
                    }
                }
            },
        }
        Ok(())
    }

    fn check_switch_target(&self, index: usize) -> Result<(), BattleError> {
        let side = &self.sides[PLAYER];
        match side.party.get(index) {
            Some(m) if !m.is_fainted() && index != side.active => Ok(()),
            _ => Err(BattleError::CantSwitchTo),
        }
    }

    pub(crate) fn who(&self, side: SideId) -> Who {
        Who::of(side, self.sides[side].active_mon())
    }

    fn push_sent_out(&mut self, side: SideId) {
        let mon = self.sides[side].active_mon();
        let event = BattleEvent::SentOut {
            who: Who::of(side, mon),
            party_index: self.sides[side].active,
            level: mon.level,
            exp: mon.exp,
            hp: mon.hp,
            max_hp: mon.max_hp(self.data),
            status: mon.status,
        };
        self.events.push_back(event);
    }

    fn mark_participant(&mut self) {
        let active = self.sides[PLAYER].active;
        if let Some(p) = self.participants.get_mut(active) {
            *p = true;
        }
    }

    fn switch_in(&mut self, side: SideId, index: usize) {
        let s = &mut self.sides[side];
        s.active = index;
        s.stages = [0; 6];
        s.flinched = false;
        self.push_sent_out(side);
        if side == PLAYER {
            self.mark_participant();
        }
    }

    fn end(&mut self, outcome: Outcome) {
        if self.outcome.is_none() {
            self.outcome = Some(outcome);
            self.events.push_back(BattleEvent::Ended(outcome));
        }
    }

    pub(crate) fn effective_speed(&self, side: SideId) -> u32 {
        let mon = self.sides[side].active_mon();
        let mut speed = stage_scaled(
            mon.stats(self.data).spe as u32,
            self.sides[side].stages[Stat::Spe.index()],
        );
        if mon.status == Some(Status::Paralysis) {
            speed /= 2;
        }
        speed
    }

    fn resolve_turn(&mut self, player: Action) {
        let foe_action = ai::choose(self, OPPONENT);
        self.sides[PLAYER].flinched = false;
        self.sides[OPPONENT].flinched = false;

        // Running, switching and items happen before any move.
        match player {
            Action::Run => {
                if self.try_run() {
                    return;
                }
            }
            Action::Switch(index) => {
                let who = self.who(PLAYER);
                self.events.push_back(BattleEvent::Withdrew { who });
                self.switch_in(PLAYER, index);
            }
            Action::Item { item, target } => {
                self.use_item(item, target);
                if self.outcome.is_some() {
                    return;
                }
            }
            Action::Move(_) | Action::Struggle => {}
        }

        // Moves, by priority then speed (ties broken at random).
        let player_move = match player {
            Action::Move(slot) => self.sides[PLAYER].active_mon().moves[slot].map(|m| (slot, m.id)),
            Action::Struggle => Some((usize::MAX, STRUGGLE)),
            _ => None,
        };
        let mut order: Vec<(SideId, usize, MoveId)> = Vec::new();
        if let Some((slot, id)) = player_move {
            order.push((PLAYER, slot, id));
        }
        if let Some((slot, id)) = foe_action {
            order.push((OPPONENT, slot, id));
        }
        if order.len() == 2 && self.goes_second(order[0], order[1]) {
            order.swap(0, 1);
        }
        for (side, slot, id) in order {
            if self.outcome.is_some() || self.sides[side].active_mon().is_fainted() {
                continue;
            }
            moves::use_move(self, side, slot, id);
            self.check_faints();
        }

        if self.outcome.is_none() {
            self.end_of_turn();
            self.check_faints();
        }
        self.after_turn();
    }

    /// Whether `a` moves after `b`.
    fn goes_second(&mut self, a: (SideId, usize, MoveId), b: (SideId, usize, MoveId)) -> bool {
        let pa = self.data.move_data(a.2).priority;
        let pb = self.data.move_data(b.2).priority;
        if pa != pb {
            return pa < pb;
        }
        let (sa, sb) = (self.effective_speed(a.0), self.effective_speed(b.0));
        if sa != sb {
            return sa < sb;
        }
        self.rng.below(2) == 0
    }

    fn try_run(&mut self) -> bool {
        self.run_attempts += 1;
        let ours = self.effective_speed(PLAYER).max(1);
        let theirs = self.effective_speed(OPPONENT).max(1);
        let escaped = ours >= theirs
            || self.rng.below(256) < (ours * 128 / theirs + 30 * self.run_attempts) % 256;
        if escaped {
            self.events.push_back(BattleEvent::RanAway);
            self.end(Outcome::Escaped);
        } else {
            self.events.push_back(BattleEvent::CouldNotEscape);
        }
        escaped
    }

    fn use_item(&mut self, item: ItemId, target: usize) {
        self.events.push_back(BattleEvent::ItemUsed { item });
        match self.data.item(item).effect {
            ItemEffect::HealHp(amount) => {
                let data = self.data;
                let mon = &mut self.sides[PLAYER].party[target];
                let max = mon.max_hp(data);
                mon.hp = (mon.hp + amount).min(max);
                let event = BattleEvent::Healed {
                    who: Who::of(PLAYER, mon),
                    hp: mon.hp,
                    max_hp: max,
                };
                self.events.push_back(event);
            }
            ItemEffect::CureStatus => {
                let mon = &mut self.sides[PLAYER].party[target];
                if let Some(status) = mon.status.take() {
                    mon.sleep_turns = 0;
                    let who = Who::of(PLAYER, mon);
                    self.events
                        .push_back(BattleEvent::StatusCured { who, status });
                }
            }
            ItemEffect::LevelUp => {
                let amount = self.sides[PLAYER].party[target].exp_to_next_level(self.data);
                self.give_exp(target, amount);
            }
            ItemEffect::Capture { bonus } => self.try_capture(bonus),
        }
    }

    fn try_capture(&mut self, bonus: u8) {
        let data = self.data;
        let foe = self.sides[OPPONENT].active_mon().clone();
        let max = foe.max_hp(data) as u32;
        let rate = data.species(foe.species).catch_rate as u32;
        let status_bonus = match foe.status {
            Some(Status::Sleep) => 20,
            Some(_) => 15,
            None => 10,
        };
        // 0..=255 chance-ish value: low HP, high catch rate, status and a good item all help.
        let a = ((3 * max - 2 * foe.hp as u32) * rate * bonus as u32 * status_bonus
            / (3 * max * 100))
            .min(255);
        let who = self.who(OPPONENT);
        let sure = bonus == ItemEffect::ALWAYS_CATCHES;
        let percent = if sure {
            100
        } else {
            (a.max(1) * 100).div_ceil(256).min(100) as u8
        };
        self.events
            .push_back(BattleEvent::CaptureChance { percent });
        if sure || self.rng.below(256) < a.max(1) {
            self.events.push_back(BattleEvent::CaptureShakes(3));
            self.events.push_back(BattleEvent::Caught { who });
            self.caught = Some(foe);
            self.end(Outcome::Caught);
        } else {
            let shakes = self.rng.below(3) as u8;
            self.events.push_back(BattleEvent::CaptureShakes(shakes));
            self.events.push_back(BattleEvent::BrokeFree { who });
        }
    }

    fn end_of_turn(&mut self) {
        for side in [PLAYER, OPPONENT] {
            if self.outcome.is_some() || self.sides[side].active_mon().is_fainted() {
                continue;
            }
            let data = self.data;
            let mon = self.sides[side].active_mon().clone();
            let max = mon.max_hp(data);
            let who = self.who(side);

            if let Some(status @ (Status::Burn | Status::Poison)) = mon.status {
                let amount = (max / 8).max(1);
                let m = self.sides[side].active_mut();
                m.hp = m.hp.saturating_sub(amount);
                let hp = m.hp;
                self.events.push_back(BattleEvent::HurtBy {
                    who,
                    cause: Cause::Status(status),
                    hp,
                    max_hp: max,
                });
                if hp == 0 {
                    continue;
                }
            }

            let ability = data.species(mon.species).ability;
            if let AbilityEffect::EndOfTurnHeal { sixteenths } = data.ability(ability).effect {
                let m = self.sides[side].active_mut();
                if m.hp < max {
                    m.hp = (m.hp + (max * sixteenths as u16 / 16).max(1)).min(max);
                    let hp = m.hp;
                    self.events
                        .push_back(BattleEvent::AbilityActivated { who, ability });
                    self.events.push_back(BattleEvent::Healed {
                        who,
                        hp,
                        max_hp: max,
                    });
                }
            }
        }
    }

    /// Handles monsters that just fainted: experience, and the end of the battle.
    fn check_faints(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        // Fainted events are emitted where damage is dealt; here we only resolve consequences.
        if self.sides[OPPONENT].active_mon().is_fainted() && !self.foe_faint_handled {
            self.foe_faint_handled = true;
            self.award_exp();
        }
        if !self.sides[PLAYER].can_fight() {
            self.end(Outcome::Lost);
        } else if !self.sides[OPPONENT].can_fight() {
            self.end(Outcome::Won);
        }
    }

    fn award_exp(&mut self) {
        let data = self.data;
        let foe = self.sides[OPPONENT].active_mon();
        let base = data.species(foe.species).exp_yield as u32 * foe.level as u32 / 7;
        let total = if self.kind == BattleKind::Trainer {
            base * 3 / 2
        } else {
            base
        }
        .max(1);

        let earners: Vec<usize> = (0..self.sides[PLAYER].party.len())
            .filter(|&i| self.participants[i] && !self.sides[PLAYER].party[i].is_fainted())
            .collect();
        if earners.is_empty() {
            return;
        }
        let share = (total / earners.len() as u32).max(1);
        for index in earners {
            self.give_exp(index, share);
        }
    }

    /// Gives party member `index` experience, with events for each level and new move.
    fn give_exp(&mut self, index: usize, amount: u32) {
        let data = self.data;
        let mon = &mut self.sides[PLAYER].party[index];
        let who = Who::of(PLAYER, mon);
        let progress = mon.add_exp(data, amount);
        self.events
            .push_back(BattleEvent::ExpGained { who, amount });
        for step in progress {
            let mon = &mut self.sides[PLAYER].party[index];
            match step {
                Progress::LevelUp(level) => {
                    let event = BattleEvent::LevelUp {
                        who,
                        level,
                        max_hp: mon.max_hp(data),
                        hp: mon.hp,
                    };
                    self.events.push_back(event);
                }
                Progress::NewMove(move_id) => {
                    if mon.try_learn(data, move_id) {
                        self.events
                            .push_back(BattleEvent::LearnedMove { who, move_id });
                    } else {
                        self.pending_learn.push_back((index, move_id));
                    }
                }
            }
        }
    }

    /// Replaces fainted monsters once the turn is over.
    fn after_turn(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        if self.sides[OPPONENT].active_mon().is_fainted()
            && let Some(next) = ai::choose_replacement(self, OPPONENT)
        {
            self.participants.iter_mut().for_each(|p| *p = false);
            self.foe_faint_handled = false;
            self.switch_in(OPPONENT, next);
            self.mark_participant();
        }
        if self.sides[PLAYER].active_mon().is_fainted() {
            self.needs_switch = true;
        }
    }
}

/// Applies a stat stage (-6..=6) to a stat: +1 is 1.5x, +2 is 2x, -1 is 2/3...
pub(crate) fn stage_scaled(value: u32, stage: i8) -> u32 {
    if stage >= 0 {
        value * (2 + stage as u32) / 2
    } else {
        value * 2 / (2 + (-stage) as u32)
    }
}

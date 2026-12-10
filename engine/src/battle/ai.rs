//! Opponent decisions: usually the move that should do the most damage, sometimes a random one.

use alloc::vec::Vec;

use super::{Battle, SideId};
use crate::data::{Category, MoveId, STRUGGLE};

/// Picks a move for `side`'s active monster: `(slot, move)`, or `None` if it can't act.
pub(super) fn choose(b: &mut Battle, side: SideId) -> Option<(usize, MoveId)> {
    let data = b.data;
    let mon = b.sides[side].active_mon();
    if mon.is_fainted() {
        return None;
    }
    let usable: Vec<(usize, MoveId)> = mon
        .moves
        .iter()
        .enumerate()
        .filter_map(|(i, m)| m.filter(|m| m.pp > 0).map(|m| (i, m.id)))
        .collect();
    if usable.is_empty() {
        return Some((usize::MAX, STRUGGLE));
    }

    // One time in four, keep things unpredictable.
    if b.rng.below(4) == 0 {
        return Some(usable[b.rng.below(usable.len() as u32) as usize]);
    }

    let my_types = data.species(mon.species).types;
    let foe = b.sides[1 - side].active_mon();
    let foe_types = data.species(foe.species).types;
    let score = |id: MoveId| -> u32 {
        let mv = data.move_data(id);
        if mv.category == Category::Status {
            // Worth about a weak attack, so status moves get used now and then.
            return 30;
        }
        let stab = match mv.typ {
            Some(t) if my_types.contains(&t) => 3,
            _ => 2,
        };
        let accuracy = if mv.accuracy == 0 {
            100
        } else {
            mv.accuracy as u32
        };
        mv.power as u32 * stab * data.effectiveness(mv.typ, foe_types) * accuracy / 800
    };
    usable.iter().copied().max_by_key(|(_, id)| score(*id))
}

/// The next monster a trainer sends out after one faints.
pub(super) fn choose_replacement(b: &Battle, side: SideId) -> Option<usize> {
    b.sides[side].party.iter().position(|m| !m.is_fainted())
}

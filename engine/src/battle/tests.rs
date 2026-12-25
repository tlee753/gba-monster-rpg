use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::{
    mon::Mon,
    save::SaveData,
    test_data::*,
    world::{Bag, Facing, Flags},
};

fn mon(species: SpeciesId, level: u8) -> Mon {
    Mon::new(&DATA, species, level)
}

use crate::data::SpeciesId;

fn slot_of(m: &Mon, id: MoveId) -> usize {
    m.moves
        .iter()
        .position(|s| s.map(|s| s.id) == Some(id))
        .expect("mon knows the move")
}

/// Plays a battle out by always using the first move with PP, switching in the first healthy
/// monster when needed, and skipping new moves.
fn auto_play(b: &mut Battle, max_turns: usize) -> Outcome {
    for _ in 0..max_turns {
        match b.request() {
            Request::Ended(o) => return o,
            Request::LearnMove { .. } => b.learn(LearnChoice::Skip).unwrap(),
            Request::Switch => {
                let i = b
                    .player_party()
                    .iter()
                    .position(|m| !m.is_fainted())
                    .unwrap();
                b.switch_to(i).unwrap();
            }
            Request::Action => {
                let action = if b.must_struggle() {
                    Action::Struggle
                } else {
                    let m = b.sides[PLAYER].active_mon();
                    Action::Move(
                        m.moves
                            .iter()
                            .position(|s| s.is_some_and(|s| s.pp > 0))
                            .unwrap(),
                    )
                };
                b.act(action).unwrap();
            }
        }
    }
    panic!("battle did not end in {max_turns} turns");
}

#[test]
fn new_mon_knows_latest_moves_and_has_full_hp() {
    let m = mon(EMBERPUP, 9);
    let ids: Vec<_> = m.moves.iter().flatten().map(|s| s.id).collect();
    assert_eq!(ids, vec![EMBER, GROWL, FLAME_WHEEL, DOUBLE_HIT]);
    assert_eq!(m.hp, m.max_hp(&DATA));
    assert_eq!(m.exp, 729);
}

#[test]
fn type_chart_applies() {
    assert_eq!(DATA.effectiveness(Some(FIRE), &[GRASS]), 8);
    assert_eq!(DATA.effectiveness(Some(FIRE), &[FIRE]), 2);
    assert_eq!(DATA.effectiveness(Some(NORMAL), &[GHOST]), 0);
    assert_eq!(DATA.effectiveness(None, &[GHOST]), 4);
}

#[test]
fn battles_end_and_winner_gains_exp() {
    for seed in 1..50 {
        let mut b = Battle::new(
            &DATA,
            BattleKind::Wild,
            vec![mon(EMBERPUP, 10)],
            vec![mon(SPROUTLE, 3)],
            seed,
        );
        let outcome = auto_play(&mut b, 100);
        assert_eq!(outcome, Outcome::Won, "seed {seed}");
        let party = b.into_player_party();
        assert!(party[0].exp > 1000, "seed {seed}: exp {}", party[0].exp);
    }
}

#[test]
fn super_effective_move_does_more_damage() {
    let damage = |move_id| {
        let mut total = 0;
        for seed in 1..40 {
            let mut b = Battle::new(
                &DATA,
                BattleKind::Wild,
                vec![mon(EMBERPUP, 20)],
                vec![mon(SPROUTLE, 50)],
                seed,
            );
            let slot = slot_of(b.sides[PLAYER].active_mon(), move_id);
            let before = b.sides[OPPONENT].active_mon().hp;
            b.act(Action::Move(slot)).unwrap();
            total += (before - b.sides[OPPONENT].active_mon().hp) as u32;
        }
        total
    };
    // Ember (Fire, 40, special) vs Double Hit (Normal, 2x20, physical) on a Grass target.
    assert!(damage(EMBER) > damage(DOUBLE_HIT));
}

#[test]
fn immune_target_takes_no_damage() {
    let mut b = Battle::new(
        &DATA,
        BattleKind::Wild,
        vec![mon(SPROUTLE, 10)],
        vec![mon(WISP, 10)],
        7,
    );
    let hp = b.sides[OPPONENT].active_mon().hp;
    let slot = slot_of(b.sides[PLAYER].active_mon(), TACKLE);
    b.act(Action::Move(slot)).unwrap();
    assert_eq!(b.sides[OPPONENT].active_mon().hp, hp);
    assert!(
        b.take_events()
            .iter()
            .any(|e| matches!(e, BattleEvent::NoEffect { .. }))
    );
}

#[test]
fn contact_ability_paralyzes_attacker() {
    // Wisp is a Ghost (Normal does nothing), so use a fire physical move.
    let mut b = Battle::new(
        &DATA,
        BattleKind::Wild,
        vec![mon(EMBERPUP, 30)],
        vec![mon(WISP, 30)],
        3,
    );
    let slot = slot_of(b.sides[PLAYER].active_mon(), FLAME_WHEEL);
    b.act(Action::Move(slot)).unwrap();
    assert_eq!(b.sides[PLAYER].active_mon().status, Some(Status::Paralysis));
}

#[test]
fn end_of_turn_heal_and_drain() {
    let mut player = mon(SPROUTLE, 10);
    player.hp = 5;
    let mut b = Battle::new(
        &DATA,
        BattleKind::Wild,
        vec![player],
        vec![mon(SPROUTLE, 50)],
        11,
    );
    let slot = slot_of(b.sides[PLAYER].active_mon(), LEECH);
    b.act(Action::Move(slot)).unwrap();
    let events = b.take_events();
    let heals = events
        .iter()
        .filter(|e| matches!(e, BattleEvent::Healed { who, .. } if who.side == PLAYER))
        .count();
    // Drain, then the Regrow ability at the end of the turn (if still standing).
    if !b.sides[PLAYER].active_mon().is_fainted() {
        assert_eq!(heals, 2, "{events:?}");
    }
}

#[test]
fn sleep_stops_moves_then_wears_off() {
    let mut b = Battle::new(
        &DATA,
        BattleKind::Wild,
        vec![mon(SPROUTLE, 50)],
        vec![mon(EMBERPUP, 5)],
        5,
    );
    let slot = slot_of(b.sides[PLAYER].active_mon(), SLEEP_DUST);
    b.act(Action::Move(slot)).unwrap();
    assert_eq!(b.sides[OPPONENT].active_mon().status, Some(Status::Sleep));
    let mut woke = false;
    for _ in 0..5 {
        let slot = slot_of(b.sides[PLAYER].active_mon(), SLEEP_DUST);
        // Sleep Dust on a sleeping target has no effect, so this just passes turns.
        b.act(Action::Move(slot)).unwrap();
        if b.take_events()
            .iter()
            .any(|e| matches!(e, BattleEvent::WokeUp { .. }))
        {
            woke = true;
            break;
        }
    }
    assert!(woke);
}

#[test]
fn level_up_offers_moves_when_full() {
    // Level 8 Emberpup knows Tackle, Ember, Growl, Flame Wheel; Double Hit comes at 9.
    let mut player = mon(EMBERPUP, 8);
    player.exp = crate::mon::exp_for_level(crate::data::Growth::Medium, 9) - 1;
    let mut b = Battle::new(
        &DATA,
        BattleKind::Trainer,
        vec![player],
        vec![mon(SPROUTLE, 2)],
        9,
    );
    let mut offered = false;
    for _ in 0..20 {
        match b.request() {
            Request::LearnMove { move_id, .. } => {
                assert_eq!(move_id, DOUBLE_HIT);
                offered = true;
                b.learn(LearnChoice::Forget(0)).unwrap();
            }
            Request::Ended(_) => break,
            Request::Action => {
                let slot = slot_of(b.sides[PLAYER].active_mon(), EMBER);
                b.act(Action::Move(slot)).unwrap();
            }
            Request::Switch => unreachable!(),
        }
    }
    assert!(offered);
    let party = b.into_player_party();
    assert!(party[0].knows(DOUBLE_HIT));
    assert!(!party[0].knows(TACKLE));
    assert_eq!(party[0].level, 9);
}

#[test]
fn trainer_sends_next_mon_and_player_must_switch() {
    // A weak lead that will faint, a strong backup; the trainer has two monsters.
    let mut b = Battle::new(
        &DATA,
        BattleKind::Trainer,
        vec![mon(SPROUTLE, 2), mon(EMBERPUP, 40)],
        vec![mon(EMBERPUP, 30), mon(SPROUTLE, 5)],
        2,
    );
    let mut log = b.take_events();
    let mut forced_switch = false;
    for _ in 0..200 {
        match b.request() {
            Request::Ended(outcome) => {
                assert_eq!(outcome, Outcome::Won);
                break;
            }
            Request::LearnMove { .. } => b.learn(LearnChoice::Skip).unwrap(),
            Request::Switch => {
                forced_switch = true;
                assert_eq!(
                    b.switch_to(0),
                    Err(BattleError::CantSwitchTo),
                    "fainted lead"
                );
                b.switch_to(1).unwrap();
            }
            Request::Action => b.act(Action::Move(0)).unwrap(),
        }
        log.extend(b.take_events());
    }
    assert!(forced_switch, "the level 2 lead should have fainted");
    let trainer_sent_second = log.iter().any(
        |e| matches!(e, BattleEvent::SentOut { who, party_index: 1, .. } if who.side == OPPONENT),
    );
    assert!(trainer_sent_second, "{log:?}");
}

#[test]
fn cannot_run_from_trainers_or_catch_their_monsters() {
    let mut b = Battle::new(
        &DATA,
        BattleKind::Trainer,
        vec![mon(EMBERPUP, 5)],
        vec![mon(SPROUTLE, 5)],
        1,
    );
    assert_eq!(b.act(Action::Run), Err(BattleError::CantRunFromTrainer));
    assert_eq!(
        b.act(Action::Item {
            item: ORB,
            target: 0
        }),
        Err(BattleError::CantCatchTrainerMon)
    );
}

#[test]
fn faster_monster_always_escapes() {
    let mut b = Battle::new(
        &DATA,
        BattleKind::Wild,
        vec![mon(WISP, 20)],
        vec![mon(SPROUTLE, 2)],
        1,
    );
    b.act(Action::Run).unwrap();
    assert_eq!(b.request(), Request::Ended(Outcome::Escaped));
}

#[test]
fn capture_with_a_perfect_item_succeeds() {
    let mut b = Battle::new(
        &DATA,
        BattleKind::Wild,
        vec![mon(EMBERPUP, 5)],
        vec![mon(SPROUTLE, 5)],
        4,
    );
    b.act(Action::Item {
        item: MASTER_ORB,
        target: 0,
    })
    .unwrap();
    assert_eq!(b.request(), Request::Ended(Outcome::Caught));
    assert_eq!(b.caught.as_ref().map(|m| m.species), Some(SPROUTLE));
}

/// The chance a throw reported, from the events after it.
fn capture_chance(b: &mut Battle) -> Option<u8> {
    b.take_events().into_iter().find_map(|e| match e {
        BattleEvent::CaptureChance { percent } => Some(percent),
        _ => None,
    })
}

#[test]
fn each_throw_reports_its_catch_chance() {
    let throw = |item, foe: Mon| {
        let mut b = Battle::new(
            &DATA,
            BattleKind::Wild,
            vec![mon(EMBERPUP, 5)],
            vec![foe],
            4,
        );
        b.take_events();
        b.act(Action::Item { item, target: 0 }).unwrap();
        capture_chance(&mut b).expect("a CaptureChance event")
    };
    assert_eq!(throw(MASTER_ORB, mon(WISP, 50)), 100);
    assert!(throw(ORB, mon(WISP, 50)) < 10);
    let healthy = throw(ORB, mon(SPROUTLE, 5));
    let mut weak = mon(SPROUTLE, 5);
    weak.hp = 1;
    let easier = throw(ORB, weak);
    assert!(easier > healthy, "{easier}% vs {healthy}%");
}

#[test]
fn hard_to_catch_monster_usually_breaks_free_at_full_hp() {
    let mut caught = 0;
    for seed in 1..100 {
        let mut b = Battle::new(
            &DATA,
            BattleKind::Wild,
            vec![mon(EMBERPUP, 5)],
            vec![mon(WISP, 50)],
            seed,
        );
        b.act(Action::Item {
            item: ORB,
            target: 0,
        })
        .unwrap();
        if b.request() == Request::Ended(Outcome::Caught) {
            caught += 1;
        }
    }
    assert!(caught < 10, "caught {caught}/99");
}

#[test]
fn potion_heals_and_cannot_be_wasted() {
    let mut hurt = mon(EMBERPUP, 10);
    hurt.hp = 3;
    let mut b = Battle::new(
        &DATA,
        BattleKind::Wild,
        vec![hurt, mon(SPROUTLE, 10)],
        vec![mon(SPROUTLE, 2)],
        8,
    );
    assert_eq!(
        b.act(Action::Item {
            item: POTION,
            target: 1
        }),
        Err(BattleError::ItemHasNoEffect)
    );
    b.act(Action::Item {
        item: POTION,
        target: 0,
    })
    .unwrap();
    assert!(
        b.take_events()
            .iter()
            .any(|e| matches!(e, BattleEvent::Healed { .. }))
    );
}

#[test]
fn struggle_only_when_out_of_pp() {
    let mut m = mon(EMBERPUP, 10);
    assert!(!{
        let b = Battle::new(
            &DATA,
            BattleKind::Wild,
            vec![m.clone()],
            vec![mon(SPROUTLE, 2)],
            1,
        );
        b.must_struggle()
    });
    for slot in m.moves.iter_mut().flatten() {
        slot.pp = 0;
    }
    let mut b = Battle::new(&DATA, BattleKind::Wild, vec![m], vec![mon(SPROUTLE, 2)], 1);
    assert_eq!(b.act(Action::Move(0)), Err(BattleError::NoPp));
    b.act(Action::Struggle).unwrap();
}

#[test]
fn same_seed_same_battle() {
    let run = |seed| {
        let mut b = Battle::new(
            &DATA,
            BattleKind::Trainer,
            vec![mon(EMBERPUP, 12), mon(SPROUTLE, 10)],
            vec![mon(SPROUTLE, 12), mon(EMBERPUP, 11)],
            seed,
        );
        let mut log = b.take_events();
        for _ in 0..200 {
            match b.request() {
                Request::Ended(_) => break,
                Request::LearnMove { .. } => b.learn(LearnChoice::Skip).unwrap(),
                Request::Switch => {
                    let i = b
                        .player_party()
                        .iter()
                        .position(|m| !m.is_fainted())
                        .unwrap();
                    b.switch_to(i).unwrap()
                }
                Request::Action => b.act(Action::Move(0)).unwrap(),
            }
            log.extend(b.take_events());
        }
        log
    };
    assert_eq!(run(77), run(77));
    assert_ne!(run(77), run(78));
}

#[test]
fn every_event_in_many_battles_can_be_described() {
    for seed in 1..30 {
        let mut b = Battle::new(
            &DATA,
            BattleKind::Trainer,
            vec![mon(EMBERPUP, 12), mon(SPROUTLE, 12)],
            vec![mon(SPROUTLE, 12), mon(WISP, 12)],
            seed,
        );
        auto_play(&mut b, 300);
        for event in b.take_events() {
            let _ = crate::text::describe(&DATA, &event);
        }
    }
}

#[test]
fn save_round_trips_and_rejects_garbage() {
    let mut flags = Flags::default();
    flags.set(3);
    flags.set(200);
    let mut bag = Bag::default();
    bag.add(POTION, 3);
    bag.add(ORB, 5);
    let mut hurt = mon(SPROUTLE, 7);
    hurt.hp = 4;
    hurt.status = Some(Status::Poison);
    let save = SaveData {
        map: 2,
        x: 5,
        y: -1,
        facing: Facing::Left,
        party: vec![mon(EMBERPUP, 12), hurt],
        bag,
        flags,
        player: {
            let mut p = crate::save::Player {
                name: crate::mon::Name::new("Robin"),
                money: 123_456,
                badges: 0b101,
                ..Default::default()
            };
            p.seen.insert(EMBERPUP);
            p.seen.insert(SPROUTLE);
            p.caught.insert(EMBERPUP);
            p.visited.insert(2);
            p.visited.insert(40);
            p
        },
        storage: {
            let mut s = crate::storage::Storage::default();
            s.deposit(0, mon(SPROUTLE, 20)).unwrap();
            s.deposit(5, mon(WISP, 9)).unwrap();
            s
        },
    };
    let bytes = save.to_bytes();
    assert_eq!(SaveData::from_bytes(&bytes, &DATA), Ok(save));

    assert_eq!(
        SaveData::from_bytes(&[0; 64], &DATA),
        Err(crate::save::LoadError::NotASave)
    );
    let mut corrupted = bytes.clone();
    let last = corrupted.len() - 3;
    corrupted[last] ^= 0xFF;
    assert_eq!(
        SaveData::from_bytes(&corrupted, &DATA),
        Err(crate::save::LoadError::Corrupt)
    );
}

#[test]
fn items_outside_battle_only_work_when_they_help() {
    let mut m = mon(EMBERPUP, 10);
    assert!(!m.use_item(&DATA, POTION), "already at full HP");
    m.hp = 1;
    assert!(m.use_item(&DATA, POTION));
    assert_eq!(m.hp, 21.min(m.max_hp(&DATA)));
    assert!(!m.use_item(&DATA, ORB));
    m.hp = 0;
    assert!(!m.use_item(&DATA, POTION), "can't heal a fainted monster");
}

#[test]
fn perfect_item_catches_even_the_hardest_monster_at_full_hp() {
    for seed in 1..50 {
        let mut b = Battle::new(
            &DATA,
            BattleKind::Wild,
            vec![mon(EMBERPUP, 5)],
            vec![mon(WISP, 50)],
            seed,
        );
        b.act(Action::Item {
            item: MASTER_ORB,
            target: 0,
        })
        .unwrap();
        assert_eq!(b.request(), Request::Ended(Outcome::Caught), "seed {seed}");
    }
}

#[test]
fn candy_raises_one_level_in_battle() {
    let mut b = Battle::new(
        &DATA,
        BattleKind::Wild,
        vec![mon(EMBERPUP, 10)],
        vec![mon(SPROUTLE, 2)],
        3,
    );
    b.act(Action::Item {
        item: CANDY,
        target: 0,
    })
    .unwrap();
    let m = &b.player_party()[0];
    assert_eq!(m.level, 11);
    assert_eq!(
        m.exp,
        crate::mon::exp_for_level(DATA.species(EMBERPUP).growth, 11)
    );
    let events = b.take_events();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BattleEvent::LevelUp { level: 11, .. }))
    );
}

#[test]
fn candy_does_nothing_at_max_level() {
    let mut b = Battle::new(
        &DATA,
        BattleKind::Wild,
        vec![mon(EMBERPUP, crate::mon::MAX_LEVEL)],
        vec![mon(SPROUTLE, 2)],
        3,
    );
    assert_eq!(
        b.act(Action::Item {
            item: CANDY,
            target: 0,
        }),
        Err(BattleError::ItemHasNoEffect)
    );
    let mut m = mon(EMBERPUP, crate::mon::MAX_LEVEL);
    assert!(!m.use_item(&DATA, CANDY));
}

#[test]
fn candy_outside_battle_levels_up_and_learns_moves_that_fit() {
    let mut m = mon(EMBERPUP, 1);
    let known = m.moves.iter().flatten().count();
    let next_move = DATA
        .species(EMBERPUP)
        .learnset
        .iter()
        .find(|&&(level, _)| level > 1)
        .copied();
    let (target, id) = next_move.expect("fixture learns something after level 1");
    for _ in 1..target {
        assert!(m.use_item(&DATA, CANDY));
    }
    assert_eq!(m.level, target);
    if known < crate::mon::MAX_MOVES {
        assert!(m.knows(id));
    }
}

#[test]
fn names_keep_printable_ascii_up_to_the_limit() {
    use crate::mon::{NAME_LEN, Name};
    assert_eq!(Name::new("  Sparky ").as_str(), "Sparky");
    assert_eq!(Name::new("Ab\u{e9}c\n").as_str(), "Abc");
    assert_eq!(Name::new("ABCDEFGHIJKLMNOP").as_str().len(), NAME_LEN);
    assert!(Name::new("   ").is_empty());
}

#[test]
fn nicknames_round_trip_and_show_in_battle_text() {
    let mut named = mon(EMBERPUP, 12);
    named.nickname = crate::mon::Name::new("Sparky");
    assert_eq!(named.name(&DATA), "Sparky");
    let save = SaveData {
        map: 0,
        x: 1,
        y: 2,
        facing: Facing::Down,
        party: vec![named.clone(), mon(SPROUTLE, 3)],
        bag: Bag::default(),
        flags: Flags::default(),
        player: crate::save::Player::default(),
        storage: Default::default(),
    };
    assert_eq!(SaveData::from_bytes(&save.to_bytes(), &DATA), Ok(save));

    let mut b = Battle::new(
        &DATA,
        BattleKind::Wild,
        vec![named],
        vec![mon(SPROUTLE, 2)],
        3,
    );
    let texts: Vec<_> = b
        .take_events()
        .iter()
        .filter_map(|e| crate::text::describe(&DATA, e))
        .collect();
    assert!(texts.iter().any(|t| t == "Go, Sparky!"), "{texts:?}");
}

/// Re-checksums a save body (everything but the last two bytes) after editing it.
fn with_checksum(mut body: Vec<u8>) -> Vec<u8> {
    let checksum = body
        .iter()
        .fold(0u16, |a, b| a.wrapping_mul(31).wrapping_add(*b as u16));
    body.extend_from_slice(&checksum.to_le_bytes());
    body
}

#[test]
fn moves_can_be_reordered_mid_battle_without_taking_a_turn() {
    let mut b = Battle::new(
        &DATA,
        BattleKind::Wild,
        vec![mon(EMBERPUP, 10)],
        vec![mon(SPROUTLE, 2)],
        3,
    );
    b.take_events();
    let before = b.player_party()[0].moves;
    b.swap_moves(0, 1).unwrap();
    let after = b.player_party()[0].moves;
    assert_eq!((after[0], after[1]), (before[1], before[0]));
    assert!(b.take_events().is_empty());
    assert_eq!(b.request(), Request::Action);
    assert_eq!(b.swap_moves(0, 9), Err(BattleError::NoSuchMove));
}

#[test]
fn evolution_is_ready_from_its_level_and_keeps_the_monster() {
    let mut m = mon(SPROUTLE, 7);
    assert_eq!(m.evolution(&DATA), None);
    m.add_exp(&DATA, m.exp_to_next_level(&DATA));
    assert_eq!(m.level, 8);
    assert_eq!(m.evolution(&DATA), Some(WISP));

    m.nickname = crate::mon::Name::new("Leafy");
    m.hp -= 3;
    let moves = m.moves;
    let (old_hp, old_max) = (m.hp, m.max_hp(&DATA));
    m.evolve(&DATA, WISP);
    assert_eq!(m.species, WISP);
    assert_eq!((m.level, m.moves, m.nickname.as_str()), (8, moves, "Leafy"));
    // Extra max HP heals by the same amount; less max HP only caps it.
    let new_max = m.max_hp(&DATA);
    assert_eq!(
        m.hp,
        (old_hp + new_max.saturating_sub(old_max)).min(new_max)
    );
    assert_eq!(m.evolution(&DATA), None);
    // Its experience stays inside level 8 on the new species' curve.
    assert!(m.exp_to_next_level(&DATA) > 0);
}

#[test]
fn version_6_saves_load_unplaced_with_their_maps_visited() {
    let mut player = crate::save::Player::default();
    player.visited.insert(3);
    player.visited.insert(40);
    let save = SaveData {
        map: 2,
        x: 5,
        y: 6,
        facing: Facing::Down,
        party: vec![mon(EMBERPUP, 12)],
        bag: Bag::default(),
        flags: Flags::default(),
        player,
        storage: Default::default(),
    };
    let bytes = save.to_bytes();
    // A version 6 save: the same, with only the first two words of the visited set.
    let mut old = bytes[..bytes.len() - 2].to_vec();
    old[4] = 6;
    // seen and caught (8 words each) and visited (8) end just before the storage boxes,
    // which are 1 byte for the count and 1 per (empty) box.
    let boxes = 1 + crate::storage::BOX_COUNT;
    let visited_end = old.len() - boxes;
    old.drain(visited_end - 6 * 4..visited_end);
    let loaded = SaveData::from_bytes(&with_checksum(old), &DATA).unwrap();
    assert_eq!(loaded.map, 2);
    assert_eq!(
        (loaded.x, loaded.y),
        (crate::save::UNPLACED, crate::save::UNPLACED)
    );
    assert!(loaded.player.visited.contains(3) && loaded.player.visited.contains(40));
    assert_eq!(loaded.party, save.party);
}

#[test]
fn version_7_saves_load_unplaced() {
    let save = SaveData {
        map: 4,
        x: 7,
        y: 9,
        facing: Facing::Up,
        party: vec![mon(EMBERPUP, 12)],
        bag: Bag::default(),
        flags: Flags::default(),
        player: Default::default(),
        storage: Default::default(),
    };
    let mut old = save.to_bytes();
    old.truncate(old.len() - 2);
    old[4] = 7;
    let loaded = SaveData::from_bytes(&with_checksum(old), &DATA).unwrap();
    assert_eq!(loaded.map, 4);
    assert_eq!(
        (loaded.x, loaded.y),
        (crate::save::UNPLACED, crate::save::UNPLACED)
    );
    // A save made now keeps its place.
    let now = SaveData::from_bytes(&save.to_bytes(), &DATA).unwrap();
    assert_eq!((now.x, now.y), (7, 9));
}

#[test]
fn saves_from_before_version_6_start_a_new_game() {
    let save = SaveData {
        map: 0,
        x: 1,
        y: 2,
        facing: Facing::Down,
        party: vec![mon(EMBERPUP, 12)],
        bag: Bag::default(),
        flags: Flags::default(),
        player: Default::default(),
        storage: Default::default(),
    };
    let bytes = save.to_bytes();
    for version in 1..6 {
        let mut old = bytes[..bytes.len() - 2].to_vec();
        old[4] = version;
        assert_eq!(
            SaveData::from_bytes(&with_checksum(old), &DATA),
            Err(crate::save::LoadError::WrongVersion)
        );
    }
}

#[test]
fn move_effects_read_as_short_sentences() {
    use crate::data::{Category, MoveData, MoveEffect, MoveTarget, Stat, Status};
    let mut m = MoveData {
        name: "Test",
        typ: None,
        category: Category::Special,
        power: 60,
        accuracy: 100,
        pp: 10,
        priority: 0,
        target: MoveTarget::Foe,
        contact: false,
        effects: &[],
    };
    assert_eq!(crate::text::move_effects(&m), "No added effect.");
    m.effects = &[
        MoveEffect::Status {
            status: Status::Burn,
            chance: 10,
        },
        MoveEffect::StatChange {
            stat: Stat::Spe,
            stages: -2,
            chance: 100,
            on_user: false,
        },
    ];
    m.priority = 1;
    assert_eq!(
        crate::text::move_effects(&m),
        "10%: burns the foe. Lowers foe's Speed sharply. Usually goes first."
    );
}

//! Sanity checks on the game's real content, run on the host with `cargo test`.

use content::{GAME, MAPS, START, species};
use engine::{
    battle::{Action, Battle, BattleKind, LearnChoice, Outcome, Request},
    mon::Mon,
    rng::Rng,
    world::{Collision, NpcKind},
};

#[test]
fn start_position_is_walkable() {
    let map = &MAPS[START.map as usize];
    assert!(
        map.can_walk(START.x, START.y),
        "start ({}, {}) on {}",
        START.x,
        START.y,
        map.name
    );
    let heal = &MAPS[START.heal_map as usize];
    assert!(heal.can_walk(START.heal_x, START.heal_y));
}

#[test]
fn npcs_and_signs_stand_on_open_ground_and_can_be_reached() {
    for map in &MAPS {
        for npc in map.npcs {
            assert_ne!(
                map.collision(npc.x, npc.y),
                Collision::Block,
                "{} npc at ({}, {})",
                map.name,
                npc.x,
                npc.y
            );
            let reachable = [(0, 1), (0, -1), (1, 0), (-1, 0)]
                .iter()
                .any(|(dx, dy)| map.can_walk(npc.x + dx, npc.y + dy));
            assert!(
                reachable,
                "{} npc at ({}, {}) is boxed in",
                map.name, npc.x, npc.y
            );
        }
        for sign in map.signs {
            let reachable = [(0, 1), (0, -1), (1, 0), (-1, 0)]
                .iter()
                .any(|(dx, dy)| map.can_walk(sign.x + dx, sign.y + dy));
            assert!(
                reachable,
                "{} sign at ({}, {}) is boxed in",
                map.name, sign.x, sign.y
            );
        }
    }
}

#[test]
fn every_map_is_connected_from_the_start() {
    // Flood fill across maps through warps; every map must be visited.
    let mut seen = vec![false; MAPS.len()];
    let mut stack = vec![(START.map as usize, START.x, START.y)];
    let mut visited = std::collections::HashSet::new();
    while let Some((m, x, y)) = stack.pop() {
        if !visited.insert((m, x, y)) {
            continue;
        }
        seen[m] = true;
        let map = &MAPS[m];
        if let Some(w) = map.warp_at(x, y) {
            stack.push((w.to_map as usize, w.to_x, w.to_y));
        }
        for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            let (nx, ny) = (x + dx, y + dy);
            if map.can_walk(nx, ny)
                || map.warp_at(nx, ny).is_some() && map.collision(nx, ny) != Collision::Block
            {
                stack.push((m, nx, ny));
            }
        }
    }
    for (i, map) in MAPS.iter().enumerate() {
        assert!(seen[i], "{} can't be reached from the start", map.name);
    }
}

#[test]
fn encounters_happen_in_grass_only() {
    let mut rng = Rng::new(1);
    for map in &MAPS {
        for y in 0..map.height {
            for x in 0..map.width {
                for _ in 0..20 {
                    let hit = map.roll_encounter(x, y, &mut rng);
                    if hit.is_some() {
                        assert_eq!(map.collision(x, y), Collision::Grass);
                    }
                }
            }
        }
    }
}

fn play(mut b: Battle) -> (Outcome, Vec<Mon>) {
    for _ in 0..500 {
        match b.request() {
            Request::Ended(o) => return (o, b.into_player_party()),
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
                    Action::Move(0)
                };
                if b.act(action).is_err() {
                    b.act(Action::Struggle).unwrap();
                }
            }
        }
    }
    panic!("battle did not finish");
}

#[test]
fn every_trainer_battle_finishes() {
    for map in &MAPS {
        for npc in map.npcs {
            if let NpcKind::Trainer { team, name, .. } = npc.kind {
                for seed in 1..20 {
                    let party = START
                        .party
                        .iter()
                        .map(|t| Mon::new(&GAME, t.species, t.level))
                        .collect();
                    let foes = team
                        .iter()
                        .map(|t| Mon::new(&GAME, t.species, t.level))
                        .collect();
                    let (outcome, _) =
                        play(Battle::new(&GAME, BattleKind::Trainer, party, foes, seed));
                    assert!(matches!(outcome, Outcome::Won | Outcome::Lost), "{name}");
                }
            }
        }
    }
}

#[test]
fn every_species_can_be_built_at_every_level() {
    for s in 0..GAME.species.len() as u16 {
        for level in [1, 5, 50, 100] {
            let m = Mon::new(&GAME, s, level);
            assert!(m.moves.iter().any(Option::is_some));
            assert!(m.max_hp(&GAME) > 0);
        }
    }
    assert_eq!(GAME.species(species::CINDRAKE).name, "Cindrake");
}

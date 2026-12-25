//! Sanity checks on the game's real content, run on the host with `cargo test`.

use content::{GAME, MAPS, REGION_PINS, START, species};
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
            // Doors are warps on blocking tiles, which the player can still step onto.
            if map.can_walk(nx, ny) || map.warp_at(nx, ny).is_some() {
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

fn starter_party(starter: engine::data::SpeciesId) -> Vec<Mon> {
    vec![Mon::new(&GAME, starter, START.starter_level)]
}

#[test]
fn every_trainer_battle_finishes() {
    for map in &MAPS {
        for npc in map.npcs {
            if let NpcKind::Trainer { team, name, .. } = npc.kind {
                for seed in 1..20 {
                    // Each starter in turn.
                    let starter = START.starters[seed as usize % START.starters.len()];
                    let party = starter_party(starter);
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

#[test]
fn type_chart_follows_the_standard_matchups() {
    use content::types::*;
    let e = |a, d: &[u8]| GAME.effectiveness(Some(a), d);
    assert_eq!(GAME.types.len(), 18);
    // Quarters: 0 none, 2 half, 4 normal, 8 double, 16 quadruple.
    assert_eq!(e(NORMAL, &[GHOST]), 0);
    assert_eq!(e(FIGHTING, &[GHOST]), 0);
    assert_eq!(e(GHOST, &[NORMAL]), 0);
    assert_eq!(e(DRAGON, &[FAIRY]), 0);
    assert_eq!(e(POISON, &[STEEL]), 0);
    assert_eq!(e(PSYCHIC, &[DARK]), 0);
    assert_eq!(e(ELECTRIC, &[GROUND]), 0);
    assert_eq!(e(GROUND, &[FLYING]), 0);
    assert_eq!(e(FIRE, &[STEEL]), 8);
    assert_eq!(e(ICE, &[DRAGON]), 8);
    assert_eq!(e(FAIRY, &[DRAGON]), 8);
    assert_eq!(e(BUG, &[PSYCHIC]), 8);
    assert_eq!(e(STEEL, &[FAIRY]), 8);
    assert_eq!(e(ICE, &[GRASS, GROUND]), 16);
    assert_eq!(e(FIGHTING, &[FAIRY]), 2);
    assert_eq!(e(BUG, &[FIRE, FLYING]), 1);
}

#[test]
fn every_type_has_a_monster() {
    for t in 0..GAME.types.len() as u8 {
        assert!(
            GAME.species.iter().any(|s| s.types.contains(&t)),
            "no monster of type {}",
            GAME.types[t as usize].name
        );
    }
}

#[test]
fn evolutions_lead_to_stronger_species_without_loops() {
    let total = |s: &engine::data::SpeciesData| {
        let b = s.base;
        b.hp as u32 + b.atk as u32 + b.def as u32 + b.spa as u32 + b.spd as u32 + b.spe as u32
    };
    for (id, s) in GAME.species.iter().enumerate() {
        let Some(e) = s.evolves else { continue };
        let into = GAME.species(e.into);
        assert!(total(into) > total(s), "{} -> {}", s.name, into.name);
        // Follow the chain: it must end.
        let mut at = e.into;
        for _ in 0..GAME.species.len() {
            match GAME.species(at).evolves {
                Some(next) => {
                    assert_ne!(next.into as usize, id, "{} evolves in a loop", s.name);
                    assert!(
                        next.level > e.level,
                        "{}: later stages need higher levels",
                        s.name
                    );
                    at = next.into;
                }
                None => break,
            }
        }
    }
}

/// The dex lists every species once, each evolution straight after the species it evolves
/// from (so a three-stage line reads base, middle, final).
#[test]
fn dex_order_keeps_evolutions_together() {
    let order = GAME.dex_order();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(sorted, (0..GAME.species.len() as u16).collect::<Vec<_>>());
    for (k, &id) in order.iter().enumerate() {
        if let Some(e) = GAME.species(id).evolves {
            assert_eq!(
                order.get(k + 1),
                Some(&e.into),
                "{} should come right after {}",
                GAME.species(e.into).name,
                GAME.species(id).name
            );
        }
    }
    // At least a couple of lines have three stages.
    let three = order
        .iter()
        .filter(|&&id| {
            GAME.species(id)
                .evolves
                .is_some_and(|e| GAME.species(e.into).evolves.is_some())
        })
        .count();
    assert!(three >= 2);
}

/// Saves store map ids and story flags, so the maps and trainers that existed before the
/// world grew must keep theirs.
#[test]
fn original_maps_and_flags_keep_their_ids() {
    let names: Vec<&str> = MAPS.iter().take(5).map(|m| m.name).collect();
    assert_eq!(
        names,
        [
            "Ashbrook",
            "Mossy Trail",
            "Pinecrest",
            "Pinecrest Gym",
            "Summit Pass"
        ]
    );
    let flag_of = |map: usize, trainer: &str| {
        MAPS[map]
            .npcs
            .iter()
            .find_map(|n| match n.kind {
                NpcKind::Trainer { name, flag, .. } if name == trainer => Some(flag),
                _ => None,
            })
            .unwrap()
    };
    assert_eq!(flag_of(0, "Rival Wren"), 0);
    assert_eq!(flag_of(3, "Leader Garrick"), 4);
    assert_eq!(flag_of(4, "Ace Tova"), 9);
}

#[test]
fn each_badge_is_won_from_exactly_one_leader() {
    let mut given = [0; 8];
    for npc in MAPS.iter().flat_map(|m| m.npcs) {
        if let NpcKind::Trainer { badge: Some(b), .. } = npc.kind {
            given[b as usize] += 1;
        }
    }
    assert_eq!(given, [1; 8]);
}

/// Only the League's doors ask for badges (all eight), and its rooms each open after their own
/// trainer, ending with the Champion.
#[test]
fn gates_and_the_league_follow_the_story() {
    let mut league = Vec::new();
    for map in &MAPS {
        for w in map.warps {
            if let Some(flag) = w.after {
                let beaten_here = map.npcs.iter().any(|n| {
                    matches!(n.kind, NpcKind::Trainer { flag: f, league: true, .. } if f == flag)
                });
                assert!(
                    beaten_here,
                    "{}: a warp waits on someone not here",
                    map.name
                );
                league.push(map.name);
            }
        }
    }
    league.dedup();
    assert_eq!(league.len(), 5, "four Elites and the Champion: {league:?}");
    // The only badge check is all eight, at the League's doors in Crownhaven.
    for map in &MAPS {
        for w in map.warps.iter().filter(|w| w.badges > 0) {
            assert_eq!(w.badges, 8, "{}: only the League checks badges", map.name);
            assert_eq!(map.name, "Crownhaven", "only the League checks badges");
        }
    }
    assert!(
        MAPS.iter().flat_map(|m| m.warps).any(|w| w.badges == 8),
        "the League's doors need eight badges"
    );
}

#[test]
fn losing_anywhere_wakes_you_in_front_of_a_healer() {
    for map in &MAPS {
        let (m, x, y) = map.respawn;
        let home = &MAPS[m as usize];
        assert!(
            home.can_walk(x, y),
            "{} respawns on a blocked tile",
            map.name
        );
        let healer_above = home
            .npc_at(x, y - 1)
            .is_some_and(|i| matches!(home.npcs[i].kind, NpcKind::Healer));
        let start = (m, x, y) == (START.heal_map, START.heal_x, START.heal_y);
        assert!(
            healer_above || start,
            "{} respawns away from a healer",
            map.name
        );
    }
}

#[test]
fn every_map_is_on_the_region_map_and_towns_can_be_flown_to() {
    use content::{REGION_PIN_OF_MAP, REGION_PINS};
    for (i, map) in MAPS.iter().enumerate() {
        assert!(
            (REGION_PIN_OF_MAP[i] as usize) < REGION_PINS.len(),
            "{} has no pin on the region map",
            map.name
        );
    }
    for pin in REGION_PINS.iter().filter(|p| p.town) {
        let map = &MAPS[pin.map as usize];
        // Flying lands outside the door of the town's Healing Centre (or in front of a
        // healer standing outdoors).
        let (x, y) = map.arrival;
        assert!(map.can_walk(x, y), "{}: can't land at ({x}, {y})", map.name);
        let (to, ..) = map.respawn;
        let door = map.warp_at(x, y - 1).is_some_and(|w| w.to_map == to);
        assert!(
            to == pin.map || door,
            "{}: flying doesn't land by its healer",
            map.name
        );
    }
}

/// The region map matches the world: consecutive pins sit in a straight line, and the road
/// between them leaves one map by the edge facing the other and enters it by the opposite
/// edge (walking north out of a map arrives at the bottom of the next).
#[test]
fn region_map_matches_where_the_roads_leave_each_map() {
    // The edge of `from` that its warp to `to` is on, as a direction (dx, dy).
    let edge = |from: u16, to: u16| -> (i32, i32) {
        let m = &MAPS[from as usize];
        let w = m
            .warps
            .iter()
            .find(|w| w.to_map == to)
            .unwrap_or_else(|| panic!("{} has no road to {}", m.name, MAPS[to as usize].name));
        match (w.x, w.y) {
            (_, 0) => (0, -1),
            (_, y) if y == m.height - 1 => (0, 1),
            (0, _) => (-1, 0),
            (x, _) if x == m.width - 1 => (1, 0),
            _ => panic!(
                "{}'s road to {} isn't on an edge",
                m.name, MAPS[to as usize].name
            ),
        }
    };
    for pair in REGION_PINS.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let (dx, dy) = (b.x as i32 - a.x as i32, b.y as i32 - a.y as i32);
        let names = (MAPS[a.map as usize].name, MAPS[b.map as usize].name);
        assert!(
            dx == 0 || dy == 0,
            "{names:?}: pins must be in a line across or down"
        );
        let dir = (dx.signum(), dy.signum());
        assert_eq!(edge(a.map, b.map), dir, "{names:?}: leaving the first");
        assert_eq!(
            edge(b.map, a.map),
            (-dir.0, -dir.1),
            "{names:?}: entering the second"
        );
    }
}

/// A road out of a map is as wide on both sides, and every open tile across it is a warp:
/// a walkable edge tile beside a road's warps would otherwise look like part of the exit
/// and lead nowhere.
#[test]
fn every_lane_of_a_road_out_is_a_warp() {
    for map in MAPS.iter() {
        let (w, h) = (map.width as i32, map.height as i32);
        for warp in map.warps.iter() {
            let (x, y) = (warp.x as i32, warp.y as i32);
            // Only roads out: warps on an edge to a map whose own warp back is on an edge.
            let step = match (x, y) {
                (_, 0) => (1, 0),
                (_, y) if y == h - 1 => (1, 0),
                (0, _) => (0, 1),
                (x, _) if x == w - 1 => (0, 1),
                _ => continue,
            };
            let to = &MAPS[warp.to_map as usize];
            let back = to
                .warps
                .iter()
                .filter(|v| {
                    MAPS[v.to_map as usize].name == map.name
                        && (v.x == 0 || v.y == 0 || v.x == to.width - 1 || v.y == to.height - 1)
                })
                .count();
            if back == 0 {
                continue; // a door mat back out to a street
            }
            let lanes = map
                .warps
                .iter()
                .filter(|v| v.to_map == warp.to_map && (v.x == warp.x || v.y == warp.y))
                .count();
            assert_eq!(
                lanes,
                back,
                "{}'s road to {} is a different width at each end",
                map.name,
                to.name
            );
            for side in [-1, 1] {
                let (nx, ny) = (x + step.0 * side, y + step.1 * side);
                if map.can_walk(nx, ny) {
                    assert!(
                        map.warp_at(nx, ny).is_some(),
                        "{} ({nx}, {ny}) is open beside the road to {} but isn't a warp",
                        map.name,
                        to.name
                    );
                }
            }
        }
    }
}

/// Beating the Champion opens the way into a map that resets the League (the trophy room),
/// so the Elites and the Champion can be fought again, and that map leads back out.
#[test]
fn the_champions_door_leads_to_a_league_reset() {
    let champion_room = MAPS
        .iter()
        .find(|m| {
            m.npcs.iter().any(|n| {
                matches!(n.kind, NpcKind::Trainer { name, league: true, .. } if name.starts_with("Champion"))
            })
        })
        .expect("a Champion");
    for w in champion_room.warps {
        let next = &MAPS[w.to_map as usize];
        assert!(next.resets_league, "{} doesn't reset the League", next.name);
        assert!(!next.warps.is_empty(), "{} has no way out", next.name);
    }
}

#[test]
fn a_final_stage_can_relearn_every_move_of_its_line() {
    let find = |n| GAME.find_species(n).unwrap();
    let moves = GAME.line_moves(find("Salamagma"));
    for name in ["Cindrake", "Infernewt", "Salamagma"] {
        for &(_, m) in GAME.species(find(name)).learnset {
            assert!(moves.contains(&m), "{name}'s {}", GAME.move_data(m).name);
        }
    }
    let mut unique = moves.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), moves.len(), "each move once");
    // A base form only gets its own moves.
    assert_eq!(
        GAME.line_moves(find("Cindrake")).len(),
        GAME.species(find("Cindrake")).learnset.len()
    );
}

#[test]
fn there_is_a_choice_of_starters_with_three_stages_each() {
    assert_eq!(START.starters.len(), 3);
    for &s in START.starters {
        let mid = GAME.species(s).evolves.expect("starters evolve").into;
        assert!(
            GAME.species(mid).evolves.is_some(),
            "{} has a third stage",
            GAME.species(s).name
        );
    }
}

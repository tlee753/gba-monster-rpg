//! Walking around: the map, the player and NPCs, talking, warps, encounters and the start menu.

use alloc::{format, string::String, vec::Vec};

use agb::{
    display::{
        GraphicsFrame, Priority,
        object::Object,
        tiled::{InfiniteScrolledMap, RegularBackground, RegularBackgroundSize},
    },
    fixnum::vec2,
    input::Button,
};
use content::{GAME, MAPS, START};
use engine::{
    battle::{BattleKind, Outcome},
    data::ItemEffect,
    mon::{Mon, PARTY_SIZE},
    rng::Rng,
    save::SaveData,
    world::{Facing, MapData, NpcKind},
};

use crate::{
    battle,
    gfx::{CHARACTERS, Ctx, Menu, Rect, TILESET},
    menus, naming,
    save::Saves,
};

/// Where the player is drawn on screen (the camera follows them).
const PLAYER_SCREEN: (i32, i32) = (112, 68);
/// Frames to walk one tile.
const STEP_FRAMES: i32 = 8;

fn facing_frame(f: Facing) -> usize {
    match f {
        Facing::Down => 0,
        Facing::Up => 2,
        Facing::Left => 4,
        Facing::Right => 6,
    }
}

pub struct World {
    map: &'static MapData,
    bg: InfiniteScrolledMap,
    npc_facing: Vec<Facing>,
    /// Pixel offset of the walk in progress, counting down to 0.
    walk: i32,
    /// Alternates which foot steps forward.
    stride: bool,
}

impl World {
    fn new(map_id: u16) -> Self {
        let map = &MAPS[map_id as usize];
        let bg = RegularBackground::new(
            Priority::P2,
            RegularBackgroundSize::Background32x32,
            TILESET.tiles.format(),
        );
        Self {
            map,
            bg: InfiniteScrolledMap::new(bg),
            npc_facing: map.npcs.iter().map(|n| n.facing).collect(),
            walk: 0,
            stride: false,
        }
    }

    /// Player's pixel position, including a walk in progress.
    fn player_px(state: &SaveData, walk: i32) -> (i32, i32) {
        let (dx, dy) = state.facing.delta();
        (state.x * 16 - dx * walk, state.y * 16 - dy * walk)
    }

    fn update_scroll(&mut self, state: &SaveData) {
        let (px, py) = Self::player_px(state, self.walk);
        let map = self.map;
        self.bg
            .set_scroll_pos(vec2(px - PLAYER_SCREEN.0, py - PLAYER_SCREEN.1), move |p| {
                let (mx, my) = (p.x.div_euclid(2), p.y.div_euclid(2));
                let metatile = map.tile(mx, my) as usize;
                let index = metatile * 4 + (p.y.rem_euclid(2) * 2 + p.x.rem_euclid(2)) as usize;
                (&TILESET.tiles, TILESET.tile_settings[index])
            });
    }

    fn draw(&self, state: &SaveData, frame: &mut GraphicsFrame) {
        if self.bg.show_if_done(frame).is_none() {
            return;
        }
        let (px, py) = Self::player_px(state, self.walk);
        let camera = (px - PLAYER_SCREEN.0, py - PLAYER_SCREEN.1);
        for (npc, facing) in self.map.npcs.iter().zip(&self.npc_facing) {
            let (x, y) = (npc.x * 16 - camera.0, npc.y * 16 - camera.1);
            if x > -16 && x < 240 && y > -16 && y < 160 {
                let sprite = CHARACTERS[npc.sprite as usize].sprite(facing_frame(*facing));
                Object::new(sprite)
                    .set_pos((x, y - 2))
                    .set_priority(Priority::P2)
                    .show(frame);
            }
        }
        // Mid-step shows the stepping frame; facing up or down, alternate steps mirror it so
        // the feet alternate.
        let mid_step = (5..=12).contains(&self.walk);
        let vertical = matches!(state.facing, Facing::Up | Facing::Down);
        let sprite = CHARACTERS[0].sprite(facing_frame(state.facing) + mid_step as usize);
        Object::new(sprite)
            .set_pos((PLAYER_SCREEN.0, PLAYER_SCREEN.1 - 2))
            .set_hflip(mid_step && vertical && self.stride)
            .set_priority(Priority::P2)
            .show(frame);
    }
}

fn held_direction(ctx: &Ctx) -> Option<Facing> {
    let i = &ctx.input;
    if i.is_pressed(Button::Up) {
        Some(Facing::Up)
    } else if i.is_pressed(Button::Down) {
        Some(Facing::Down)
    } else if i.is_pressed(Button::Left) {
        Some(Facing::Left)
    } else if i.is_pressed(Button::Right) {
        Some(Facing::Right)
    } else {
        None
    }
}

/// Plays dialogue lines over the world.
fn say(ctx: &mut Ctx, world: &World, state: &SaveData, lines: &[&str]) {
    for line in lines {
        ctx.message(line, &mut |f| world.draw(state, f));
    }
    ctx.clear_screen();
}

fn heal_party(state: &mut SaveData) {
    for m in &mut state.party {
        m.restore(&GAME);
    }
}

fn new_mon(species: u16, level: u8) -> Mon {
    Mon::new(&GAME, species, level)
}

/// After a battle: store the party, add a caught monster, handle losing.
fn after_battle(
    ctx: &mut Ctx,
    world: &mut World,
    state: &mut SaveData,
    result: battle::BattleResult,
) {
    state.party = result.party;
    if let Some(mut caught) = result.caught {
        let name = GAME.species(caught.species).name;
        if state.party.len() < PARTY_SIZE {
            caught.nickname = naming::offer_nickname(ctx, name, &mut |f| world.draw(state, f));
            let joined = format!("{} joined your team!", caught.name(&GAME));
            state.party.push(caught);
            say(ctx, world, state, &[&joined]);
        } else {
            // There is no storage system in the template yet; see README.
            say(
                ctx,
                world,
                state,
                &[&format!("Your team is full, so {name} was released.")],
            );
        }
    }
    if result.outcome == Outcome::Lost {
        heal_party(state);
        state.map = START.heal_map;
        state.x = START.heal_x;
        state.y = START.heal_y;
        state.facing = Facing::Down;
        *world = World::new(state.map);
        world.update_scroll(state);
        say(
            ctx,
            world,
            state,
            &[
                "You hurried back to safety...",
                "Your team has been healed.",
            ],
        );
    }
}

fn talk(ctx: &mut Ctx, world: &mut World, state: &mut SaveData, npc_index: usize) {
    let npc = world.map.npcs[npc_index];
    world.npc_facing[npc_index] = state.facing.opposite();
    match npc.kind {
        NpcKind::Talk => say(ctx, world, state, npc.lines),
        NpcKind::Healer => {
            say(ctx, world, state, npc.lines);
            heal_party(state);
            say(ctx, world, state, &["Your team is fully healed!"]);
        }
        NpcKind::GiveItem {
            item,
            count,
            after_lines,
            flag,
        } => {
            if flag.is_some_and(|f| state.flags.get(f)) {
                say(ctx, world, state, after_lines);
            } else {
                say(ctx, world, state, npc.lines);
                state.bag.add(item, count);
                if let Some(f) = flag {
                    state.flags.set(f);
                }
                say(
                    ctx,
                    world,
                    state,
                    &[&format!("You received {count} {}!", GAME.item(item).name)],
                );
            }
        }
        NpcKind::Trainer {
            name,
            team,
            defeated_lines,
            flag,
        } => {
            if state.flags.get(flag) {
                say(ctx, world, state, defeated_lines);
                return;
            }
            say(ctx, world, state, npc.lines);
            let foes = team.iter().map(|t| new_mon(t.species, t.level)).collect();
            let party = core::mem::take(&mut state.party);
            let result = battle::run(
                ctx,
                BattleKind::Trainer,
                Some(format!("{name} wants to battle!")),
                party,
                foes,
                &mut state.bag,
            );
            let won = result.outcome == Outcome::Won;
            after_battle(ctx, world, state, result);
            if won {
                state.flags.set(flag);
                say(ctx, world, state, defeated_lines);
            }
        }
    }
}

fn start_menu(ctx: &mut Ctx, world: &mut World, state: &mut SaveData, saves: &mut Saves) {
    let mut pos = ctx.memory.start_menu;
    loop {
        let options: Vec<String> = ["Team", "Bag", "Save", "Close"]
            .iter()
            .map(|s| String::from(*s))
            .collect();
        let Some(choice) = ctx.choose(
            &Menu::list(Rect::new(21, 0, 9, 10), &options)
                .start_at(pos)
                .cancellable(true),
            &mut |f| world.draw(state, f),
        ) else {
            break;
        };
        pos = choice;
        ctx.memory.start_menu = choice;
        match choice {
            0 => {
                // The scene only needs the player's position, so the party can be lent out.
                let mut party = core::mem::take(&mut state.party);
                menus::team(ctx, &mut party, &mut |f| world.draw(state, f));
                state.party = party;
            }
            1 => {
                let Some(item) = menus::bag(ctx, &state.bag, &mut |f| world.draw(state, f)) else {
                    continue;
                };
                if matches!(GAME.item(item).effect, ItemEffect::Capture { .. }) {
                    say(ctx, world, state, &["That's for battles."]);
                    continue;
                }
                let Some(i) = menus::party(
                    ctx,
                    &state.party,
                    "Use it on which monster?",
                    true,
                    &mut |f| world.draw(state, f),
                ) else {
                    continue;
                };
                if state.party[i].use_item(&GAME, item) {
                    state.bag.take(item);
                    let m = &state.party[i];
                    let name = m.name(&GAME);
                    let used = format!("You used {} on {name}.", GAME.item(item).name);
                    let grew = format!("{name} grew to Lv{}!", m.level);
                    let lines: &[&str] = if matches!(GAME.item(item).effect, ItemEffect::LevelUp) {
                        &[&used, &grew]
                    } else {
                        &[&used]
                    };
                    say(ctx, world, state, lines);
                } else {
                    say(ctx, world, state, &["It won't have any effect."]);
                }
            }
            2 => {
                let ok = saves.write(state);
                ctx.clear_screen();
                say(
                    ctx,
                    world,
                    state,
                    &[if ok {
                        "Your progress was saved."
                    } else {
                        "Saving failed."
                    }],
                );
            }
            _ => break,
        }
    }
    ctx.clear_screen();
}

/// Runs the overworld forever (the game never returns to the title screen).
pub fn run(ctx: &mut Ctx, mut state: SaveData, saves: &mut Saves) -> ! {
    let mut world = World::new(state.map);
    let mut rng = Rng::new(ctx.frame_count | 1);
    ctx.clear_screen();
    loop {
        world.update_scroll(&state);
        ctx.present(&mut |f| world.draw(&state, f));

        if world.walk > 0 {
            world.walk -= 16 / STEP_FRAMES;
            if world.walk > 0 {
                continue;
            }
            // Arrived on a new tile.
            world.stride = !world.stride;
            if let Some(warp) = world.map.warp_at(state.x, state.y) {
                state.map = warp.to_map;
                state.x = warp.to_x;
                state.y = warp.to_y;
                world = World::new(state.map);
                continue;
            }
            if let Some((species, level)) = world.map.roll_encounter(state.x, state.y, &mut rng) {
                let wild = alloc::vec![new_mon(species, level)];
                let party = core::mem::take(&mut state.party);
                let result = battle::run(ctx, BattleKind::Wild, None, party, wild, &mut state.bag);
                after_battle(ctx, &mut world, &mut state, result);
                continue;
            }
        }

        if ctx.pressed(Button::Start) {
            start_menu(ctx, &mut world, &mut state, saves);
            continue;
        }
        if ctx.pressed(Button::A) {
            let (dx, dy) = state.facing.delta();
            let (tx, ty) = (state.x + dx, state.y + dy);
            if let Some(i) = world.map.npc_at(tx, ty) {
                talk(ctx, &mut world, &mut state, i);
                continue;
            }
            if let Some(sign) = world.map.sign_at(tx, ty) {
                say(ctx, &world, &state, sign.lines);
                continue;
            }
        }
        if let Some(dir) = held_direction(ctx) {
            state.facing = dir;
            let (dx, dy) = dir.delta();
            let (tx, ty) = (state.x + dx, state.y + dy);
            if world.map.can_walk(tx, ty) || world.map.warp_at(tx, ty).is_some() {
                state.x = tx;
                state.y = ty;
                world.walk = 16;
            }
        }
    }
}

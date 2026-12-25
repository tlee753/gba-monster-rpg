//! Walking around: the map, the player and NPCs, talking, warps, encounters and the start menu.

use alloc::{format, string::String, vec::Vec};

use agb::{
    display::{
        GraphicsFrame, Priority,
        object::Object,
        tiled::{
            InfiniteScrolledMap, PartialUpdateStatus, RegularBackground, RegularBackgroundSize,
        },
    },
    fixnum::vec2,
    input::Button,
};
use content::{GAME, MAPS};
use engine::{
    battle::{BattleKind, Outcome},
    data::ItemEffect,
    mon::{MAX_LEVEL, Mon, PARTY_SIZE, Progress},
    rng::Rng,
    save::SaveData,
    world::{Facing, MapData, NpcKind},
};

use crate::{
    battle, card, dex, evolve,
    gfx::{self, CHARACTERS, Ctx, Menu, Rect},
    menus, naming, pc, region,
    save::Saves,
    shop, tutor,
};

/// Where the player is drawn on screen (the camera follows them).
const PLAYER_SCREEN: (i32, i32) = (112, 68);
/// Frames to walk one tile, and to run one (B toggles running).
const STEP_FRAMES: i32 = 8;
const RUN_STEP_FRAMES: i32 = 4;

fn facing_frame(f: Facing) -> usize {
    match f {
        Facing::Down => 0,
        Facing::Up => 2,
        Facing::Left => 4,
        Facing::Right => 6,
    }
}

pub struct World {
    id: u16,
    map: &'static MapData,
    /// The tileset (and palette) of the map's area.
    area: &'static gfx::Area,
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
        Self {
            id: map_id,
            map,
            area: gfx::area(map_id),
            bg: Self::empty_map(),
            npc_facing: map.npcs.iter().map(|n| n.facing).collect(),
            walk: 0,
            stride: false,
        }
    }

    fn empty_map() -> InfiniteScrolledMap {
        InfiniteScrolledMap::new(RegularBackground::new(
            Priority::P2,
            RegularBackgroundSize::Background32x32,
            gfx::AREAS[0].tileset.tiles.format(),
        ))
    }

    /// Loads the palette of the map's area (with a blank frame first, if it changes).
    fn use_palette(&self, ctx: &mut Ctx) {
        ctx.set_palette(gfx::Palette::of_map(self.id));
    }

    /// Frees the map's tiles (a battle backdrop needs the video memory), then shows one empty
    /// frame so nothing allocates over them while they are still on screen.
    fn unload(&mut self, ctx: &mut Ctx) {
        self.bg = Self::empty_map();
        ctx.present(&mut |_| {});
    }

    /// Fills the map in again after [`World::unload`], showing nothing until it is done.
    fn reload(&mut self, ctx: &mut Ctx, state: &SaveData) {
        // One empty frame first: what was on screen (the battle) has just been freed.
        ctx.present(&mut |_| {});
        self.use_palette(ctx);
        loop {
            self.update_scroll(state);
            ctx.present(&mut |f| self.draw(state, f));
            if self.bg.partial_update_status() != PartialUpdateStatus::Continue {
                break;
            }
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
        let tileset = self.area.tileset;
        self.bg
            .set_scroll_pos(vec2(px - PLAYER_SCREEN.0, py - PLAYER_SCREEN.1), move |p| {
                let (mx, my) = (p.x.div_euclid(2), p.y.div_euclid(2));
                let metatile = map.tile(mx, my) as usize;
                let index = metatile * 4 + (p.y.rem_euclid(2) * 2 + p.x.rem_euclid(2)) as usize;
                (&tileset.tiles, tileset.tile_settings[index])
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
        // Mid-step shows the stepping frame; facing up or down, alternate steps use the frames
        // on the other foot (8 and 9) so the feet alternate.
        let mid_step = (5..=12).contains(&self.walk);
        let other_foot = match state.facing {
            Facing::Down => Some(8),
            Facing::Up => Some(9),
            _ => None,
        }
        .filter(|_| mid_step && self.stride);
        let index = other_foot.unwrap_or(facing_frame(state.facing) + mid_step as usize);
        let sprite = CHARACTERS[0].sprite(index);
        Object::new(sprite)
            .set_pos((PLAYER_SCREEN.0, PLAYER_SCREEN.1 - 2))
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

/// Offers party member `index` each of `moves` in turn (asking which to forget when full).
fn teach_moves(
    ctx: &mut Ctx,
    world: &mut World,
    state: &mut SaveData,
    index: usize,
    moves: &[engine::data::MoveId],
) {
    // The scene only needs the player's position, so the party can be lent out.
    let mut party = core::mem::take(&mut state.party);
    for &id in moves {
        menus::learn_move(ctx, &mut party[index], id, &mut |f| world.draw(state, f));
    }
    state.party = party;
}

/// Offers to evolve every party member whose level has reached its evolution.
fn offer_evolutions(ctx: &mut Ctx, world: &mut World, state: &mut SaveData) {
    let mut party = core::mem::take(&mut state.party);
    for m in &mut party {
        if let Some(into) = m.evolution(&GAME)
            && evolve::offer(ctx, m, into, &mut |f| world.draw(state, f))
        {
            state.player.seen.insert(into);
            state.player.caught.insert(into);
        }
    }
    state.party = party;
}

/// After a battle: store the party, add a caught monster, handle losing.
/// Runs a battle with the map unloaded, since the backdrop needs its video memory.
fn fight(
    ctx: &mut Ctx,
    world: &mut World,
    state: &mut SaveData,
    kind: BattleKind,
    intro: Option<String>,
    foes: Vec<Mon>,
) -> battle::BattleResult {
    world.unload(ctx);
    let party = core::mem::take(&mut state.party);
    let result = battle::run(
        ctx,
        kind,
        world.map.backdrop,
        intro,
        party,
        foes,
        &mut state.bag,
    );
    world.reload(ctx, state);
    result
}

fn after_battle(
    ctx: &mut Ctx,
    world: &mut World,
    state: &mut SaveData,
    result: battle::BattleResult,
) {
    state.party = result.party;
    for &s in &result.seen {
        state.player.seen.insert(s);
    }
    if let Some(mut caught) = result.caught {
        state.player.seen.insert(caught.species);
        state.player.caught.insert(caught.species);
        let name = GAME.species(caught.species).name;
        caught.nickname = naming::offer_nickname(ctx, name, &mut |f| world.draw(state, f));
        let shown = String::from(caught.name(&GAME));
        if state.party.len() < PARTY_SIZE {
            state.party.push(caught);
            say(ctx, world, state, &[&format!("{shown} joined your team!")]);
        } else {
            // A full team sends the catch to the PC's boxes.
            let line = match state.storage.deposit(ctx.memory.pc_box, caught) {
                Ok(b) => format!(
                    "Your team is full, so {shown} was sent to Box {} on the PC.",
                    b + 1
                ),
                Err(_) => format!("Every box is full, so {shown} was released."),
            };
            say(ctx, world, state, &[&line]);
        }
    }
    if result.outcome == Outcome::Lost {
        heal_party(state);
        // Losing to anyone in the League means starting its challenge again.
        // (League rooms have no wild monsters, so a loss there was to its trainer.)
        let league_lost = world
            .map
            .npcs
            .iter()
            .any(|n| matches!(n.kind, NpcKind::Trainer { league: true, .. }));
        if league_lost {
            reset_league(state);
        }
        (state.map, state.x, state.y) = world.map.respawn;
        state.facing = Facing::Down;
        world.unload(ctx);
        *world = World::new(state.map);
        world.reload(ctx, state);
        say(
            ctx,
            world,
            state,
            &["You hurried back to safety. Your team was healed."],
        );
    } else {
        // Levels gained in battle can make a monster ready to evolve.
        offer_evolutions(ctx, world, state);
    }
}

/// Clears every League trainer's flag: the Elites and the Champion fight again, and their
/// doors lock until each is beaten.
fn reset_league(state: &mut SaveData) {
    for npc in MAPS.iter().flat_map(|m| m.npcs) {
        if let NpcKind::Trainer {
            league: true, flag, ..
        } = npc.kind
        {
            state.flags.clear(flag);
        }
    }
}

fn talk(ctx: &mut Ctx, world: &mut World, state: &mut SaveData, npc_index: usize) {
    let npc = world.map.npcs[npc_index];
    world.npc_facing[npc_index] = state.facing.opposite();
    match npc.kind {
        NpcKind::Talk => say(ctx, world, state, npc.lines),
        NpcKind::Healer => {
            heal_party(state);
            say(ctx, world, state, &["Your team was healed."]);
        }
        NpcKind::GiveItem {
            items,
            after_lines,
            flag,
        } => {
            if flag.is_some_and(|f| state.flags.get(f)) {
                say(ctx, world, state, after_lines);
            } else {
                say(ctx, world, state, npc.lines);
                let mut got: Vec<String> = Vec::new();
                for &(item, count) in items {
                    state.bag.add(item, count);
                    got.push(format!("{count} {}", GAME.item(item).name));
                }
                if let Some(f) = flag {
                    state.flags.set(f);
                }
                // "a", "a and b", "a, b and c".
                let list = match got.split_last() {
                    Some((last, rest)) if !rest.is_empty() => {
                        format!("{} and {last}", rest.join(", "))
                    }
                    _ => got.concat(),
                };
                say(ctx, world, state, &[&format!("You received {list}!")]);
            }
        }
        NpcKind::CompleteDex => {
            say(ctx, world, state, npc.lines);
            for s in 0..GAME.species.len() as engine::data::SpeciesId {
                state.player.seen.insert(s);
                state.player.caught.insert(s);
            }
            say(ctx, world, state, &["Every species is in your Dex!"]);
        }
        NpcKind::MoveRelearner => {
            say(ctx, world, state, npc.lines);
            // As with the shop, the scene only needs the player's position.
            let mut party = core::mem::take(&mut state.party);
            tutor::run(ctx, &mut party, &mut |f| world.draw(state, f));
            state.party = party;
            say(
                ctx,
                world,
                state,
                &["Come back whenever one needs reminding."],
            );
        }
        NpcKind::Shop { items } => {
            say(ctx, world, state, npc.lines);
            // The scene only needs the player's position, so the bag and money can be lent out.
            let mut bag = core::mem::take(&mut state.bag);
            let mut money = state.player.money;
            shop::run(ctx, items, &mut money, &mut bag, &mut |f| {
                world.draw(state, f)
            });
            state.bag = bag;
            state.player.money = money;
            say(ctx, world, state, &["Please come again!"]);
        }
        NpcKind::Trainer {
            name,
            team,
            defeated_lines,
            flag,
            badge,
            ..
        } => {
            if state.flags.get(flag) {
                say(ctx, world, state, defeated_lines);
                return;
            }
            say(ctx, world, state, npc.lines);
            let foes = team.iter().map(|t| new_mon(t.species, t.level)).collect();
            let result = fight(
                ctx,
                world,
                state,
                BattleKind::Trainer,
                Some(format!("{name} wants to battle!")),
                foes,
            );
            let won = result.outcome == Outcome::Won;
            after_battle(ctx, world, state, result);
            if won {
                state.flags.set(flag);
                // Prize money: 20 per level of the trainer's team.
                let prize: u32 = team.iter().map(|t| t.level as u32 * 20).sum();
                state.player.money = state.player.money.saturating_add(prize);
                let mut lines: Vec<String> =
                    defeated_lines.iter().map(|l| String::from(*l)).collect();
                lines.push(format!("You got ${prize} for winning."));
                if let Some(b) = badge {
                    state.player.badges |= 1 << b;
                    lines.push(format!("You received the {}!", content::BADGES[b as usize]));
                }
                let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
                say(ctx, world, state, &refs);
            }
        }
    }
}

fn start_menu(ctx: &mut Ctx, world: &mut World, state: &mut SaveData, saves: &mut Saves) {
    let mut pos = ctx.memory.start_menu;
    loop {
        let options: Vec<String> = ["Team", "Bag", "Dex", "Map", "Card", "Save", "Close"]
            .iter()
            .map(|s| String::from(*s))
            .collect();
        let Some(choice) = ctx.choose(
            &Menu::list(Rect::new(21, 0, 9, 16), &options)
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
                let level_up = matches!(GAME.item(item).effect, ItemEffect::LevelUp);
                // Level-up items can be used several at once, up to the level cap.
                let mut count = 1;
                if level_up {
                    let room = MAX_LEVEL.saturating_sub(state.party[i].level);
                    let max = state.bag.count(item).min(room);
                    if max > 1 {
                        let prompt = format!("Use how many {}?", GAME.item(item).name);
                        let Some(n) =
                            menus::quantity(ctx, &prompt, max, &mut |f| world.draw(state, f))
                        else {
                            continue;
                        };
                        count = n;
                    }
                }
                let mut used = 0;
                // Moves reached on the way up, offered once the candies are used.
                let mut new_moves = Vec::new();
                if level_up {
                    while used < count && state.party[i].level < MAX_LEVEL {
                        let m = &mut state.party[i];
                        for step in m.add_exp(&GAME, m.exp_to_next_level(&GAME)) {
                            if let Progress::NewMove(id) = step {
                                new_moves.push(id);
                            }
                        }
                        state.bag.take(item);
                        used += 1;
                    }
                } else {
                    while used < count && state.party[i].use_item(&GAME, item) {
                        state.bag.take(item);
                        used += 1;
                    }
                }
                if used > 0 {
                    let m = &state.party[i];
                    let name = m.name(&GAME);
                    let item_name = GAME.item(item).name;
                    let used_line = if used == 1 {
                        format!("You used {item_name} on {name}.")
                    } else {
                        format!("You used {used} {item_name} on {name}.")
                    };
                    let grew = format!("{name} grew to Lv{}!", m.level);
                    let lines: &[&str] = if level_up {
                        &[&used_line, &grew]
                    } else {
                        &[&used_line]
                    };
                    say(ctx, world, state, lines);
                    teach_moves(ctx, world, state, i, &new_moves);
                    offer_evolutions(ctx, world, state);
                } else {
                    say(ctx, world, state, &["It won't have any effect."]);
                }
            }
            2 => dex::show(ctx, &state.player),
            3 => {
                // The map art needs the overworld's video memory.
                world.unload(ctx);
                let fly = region::show(ctx, state);
                if let Some(map) = fly {
                    // Outside the healer's building (or in front of the healer).
                    state.map = map;
                    (state.x, state.y) = MAPS[map as usize].arrival;
                    state.facing = Facing::Down;
                    *world = World::new(state.map);
                }
                world.reload(ctx, state);
                if fly.is_some() {
                    break;
                }
            }
            4 => card::show(ctx, &state.player),
            5 => {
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
    let mut running = false;
    ctx.clear_screen();
    world.use_palette(ctx);
    loop {
        state.player.visited.insert(state.map);
        world.update_scroll(&state);
        ctx.present(&mut |f| world.draw(&state, f));
        // After a warp the map takes some frames to fill in (the screen shows nothing until
        // it's done). Hold everything until then, or a held direction keeps walking the player
        // into the new map unseen.
        if world.bg.partial_update_status() == PartialUpdateStatus::Continue {
            continue;
        }

        // Checked before a step in progress returns early, so a press mid-step still counts.
        if ctx.pressed(Button::B) {
            running = !running;
        }
        if world.walk > 0 {
            let frames = if running {
                RUN_STEP_FRAMES
            } else {
                STEP_FRAMES
            };
            world.walk = (world.walk - 16 / frames).max(0);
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
                world.use_palette(ctx);
                // The trophy room after the Champion: the League is ready for a rematch.
                if world.map.resets_league {
                    reset_league(&mut state);
                }
                continue;
            }
            if let Some((species, level)) = world.map.roll_encounter(state.x, state.y, &mut rng) {
                let wild = alloc::vec![new_mon(species, level)];
                let result = fight(ctx, &mut world, &mut state, BattleKind::Wild, None, wild);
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
            if content::PC_TILE == Some(world.map.tile(tx, ty)) {
                let mut party = core::mem::take(&mut state.party);
                let mut storage = core::mem::take(&mut state.storage);
                pc::run(ctx, &mut party, &mut storage, &mut |f| {
                    world.draw(&state, f)
                });
                state.party = party;
                state.storage = storage;
                continue;
            }
        }
        if let Some(dir) = held_direction(ctx) {
            state.facing = dir;
            let (dx, dy) = dir.delta();
            let (tx, ty) = (state.x + dx, state.y + dy);
            if let Some(warp) = world.map.warp_at(tx, ty)
                && !warp.is_open(state.player.badge_count(), &state.flags)
            {
                let need = format!("You need {} badges to go this way.", warp.badges);
                let lines: Vec<&str> = if !warp.locked_lines.is_empty() {
                    warp.locked_lines.to_vec()
                } else if state.player.badge_count() < warp.badges as u32 {
                    alloc::vec![need.as_str()]
                } else {
                    alloc::vec!["The way is shut."]
                };
                say(ctx, &world, &state, &lines);
                continue;
            }
            if world.map.can_walk(tx, ty) || world.map.warp_at(tx, ty).is_some() {
                state.x = tx;
                state.y = ty;
                world.walk = 16;
            }
        }
    }
}

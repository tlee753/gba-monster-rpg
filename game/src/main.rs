//! A monster-collecting RPG template for the Game Boy Advance.
//!
//! The rules live in the `engine` crate and the game's data in `content`; this crate only draws
//! things and reads buttons.

#![no_std]
#![no_main]

extern crate alloc;

mod battle;
mod card;
mod dex;
mod evolve;
mod gfx;
mod learn;
mod menus;
mod naming;
mod overworld;
mod pc;
mod region;
mod save;
mod shop;
mod starter;
mod summary;
mod tutor;

use alloc::{string::String, vec::Vec};

use content::{GAME, START};
use engine::{
    mon::{Mon, Name},
    save::{Player, SaveData},
    world::{Bag, Flags},
};

use gfx::{Ctx, Menu, Rect, TextLayer};

/// The player's name if they leave it empty (and on the card for saves from before names).
pub const DEFAULT_PLAYER_NAME: &str = "Robin";

/// A new game with `starter` as the only member of the party.
fn new_game(starter: engine::data::SpeciesId) -> SaveData {
    let mut bag = Bag::default();
    for (item, count) in START.bag {
        bag.add(*item, *count);
    }
    let party: Vec<Mon> = alloc::vec![Mon::new(&GAME, starter, START.starter_level)];
    SaveData {
        map: START.map,
        x: START.x,
        y: START.y,
        facing: START.facing,
        player: Player::from_party(&party),
        party,
        bag,
        flags: Flags::default(),
        storage: Default::default(),
    }
}

fn title(ctx: &mut Ctx, has_save: bool) -> bool {
    ctx.clear_screen();
    for (y, line) in [(36, "MONSTER RPG TEMPLATE"), (52, "Built with agb")] {
        let w = TextLayer::width(line);
        ctx.text.print((240 - w) / 2, y, w + 2, 12, line);
    }
    // The version from game/Cargo.toml, as major.minor, in the bottom-right corner.
    let version = concat!(
        "v",
        env!("CARGO_PKG_VERSION_MAJOR"),
        ".",
        env!("CARGO_PKG_VERSION_MINOR")
    );
    let w = TextLayer::width(version);
    ctx.text.print(232 - w, 144, w + 2, 12, version);
    let mut options: Vec<String> = Vec::new();
    if has_save {
        options.push("Continue".into());
    }
    options.push("New Game".into());
    let choice = ctx.choose(
        &Menu::list(Rect::new(9, 11, 12, 2 + 2 * options.len() as i32), &options).centred(),
        &mut |_| {},
    );
    ctx.clear_screen();
    has_save && choice == Some(0)
}

#[agb::entry]
fn main(mut gba: agb::Gba) -> ! {
    let mut ctx = Ctx::new(gba.graphics.get());
    let mut saves = save::Saves::new(&mut gba.save);
    let saved = saves.load();
    let state = if title(&mut ctx, saved.is_some()) {
        // Saves from older builds don't load (see engine::save), so they start a new game.
        let mut state = saved.unwrap();
        // A save from before the maps were redrawn wakes up at its map's respawn spot.
        if state.x == engine::save::UNPLACED {
            (state.map, state.x, state.y) = content::MAPS[state.map as usize].respawn;
            state.facing = engine::world::Facing::Down;
        }
        state
    } else {
        let name = naming::enter_name(&mut ctx, "Your name?", Name::EMPTY, &mut |_| {});
        let mut state = new_game(starter::choose(&mut ctx));
        state.player.name = if name.is_empty() {
            Name::new(DEFAULT_PLAYER_NAME)
        } else {
            name
        };
        for m in &mut state.party {
            let species = GAME.species(m.species).name;
            m.nickname = naming::offer_nickname(&mut ctx, species, &mut |_| {});
        }
        state
    };
    overworld::run(&mut ctx, state, &mut saves)
}

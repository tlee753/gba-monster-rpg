//! A monster-collecting RPG template for the Game Boy Advance.
//!
//! The rules live in the `engine` crate and the game's data in `content`; this crate only draws
//! things and reads buttons.

#![no_std]
#![no_main]

extern crate alloc;

mod battle;
mod gfx;
mod menus;
mod naming;
mod overworld;
mod save;
mod summary;

use alloc::{string::String, vec::Vec};

use content::{GAME, START};
use engine::{
    mon::Mon,
    save::SaveData,
    world::{Bag, Flags},
};

use gfx::{Ctx, Menu, Rect};

fn new_game() -> SaveData {
    let mut bag = Bag::default();
    for (item, count) in START.bag {
        bag.add(*item, *count);
    }
    SaveData {
        map: START.map,
        x: START.x,
        y: START.y,
        facing: START.facing,
        party: START
            .party
            .iter()
            .map(|t| Mon::new(&GAME, t.species, t.level))
            .collect(),
        bag,
        flags: Flags::default(),
    }
}

fn title(ctx: &mut Ctx, has_save: bool) -> bool {
    ctx.clear_screen();
    ctx.ui.draw_box(Rect::new(3, 3, 24, 6));
    ctx.text.print(40, 36, 160, 12, "MONSTER RPG TEMPLATE");
    ctx.text.print(40, 52, 160, 12, "Built with agb");
    let mut options: Vec<String> = Vec::new();
    if has_save {
        options.push("Continue".into());
    }
    options.push("New Game".into());
    let choice = ctx.choose(
        &Menu::list(Rect::new(9, 11, 12, 2 + 2 * options.len() as i32), &options),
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
        saved.unwrap()
    } else {
        let mut state = new_game();
        for m in &mut state.party {
            let species = GAME.species(m.species).name;
            m.nickname = naming::offer_nickname(&mut ctx, species, &mut |_| {});
        }
        state
    };
    overworld::run(&mut ctx, state, &mut saves)
}

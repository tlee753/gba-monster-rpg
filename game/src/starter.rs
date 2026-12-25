//! Choosing a starter at the start of a new game: game.json's `starters`, each shown with its
//! sprite and types, then a yes/no to make sure.

use alloc::{format, string::String, vec::Vec};
use core::cell::Cell;

use agb::display::{GraphicsFrame, Priority, object::Object};
use content::{GAME, START};
use engine::data::SpeciesId;

use crate::{
    gfx::{Ctx, MESSAGE_BOX, MONSTER_FRONT, Menu, Pick, Rect, ui_tile},
    menus,
};

/// The box with the sprite and type badges, and the list of names beside it.
const PORTRAIT: Rect = Rect::new(0, 0, 14, 14);
const LIST: Rect = Rect::new(15, 0, 15, 8);
/// The type badges, one under the other, under the sprite.
const BADGE_X: i32 = 4;
const BADGE_Y: i32 = 9;

/// Asks which starter to take and returns it.
pub fn choose(ctx: &mut Ctx) -> SpeciesId {
    ctx.full_ui(choose_starter)
}

fn choose_starter(ctx: &mut Ctx) -> SpeciesId {
    let names: Vec<String> = START
        .starters
        .iter()
        .map(|&s| String::from(GAME.species(s).name))
        .collect();
    let current = Cell::new(0usize);
    let mut start = 0;
    loop {
        let mut scene = |f: &mut GraphicsFrame| {
            let species = GAME.species(START.starters[current.get()]);
            Object::new(MONSTER_FRONT[species.sprite as usize].sprite(0))
                .set_pos((24, 8))
                .set_priority(Priority::P1)
                .show(f);
        };
        ctx.clear_screen();
        ctx.ui.draw_box(PORTRAIT);
        ctx.show_message(
            MESSAGE_BOX,
            "Which monster will you take with you on your journey?",
            &mut scene,
        );
        let pick = ctx.pick(
            &Menu::list(LIST, &names).start_at(start),
            &mut scene,
            &mut |ctx, i| {
                current.set(i);
                draw_types(ctx, START.starters[i]);
            },
        );
        let Pick::Chosen(i) = pick else {
            continue;
        };
        start = i;
        current.set(i);
        let species = GAME.species(START.starters[i]);
        let types: Vec<&str> = species
            .types
            .iter()
            .map(|&t| GAME.types[t as usize].name)
            .collect();
        let prompt = format!("Take {}, the {} type?", species.name, types.join("/"));
        if menus::yes_no(ctx, &prompt, &mut scene) {
            ctx.clear_screen();
            return START.starters[i];
        }
    }
}

/// The species' type badges under the sprite (wiping the second one if it has a single type).
fn draw_types(ctx: &mut Ctx, species: SpeciesId) {
    let area = Rect::new(BADGE_X, BADGE_Y, 6, 4);
    for ty in area.y..area.y + area.h {
        for tx in area.x..area.x + area.w {
            ctx.ui.set(tx, ty, ui_tile::FILL);
        }
    }
    ctx.text.clear(area);
    for (k, &t) in GAME.species(species).types.iter().enumerate() {
        ctx.type_badge(BADGE_X, BADGE_Y + 2 * k as i32, t);
    }
}

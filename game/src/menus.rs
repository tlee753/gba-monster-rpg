//! Party and bag screens, shared by the overworld and battles.

use alloc::{format, string::String, vec, vec::Vec};

use agb::{display::GraphicsFrame, input::Button};
use content::GAME;
use engine::{data::ItemId, mon::Mon, world::Bag};

use crate::{
    gfx::{Ctx, MESSAGE_BOX, Menu, Pick, Rect, TextLayer},
    naming, summary,
};

type Scene<'a> = &'a mut dyn FnMut(&mut GraphicsFrame);

/// Lists the party and returns the chosen index. Clears the screen afterwards.
pub fn party(
    ctx: &mut Ctx,
    party: &[Mon],
    prompt: &str,
    cancel: bool,
    scene: Scene,
) -> Option<usize> {
    party_from(ctx, party, prompt, cancel, 0, scene)
}

/// [`party`] with the cursor starting on member `start`.
fn party_from(
    ctx: &mut Ctx,
    party: &[Mon],
    prompt: &str,
    cancel: bool,
    start: usize,
    scene: Scene,
) -> Option<usize> {
    let options: Vec<String> = party.iter().map(|m| String::from(m.name(&GAME))).collect();
    ctx.clear_screen();
    ctx.show_message(MESSAGE_BOX, prompt, scene);
    let rect = Rect::new(0, 0, 30, 2 + 2 * options.len() as i32);
    // The highlight covers only the names; the levels and HP bars beside them are drawn once,
    // after the menu has drawn its box.
    let mut drawn = false;
    let pick = ctx.pick(
        &Menu::list(rect, &options)
            .grid(1, PARTY_NAME_W * 8)
            .cancellable(cancel)
            .start_at(start),
        scene,
        &mut |ctx, _| {
            if !drawn {
                draw_party_details(ctx, party, rect);
                drawn = true;
            }
        },
    );
    ctx.clear_screen();
    match pick {
        Pick::Chosen(i) => Some(i),
        _ => None,
    }
}

/// Party rows: the name (the menu option) in this many tiles, the level right-aligned to the
/// end of tile column `PARTY_LEVEL_END`, then the HP bar to the box's right edge.
const PARTY_NAME_W: i32 = 12;
const PARTY_LEVEL_END: i32 = 16;

/// Each party member's level and HP bar (numbers inside at the right, status at the left), as
/// in battle.
fn draw_party_details(ctx: &mut Ctx, party: &[Mon], rect: Rect) {
    let bar_x = PARTY_LEVEL_END;
    let bar_w = rect.x + rect.w - 1 - bar_x;
    for (i, m) in party.iter().enumerate() {
        let ty = rect.y + 1 + 2 * i as i32;
        let level = format!("{}", m.level);
        let w = TextLayer::width(&level);
        ctx.text
            .print(PARTY_LEVEL_END * 8 - 6 - w, ty * 8, w + 2, 12, &level);
        let max = m.max_hp(&GAME);
        ctx.ui.big_hp_bar(bar_x, ty, bar_w, m.hp, max);
        let hp = format!("{}/{max}", m.hp);
        let w = TextLayer::width(&hp);
        ctx.text
            .print((bar_x + bar_w) * 8 - w - 2, ty * 8, w + 2, 12, &hp);
        if let Some(status) = m.status {
            let label = engine::text::status_label(status);
            ctx.text.print(
                bar_x * 8 + 3,
                ty * 8,
                TextLayer::width(label) + 2,
                12,
                label,
            );
        }
    }
}

/// Asks a yes/no question in the message box. B answers no.
pub fn yes_no(ctx: &mut Ctx, prompt: &str, scene: Scene) -> bool {
    ctx.clear_screen();
    ctx.show_message(MESSAGE_BOX, prompt, scene);
    let options = vec![String::from("Yes"), String::from("No")];
    let choice = ctx.choose(
        &Menu::list(Rect::new(22, 8, 8, 6), &options).cancellable(true),
        scene,
    );
    ctx.clear_screen();
    choice == Some(0)
}

/// Asks how many of something to use, from 1 to `max`, and returns `None` if B backs out.
/// UP/DOWN change the number by one (wrapping around), RIGHT/LEFT by ten.
pub fn quantity(ctx: &mut Ctx, prompt: &str, max: u8, scene: Scene) -> Option<u8> {
    let max = max.max(1) as i32;
    ctx.clear_screen();
    ctx.show_message(MESSAGE_BOX, prompt, scene);
    let rect = Rect::new(19, 10, 11, 4);
    ctx.ui.draw_box(rect);
    let (x, y) = rect.text_origin();
    let mut n = 1;
    let mut shown = 0;
    let choice = loop {
        if n != shown {
            ctx.text
                .print(x, y + 2, rect.w * 8 - 20, 12, &format!("x{n}  / {max}"));
            shown = n;
        }
        ctx.present(scene);
        if ctx.pressed(Button::A) {
            break Some(n as u8);
        }
        if ctx.pressed(Button::B) {
            break None;
        }
        if ctx.pressed(Button::Up) {
            n = if n >= max { 1 } else { n + 1 };
        }
        if ctx.pressed(Button::Down) {
            n = if n <= 1 { max } else { n - 1 };
        }
        if ctx.pressed(Button::Right) {
            n = (n + 10).min(max);
        }
        if ctx.pressed(Button::Left) {
            n = (n - 10).max(1);
        }
    };
    ctx.clear_screen();
    choice
}

/// The team screen from the start menu: look at, rename and reorder the party.
pub fn team(ctx: &mut Ctx, party: &mut [Mon], scene: Scene) {
    let mut pos = 0;
    while let Some(i) = party_from(ctx, party, "Choose a monster.", true, pos, scene) {
        pos = i;
        let name = String::from(party[i].name(&GAME));
        ctx.show_message(MESSAGE_BOX, &format!("What about {name}?"), scene);
        let options: Vec<String> = ["Summary", "Rename", "Switch"]
            .iter()
            .map(|s| String::from(*s))
            .collect();
        let choice = ctx.choose(
            &Menu::list(Rect::new(19, 6, 11, 8), &options).cancellable(true),
            scene,
        );
        ctx.clear_screen();
        match choice {
            Some(0) => pos = summary::show(ctx, party, i),
            Some(1) => {
                let species = GAME.species(party[i].species).name;
                party[i].nickname = naming::enter_name(
                    ctx,
                    &format!("Nickname for {species}?"),
                    party[i].nickname,
                    scene,
                );
            }
            Some(2) => {
                let prompt = format!("Switch {name} with which monster?");
                if let Some(j) = party_from(ctx, party, &prompt, true, i, scene) {
                    party.swap(i, j);
                    pos = j;
                }
            }
            _ => {}
        }
    }
}

/// Lists the bag and returns the chosen item.
pub fn bag(ctx: &mut Ctx, bag: &Bag, scene: Scene) -> Option<ItemId> {
    let mut items: Vec<(ItemId, u8)> = bag.0.clone();
    items.sort_by_key(|(item, _)| GAME.item(*item).name);
    ctx.clear_screen();
    if items.is_empty() {
        ctx.message("The bag is empty.", scene);
        ctx.clear_screen();
        return None;
    }
    let options: Vec<String> = items
        .iter()
        .map(|(item, count)| format!("{}  x{count}", GAME.item(*item).name))
        .collect();
    ctx.show_message(MESSAGE_BOX, "Use which item?", scene);
    let rect = Rect::new(0, 0, 30, 2 + 2 * options.len().min(6) as i32);
    // Start on the item chosen last time (it may have been used up).
    let start = ctx
        .memory
        .bag_item
        .and_then(|last| items.iter().position(|(item, _)| *item == last))
        .unwrap_or(0);
    let choice = ctx.choose(
        &Menu::list(rect, &options).cancellable(true).start_at(start),
        scene,
    );
    ctx.clear_screen();
    let item = choice.map(|i| items[i].0);
    if item.is_some() {
        ctx.memory.bag_item = item;
    }
    item
}

/// Teaches `move_id` to `mon` outside battle: straight away if it has a free slot, otherwise
/// after asking which move to forget (or to skip it). Says what happened.
pub fn learn_move(ctx: &mut Ctx, mon: &mut Mon, move_id: engine::data::MoveId, scene: Scene) {
    if mon.knows(move_id) {
        return;
    }
    let name = String::from(mon.name(&GAME));
    let new = GAME.move_data(move_id).name;
    if mon.try_learn(&GAME, move_id) {
        ctx.message(&format!("{name} learned {new}!"), scene);
        return;
    }
    ctx.message(
        &format!("{name} wants to learn {new}, but already knows four moves."),
        scene,
    );
    let mut options: Vec<String> = mon
        .moves
        .iter()
        .flatten()
        .map(|s| format!("Forget {}", GAME.move_data(s.id).name))
        .collect();
    options.push(format!("Don't learn {new}"));
    ctx.clear_screen();
    ctx.show_message(MESSAGE_BOX, "Which move should be forgotten?", scene);
    let pick = ctx.choose(&Menu::list(Rect::new(0, 0, 30, 12), &options), scene);
    ctx.clear_screen();
    let text = match pick {
        Some(slot) if slot < options.len() - 1 => {
            let old = mon.replace_move(&GAME, slot, move_id);
            let old = old.map_or("", |id| GAME.move_data(id).name);
            format!("{name} forgot {old} and learned {new}!")
        }
        _ => format!("{name} did not learn {new}."),
    };
    ctx.message(&text, scene);
}

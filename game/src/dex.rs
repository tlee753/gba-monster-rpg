//! The dex: every species, with the ones seen and caught marked. It lists them in
//! `GameData::dex_order`, so each evolution comes straight after the one it evolves from (and
//! is marked with an arrow), and numbers them in that order.
//!
//! A scrolling list on the right (UP/DOWN, held to scroll; L/R or LEFT/RIGHT a page), and the
//! selected species' sprite and types on the left once it has been seen. A on a seen species
//! opens its page (base stats, ability, every move it learns: `summary::show_species`). B
//! leaves.

use alloc::format;

use agb::{
    display::{GraphicsFrame, Priority, object::Object},
    input::Button,
};
use content::GAME;
use engine::{data::SpeciesId, save::Player};

use crate::{
    gfx::{
        self, Ctx, MONSTER_FRONT, REPEAT_DELAY, REPEAT_EVERY, Rect, SELECTED_PALETTE, TEXT_PALETTE,
        TextLayer,
    },
    summary,
};

const LEFT: Rect = Rect::new(0, 0, 11, 20);
const RIGHT: Rect = Rect::new(11, 0, 19, 20);
/// List rows: the first row's tile row, how many show at once, and their width in tiles.
const LIST_Y: i32 = 3;
const ROWS: usize = 8;
const ROW_X: i32 = 12;
const ROW_W: i32 = 17;
/// The tile column where names start.
const NAME_X: i32 = 18;
/// The tile column of the caught mark.
const MARK_X: i32 = 27;

/// Whether some species evolves into `species` (it isn't a base form).
fn is_evolution(species: SpeciesId) -> bool {
    GAME.species
        .iter()
        .any(|s| s.evolves.is_some_and(|e| e.into == species))
}

/// `order` is the dex's order (`GameData::dex_order`); `top` and `cursor` index into it.
fn draw(ctx: &mut Ctx, player: &Player, order: &[SpeciesId], top: usize, cursor: usize) {
    ctx.clear_screen();
    ctx.ui.draw_box(LEFT);
    ctx.ui.draw_box(RIGHT);
    let header = format!(
        "Seen {}    Caught {}",
        player.seen.len(),
        player.caught.len()
    );
    ctx.text
        .print(ROW_X * 8 + 6, 8, ROW_W * 8 - 12, 12, &header);

    let count = GAME.species.len();
    for row in 0..ROWS.min(count - top) {
        let id = top + row;
        let species = order[id];
        let ty = LIST_Y + 2 * row as i32;
        let selected = id == cursor;
        ctx.highlight(ROW_X, ty, ROW_W, selected);
        let palette = if selected {
            SELECTED_PALETTE
        } else {
            TEXT_PALETTE
        };
        let name = if player.seen.contains(species) {
            GAME.species(species).name
        } else {
            "-----"
        };
        // The number (with an arrow for an evolution), then the name in a column of its own.
        let number = if is_evolution(species) {
            format!("{:03} {}↳", id + 1, gfx::DIM)
        } else {
            format!("{:03}", id + 1)
        };
        let x = ROW_X * 8 + 6;
        ctx.text
            .print_in(palette, x, ty * 8, NAME_X * 8 - x, 12, &number);
        ctx.text.print_in(
            palette,
            NAME_X * 8,
            ty * 8,
            (MARK_X - 1 - NAME_X) * 8,
            12,
            name,
        );
        if player.caught.contains(species) {
            let mark = format!("{}●", gfx::GREEN);
            ctx.text
                .print_in(palette, MARK_X * 8, ty * 8, 12, 12, &mark);
        }
    }

    // The selected species, if it has been seen.
    let species = order[cursor];
    if player.seen.contains(species) {
        for (k, &t) in GAME.species(species).types.iter().enumerate() {
            ctx.type_badge(2, 11 + 2 * k as i32, t);
        }
        let label = if player.caught.contains(species) {
            "Caught"
        } else {
            "Seen"
        };
        let w = TextLayer::width(label);
        ctx.text.print((LEFT.w * 8 - w) / 2, 128, w + 2, 12, label);
    } else {
        let w = TextLayer::width("Unknown");
        ctx.text
            .print((LEFT.w * 8 - w) / 2, 96, w + 2, 12, "Unknown");
    }
}

/// Shows the dex until B is pressed.
pub fn show(ctx: &mut Ctx, player: &Player) {
    ctx.full_ui(|ctx| show_dex(ctx, player))
}

fn show_dex(ctx: &mut Ctx, player: &Player) {
    let order = GAME.dex_order();
    let count = order.len();
    let mut cursor = 0usize;
    let mut top = 0usize;
    let mut held = 0u32;
    loop {
        draw(ctx, player, &order, top, cursor);
        let species = order[cursor];
        let sprite = player
            .seen
            .contains(species)
            .then(|| MONSTER_FRONT[GAME.species(species).sprite as usize].sprite(0));
        let mut scene = |f: &mut GraphicsFrame| {
            if let Some(sprite) = sprite {
                Object::new(sprite)
                    .set_pos((12, 12))
                    .set_priority(Priority::P1)
                    .show(f);
            }
        };
        let step: isize = loop {
            ctx.present(&mut scene);
            if ctx.pressed(Button::B) {
                ctx.clear_screen();
                return;
            }
            // A opens a seen species' page; the cursor follows it if L/R moved there.
            if ctx.pressed(Button::A) && player.seen.contains(species) {
                let shown = summary::show_species(ctx, player, species);
                let at = order.iter().position(|&s| s == shown).unwrap_or(cursor);
                break at as isize - cursor as isize;
            }
            let page = ROWS as isize;
            if ctx.pressed(Button::L) || ctx.pressed(Button::Left) {
                break -page;
            }
            if ctx.pressed(Button::R) || ctx.pressed(Button::Right) {
                break page;
            }
            let dir = if ctx.input.is_pressed(Button::Up) {
                -1
            } else if ctx.input.is_pressed(Button::Down) {
                1
            } else {
                0
            };
            if dir == 0 {
                held = 0;
                continue;
            }
            held += 1;
            if held == 1 || (held > REPEAT_DELAY && held.is_multiple_of(REPEAT_EVERY)) {
                break dir;
            }
        };
        let next = (cursor as isize + step).clamp(0, count as isize - 1) as usize;
        cursor = next;
        if cursor < top {
            top = cursor;
        } else if cursor >= top + ROWS {
            top = cursor + 1 - ROWS;
        }
    }
}

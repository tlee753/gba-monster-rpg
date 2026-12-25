//! Choosing a move to forget for a new one. The new move sits above the four the monster
//! knows, each with its type and category badges, power and accuracy, so they can be
//! compared at a glance; below the new move, what it and the highlighted move do.

use alloc::{format, string::String, vec::Vec};

use agb::input::Button;
use content::GAME;
use engine::{data::MoveId, mon::Mon, text};

use crate::gfx::{BADGE_W, Ctx, DIM, GOLD, NORMAL, Rect, SELECTED_PALETTE, TextLayer};

const TOP: Rect = Rect::new(0, 0, 30, 10);
const LIST: Rect = Rect::new(0, 10, 30, 10);
/// A row's name (and highlight) fills this many tiles from tile column 1.
const NAME_W: i32 = 10;
const TYPE_X: i32 = 1 + NAME_W;
const CATEGORY_X: i32 = TYPE_X + BADGE_W;
/// Right edges, in pixels, of the power and accuracy columns.
const POWER_END: i32 = 204;
const ACCURACY_END: i32 = 228;
const NEW_ROW: i32 = 3;
const FIRST_ROW: i32 = 11;
const TEXT_W: i32 = 212;

fn power(power: u8) -> String {
    if power > 0 {
        format!("{power}")
    } else {
        String::from("-")
    }
}

fn accuracy(accuracy: u8) -> String {
    if accuracy > 0 {
        format!("{accuracy}")
    } else {
        String::from("-")
    }
}

fn right(ctx: &mut Ctx, end: i32, ty: i32, s: &str) {
    let w = TextLayer::width(s);
    ctx.text.print(end - w, ty * 8, w + 2, 12, s);
}

/// One move's row at tile row `ty`: name, type and category badges, power and accuracy.
fn draw_row(ctx: &mut Ctx, ty: i32, id: MoveId, selected: bool, new: bool) {
    let data = GAME.move_data(id);
    ctx.highlight(1, ty, NAME_W, selected);
    let palette = if selected {
        SELECTED_PALETTE
    } else {
        crate::gfx::TEXT_PALETTE
    };
    let name = if new {
        format!("{GOLD}{}", data.name)
    } else {
        String::from(data.name)
    };
    ctx.text
        .print_in(palette, 14, ty * 8, NAME_W * 8 - 8, 12, &name);
    if let Some(t) = data.typ {
        ctx.type_badge_raised(TYPE_X, ty, t, 1);
    }
    ctx.category_badge(CATEGORY_X, ty, data.category);
    right(ctx, POWER_END, ty, &power(data.power));
    right(ctx, ACCURACY_END, ty, &accuracy(data.accuracy));
}

/// The line under the new move describing `id` (PP `pp` of its maximum, if known).
fn draw_effects(ctx: &mut Ctx, ty: i32, label: &str, id: MoveId, pp: Option<u8>) {
    let data = GAME.move_data(id);
    let pp = match pp {
        Some(left) => format!("PP {left}/{}", data.pp),
        None => format!("PP {}", data.pp),
    };
    let line = format!("{label}{NORMAL} {pp}. {}", text::move_effects(data));
    ctx.text.print(14, ty * 8, TEXT_W, 12, &line);
}

/// Shows `new` against the moves `mon` knows and returns the slot to forget, or `None` if
/// the player keeps the moves they have (B).
pub fn choose_forget(ctx: &mut Ctx, mon: &Mon, new: MoveId) -> Option<usize> {
    ctx.full_ui(|ctx| compare(ctx, mon, new))
}

fn compare(ctx: &mut Ctx, mon: &Mon, new: MoveId) -> Option<usize> {
    let slots: Vec<(usize, MoveId, u8)> = mon
        .moves
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.map(|s| (i, s.id, s.pp)))
        .collect();
    if slots.is_empty() {
        return None;
    }
    let mut scene = |_: &mut agb::display::GraphicsFrame| {};
    ctx.clear_screen();
    ctx.ui.draw_box(TOP);
    ctx.ui.draw_box(LIST);
    ctx.text.print(14, 8, 64, 12, &format!("{DIM}New move"));
    ctx.text
        .print(80, 8, 96, 12, &format!("{DIM}B: don't learn"));
    right(ctx, POWER_END, 1, &format!("{DIM}Pow"));
    right(ctx, ACCURACY_END, 1, &format!("{DIM}Acc"));
    draw_row(ctx, NEW_ROW, new, false, true);
    draw_effects(ctx, 5, &format!("{GOLD}New"), new, None);
    for (k, &(_, id, _)) in slots.iter().enumerate() {
        draw_row(ctx, FIRST_ROW + 2 * k as i32, id, k == 0, false);
    }
    let mut cursor = 0;
    let show_cursor = |ctx: &mut Ctx, k: usize| {
        let (_, id, pp) = slots[k];
        draw_effects(ctx, 7, &format!("{DIM}Old"), id, Some(pp));
    };
    show_cursor(ctx, cursor);
    loop {
        ctx.present(&mut scene);
        if ctx.pressed(Button::A) {
            ctx.clear_screen();
            return Some(slots[cursor].0);
        }
        if ctx.pressed(Button::B) {
            ctx.clear_screen();
            return None;
        }
        let next = if ctx.pressed(Button::Up) {
            (cursor + slots.len() - 1) % slots.len()
        } else if ctx.pressed(Button::Down) {
            (cursor + 1) % slots.len()
        } else {
            continue;
        };
        draw_row(
            ctx,
            FIRST_ROW + 2 * cursor as i32,
            slots[cursor].1,
            false,
            false,
        );
        cursor = next;
        draw_row(
            ctx,
            FIRST_ROW + 2 * cursor as i32,
            slots[cursor].1,
            true,
            false,
        );
        show_cursor(ctx, cursor);
    }
}

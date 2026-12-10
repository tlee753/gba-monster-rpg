//! The nickname entry screen: a grid of letters to type a name with.

use alloc::{format, string::String};

use agb::{display::GraphicsFrame, input::Button};
use engine::mon::{NAME_LEN, Name};

use crate::gfx::{Ctx, Rect, SELECTED_PALETTE, TEXT_PALETTE, TextLayer};

const ROWS: [&str; 5] = [
    "ABCDEFGHIJKLM",
    "NOPQRSTUVWXYZ",
    "abcdefghijklm",
    "nopqrstuvwxyz",
    "0123456789.-'",
];
const COLS: usize = 13;
const CELLS: usize = COLS * ROWS.len();

const NAME_BOX: Rect = Rect::new(0, 0, 30, 5);
const GRID: Rect = Rect::new(0, 5, 30, 12);
const HINT: Rect = Rect::new(0, 17, 30, 3);

fn cell_char(i: usize) -> char {
    ROWS[i / COLS].as_bytes()[i % COLS] as char
}

/// Tile position of cell `i`: two tiles per letter, centred in the grid box.
fn cell_pos(i: usize) -> (i32, i32) {
    (
        2 + (i % COLS) as i32 * 2,
        GRID.y + 1 + (i / COLS) as i32 * 2,
    )
}

fn draw_cell(ctx: &mut Ctx, i: usize, selected: bool) {
    let (tx, ty) = cell_pos(i);
    ctx.highlight(tx, ty, 2, selected);
    let palette = if selected {
        SELECTED_PALETTE
    } else {
        TEXT_PALETTE
    };
    let mut buf = [0u8; 4];
    let letter = cell_char(i).encode_utf8(&mut buf);
    let w = TextLayer::width(letter);
    ctx.text
        .print_in(palette, tx * 8 + (16 - w) / 2, ty * 8, w + 2, 12, letter);
}

/// The prompt and the name are one text, so they can sit closer than two tile rows apart
/// (separate texts can't share a tile row) and both fit in the box.
fn draw_name(ctx: &mut Ctx, prompt: &str, name: &str) {
    ctx.text
        .print(10, 4, 160, 30, &format!("{prompt}\n{name}_"));
    ctx.text
        .print(184, 4, 40, 12, &format!("{}/{NAME_LEN}", name.len()));
}

/// Asks for a name, starting from `current`. START finishes; an empty name means none.
pub fn enter_name(
    ctx: &mut Ctx,
    prompt: &str,
    current: Name,
    scene: &mut dyn FnMut(&mut GraphicsFrame),
) -> Name {
    ctx.clear_screen();
    for r in [NAME_BOX, GRID, HINT] {
        ctx.ui.draw_box(r);
    }
    let (hx, hy) = HINT.text_origin();
    ctx.text
        .print(hx, hy, 210, 12, "B: delete   SELECT: space   START: done");

    let mut name = String::from(current.as_str());
    let mut cursor = 0;
    for i in 0..CELLS {
        draw_cell(ctx, i, i == cursor);
    }
    draw_name(ctx, prompt, &name);
    loop {
        ctx.present(scene);
        let before = cursor;
        let len_before = name.len();
        if ctx.pressed(Button::Start) {
            break;
        }
        if ctx.pressed(Button::A) && name.len() < NAME_LEN {
            name.push(cell_char(cursor));
        }
        if ctx.pressed(Button::Select) && !name.is_empty() && name.len() < NAME_LEN {
            name.push(' ');
        }
        if ctx.pressed(Button::B) {
            name.pop();
        }
        let (col, row) = (cursor % COLS, cursor / COLS);
        if ctx.pressed(Button::Right) {
            cursor = row * COLS + (col + 1) % COLS;
        }
        if ctx.pressed(Button::Left) {
            cursor = row * COLS + (col + COLS - 1) % COLS;
        }
        if ctx.pressed(Button::Down) {
            cursor = (cursor + COLS) % CELLS;
        }
        if ctx.pressed(Button::Up) {
            cursor = (cursor + CELLS - COLS) % CELLS;
        }
        if cursor != before {
            draw_cell(ctx, before, false);
            draw_cell(ctx, cursor, true);
        }
        if name.len() != len_before {
            draw_name(ctx, prompt, &name);
        }
    }
    ctx.clear_screen();
    Name::new(&name)
}

/// Asks whether to nickname `species_name`, and if so, for the nickname.
pub fn offer_nickname(
    ctx: &mut Ctx,
    species_name: &str,
    scene: &mut dyn FnMut(&mut GraphicsFrame),
) -> Name {
    if !crate::menus::yes_no(ctx, &format!("Give {species_name} a nickname?"), scene) {
        return Name::EMPTY;
    }
    enter_name(
        ctx,
        &format!("{species_name}'s nickname?"),
        Name::EMPTY,
        scene,
    )
}

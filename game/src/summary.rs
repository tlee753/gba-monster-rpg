//! A party member's summary: info and ability, stats, and moves (which can be reordered).
//!
//! Tabs in the top-right corner show the page. LEFT/RIGHT change page; L/R (and UP/DOWN outside the moves page) change monster; B leaves.
//! On the moves page, SELECT marks a move and A on another swaps them.

use alloc::{format, string::String, vec::Vec};

use agb::{
    display::{GraphicsFrame, Priority, object::Object},
    input::Button,
};
use content::GAME;
use engine::{
    data::Category,
    mon::{MAX_LEVEL, Mon, exp_for_level},
    text,
};

use crate::gfx::{
    BADGE_W, Ctx, MONSTER_FRONT, Menu, Pick, Rect, SELECTED_PALETTE, TEXT_PALETTE, TextLayer,
};

const TOP: Rect = Rect::new(0, 0, 30, 10);
const BOTTOM: Rect = Rect::new(0, 10, 30, 10);
/// Where the info beside the sprite starts, in pixels.
const INFO_X: i32 = 84;
/// Text rows in the bottom box, in pixels (one per two tile rows).
const LINES: [i32; 4] = [88, 104, 120, 136];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Info,
    Stats,
    Moves,
}

const PAGES: [Page; 3] = [Page::Info, Page::Stats, Page::Moves];

impl Page {
    fn title(self) -> &'static str {
        match self {
            Page::Info => "Info",
            Page::Stats => "Stats",
            Page::Moves => "Moves",
        }
    }
}

/// The page tabs, stacked down the top-right corner; the current one is highlighted.
const TABS_X: i32 = 23;
const TABS_W: i32 = 6;

fn draw_tabs(ctx: &mut Ctx, current: Page) {
    for (k, page) in PAGES.into_iter().enumerate() {
        let ty = 1 + 2 * k as i32;
        let selected = page == current;
        ctx.highlight(TABS_X, ty, TABS_W, selected);
        let palette = if selected {
            SELECTED_PALETTE
        } else {
            TEXT_PALETTE
        };
        let w = TextLayer::width(page.title());
        ctx.text.print_in(
            palette,
            TABS_X * 8 + (TABS_W * 8 - w) / 2,
            ty * 8,
            w + 2,
            12,
            page.title(),
        );
    }
}

enum Nav {
    Exit,
    Page(i32),
    Mon(i32),
    Stay,
}

fn nav_for(b: Button) -> Nav {
    match b {
        Button::Left => Nav::Page(-1),
        Button::Right => Nav::Page(1),
        Button::L | Button::Up => Nav::Mon(-1),
        Button::R | Button::Down => Nav::Mon(1),
        _ => Nav::Stay,
    }
}

/// Pixels of a 64-pixel exp bar filled towards the next level.
fn exp_px(m: &Mon) -> i32 {
    if m.level >= MAX_LEVEL {
        return 64;
    }
    let growth = GAME.species(m.species).growth;
    let (base, next) = (
        exp_for_level(growth, m.level),
        exp_for_level(growth, m.level + 1),
    );
    (m.exp.saturating_sub(base) as u64 * 64 / (next - base).max(1) as u64).min(64) as i32
}

fn draw_header(ctx: &mut Ctx, m: &Mon, page: Page) {
    ctx.clear_screen();
    ctx.ui.draw_box(TOP);
    ctx.ui.draw_box(BOTTOM);
    let sp = GAME.species(m.species);
    // Everything above the HP bar stops short of the tabs (tile column 23).
    ctx.text.print(INFO_X, 8, 88, 12, m.name(&GAME));
    draw_tabs(ctx, page);
    let status = m.status.map_or("", text::status_label);
    ctx.text.print(
        INFO_X,
        24,
        96,
        12,
        &format!("{}  Lv{}  {status}", sp.name, m.level),
    );
    if page == Page::Moves {
        return;
    }
    for (k, &t) in sp.types.iter().enumerate() {
        ctx.type_badge(10 + k as i32 * (BADGE_W + 1), 5, t);
    }
    let max = m.max_hp(&GAME);
    ctx.ui.hp_bar(10, 7, m.hp, max);
    ctx.text.print(152, 57, 60, 12, &format!("{}/{max}", m.hp));
    ctx.ui.exp_bar(10, 8, exp_px(m));
}

fn draw_info(ctx: &mut Ctx, m: &Mon) {
    let ability = GAME.ability(GAME.species(m.species).ability);
    ctx.text
        .print(10, LINES[0], 210, 12, &format!("Ability: {}", ability.name));
    ctx.text.print(10, LINES[1], 210, 28, ability.description);
    let next = if m.level >= MAX_LEVEL {
        String::from("Max level")
    } else {
        format!("Next level: {}", m.exp_to_next_level(&GAME))
    };
    ctx.text
        .print(10, LINES[3], 100, 12, &format!("Exp: {}", m.exp));
    ctx.text.print(120, LINES[3], 100, 12, &next);
}

fn draw_stats(ctx: &mut Ctx, m: &Mon) {
    let s = m.stats(&GAME);
    let b = GAME.species(m.species).base;
    let rows = [
        ("HP", s.hp, b.hp),
        ("Attack", s.atk, b.atk),
        ("Defense", s.def, b.def),
        ("Sp. Atk", s.spa, b.spa),
        ("Sp. Def", s.spd, b.spd),
        ("Speed", s.spe, b.spe),
    ];
    // Two columns of three; each piece of text starts on its own tile so none overlap.
    for (k, (label, value, base)) in rows.into_iter().enumerate() {
        let (x, y) = ((k / 3) as i32 * 112, LINES[k % 3]);
        ctx.text.print(x + 10, y, 44, 12, label);
        ctx.text.print(x + 58, y, 20, 12, &format!("{value}"));
        ctx.text.print(x + 82, y, 28, 12, &format!("({base})"));
    }
    let total: u32 = [b.hp, b.atk, b.def, b.spa, b.spd, b.spe]
        .iter()
        .map(|&v| v as u32)
        .sum();
    ctx.text.print(
        10,
        LINES[3],
        210,
        12,
        &format!("(Base stats)   Base total: {total}"),
    );
}

/// The moves page: each move's type badge and PP. The names are the menu's options.
fn draw_moves(ctx: &mut Ctx, m: &Mon) {
    for (k, slot) in m.moves.iter().flatten().enumerate() {
        let ty = BOTTOM.y + 1 + 2 * k as i32;
        let data = GAME.move_data(slot.id);
        if let Some(t) = data.typ {
            ctx.type_badge(14, ty, t);
        }
        ctx.text
            .print(164, ty * 8, 56, 12, &format!("PP {}/{}", slot.pp, data.pp));
    }
}

/// Details of the move in `slot`, beside the sprite.
fn draw_move_details(ctx: &mut Ctx, m: &Mon, slot: usize) {
    let Some(s) = m.moves[slot] else {
        return;
    };
    let data = GAME.move_data(s.id);
    let category = match data.category {
        Category::Physical => "Physical",
        Category::Special => "Special",
        Category::Status => "Status",
    };
    let power = if data.power > 0 {
        format!("Power {}", data.power)
    } else {
        String::from("Power -")
    };
    let accuracy = if data.accuracy > 0 {
        format!("Accuracy {}", data.accuracy)
    } else {
        String::from("Never misses")
    };
    ctx.text.print(INFO_X, 40, 96, 12, category);
    ctx.text
        .print(INFO_X, 56, 150, 12, &format!("{power}   {accuracy}"));
}

/// Shows party member `index` and returns the one being looked at when B is pressed.
///
/// The map isn't drawn behind it: its sprites would show through the boxes (on the GBA an
/// object earlier in OAM wins over a later one regardless of priority).
pub fn show(ctx: &mut Ctx, party: &mut [Mon], mut index: usize) -> usize {
    let mut page = 0;
    let mut move_cursor = 0;
    loop {
        let m = &party[index];
        let sprite = MONSTER_FRONT[GAME.species(m.species).sprite as usize].sprite(0);
        let mut scene = |f: &mut GraphicsFrame| {
            Object::new(sprite)
                .set_pos((8, 8))
                .set_priority(Priority::P1)
                .show(f);
        };
        draw_header(ctx, m, PAGES[page]);
        let mut swap = None;
        let nav = match PAGES[page] {
            Page::Info | Page::Stats => {
                if PAGES[page] == Page::Info {
                    draw_info(ctx, m);
                } else {
                    draw_stats(ctx, m);
                }
                loop {
                    ctx.present(&mut scene);
                    if ctx.pressed(Button::B) {
                        break Nav::Exit;
                    }
                    let pressed = [
                        Button::Left,
                        Button::Right,
                        Button::L,
                        Button::R,
                        Button::Up,
                        Button::Down,
                    ]
                    .into_iter()
                    .find(|&b| ctx.pressed(b));
                    if let Some(b) = pressed {
                        break nav_for(b);
                    }
                }
            }
            Page::Moves => {
                draw_moves(ctx, m);
                let names: Vec<String> = m
                    .moves
                    .iter()
                    .flatten()
                    .map(|s| String::from(GAME.move_data(s.id).name))
                    .collect();
                let menu = Menu::list(BOTTOM, &names)
                    .grid(1, 96)
                    .without_frame()
                    .reorderable(true)
                    .cancellable(true)
                    .start_at(move_cursor)
                    .exit_on(&[Button::Left, Button::Right, Button::L, Button::R]);
                match ctx.pick(&menu, &mut scene, &mut |ctx, i| {
                    draw_move_details(ctx, m, i)
                }) {
                    Pick::Chosen(i) => {
                        move_cursor = i;
                        Nav::Stay
                    }
                    Pick::Swap(a, b) => {
                        swap = Some((a, b));
                        move_cursor = b;
                        Nav::Stay
                    }
                    Pick::Cancelled => Nav::Exit,
                    Pick::Button(b, i) => {
                        move_cursor = i;
                        nav_for(b)
                    }
                }
            }
        };
        if let Some((a, b)) = swap {
            party[index].swap_moves(a, b);
        }
        match nav {
            Nav::Exit => break,
            Nav::Page(d) => page = (page as i32 + d).rem_euclid(PAGES.len() as i32) as usize,
            Nav::Mon(d) => {
                index = (index as i32 + d).rem_euclid(party.len() as i32) as usize;
                move_cursor = 0;
            }
            Nav::Stay => {}
        }
    }
    ctx.clear_screen();
    index
}

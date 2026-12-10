//! A party member's summary: info and ability, stats, and moves (which can be reordered).
//!
//! A row of tabs along the top shows the page. LEFT/RIGHT change page; L/R (and UP/DOWN
//! outside the moves page) change monster; B leaves.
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
/// Where the info beside the sprite starts, in pixels (tile column 10).
const INFO_X: i32 = 84;
/// The right edge of the text beside the sprite, in pixels.
const INFO_RIGHT: i32 = 232;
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

/// The page tabs, side by side along the top beside the sprite, in the order LEFT/RIGHT
/// visit them; the current one is highlighted.
const TABS_X: i32 = 10;
const TABS_Y: i32 = 1;
const TABS_W: i32 = 6;

fn draw_tabs(ctx: &mut Ctx, current: Page) {
    for (k, page) in PAGES.into_iter().enumerate() {
        let tx = TABS_X + k as i32 * TABS_W;
        let ty = TABS_Y;
        let selected = page == current;
        ctx.highlight(tx, ty, TABS_W, selected);
        let palette = if selected {
            SELECTED_PALETTE
        } else {
            TEXT_PALETTE
        };
        let w = TextLayer::width(page.title());
        ctx.text.print_in(
            palette,
            tx * 8 + (TABS_W * 8 - w) / 2,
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

/// The HP bar (two tiles tall, numbers inside) and the exp bar (set into the top box's bottom
/// edge) run from beside the sprite to the box's right edge.
const BAR_X: i32 = 10;
const BAR_W: i32 = TOP.w - 1 - BAR_X;
const HP_Y: i32 = 7;
/// Base stats fill their bar at this value.
const STAT_MAX: u32 = 150;
/// The stats page's rows: the first one's top, the gap between them in pixels (12, so all six
/// fit), and the tile column the bars start in.
const STAT_Y: i32 = 80;
const STAT_PITCH: i32 = 12;
const STAT_BAR_X: i32 = 11;

/// Pixels of a `w`-pixel exp bar filled towards the next level.
fn exp_px(m: &Mon, w: i32) -> i32 {
    if m.level >= MAX_LEVEL {
        return w;
    }
    let growth = GAME.species(m.species).growth;
    let (base, next) = (
        exp_for_level(growth, m.level),
        exp_for_level(growth, m.level + 1),
    );
    (m.exp.saturating_sub(base) as u64 * w as u64 / (next - base).max(1) as u64).min(w as u64)
        as i32
}

fn draw_header(ctx: &mut Ctx, m: &Mon, page: Page) {
    ctx.clear_screen();
    ctx.ui.draw_box(TOP);
    ctx.ui.draw_box(BOTTOM);
    let sp = GAME.species(m.species);
    draw_tabs(ctx, page);
    // Under the tabs: the name (with the species after a nickname, if it fits), and the level
    // and status at the right.
    let status = m.status.map_or("", text::status_label);
    let level = if status.is_empty() {
        format!("{}", m.level)
    } else {
        format!("{status}  {}", m.level)
    };
    let level_w = TextLayer::width(&level);
    let level_x = (INFO_RIGHT - level_w) & !7;
    let name_w = level_x - 8 - INFO_X;
    let mut name = String::from(m.name(&GAME));
    if !m.nickname.is_empty() {
        let both = format!("{name}  ({})", sp.name);
        if TextLayer::width(&both) <= name_w {
            name = both;
        }
    }
    ctx.text.print(INFO_X, 24, name_w, 12, &name);
    ctx.text.print(level_x, 24, level_w + 2, 12, &level);
    if page == Page::Moves {
        return;
    }
    for (k, &t) in sp.types.iter().enumerate() {
        ctx.type_badge_raised(10 + k as i32 * (BADGE_W + 1), 5, t, 1);
    }
    let max = m.max_hp(&GAME);
    ctx.ui.big_hp_bar(BAR_X, HP_Y, BAR_W, m.hp, max);
    let hp = format!("{}/{max}", m.hp);
    let w = TextLayer::width(&hp);
    ctx.text
        .print((BAR_X + BAR_W) * 8 - w - 2, HP_Y * 8, w + 2, 12, &hp);
}

fn draw_info(ctx: &mut Ctx, m: &Mon) {
    let ability = GAME.ability(GAME.species(m.species).ability);
    ctx.text
        .print(10, LINES[0], 210, 12, &format!("Ability: {}", ability.name));
    ctx.text.print(10, LINES[1], 210, 28, ability.description);
    // Along the bottom, the exp bar (blue, like the HP bar) with the exp still needed for the
    // next level inside it at the right.
    let (x, y, w) = (BOTTOM.x + 1, LINES[3] / 8, BOTTOM.w - 2);
    ctx.ui.big_exp_bar(x, y, w, exp_px(m, w * 8));
    let next = if m.level >= MAX_LEVEL {
        String::from("Max")
    } else {
        format!("{}", m.exp_to_next_level(&GAME))
    };
    let text_w = TextLayer::width(&next);
    ctx.text
        .print((x + w) * 8 - text_w - 2, y * 8, text_w + 2, 12, &next);
}

fn draw_stats(ctx: &mut Ctx, m: &Mon) {
    let s = m.stats(&GAME);
    let b = GAME.species(m.species).base;
    let rows = [
        ("HP", s.hp, b.hp),
        ("Atk", s.atk, b.atk),
        ("Def", s.def, b.def),
        ("SpA", s.spa, b.spa),
        ("SpD", s.spd, b.spd),
        ("Spe", s.spe, b.spe),
    ];
    // Six rows STAT_PITCH apart: the names, then the values, each column one piece of text
    // (rows this close share tile rows). On the right, each base stat as a bar out of
    // STAT_MAX, red when low to green when high, over a grey track.
    let labels: Vec<&str> = rows.iter().map(|r| r.0).collect();
    let values: Vec<String> = rows.iter().map(|r| format!("{}", r.1)).collect();
    let values: Vec<&str> = values.iter().map(String::as_str).collect();
    ctx.text.print_lines(10, STAT_Y, 36, STAT_PITCH, &labels);
    ctx.text.print_lines(48, STAT_Y, 32, STAT_PITCH, &values);
    for (k, row) in rows.iter().enumerate() {
        let band_y = STAT_Y + STAT_PITCH * k as i32 + 8;
        ctx.ui.stat_bar(
            STAT_BAR_X,
            band_y,
            BOTTOM.w - 1 - STAT_BAR_X,
            row.2 as u32,
            STAT_MAX,
        );
    }
}

/// The moves page: each move's type badge and PP. The names are the menu's options.
fn draw_moves(ctx: &mut Ctx, m: &Mon) {
    for (k, slot) in m.moves.iter().flatten().enumerate() {
        let ty = BOTTOM.y + 1 + 2 * k as i32;
        let data = GAME.move_data(slot.id);
        if let Some(t) = data.typ {
            ctx.type_badge_raised(14, ty, t, 1);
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

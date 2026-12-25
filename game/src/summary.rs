//! A party member's summary: info and ability, stats, and moves (which can be reordered).
//!
//! A row of tabs along the top shows the page. LEFT/RIGHT change page; L/R (and UP/DOWN
//! outside the moves page) change monster; B leaves.
//! On the moves page, SELECT marks a move and A on another swaps them.
//!
//! The dex's species page ([`show_species`]) uses the same layout for a species: its ability
//! and evolution, base stats, and every move it learns in a scrolling list.

use alloc::{format, string::String, vec::Vec};

use agb::{
    display::{GraphicsFrame, Priority, object::Object},
    input::Button,
};
use content::GAME;
use engine::{
    data::{MoveId, SpeciesId},
    mon::{MAX_LEVEL, Mon, exp_for_level},
    save::Player,
    text,
};

use crate::gfx::{
    BADGE_W, Ctx, MONSTER_FRONT, Menu, Pick, Rect, SELECTED_PALETTE, ScrollArea, TEXT_PALETTE,
    TextLayer, ui_tile,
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
        format!("{} to next level", m.exp_to_next_level(&GAME))
    };
    ctx.text.print(x * 8 + 4, y * 8, 40, 12, "Exp");
    let text_w = TextLayer::width(&next);
    ctx.text
        .print((x + w) * 8 - text_w - 2, y * 8, text_w + 2, 12, &next);
}

fn draw_stats(ctx: &mut Ctx, m: &Mon) {
    let s = m.stats(&GAME);
    let values = [s.hp, s.atk, s.def, s.spa, s.spd, s.spe];
    draw_stat_rows(ctx, values, GAME.species(m.species).base);
}

/// The six stats as rows: each one's name, `values`, and its base stat as a bar.
fn draw_stat_rows(ctx: &mut Ctx, values: [u16; 6], b: engine::data::BaseStats) {
    let bases = [b.hp, b.atk, b.def, b.spa, b.spd, b.spe];
    let names = ["HP", "Atk", "Def", "SpA", "SpD", "Spe"];
    let rows: Vec<(&str, u16, u8)> = (0..6).map(|k| (names[k], values[k], bases[k])).collect();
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
    if let Some(s) = m.moves[slot] {
        draw_move_info(ctx, s.id, false);
    }
}

/// A move's category badge (after its type badge, if `with_type`), power and accuracy,
/// beside the sprite.
fn draw_move_info(ctx: &mut Ctx, id: MoveId, with_type: bool) {
    let data = GAME.move_data(id);
    let mut x = INFO_X / 8;
    // Wipe the last move's details back to the plain box.
    for ty in 5..8 {
        for tx in x..TOP.w - 1 {
            ctx.ui.set(tx, ty, ui_tile::FILL);
        }
    }
    ctx.text.clear(Rect::new(x, 5, TOP.w - 1 - x, 3));
    if with_type && let Some(t) = data.typ {
        ctx.type_badge_raised(x, 5, t, 1);
        x += BADGE_W + 1;
    }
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
    ctx.category_badge(x, 5, data.category);
    ctx.text
        .print(INFO_X, 56, 150, 12, &format!("{power}   {accuracy}"));
}

/// Shows party member `index` and returns the one being looked at when B is pressed.
///
/// The map isn't drawn behind it: its sprites would show through the boxes (on the GBA an
/// object earlier in OAM wins over a later one regardless of priority).
pub fn show(ctx: &mut Ctx, party: &mut [Mon], index: usize) -> usize {
    ctx.full_ui(|ctx| show_party(ctx, party, index))
}

fn show_party(ctx: &mut Ctx, party: &mut [Mon], mut index: usize) -> usize {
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

/// The species page's moves list: every move learned, with the level.
const LEARNSET: ScrollArea = ScrollArea {
    x: 1,
    y: BOTTOM.y + 1,
    w: 27,
    rows: 4,
    right_w: 6,
};

/// The dex's page for `species` (which the player has seen): Info (ability, evolution),
/// Stats (base stats) and Moves (every move it learns, in a list to scroll through, with the
/// selected one's details at the top). LEFT/RIGHT change page; L/R (and UP/DOWN outside the
/// moves page, as in the party summary) change species, stepping over ones not yet seen. Returns the species last shown, for the dex's cursor.
pub fn show_species(ctx: &mut Ctx, player: &Player, species: SpeciesId) -> SpeciesId {
    ctx.full_ui(|ctx| show_one_species(ctx, player, species))
}

fn show_one_species(ctx: &mut Ctx, player: &Player, mut species: SpeciesId) -> SpeciesId {
    let mut page = 0;
    let mut move_cursor = 0;
    loop {
        let sp = GAME.species(species);
        let sprite = MONSTER_FRONT[sp.sprite as usize].sprite(0);
        let mut scene = |f: &mut GraphicsFrame| {
            Object::new(sprite)
                .set_pos((8, 8))
                .set_priority(Priority::P1)
                .show(f);
        };
        draw_species_header(ctx, species, PAGES[page]);
        let nav = match PAGES[page] {
            Page::Info | Page::Stats => {
                if PAGES[page] == Page::Info {
                    draw_species_info(ctx, species, player);
                } else {
                    draw_stat_rows(ctx, base_values(sp.base), sp.base);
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
                let options: Vec<(String, String)> = sp
                    .learnset
                    .iter()
                    .map(|&(level, id)| {
                        (String::from(GAME.move_data(id).name), format!("Lv {level}"))
                    })
                    .collect();
                let pick = ctx.scroll_list(
                    LEARNSET,
                    &options,
                    "No moves",
                    move_cursor,
                    &[Button::Left, Button::Right, Button::L, Button::R],
                    &mut scene,
                    &mut |ctx, i| draw_move_info(ctx, sp.learnset[i].1, true),
                );
                match pick {
                    Pick::Cancelled => Nav::Exit,
                    Pick::Chosen(i) => {
                        move_cursor = i;
                        Nav::Stay
                    }
                    Pick::Button(b, i) => {
                        move_cursor = i;
                        nav_for(b)
                    }
                    Pick::Swap(..) => Nav::Stay,
                }
            }
        };
        match nav {
            Nav::Exit => break,
            Nav::Page(d) => page = (page as i32 + d).rem_euclid(PAGES.len() as i32) as usize,
            Nav::Mon(d) => {
                species = next_seen(player, species, d);
                move_cursor = 0;
            }
            Nav::Stay => {}
        }
    }
    ctx.clear_screen();
    species
}

/// The next species the player has seen from `from` in dex order, one way or the other
/// (wrapping).
fn next_seen(player: &Player, from: SpeciesId, step: i32) -> SpeciesId {
    let order = GAME.dex_order();
    let n = order.len() as i32;
    let mut at = order.iter().position(|&s| s == from).unwrap_or(0) as i32;
    for _ in 0..n {
        at = (at + step).rem_euclid(n);
        if player.seen.contains(order[at as usize]) {
            return order[at as usize];
        }
    }
    from
}

/// `species`' number in the dex (from 1, in dex order).
fn dex_number(species: SpeciesId) -> usize {
    GAME.dex_order()
        .iter()
        .position(|&s| s == species)
        .unwrap_or(0)
        + 1
}

fn base_values(b: engine::data::BaseStats) -> [u16; 6] {
    [b.hp, b.atk, b.def, b.spa, b.spd, b.spe].map(u16::from)
}

/// The tabs, then the species' name with its dex number at the right, and on the Info and
/// Stats pages its types (the Moves page puts the selected move there instead).
fn draw_species_header(ctx: &mut Ctx, species: SpeciesId, page: Page) {
    ctx.clear_screen();
    ctx.ui.draw_box(TOP);
    ctx.ui.draw_box(BOTTOM);
    draw_tabs(ctx, page);
    let sp = GAME.species(species);
    let number = format!("No. {:03}", dex_number(species));
    let number_w = TextLayer::width(&number);
    let number_x = (INFO_RIGHT - number_w) & !7;
    ctx.text
        .print(INFO_X, 24, number_x - 8 - INFO_X, 12, sp.name);
    ctx.text.print(number_x, 24, number_w + 2, 12, &number);
    if page == Page::Moves {
        return;
    }
    for (k, &t) in sp.types.iter().enumerate() {
        ctx.type_badge_raised(10 + k as i32 * (BADGE_W + 1), 5, t, 1);
    }
    if page == Page::Stats {
        let b = sp.base;
        let total: u32 = base_values(b).iter().map(|&v| v as u32).sum();
        ctx.text
            .print(INFO_X, 56, 150, 12, &format!("Base stat total {total}"));
    }
}

/// The species' ability, then what it evolves from or into.
fn draw_species_info(ctx: &mut Ctx, species: SpeciesId, player: &Player) {
    let sp = GAME.species(species);
    let ability = GAME.ability(sp.ability);
    ctx.text
        .print(10, LINES[0], 210, 12, &format!("Ability: {}", ability.name));
    ctx.text.print(10, LINES[1], 210, 28, ability.description);
    // A species not yet seen shows as "?" here too.
    let name = |id: SpeciesId| {
        if player.seen.contains(id) {
            GAME.species(id).name
        } else {
            "?"
        }
    };
    let from = GAME.species.iter().enumerate().find_map(|(id, s)| {
        s.evolves
            .filter(|e| e.into == species)
            .map(|e| (id as SpeciesId, e.level))
    });
    let line = match (from, sp.evolves) {
        (_, Some(e)) => format!("Evolves into {} at level {}", name(e.into), e.level),
        (Some((id, level)), None) => format!("Evolves from {} at level {level}", name(id)),
        (None, None) => String::from("Doesn't evolve"),
    };
    ctx.text.print(10, LINES[3], 210, 12, &line);
}

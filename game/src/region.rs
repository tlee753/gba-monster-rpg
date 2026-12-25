//! The region map (the start menu's Map): the towns and routes, where the player is, and
//! flying to a town already visited. The art is `assets/region_map.png` (tools/artgen), with
//! the towns' markers put over it on the UI layer.

use alloc::format;

use agb::{
    display::{
        GraphicsFrame, Priority,
        object::Object,
        tiled::{RegularBackground, RegularBackgroundSize},
    },
    input::Button,
};
use content::{MAPS, REGION_PIN_OF_MAP, REGION_PINS, RegionPin};
use engine::save::SaveData;

use crate::{
    gfx::{CHARACTERS, Ctx, REGION_MAP, Rect, TextLayer, ui_tile},
    menus,
};

/// The name box along the bottom (the map art leaves rows 16 and down as sea).
const NAME_BOX: Rect = Rect::new(0, 16, 30, 4);
const TEXT_Y: i32 = 136;

fn visited(state: &SaveData, pin: &RegionPin) -> bool {
    state.player.visited.contains(pin.map)
}

/// The pin the player is at: their map's, or for a map with none, the first.
fn current_pin(state: &SaveData) -> usize {
    match REGION_PIN_OF_MAP.get(state.map as usize) {
        Some(&p) if (p as usize) < REGION_PINS.len() => p as usize,
        _ => 0,
    }
}

/// The town nearest `from` along the road (towns come first when two are as near).
fn nearest_town(from: usize) -> usize {
    (0..REGION_PINS.len())
        .filter(|&i| REGION_PINS[i].town)
        .min_by_key(|&i| i.abs_diff(from))
        .unwrap_or(0)
}

/// The next town from `from` in direction `(dx, dy)`: the nearest one roughly that way,
/// preferring those straight ahead.
fn step(from: usize, (dx, dy): (i32, i32)) -> usize {
    let (fx, fy) = (REGION_PINS[from].x as i32, REGION_PINS[from].y as i32);
    (0..REGION_PINS.len())
        .filter(|&i| REGION_PINS[i].town && i != from)
        .filter_map(|i| {
            let (x, y) = (REGION_PINS[i].x as i32 - fx, REGION_PINS[i].y as i32 - fy);
            let ahead = x * dx + y * dy;
            let side = (x * dy - y * dx).abs();
            (ahead > 0 && side <= ahead * 2).then_some((ahead + side * 2, i))
        })
        .min()
        .map_or(from, |(_, i)| i)
}

/// Draws a town's marker, lit up gold if `selected`.
fn marker(ctx: &mut Ctx, state: &SaveData, pin: &RegionPin, selected: bool) {
    let tile = ui_tile::TOWN + (!visited(state, pin)) as usize + 2 * selected as usize;
    ctx.ui.set(pin.x as i32, pin.y as i32, tile);
}

fn draw(ctx: &mut Ctx, state: &SaveData, cursor: usize, here: usize) {
    ctx.clear_screen();
    for (i, pin) in REGION_PINS.iter().enumerate() {
        if pin.town {
            marker(ctx, state, pin, i == cursor);
        }
    }
    ctx.ui.draw_box(NAME_BOX);
    let pin = &REGION_PINS[cursor];
    let name = if visited(state, pin) {
        MAPS[pin.map as usize].name
    } else {
        "???"
    };
    ctx.text.print(12, TEXT_Y, 120, 12, name);
    let hint = if REGION_PINS[here].map == pin.map {
        "You are here"
    } else if visited(state, pin) {
        "A: Fly here"
    } else {
        "Not visited yet"
    };
    let w = TextLayer::width(hint);
    ctx.text.print(228 - w, TEXT_Y, w + 2, 12, hint);
}

/// Shows the region map. Returns the map to fly to, if the player chose a town.
/// The caller frees the overworld's video memory first, since the map art needs it.
pub fn show(ctx: &mut Ctx, state: &SaveData) -> Option<u16> {
    // The region map has its own palette; the overworld loads its own again.
    ctx.set_palette(crate::gfx::Palette::Menu);
    let mut bg = RegularBackground::new(
        Priority::P3,
        RegularBackgroundSize::Background32x32,
        REGION_MAP.tiles.format(),
    );
    bg.fill_with(&REGION_MAP);
    let here = current_pin(state);
    let mut cursor = if REGION_PINS[here].town {
        here
    } else {
        nearest_town(here)
    };
    // The player stands on their pin, feet on the marker.
    let (px, py) = (
        REGION_PINS[here].x as i32 * 8 - 4,
        REGION_PINS[here].y as i32 * 8 - 10,
    );
    let sprite = CHARACTERS[0].sprite(0);
    let mut scene = |f: &mut GraphicsFrame| {
        bg.show(f);
        Object::new(sprite)
            .set_pos((px, py))
            .set_priority(Priority::P0)
            .show(f);
    };
    draw(ctx, state, cursor, here);
    let result = loop {
        // The cursor blinks.
        let lit = ctx.frame_count % 32 < 20;
        marker(ctx, state, &REGION_PINS[cursor], lit);
        ctx.present(&mut scene);
        if ctx.pressed(Button::B) || ctx.pressed(Button::Start) {
            break None;
        }
        let dir = [
            (Button::Up, (0, -1)),
            (Button::Down, (0, 1)),
            (Button::Left, (-1, 0)),
            (Button::Right, (1, 0)),
        ]
        .into_iter()
        .find(|(b, _)| ctx.pressed(*b));
        if let Some((_, d)) = dir {
            let next = step(cursor, d);
            if next != cursor {
                cursor = next;
                draw(ctx, state, cursor, here);
            }
            continue;
        }
        if ctx.pressed(Button::A) {
            let pin = &REGION_PINS[cursor];
            if pin.map == REGION_PINS[here].map || !visited(state, pin) {
                continue;
            }
            let prompt = format!("Fly to {}?", MAPS[pin.map as usize].name);
            if menus::yes_no(ctx, &prompt, &mut scene) {
                break Some(pin.map);
            }
            draw(ctx, state, cursor, here);
        }
    };
    ctx.clear_screen();
    result
}

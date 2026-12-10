//! The player card: portrait, name, money, dex progress and the eight badge slots. B leaves.

use alloc::{format, string::String};

use agb::{
    display::{GraphicsFrame, Priority, object::Object},
    input::Button,
};
use engine::save::Player;

use crate::gfx::{self, Ctx, PORTRAIT, Rect, TextLayer};

const CARD: Rect = Rect::new(0, 0, 30, 20);
/// The frame around the portrait; the 64x64 picture sits in it at `PORTRAIT_POS`.
const FRAME: Rect = Rect::new(1, 3, 10, 10);
const PORTRAIT_POS: (i32, i32) = (16, 32);
/// Where the details start, in pixels, and the column their values line up in.
const INFO_X: i32 = 96;
const VALUE_X: i32 = 152;
/// The badge row: the first slot's tile column, the gap between slots in tiles, and the tile row.
const BADGES_X: i32 = 3;
const BADGE_STEP: i32 = 3;
const BADGES_Y: i32 = 15;

fn draw(ctx: &mut Ctx, player: &Player) {
    ctx.clear_screen();
    ctx.ui.draw_box(CARD);
    ctx.ui.draw_box(FRAME);
    let title = "Player Card";
    let w = TextLayer::width(title);
    ctx.text.print((240 - w) / 2, 8, w + 2, 12, title);

    let rows = [
        ("Name", String::from(player.name.as_str())),
        ("Money", format!("${}", player.money)),
        ("Dex", format!("{} caught", player.caught.len())),
        ("Badges", format!("{}/8", player.badge_count())),
    ];
    for (k, (label, value)) in rows.iter().enumerate() {
        let y = 32 + 16 * k as i32;
        ctx.text.print(INFO_X, y, VALUE_X - INFO_X - 8, 12, label);
        ctx.text.print(VALUE_X, y, 232 - VALUE_X, 12, value);
    }

    // A gold star for each badge earned, a dim one for each still to win.
    for b in 0..8 {
        let earned = player.badges & (1 << b) != 0;
        let star = if earned {
            format!("{}★", gfx::GOLD)
        } else {
            format!("{}☆", gfx::DIM)
        };
        ctx.text
            .print((BADGES_X + b * BADGE_STEP) * 8, BADGES_Y * 8, 12, 12, &star);
    }
}

/// Shows the card until B (or A) is pressed.
pub fn show(ctx: &mut Ctx, player: &Player) {
    draw(ctx, player);
    let sprite = PORTRAIT.sprite(0);
    let mut scene = |f: &mut GraphicsFrame| {
        Object::new(sprite)
            .set_pos(PORTRAIT_POS)
            .set_priority(Priority::P1)
            .show(f);
    };
    loop {
        ctx.present(&mut scene);
        if ctx.pressed(Button::B) || ctx.pressed(Button::A) {
            break;
        }
    }
    ctx.clear_screen();
}

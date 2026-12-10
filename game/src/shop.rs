//! A shop: a list of items with prices; choose one, say how many, and confirm.

use alloc::{format, string::String, vec::Vec};

use content::GAME;
use engine::{data::ItemId, world::Bag};

use crate::{
    gfx::{Ctx, Pick, Rect, ScrollArea, TextLayer},
    menus,
};

type Scene<'a> = &'a mut dyn FnMut(&mut agb::display::GraphicsFrame);

const SHOP_BOX: Rect = Rect::new(0, 0, 30, 14);
const LIST: ScrollArea = ScrollArea {
    x: 1,
    y: 3,
    w: 26,
    rows: 5,
    right_w: 6,
};

/// The most of one item the bag holds.
const BAG_MAX: u8 = 99;

/// The header: the player's money on the left, and how many of the item under the cursor
/// they already have on the right.
fn draw_header(ctx: &mut Ctx, money: u32, have: Option<u8>) {
    let header = Rect::new(1, 1, 28, 2);
    ctx.text.clear(header);
    ctx.text.print(14, 8, 120, 12, &format!("Money  ${money}"));
    if let Some(n) = have {
        let text = format!("In bag  {n}");
        let w = TextLayer::width(&text);
        ctx.text.print(29 * 8 - 6 - w, 8, w + 2, 12, &text);
    }
}

/// Runs the shop until the player leaves with B. Money and items change as they buy.
pub fn run(ctx: &mut Ctx, stock: &[ItemId], money: &mut u32, bag: &mut Bag, scene: Scene) {
    let options: Vec<(String, String)> = stock
        .iter()
        .map(|&i| {
            let item = GAME.item(i);
            (String::from(item.name), format!("${}", item.price))
        })
        .collect();
    let mut pos = 0;
    loop {
        ctx.clear_screen();
        ctx.ui.draw_box(SHOP_BOX);
        let shown_money = *money;
        let pick = ctx.scroll_list(LIST, &options, "", pos, &[], scene, &mut |ctx, i| {
            draw_header(ctx, shown_money, Some(bag.count(stock[i])));
            menus::describe(ctx, GAME.item(stock[i]).description);
        });
        let Pick::Chosen(i) = pick else {
            break;
        };
        pos = i;
        let item = GAME.item(stock[i]);
        let room = BAG_MAX.saturating_sub(bag.count(stock[i]));
        let affordable = (*money / item.price.max(1)).min(u8::MAX as u32) as u8;
        let max = room.min(affordable);
        ctx.clear_screen();
        if max == 0 {
            let why = if room == 0 {
                format!("Your bag can't hold any more {}.", item.name)
            } else {
                String::from("You don't have enough money.")
            };
            ctx.message(&why, scene);
            continue;
        }
        let price = item.price;
        let prompt = format!("{}? How many would you like?", item.name);
        let Some(n) = menus::quantity_with(
            ctx,
            &prompt,
            max,
            &|n| format!("x{n}  ${}", n as u32 * price),
            scene,
        ) else {
            continue;
        };
        let total = n as u32 * price;
        let what = if n == 1 {
            format!("A {}", item.name)
        } else {
            format!("{n} {}", item.name)
        };
        if !menus::yes_no(ctx, &format!("{what} will be ${total}. Okay?"), scene) {
            continue;
        }
        *money -= total;
        bag.add(stock[i], n);
        ctx.message("Here you are! Thank you.", scene);
    }
    ctx.clear_screen();
}

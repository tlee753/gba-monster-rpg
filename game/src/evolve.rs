//! Evolution: asked first, then the old and new sprites flicker until the new one stays.

use alloc::{format, string::String};

use agb::display::{GraphicsFrame, Priority, object::Object};
use content::GAME;
use engine::{data::SpeciesId, mon::Mon};

use crate::{
    gfx::{Ctx, MONSTER_FRONT, Rect},
    menus,
};

/// The box the sprite sits in, above the message box.
const STAGE: Rect = Rect::new(0, 0, 30, 14);
/// The sprite's top-left corner, centred in the stage.
const SPRITE_POS: (i32, i32) = (88, 24);
/// Frames of flickering before the new form stays.
const FLICKER_FRAMES: u32 = 150;

/// Offers to evolve `mon` into `into`. Returns true if it evolved. `scene` is drawn behind
/// the question; the evolution itself has its own screen.
pub fn offer(
    ctx: &mut Ctx,
    mon: &mut Mon,
    into: SpeciesId,
    scene: &mut dyn FnMut(&mut GraphicsFrame),
) -> bool {
    let name = String::from(mon.name(&GAME));
    let new_name = GAME.species(into).name;
    let question = format!("{name} is ready to evolve into {new_name}! Let it evolve?");
    if !menus::yes_no(ctx, &question, scene) {
        ctx.clear_screen();
        return false;
    }
    ctx.clear_screen();
    ctx.ui.draw_box(STAGE);
    let before = MONSTER_FRONT[GAME.species(mon.species).sprite as usize].sprite(0);
    let after = MONSTER_FRONT[GAME.species(into).sprite as usize].sprite(0);
    let show = |f: &mut GraphicsFrame, new: bool| {
        Object::new(if new { after } else { before })
            .set_pos(SPRITE_POS)
            .set_priority(Priority::P1)
            .show(f);
    };
    ctx.show_message(
        crate::gfx::MESSAGE_BOX,
        &format!("{name} is evolving!"),
        &mut |f| show(f, false),
    );
    // Swap between the forms, faster and faster: each form shows for `period` frames.
    let mut period = 24;
    let mut left = period;
    let mut new = false;
    for _ in 0..FLICKER_FRAMES {
        ctx.present(&mut |f| show(f, new));
        left -= 1;
        if left == 0 {
            new = !new;
            period = (period * 4 / 5).max(2);
            left = period;
        }
    }
    mon.evolve(&GAME, into);
    ctx.message(&format!("{name} evolved into {new_name}!"), &mut |f| {
        show(f, true)
    });
    ctx.clear_screen();
    true
}

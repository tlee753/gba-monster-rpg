//! The Move Tutor (`NpcKind::MoveRelearner`): pick a party member, then any move it or its
//! earlier forms learn by level that it doesn't know now.

use alloc::{format, string::String, vec::Vec};

use content::GAME;
use engine::{data::MoveId, mon::Mon};

use crate::{
    gfx::{Ctx, Pick, Rect, ScrollArea},
    menus,
};

type Scene<'a> = &'a mut dyn FnMut(&mut agb::display::GraphicsFrame);

const LIST_BOX: Rect = Rect::new(0, 0, 30, 14);
const LIST: ScrollArea = ScrollArea {
    x: 1,
    y: 3,
    w: 26,
    rows: 5,
    right_w: 7,
};

/// Runs until the player backs out of choosing a monster.
pub fn run(ctx: &mut Ctx, party: &mut [Mon], scene: Scene) {
    let mut member = 0;
    while let Some(i) = menus::party_from(
        ctx,
        party,
        "Which monster should remember a move?",
        true,
        member,
        scene,
    ) {
        member = i;
        let name = String::from(party[i].name(&GAME));
        let moves: Vec<MoveId> = GAME
            .line_moves(party[i].species)
            .into_iter()
            .filter(|&m| !party[i].knows(m))
            .collect();
        if moves.is_empty() {
            ctx.message(&format!("{name} has no moves to remember."), scene);
            continue;
        }
        if let Some(m) = choose_move(ctx, &name, &moves, scene) {
            menus::learn_move(ctx, &mut party[i], m, scene);
        }
    }
    ctx.clear_screen();
}

/// Lists `moves` with their types; the details of the one under the cursor go in the message
/// box. Returns the one chosen, or `None` for B.
fn choose_move(ctx: &mut Ctx, name: &str, moves: &[MoveId], scene: Scene) -> Option<MoveId> {
    let options: Vec<(String, String)> = moves
        .iter()
        .map(|&m| {
            let data = GAME.move_data(m);
            let typ = data.typ.map_or("", |t| GAME.types[t as usize].name);
            (String::from(data.name), String::from(typ))
        })
        .collect();
    ctx.clear_screen();
    ctx.ui.draw_box(LIST_BOX);
    ctx.text
        .print(14, 8, 200, 12, &format!("Moves {name} can remember"));
    let pick = ctx.scroll_list(LIST, &options, "", 0, &[], scene, &mut |ctx, i| {
        let data = GAME.move_data(moves[i]);
        let category = match data.category {
            engine::data::Category::Physical => "Physical",
            engine::data::Category::Special => "Special",
            engine::data::Category::Status => "Status",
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
        menus::describe(
            ctx,
            &format!("{category}   {power}\n{accuracy}   PP {}", data.pp),
        );
    });
    ctx.clear_screen();
    match pick {
        Pick::Chosen(i) => Some(moves[i]),
        _ => None,
    }
}

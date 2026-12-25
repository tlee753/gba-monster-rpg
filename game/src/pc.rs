//! The PC: deposit party members into storage boxes, and look through the boxes to withdraw,
//! move, inspect or release the monsters in them.

use alloc::{format, string::String, vec::Vec};
use core::cell::Cell;

use agb::{
    display::{GraphicsFrame, Priority, object::Object, object::Sprite},
    input::Button,
};
use content::GAME;
use engine::{
    mon::{Mon, PARTY_SIZE},
    storage::{BOX_COUNT, BOX_SIZE, Storage},
};

use crate::{
    gfx::{Ctx, MESSAGE_BOX, MONSTER_FRONT, Menu, Pick, Rect, ScrollArea, TextLayer},
    menus, summary,
};

type Scene<'a> = &'a mut dyn FnMut(&mut GraphicsFrame);

/// The PC's menu, from the overworld. `scene` draws the map behind it.
pub fn run(ctx: &mut Ctx, party: &mut Vec<Mon>, storage: &mut Storage, scene: Scene) {
    ctx.message("You switched on the PC.", scene);
    let options: Vec<String> = ["Deposit", "Boxes", "Close"]
        .iter()
        .map(|s| String::from(*s))
        .collect();
    let mut pos = 0;
    loop {
        ctx.clear_screen();
        ctx.show_message(MESSAGE_BOX, "What would you like to do?", scene);
        let Some(choice) = ctx.choose(
            &Menu::list(Rect::new(20, 0, 10, 8), &options)
                .start_at(pos)
                .cancellable(true),
            scene,
        ) else {
            break;
        };
        pos = choice;
        match choice {
            0 => deposit(ctx, party, storage, scene),
            1 => boxes(ctx, party, storage),
            _ => break,
        }
    }
    ctx.clear_screen();
}

fn deposit(ctx: &mut Ctx, party: &mut Vec<Mon>, storage: &mut Storage, scene: Scene) {
    let mut start = 0;
    while let Some(i) = menus::party_from(ctx, party, "Deposit which monster?", true, start, scene)
    {
        start = i;
        if party.len() == 1 {
            ctx.message("That's your last monster! Keep it with you.", scene);
            continue;
        }
        let mon = party.remove(i);
        let name = String::from(mon.name(&GAME));
        match storage.deposit(ctx.memory.pc_box, mon) {
            Ok(b) => {
                ctx.message(&format!("{name} was put in Box {}.", b + 1), scene);
                start = start.min(party.len() - 1);
            }
            Err(mon) => {
                party.insert(i, mon);
                ctx.message("Every box is full.", scene);
            }
        }
    }
}

const LEFT: Rect = Rect::new(0, 0, 11, 20);
const RIGHT: Rect = Rect::new(11, 0, 19, 20);
const LIST: ScrollArea = ScrollArea {
    x: 12,
    y: 3,
    w: 16,
    rows: 8,
    right_w: 4,
};

/// The box screen's fixed parts: the two panels and the box's name and count.
fn draw_box(ctx: &mut Ctx, storage: &Storage, b: usize) {
    ctx.clear_screen();
    ctx.ui.draw_box(LEFT);
    ctx.ui.draw_box(RIGHT);
    let title = format!("< Box {} >", b + 1);
    ctx.text.print(RIGHT.x * 8 + 10, 8, 80, 12, &title);
    let count = format!("{}/{BOX_SIZE}", storage.boxes[b].len());
    let w = TextLayer::width(&count);
    ctx.text
        .print((RIGHT.x + RIGHT.w - 1) * 8 - 4 - w, 8, w + 2, 12, &count);
}

/// The left panel: the monster's types and level under its sprite (which the scene draws).
fn draw_details(ctx: &mut Ctx, mon: &Mon) {
    ctx.ui.draw_box(LEFT);
    ctx.text.clear(Rect::new(1, 9, 9, 10));
    for (k, &t) in GAME.species(mon.species).types.iter().enumerate() {
        ctx.type_badge(2, 11 + 2 * k as i32, t);
    }
    let level = format!("Lv {}", mon.level);
    let w = TextLayer::width(&level);
    ctx.text.print((LEFT.w * 8 - w) / 2, 128, w + 2, 12, &level);
    let species = GAME.species(mon.species).name;
    if !mon.nickname.is_empty() {
        let w = TextLayer::width(species);
        ctx.text
            .print((LEFT.w * 8 - w) / 2, 144, w + 2, 12, species);
    }
}

/// Looks through the boxes: UP/DOWN pick a monster, LEFT/RIGHT (or L/R) change box, A opens
/// what to do with it, B leaves.
fn boxes(ctx: &mut Ctx, party: &mut Vec<Mon>, storage: &mut Storage) {
    ctx.full_ui(|ctx| browse(ctx, party, storage))
}

fn browse(ctx: &mut Ctx, party: &mut Vec<Mon>, storage: &mut Storage) {
    let shown: Cell<Option<&'static Sprite>> = Cell::new(None);
    let mut scene = |f: &mut GraphicsFrame| {
        if let Some(sprite) = shown.get() {
            Object::new(sprite)
                .set_pos((12, 12))
                .set_priority(Priority::P1)
                .show(f);
        }
    };
    let mut b = ctx.memory.pc_box.min(BOX_COUNT - 1);
    let mut pos = 0;
    loop {
        ctx.memory.pc_box = b;
        draw_box(ctx, storage, b);
        shown.set(None);
        let options: Vec<(String, String)> = storage.boxes[b]
            .iter()
            .map(|m| (String::from(m.name(&GAME)), format!("{}", m.level)))
            .collect();
        let mons = &storage.boxes[b];
        let pick = ctx.scroll_list(
            LIST,
            &options,
            "This box is empty.",
            pos,
            &[Button::Left, Button::Right, Button::L, Button::R],
            &mut scene,
            &mut |ctx, i| {
                let m = &mons[i];
                shown.set(Some(
                    MONSTER_FRONT[GAME.species(m.species).sprite as usize].sprite(0),
                ));
                draw_details(ctx, m);
            },
        );
        match pick {
            Pick::Chosen(i) => {
                pos = i;
                act(ctx, party, storage, b, i, &shown, &mut scene);
                pos = pos.min(storage.boxes[b].len().saturating_sub(1));
            }
            Pick::Button(button, _) => {
                b = if matches!(button, Button::Left | Button::L) {
                    (b + BOX_COUNT - 1) % BOX_COUNT
                } else {
                    (b + 1) % BOX_COUNT
                };
                pos = 0;
            }
            _ => break,
        }
    }
    ctx.clear_screen();
}

/// What to do with monster `i` of box `b`.
fn act(
    ctx: &mut Ctx,
    party: &mut Vec<Mon>,
    storage: &mut Storage,
    b: usize,
    i: usize,
    shown: &Cell<Option<&'static Sprite>>,
    scene: Scene,
) {
    let name = String::from(storage.boxes[b][i].name(&GAME));
    let options: Vec<String> = ["Withdraw", "Move", "Summary", "Release"]
        .iter()
        .map(|s| String::from(*s))
        .collect();
    ctx.show_message(MESSAGE_BOX, &format!("What about {name}?"), scene);
    let choice = ctx.choose(
        &Menu::list(Rect::new(19, 4, 11, 10), &options).cancellable(true),
        scene,
    );
    match choice {
        Some(0) => {
            if party.len() >= PARTY_SIZE {
                ctx.message("Your team is full.", scene);
            } else {
                party.push(storage.take(b, i));
                ctx.message(&format!("{name} joined your team."), scene);
            }
        }
        Some(1) => {
            let labels: Vec<String> = storage
                .boxes
                .iter()
                .enumerate()
                .map(|(k, bx)| format!("Box {}  {}/{BOX_SIZE}", k + 1, bx.len()))
                .collect();
            // The box list would cover the sprite, which shows through it.
            shown.set(None);
            ctx.clear_screen();
            ctx.show_message(MESSAGE_BOX, &format!("Move {name} to which box?"), scene);
            let to = ctx.choose(
                &Menu::list(Rect::new(6, 2, 24, 2 + BOX_COUNT as i32), &labels)
                    .grid(2, 88)
                    .start_at(b)
                    .cancellable(true),
                scene,
            );
            if let Some(to) = to.filter(|&to| to != b) {
                if storage.move_to(b, i, to) {
                    ctx.message(&format!("{name} was moved to Box {}.", to + 1), scene);
                } else {
                    ctx.message(&format!("Box {} is full.", to + 1), scene);
                }
            }
        }
        Some(2) => {
            summary::show(ctx, &mut storage.boxes[b], i);
        }
        Some(3)
            if menus::yes_no(
                ctx,
                &format!("Release {name}? You won't see it again."),
                scene,
            ) =>
        {
            storage.take(b, i);
            ctx.message(&format!("{name} was released. Bye-bye, {name}!"), scene);
        }
        _ => {}
    }
}

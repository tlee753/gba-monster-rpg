//! The battle screen: draws the engine's battle and turns button presses into engine actions.

use alloc::{format, string::String, vec, vec::Vec};

use agb::display::{
    GraphicsFrame, Priority,
    object::Object,
    tiled::{RegularBackground, RegularBackgroundSize},
};
use content::GAME;
use engine::{
    battle::{
        Action, Battle, BattleError, BattleEvent, BattleKind, LearnChoice, OPPONENT, Outcome,
        PLAYER, Request, Who,
    },
    data::{AbilityEffect, Category, ItemEffect, MoveData, SpeciesData, SpeciesId, Status},
    mon::{MAX_LEVEL, Mon, Name, exp_for_level},
    text,
    world::{Backdrop, Bag},
};

use crate::{
    gfx::{
        self, Ctx, MESSAGE_BOX, MONSTER_BACK, MONSTER_FRONT, Menu, Pick, Rect, TextLayer, ui_tile,
    },
    menus,
};

/// What the screen shows for one side's active monster.
#[derive(Clone, Copy)]
struct MonView {
    species: SpeciesId,
    nickname: Name,
    level: u8,
    /// Experience the bar shows, and what it is filling towards (the player's side only).
    exp: u32,
    exp_target: u32,
    hp: u16,
    max_hp: u16,
    status: Option<Status>,
    visible: bool,
}

impl MonView {
    /// Experience needed for this level and the next.
    fn level_bounds(&self) -> (u32, u32) {
        let growth = GAME.species(self.species).growth;
        let next = exp_for_level(growth, (self.level + 1).min(MAX_LEVEL));
        (exp_for_level(growth, self.level), next)
    }

    /// Pixels of the exp bar filled at `exp` (all of it at the level cap).
    fn exp_px(&self, exp: u32) -> i32 {
        let width = EXP_BAR_W as u64 * 8;
        let (base, next) = self.level_bounds();
        if self.level >= MAX_LEVEL || next <= base {
            return width as i32;
        }
        (exp.saturating_sub(base).min(next - base) as u64 * width / (next - base) as u64) as i32
    }
}

struct View {
    bg: RegularBackground,
    sides: [Option<MonView>; 2],
    /// Opposing species met this battle, for the dex.
    seen: Vec<engine::data::SpeciesId>,
    /// A trainer's team size and how many of it have fainted (no orbs in a wild battle).
    foe_team: Option<(usize, usize)>,
}

impl View {
    fn draw(&self, frame: &mut GraphicsFrame) {
        self.bg.show(frame);
        if let Some(m) = self.sides[OPPONENT].filter(|m| m.visible) {
            let sprite = MONSTER_FRONT[GAME.species(m.species).sprite as usize].sprite(0);
            Object::new(sprite)
                .set_pos((144, 0))
                .set_priority(Priority::P2)
                .show(frame);
        }
        if let Some(m) = self.sides[PLAYER].filter(|m| m.visible) {
            let sprite = MONSTER_BACK[GAME.species(m.species).sprite as usize].sprite(0);
            Object::new(sprite)
                .set_pos((24, 50))
                .set_priority(Priority::P2)
                .show(frame);
        }
    }
}

/// Each box: a line with the name, type icons and level, then the HP bar across the box with
/// the HP inside it. The player's box also has the exp bar in its bottom edge.
const FOE_BOX: Rect = Rect::new(1, 1, 15, 5);
const PLAYER_BOX: Rect = Rect::new(14, 9, 15, 5);

fn hud_box(side: usize) -> Rect {
    if side == PLAYER { PLAYER_BOX } else { FOE_BOX }
}

/// The HP bar, with the numbers centred inside it.
fn draw_hp(ctx: &mut Ctx, side: usize, hp: u16, max_hp: u16) {
    let r = hud_box(side);
    let (bar_x, bar_w) = (r.x + 1, r.w - 2);
    ctx.ui.big_hp_bar(bar_x, r.y + 2, bar_w, hp, max_hp);
    let text = format!("{hp}/{max_hp}");
    let w = TextLayer::width(&text);
    // Clear the old numbers first (a shorter string wouldn't cover them), but not the status
    // at the left end of the bar.
    ctx.text.clear(Rect::new(bar_x + 4, r.y + 2, bar_w - 4, 2));
    let x = (bar_x + bar_w) * 8 - w - 2;
    ctx.text.print(x, (r.y + 2) * 8, w + 2, 12, &text);
}

fn draw_hud(ctx: &mut Ctx, view: &View) {
    // Under the foe's box, a trainer's team: an orb per monster, dark once it faints.
    if let Some((n, fainted)) = view.foe_team {
        let (x, y) = (FOE_BOX.x, FOE_BOX.y + FOE_BOX.h);
        ctx.ui.set(x, y, ui_tile::TEAM_LEFT);
        for k in 0..n as i32 {
            let orb = if (k as usize) < n - fainted {
                ui_tile::TEAM_ORB
            } else {
                ui_tile::TEAM_ORB_FAINTED
            };
            ctx.ui.set(x + 1 + k, y, orb);
        }
        ctx.ui.set(x + 1 + n as i32, y, ui_tile::TEAM_RIGHT);
    }
    for side in [OPPONENT, PLAYER] {
        let r = hud_box(side);
        ctx.ui.clear(r);
        ctx.text.clear(r);
        let Some(m) = view.sides[side].filter(|m| m.visible) else {
            continue;
        };
        ctx.ui.draw_box(r);
        // Text lines up with the ends of the HP bar.
        let (left, right) = ((r.x + 1) * 8, (r.x + r.w - 1) * 8);
        // Top line, right to left: the level, then an icon per type.
        let level = format!("{}", m.level);
        let w = TextLayer::width(&level);
        ctx.text
            .print(right - w + 1, r.y * 8 + 2, w + 2, 12, &level);
        let types = GAME.species(m.species).types;
        let icons_x = r.x + r.w - 3 - 2 * types.len() as i32;
        for (k, &t) in types.iter().enumerate() {
            ctx.ui.type_icon(icons_x + 2 * k as i32, r.y, t);
        }
        // The name fills what's left of the line; a long one is trimmed rather than wrapped
        // onto the HP bar.
        let shown = if m.nickname.is_empty() {
            GAME.species(m.species).name
        } else {
            m.nickname.as_str()
        };
        let name_w = icons_x * 8 - left - 2;
        let mut name = String::from(shown);
        while name.len() > 1 && TextLayer::width(&name) > name_w {
            name.pop();
        }
        ctx.text.print(left, r.y * 8 + 2, name_w, 12, &name);
        draw_hp(ctx, side, m.hp, m.max_hp);
        // The status sits inside the bar at the left.
        if let Some(s) = m.status {
            let label = text::status_label(s);
            let w = TextLayer::width(label);
            ctx.text.print(left + 3, (r.y + 2) * 8, w + 2, 12, label);
        }
        if side == PLAYER {
            ctx.ui
                .edge_exp_bar(EXP_BAR.0, EXP_BAR.1, EXP_BAR_W, m.exp_px(m.exp));
        }
    }
}

/// The player's exp bar sits in the bottom edge of their box, between its corners.
const EXP_BAR: (i32, i32) = (PLAYER_BOX.x + 1, PLAYER_BOX.y + PLAYER_BOX.h - 1);
const EXP_BAR_W: i32 = PLAYER_BOX.w - 2;

/// Fills the player's exp bar towards `exp_target`, stopping at the end of the current level.
fn animate_exp(ctx: &mut Ctx, view: &mut View) {
    let Some(mut m) = view.sides[PLAYER] else {
        return;
    };
    let to = m.exp_target.min(m.level_bounds().1);
    let (from_px, to_px) = (m.exp_px(m.exp), m.exp_px(to));
    for px in from_px..=to_px {
        ctx.ui.edge_exp_bar(EXP_BAR.0, EXP_BAR.1, EXP_BAR_W, px);
        ctx.present(&mut |f| view.draw(f));
    }
    m.exp = m.exp.max(to);
    view.sides[PLAYER] = Some(m);
}

/// Moves a side's HP bar to `hp` a little each frame.
fn animate_hp(ctx: &mut Ctx, view: &mut View, side: usize, hp: u16, max_hp: u16) {
    let Some(mut m) = view.sides[side] else {
        return;
    };
    m.max_hp = max_hp;
    let step = (max_hp / 40).max(1);
    while m.hp != hp {
        m.hp = if m.hp > hp {
            m.hp.saturating_sub(step).max(hp)
        } else {
            (m.hp + step).min(hp)
        };
        draw_hp(ctx, side, m.hp, m.max_hp);
        ctx.present(&mut |f| view.draw(f));
    }
    view.sides[side] = Some(m);
    draw_hud(ctx, view);
}

fn side_view(view: &mut View, who: Who) -> Option<&mut MonView> {
    view.sides[who.side]
        .as_mut()
        .filter(|m| m.species == who.species)
}

/// Shows every pending battle event: messages, HP bars and sprites. With `opening`, the
/// monsters appear without "A wild ... appeared!" or "Go, ...!" messages, so the battle goes
/// straight to the action menu.
fn play_events(ctx: &mut Ctx, battle: &mut Battle, view: &mut View, opening: bool) {
    let events = battle.take_events();
    for (i, &event) in events.iter().enumerate() {
        use BattleEvent as E;
        if let E::WildAppeared { who, .. } | E::SentOut { who, .. } = event
            && who.side == OPPONENT
            && !view.seen.contains(&who.species)
        {
            view.seen.push(who.species);
        }
        match event {
            E::WildAppeared {
                who,
                level,
                hp,
                max_hp,
            } => {
                view.sides[who.side] = Some(MonView {
                    species: who.species,
                    nickname: who.nickname,
                    level,
                    exp: 0,
                    exp_target: 0,
                    hp,
                    max_hp,
                    status: None,
                    visible: true,
                });
                draw_hud(ctx, view);
                if opening {
                    continue;
                }
            }
            E::SentOut {
                who,
                level,
                exp,
                hp,
                max_hp,
                status,
                ..
            } => {
                view.sides[who.side] = Some(MonView {
                    species: who.species,
                    nickname: who.nickname,
                    level,
                    exp,
                    exp_target: exp,
                    hp,
                    max_hp,
                    status,
                    visible: true,
                });
                draw_hud(ctx, view);
                if opening {
                    continue;
                }
            }
            E::Withdrew { who } | E::Caught { who } => {
                if let Some(m) = side_view(view, who) {
                    m.visible = false;
                }
                draw_hud(ctx, view);
            }
            // The monster just disappears: no "fainted" message.
            E::Fainted { who } => {
                if who.side == OPPONENT
                    && let Some((n, fainted)) = &mut view.foe_team
                {
                    *fainted = (*fainted + 1).min(*n);
                }
                if let Some(m) = side_view(view, who) {
                    m.visible = false;
                }
                draw_hud(ctx, view);
                continue;
            }
            // Effectiveness shows as the colour of the move's name instead.
            E::SuperEffective { .. } | E::NotVeryEffective { .. } => continue,
            E::MoveUsed { move_id, .. } => {
                let colour = events[i + 1..]
                    .iter()
                    .take_while(|e| !matches!(e, E::MoveUsed { .. }))
                    .find_map(|e| match e {
                        E::SuperEffective { doubly: false } => Some(gfx::GREEN),
                        E::SuperEffective { doubly: true } => Some(gfx::LIME),
                        E::NotVeryEffective { doubly: false } => Some(gfx::RED),
                        E::NotVeryEffective { doubly: true } => Some(gfx::MAGENTA),
                        _ => None,
                    });
                let mut message = text::describe(&GAME, &event).unwrap_or_default();
                let name = GAME.move_data(move_id).name;
                if let (Some(c), Some(at)) = (colour, message.rfind(name)) {
                    message.insert(at + name.len(), gfx::NORMAL);
                    message.insert(at, c);
                }
                ctx.message(&message, &mut |f| view.draw(f));
                continue;
            }
            E::BrokeFree { who } => {
                if let Some(m) = side_view(view, who) {
                    m.visible = true;
                }
                draw_hud(ctx, view);
            }
            E::ItemUsed { item } => {
                if matches!(GAME.item(item).effect, ItemEffect::Capture { .. }) {
                    if let Some(m) = view.sides[OPPONENT].as_mut() {
                        m.visible = false;
                    }
                    draw_hud(ctx, view);
                }
            }
            E::Damaged { who, hp, max_hp }
            | E::HurtBy {
                who, hp, max_hp, ..
            }
            | E::Healed { who, hp, max_hp } => {
                // A message about the cause comes first for HurtBy and Healed.
                if let Some(message) = text::describe(&GAME, &event) {
                    ctx.message(&message, &mut |f| view.draw(f));
                }
                if side_view(view, who).is_some() {
                    animate_hp(ctx, view, who.side, hp, max_hp);
                }
                continue;
            }
            E::StatusInflicted { who, status } => {
                if let Some(m) = side_view(view, who) {
                    m.status = Some(status);
                }
                draw_hud(ctx, view);
            }
            E::StatusCured { who, .. } | E::WokeUp { who } => {
                if let Some(m) = side_view(view, who) {
                    m.status = None;
                }
                draw_hud(ctx, view);
            }
            // No message for experience or for winning: the exp bar shows the gain, and the
            // battle simply ends.
            E::Ended(Outcome::Won) => continue,
            E::ExpGained { who, amount } => {
                if let Some(m) = side_view(view, who) {
                    m.exp_target = m.exp.saturating_add(amount);
                    animate_exp(ctx, view);
                }
                continue;
            }
            E::LevelUp {
                who,
                level,
                max_hp,
                hp,
            } => {
                let levelled = if let Some(m) = side_view(view, who) {
                    m.level = level;
                    m.max_hp = max_hp;
                    m.hp = hp;
                    // The bar empties for the new level, then fills with what's left over.
                    m.exp = m.level_bounds().0;
                    true
                } else {
                    false
                };
                draw_hud(ctx, view);
                if levelled {
                    animate_exp(ctx, view);
                }
            }
            _ => {}
        }
        if let Some(message) = text::describe(&GAME, &event) {
            ctx.message(&message, &mut |f| view.draw(f));
        }
    }
    // Messages leave the box drawn; tidy it before the next menu.
    ctx.ui.clear(MESSAGE_BOX);
    ctx.text.clear(MESSAGE_BOX);
}

/// The colour of a damaging move's name in the move menu: orange if it can't affect the foe
/// (its types, or an ability that blocks the move's type), green if super effective (light
/// green if 4x), red if not very effective (magenta if 1/4x), otherwise cyan if it gets the
/// same-type bonus. Status moves stay plain.
fn move_colour(m: &MoveData, user: &SpeciesData, foe: &SpeciesData) -> Option<char> {
    if m.category == Category::Status {
        return None;
    }
    let t = m.typ?;
    let blocked = matches!(GAME.ability(foe.ability).effect,
        AbilityEffect::TypeImmunity { typ } if typ == t);
    let eff = GAME.effectiveness(Some(t), foe.types);
    if blocked || eff == 0 {
        Some(gfx::ORANGE)
    } else if eff >= 16 {
        Some(gfx::LIME)
    } else if eff > 4 {
        Some(gfx::GREEN)
    } else if eff <= 1 {
        Some(gfx::MAGENTA)
    } else if eff < 4 {
        Some(gfx::RED)
    } else if user.types.contains(&t) {
        Some(gfx::CYAN)
    } else {
        None
    }
}

fn error_text(e: BattleError) -> &'static str {
    match e {
        BattleError::NoPp => "There's no PP left for this move!",
        BattleError::CantSwitchTo => "That monster can't battle right now.",
        BattleError::CantRunFromTrainer => "You can't run from a trainer battle!",
        BattleError::CantCatchTrainerMon => "You can't catch another trainer's monster!",
        BattleError::ItemHasNoEffect => "It won't have any effect.",
        _ => "You can't do that now.",
    }
}

/// Asks the player what to do this turn. `None` means go back to the main menu.
fn choose_action(
    ctx: &mut Ctx,
    battle: &mut Battle,
    view: &View,
    bag: &Bag,
    menu_pos: &mut usize,
) -> Option<Action> {
    let name = String::from(battle.sides[PLAYER].active_mon().name(&GAME));
    ctx.show_message(
        Rect::new(0, 14, 16, 6),
        &format!("What will {name} do?"),
        &mut |f| view.draw(f),
    );
    let options = vec!["Fight".into(), "Bag".into(), "Team".into(), "Run".into()];
    let choice = ctx.choose(
        &Menu::list(Rect::new(16, 14, 14, 6), &options)
            .grid(2, 48)
            .start_at(*menu_pos),
        &mut |f| view.draw(f),
    )?;
    *menu_pos = choice;
    match choice {
        0 => {
            if battle.must_struggle() {
                return Some(Action::Struggle);
            }
            // SELECT marks a move and A on another swaps them, without using the turn.
            let mut start = 0;
            loop {
                let user = GAME.species(battle.sides[PLAYER].active_mon().species);
                let foe = GAME.species(battle.sides[OPPONENT].active_mon().species);
                let options: Vec<String> = battle.sides[PLAYER]
                    .active_mon()
                    .moves
                    .iter()
                    .flatten()
                    .map(|s| {
                        let m = GAME.move_data(s.id);
                        match move_colour(m, user, foe) {
                            Some(c) => format!("{c}{}{} {}/{}", m.name, gfx::NORMAL, s.pp, m.pp),
                            None => format!("{} {}/{}", m.name, s.pp, m.pp),
                        }
                    })
                    .collect();
                let menu = Menu::list(MESSAGE_BOX, &options)
                    .grid(2, 112)
                    .cancellable(true)
                    .reorderable(true)
                    .start_at(start);
                match ctx.pick(&menu, &mut |f| view.draw(f), &mut |_, _| {}) {
                    Pick::Chosen(slot) => return Some(Action::Move(slot)),
                    Pick::Swap(a, b) => {
                        // Only fails outside an action request, which this isn't.
                        let _ = battle.swap_moves(a, b);
                        start = b;
                    }
                    _ => return None,
                }
            }
        }
        1 => {
            // The bag covers the battle boxes, so they're drawn again however it was left.
            let item = menus::bag(ctx, bag, &mut |f| view.draw(f));
            draw_hud(ctx, view);
            let item = item?;
            let target = match GAME.item(item).effect {
                ItemEffect::Capture { .. } => 0,
                _ => {
                    let t = menus::party(
                        ctx,
                        battle.player_party(),
                        "Use it on which monster?",
                        true,
                        &mut |f| view.draw(f),
                    );
                    draw_hud(ctx, view);
                    t?
                }
            };
            Some(Action::Item { item, target })
        }
        2 => {
            let t = menus::party(
                ctx,
                battle.player_party(),
                "Switch to which monster?",
                true,
                &mut |f| view.draw(f),
            );
            draw_hud(ctx, view);
            Some(Action::Switch(t?))
        }
        _ => Some(Action::Run),
    }
}

pub struct BattleResult {
    pub outcome: Outcome,
    pub party: Vec<Mon>,
    pub caught: Option<Mon>,
    /// Opposing species met, for the dex.
    pub seen: Vec<engine::data::SpeciesId>,
}

/// Runs a battle to the end, in front of `backdrop`. Items used come out of `bag`.
pub fn run(
    ctx: &mut Ctx,
    kind: BattleKind,
    backdrop: Backdrop,
    intro: Option<String>,
    party: Vec<Mon>,
    foes: Vec<Mon>,
    bag: &mut Bag,
) -> BattleResult {
    // Each backdrop has its own background palette; the overworld loads its own
    // again when it shows the map.
    ctx.set_palette(gfx::Palette::Battle(backdrop));
    fight(ctx, kind, backdrop, intro, party, foes, bag)
}

fn fight(
    ctx: &mut Ctx,
    kind: BattleKind,
    backdrop: Backdrop,
    intro: Option<String>,
    party: Vec<Mon>,
    foes: Vec<Mon>,
    bag: &mut Bag,
) -> BattleResult {
    ctx.clear_screen();
    let scenery = gfx::backdrop(backdrop);
    let mut bg = RegularBackground::new(
        Priority::P3,
        RegularBackgroundSize::Background32x32,
        scenery.tiles.format(),
    );
    bg.fill_with(scenery);
    let mut view = View {
        bg,
        sides: [None, None],
        seen: Vec::new(),
        foe_team: match kind {
            BattleKind::Trainer => {
                Some((foes.len(), foes.iter().filter(|m| m.is_fainted()).count()))
            }
            BattleKind::Wild => None,
        },
    };
    let seed = ctx.frame_count.wrapping_mul(2_654_435_761) | 1;
    let mut battle = Battle::new(&GAME, kind, party, foes, seed);
    if let Some(intro) = intro {
        ctx.message(&intro, &mut |f| view.draw(f));
    }
    let mut menu_pos = 0;
    let mut opening = true;
    loop {
        play_events(ctx, &mut battle, &mut view, opening);
        opening = false;
        match battle.request() {
            Request::Ended(outcome) => {
                ctx.clear_screen();
                let caught = battle.caught.take();
                return BattleResult {
                    outcome,
                    party: battle.into_player_party(),
                    caught,
                    seen: core::mem::take(&mut view.seen),
                };
            }
            Request::Action => {
                let Some(action) = choose_action(ctx, &mut battle, &view, bag, &mut menu_pos)
                else {
                    continue;
                };
                ctx.ui.clear(MESSAGE_BOX);
                ctx.text.clear(MESSAGE_BOX);
                match battle.act(action) {
                    Ok(()) => {
                        if let Action::Item { item, .. } = action {
                            bag.take(item);
                        }
                    }
                    Err(e) => ctx.message(error_text(e), &mut |f| view.draw(f)),
                }
            }
            Request::Switch => {
                let i = menus::party(
                    ctx,
                    battle.player_party(),
                    "Choose the next monster.",
                    false,
                    &mut |f| view.draw(f),
                )
                .unwrap_or(0);
                draw_hud(ctx, &view);
                if let Err(e) = battle.switch_to(i) {
                    ctx.message(error_text(e), &mut |f| view.draw(f));
                }
            }
            Request::LearnMove {
                party_index,
                move_id,
            } => {
                let mon = &battle.player_party()[party_index];
                let name = mon.name(&GAME);
                let new = GAME.move_data(move_id).name;
                ctx.message(
                    &format!("{name} wants to learn {new}, but already knows four moves."),
                    &mut |f| view.draw(f),
                );
                let pick = crate::learn::choose_forget(ctx, mon, move_id);
                ctx.clear_screen();
                draw_hud(ctx, &view);
                let choice = match pick {
                    Some(i) => LearnChoice::Forget(i),
                    None => LearnChoice::Skip,
                };
                battle
                    .learn(choice)
                    .expect("a learn request accepts any choice");
            }
        }
    }
}

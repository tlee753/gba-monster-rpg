//! Shared graphics: assets, the UI and text layers, and the per-frame `Ctx`.
//!
//! Layer order, back to front:
//!   P3  battle backdrop          P2  overworld map, then sprites (objects) on P2
//!   P1  UI boxes and HP bars     P0  text

use alloc::{string::String, vec::Vec};

use agb::{
    display::{
        GraphicsFrame, Priority, Rgb,
        font::{Font, Layout, LayoutSettings, RegularBackgroundTextRenderer},
        tiled::{DynamicTile16, RegularBackground, RegularBackgroundSize, TileEffect, TileFormat},
    },
    include_background_gfx, include_font,
    input::{Button, ButtonController},
};

// 256-colour mode: all background art shares one palette, filled from bank 0 upwards, which
// leaves the top two banks free for text. Keep the background art under 224 colours in total.
include_background_gfx!(mod bg,
    tileset => 256 deduplicate "../assets/tileset.png",
    ui => 256 deduplicate "../assets/ui.png",
    battle_bg => 256 deduplicate "../assets/battle_bg.png",
);
pub use bg::{battle_bg as BATTLE_BG, tileset as TILESET, ui as UI};

include!(concat!(env!("OUT_DIR"), "/sprites.rs"));

pub static FONT: Font = include_font!("../assets/font/ark-pixel-10px-proportional-ja.ttf", 10);

/// Background palette banks used by the (16-colour) text layer: normal text, the inverted
/// text of a selected menu option, and the gold text of an option marked for swapping.
pub const TEXT_PALETTE: u8 = 15;
pub const SELECTED_PALETTE: u8 = 14;
pub const MARKED_PALETTE: u8 = 13;

/// ui.png tile indices (see tools/artgen).
pub mod ui_tile {
    pub const FILL: usize = 0;
    pub const TL: usize = 1;
    pub const T: usize = 2;
    pub const TR: usize = 3;
    pub const L: usize = 4;
    pub const R: usize = 5;
    pub const BL: usize = 6;
    pub const B: usize = 7;
    pub const BR: usize = 8;
    pub const BAR_GREEN: usize = 10;
    pub const BAR_YELLOW: usize = 20;
    pub const BAR_RED: usize = 30;
    pub const BAR_CAP: usize = 19;
    pub const CLEAR: usize = 39;
    /// The rounded highlight behind a selected option: top row, then bottom row.
    pub const PILL_TL: usize = 40;
    pub const PILL_T: usize = 41;
    pub const PILL_TR: usize = 42;
    pub const PILL_BL: usize = 43;
    pub const PILL_B: usize = 44;
    pub const PILL_BR: usize = 45;
    /// The thin experience bar, filled 0..=8 px.
    pub const EXP: usize = 50;
    /// Type badges: six tiles per type (top-left, top, top-right, then the bottom row).
    pub const TYPE_BADGE: usize = 60;
}

/// Type badges are this many tiles wide (and two tall).
pub const BADGE_W: i32 = 6;

/// A rectangle in 8x8 tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    fn overlaps(&self, o: &Rect) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }

    /// Top-left pixel of the box's inside, where text starts.
    pub const fn text_origin(&self) -> (i32, i32) {
        (self.x * 8 + 10, self.y * 8 + 6)
    }
}

/// A menu of options in a box, in one column or a grid.
#[derive(Clone, Copy)]
pub struct Menu<'a> {
    pub rect: Rect,
    pub options: &'a [String],
    pub cols: usize,
    /// Column width in pixels.
    pub col_w: i32,
    pub start: usize,
    /// Whether B backs out (returning `None`).
    pub cancel: bool,
    /// Whether SELECT marks an option and A on another swaps them ([`Pick::Swap`]).
    pub reorder: bool,
    /// Whether to draw the box (otherwise the caller has drawn it and anything else inside).
    pub frame: bool,
    /// Buttons that leave the menu with [`Pick::Button`].
    pub exit_on: &'a [Button],
}

/// How a menu was left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Chosen(usize),
    Cancelled,
    /// SELECT marked the first option, then A was pressed on the second.
    Swap(usize, usize),
    /// One of the menu's `exit_on` buttons, with the cursor position.
    Button(Button, usize),
}

impl<'a> Menu<'a> {
    /// A single column filling `rect`.
    pub fn list(rect: Rect, options: &'a [String]) -> Self {
        Self {
            rect,
            options,
            cols: 1,
            col_w: rect.w * 8 - 16,
            start: 0,
            cancel: false,
            reorder: false,
            frame: true,
            exit_on: &[],
        }
    }

    pub fn grid(self, cols: usize, col_w: i32) -> Self {
        Self {
            cols,
            col_w,
            ..self
        }
    }

    pub fn start_at(self, start: usize) -> Self {
        Self { start, ..self }
    }

    pub fn cancellable(self, cancel: bool) -> Self {
        Self { cancel, ..self }
    }

    pub fn reorderable(self, reorder: bool) -> Self {
        Self { reorder, ..self }
    }

    pub fn without_frame(self) -> Self {
        Self {
            frame: false,
            ..self
        }
    }

    pub fn exit_on(self, exit_on: &'a [Button]) -> Self {
        Self { exit_on, ..self }
    }
}

/// The message box along the bottom of the screen.
pub const MESSAGE_BOX: Rect = Rect::new(0, 14, 30, 6);

fn new_layer(priority: Priority, format: TileFormat) -> RegularBackground {
    RegularBackground::new(priority, RegularBackgroundSize::Background32x32, format)
}

/// Window boxes, the cursor and HP bars, drawn from ui.png.
pub struct UiLayer {
    pub bg: RegularBackground,
}

impl UiLayer {
    fn new() -> Self {
        Self {
            bg: new_layer(Priority::P1, UI.tiles.format()),
        }
    }

    pub fn clear_all(&mut self) {
        self.bg = new_layer(Priority::P1, UI.tiles.format());
    }

    pub fn set(&mut self, x: i32, y: i32, tile: usize) {
        self.bg.set_tile((x, y), &UI.tiles, UI.tile_settings[tile]);
    }

    pub fn clear(&mut self, r: Rect) {
        for y in r.y..r.y + r.h {
            for x in r.x..r.x + r.w {
                self.set(x, y, ui_tile::CLEAR);
            }
        }
    }

    pub fn draw_box(&mut self, r: Rect) {
        use ui_tile::*;
        for y in r.y..r.y + r.h {
            for x in r.x..r.x + r.w {
                let (left, right) = (x == r.x, x == r.x + r.w - 1);
                let (top, bottom) = (y == r.y, y == r.y + r.h - 1);
                let tile = match (left, right, top, bottom) {
                    (true, _, true, _) => TL,
                    (_, true, true, _) => TR,
                    (true, _, _, true) => BL,
                    (_, true, _, true) => BR,
                    (_, _, true, _) => T,
                    (_, _, _, true) => B,
                    (true, ..) => L,
                    (_, true, ..) => R,
                    _ => FILL,
                };
                self.set(x, y, tile);
            }
        }
    }

    /// An 8-tile HP bar (two caps and 48 pixels of fill) starting at tile `(x, y)`.
    pub fn hp_bar(&mut self, x: i32, y: i32, hp: u16, max: u16) {
        let max = max.max(1) as i32;
        let hp = hp as i32;
        let px = if hp > 0 { (hp * 48 / max).max(1) } else { 0 };
        let colour = if hp * 2 > max {
            ui_tile::BAR_GREEN
        } else if hp * 5 > max {
            ui_tile::BAR_YELLOW
        } else {
            ui_tile::BAR_RED
        };
        self.set(x, y, ui_tile::BAR_CAP);
        for i in 0..6 {
            self.set(x + 1 + i, y, colour + (px - i * 8).clamp(0, 8) as usize);
        }
        self.set(x + 7, y, ui_tile::BAR_CAP);
    }

    /// An 8-tile (64 pixel) experience bar starting at tile `(x, y)`, filled `px` pixels.
    pub fn exp_bar(&mut self, x: i32, y: i32, px: i32) {
        for i in 0..8 {
            self.set(x + i, y, ui_tile::EXP + (px - i * 8).clamp(0, 8) as usize);
        }
    }
}

/// Text drawn onto its own background. Each piece of text owns a rectangle of tiles; clearing
/// a rectangle frees the text inside it.
pub struct TextLayer {
    pub bg: RegularBackground,
    items: Vec<TextItem>,
    blank: DynamicTile16,
}

/// One piece of text on the layer: the tiles it owns, its renderer (which owns the glyph
/// tiles), and how to draw it again if a neighbour damages it.
struct TextItem {
    area: Rect,
    _renderer: RegularBackgroundTextRenderer,
    redraw: Option<Redraw>,
}

struct Redraw {
    palette: u8,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    text: String,
}

impl TextLayer {
    fn new() -> Self {
        Self {
            bg: new_layer(Priority::P0, TileFormat::FourBpp),
            items: Vec::new(),
            blank: DynamicTile16::new().fill_with(0),
        }
    }

    pub fn clear_all(&mut self) {
        self.bg = new_layer(Priority::P0, TileFormat::FourBpp);
        self.items.clear();
    }

    pub fn clear(&mut self, r: Rect) {
        let mut dropped = Vec::new();
        self.items.retain(|item| {
            let hit = item.area.overlaps(&r);
            if hit {
                dropped.push(item.area);
            }
            !hit
        });
        dropped.push(r);
        for area in dropped {
            for y in area.y..area.y + area.h {
                for x in area.x..area.x + area.w {
                    self.bg
                        .set_tile_dynamic16((x, y), &self.blank, TileEffect::default());
                }
            }
        }
    }

    fn settings(width: i32) -> LayoutSettings {
        LayoutSettings::new()
            .with_max_line_length(width)
            .with_palette_index(1)
            .with_drop_shadow(2)
            .with_max_group_width(16)
    }

    /// agb 0.25's line breaking drops a final line of a single byte (so "A" never shows).
    /// A trailing space avoids that and draws nothing.
    fn padded(text: &str) -> String {
        let mut s = String::with_capacity(text.len() + 1);
        s.push_str(text);
        s.push(' ');
        s
    }

    /// Width in pixels of `text` on one line, including the drop shadow.
    pub fn width(text: &str) -> i32 {
        Layout::new(&Self::padded(text), &FONT, &Self::settings(1000))
            .map(|g| g.position().x + g.bounds().x)
            .max()
            .unwrap_or(0)
    }

    fn area(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect::new(
            x / 8,
            y / 8,
            (x + w - 1) / 8 - x / 8 + 1,
            (y + h - 1) / 8 - y / 8 + 1,
        )
    }

    /// Draws text at pixel `(x, y)`, wrapped to `w` pixels, replacing whatever text was there.
    pub fn print(&mut self, x: i32, y: i32, w: i32, h: i32, text: &str) {
        self.print_in(TEXT_PALETTE, x, y, w, h, text);
    }

    /// [`TextLayer::print`] in another palette bank.
    pub fn print_in(&mut self, palette: u8, x: i32, y: i32, w: i32, h: i32, text: &str) {
        let area = Self::area(x, y, w, h);
        self.clear(area);
        let mut renderer = RegularBackgroundTextRenderer::new((x, y), palette);
        for group in Layout::new(&Self::padded(text), &FONT, &Self::settings(w)) {
            renderer.show(&mut self.bg, &group);
        }
        // agb's renderer also claims the tile column just right of the text, writing a blank
        // tile there. Text that starts in that column has lost a tile, so draw it again (which
        // may in turn damage the text to its right, and so on along the row).
        let spill = Rect::new(area.x + area.w, area.y, 1, area.h);
        let damaged: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.redraw.is_some() && item.area.overlaps(&spill))
            .map(|(i, _)| i)
            .collect();
        self.items.push(TextItem {
            area,
            _renderer: renderer,
            redraw: Some(Redraw {
                palette,
                x,
                y,
                w,
                h,
                text: String::from(text),
            }),
        });
        let mut redraws = Vec::new();
        for i in damaged.into_iter().rev() {
            redraws.extend(self.items.remove(i).redraw);
        }
        for r in redraws {
            self.print_in(r.palette, r.x, r.y, r.w, r.h, &r.text);
        }
    }
}

/// Everything a scene needs each frame.
pub struct Ctx<'g> {
    pub gfx: agb::display::Graphics<'g>,
    pub input: ButtonController,
    pub ui: UiLayer,
    pub text: TextLayer,
    pub frame_count: u32,
    /// Where menus were left, so they reopen there.
    pub memory: MenuMemory,
}

/// Cursor positions remembered between visits to a menu.
#[derive(Clone, Copy, Debug, Default)]
pub struct MenuMemory {
    /// The start menu's last option.
    pub start_menu: usize,
    /// The last item chosen from the bag (by id, since the bag is sorted by name).
    pub bag_item: Option<engine::data::ItemId>,
}

impl<'g> Ctx<'g> {
    pub fn new(mut gfx: agb::display::Graphics<'g>) -> Self {
        gfx.set_background_palettes(bg::PALETTES);
        // Light text with a dark shadow on dark windows.
        gfx.set_background_palette_colour(TEXT_PALETTE as usize, 1, Rgb::new(232, 236, 244).into());
        gfx.set_background_palette_colour(TEXT_PALETTE as usize, 2, Rgb::new(8, 10, 16).into());
        // Selected options: dark text on the light highlight (the shadow colour matches the
        // highlight, so it disappears). Keep in step with PILL in tools/artgen.
        gfx.set_background_palette_colour(
            SELECTED_PALETTE as usize,
            1,
            Rgb::new(24, 28, 40).into(),
        );
        gfx.set_background_palette_colour(
            SELECTED_PALETTE as usize,
            2,
            Rgb::new(216, 222, 240).into(),
        );
        // Marked options: gold text with the usual dark shadow.
        gfx.set_background_palette_colour(
            MARKED_PALETTE as usize,
            1,
            Rgb::new(248, 204, 72).into(),
        );
        gfx.set_background_palette_colour(MARKED_PALETTE as usize, 2, Rgb::new(8, 10, 16).into());
        Self {
            gfx,
            input: ButtonController::new(),
            ui: UiLayer::new(),
            text: TextLayer::new(),
            frame_count: 0,
            memory: MenuMemory::default(),
        }
    }

    /// Shows one frame: `scene` draws the map or battle and its sprites, then UI and text go on
    /// top. Then reads the buttons for the next frame.
    pub fn present(&mut self, scene: &mut dyn FnMut(&mut GraphicsFrame)) {
        let mut frame = self.gfx.frame();
        scene(&mut frame);
        self.ui.bg.show(&mut frame);
        self.text.bg.show(&mut frame);
        frame.commit();
        self.input.update();
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    pub fn pressed(&self, button: Button) -> bool {
        self.input.is_just_pressed(button)
    }

    pub fn clear_screen(&mut self) {
        self.ui.clear_all();
        self.text.clear_all();
    }

    /// Shows `text` in the message box, letter by letter, and waits for A or B.
    pub fn message(&mut self, text: &str, scene: &mut dyn FnMut(&mut GraphicsFrame)) {
        self.show_message(MESSAGE_BOX, text, scene);
        loop {
            self.present(scene);
            if self.pressed(Button::A) || self.pressed(Button::B) {
                break;
            }
        }
    }

    /// Draws `text` in box `r` with a typewriter effect (A skips ahead), without waiting after.
    pub fn show_message(&mut self, r: Rect, text: &str, scene: &mut dyn FnMut(&mut GraphicsFrame)) {
        self.ui.draw_box(r);
        self.text.clear(r);
        let (x, y) = r.text_origin();
        let w = r.w * 8 - 20;
        let mut layout = Layout::new(&TextLayer::padded(text), &FONT, &TextLayer::settings(w));
        let mut renderer = RegularBackgroundTextRenderer::new((x, y), TEXT_PALETTE);
        let mut instant = false;
        loop {
            let mut done = false;
            for _ in 0..if instant { 1000 } else { 2 } {
                match layout.next() {
                    Some(group) => renderer.show(&mut self.text.bg, &group),
                    None => {
                        done = true;
                        break;
                    }
                }
            }
            if done {
                break;
            }
            self.present(scene);
            instant |= self.pressed(Button::A);
        }
        self.text.items.push(TextItem {
            area: r,
            _renderer: renderer,
            redraw: None,
        });
    }

    /// Shows `menu` and returns the chosen index, or `None` if it was cancelled with B.
    pub fn choose(
        &mut self,
        menu: &Menu,
        scene: &mut dyn FnMut(&mut GraphicsFrame),
    ) -> Option<usize> {
        match self.pick(menu, scene, &mut |_, _| {}) {
            Pick::Chosen(i) => Some(i),
            _ => None,
        }
    }

    /// Draws the rounded highlight (or plain box fill) behind `w` tiles at `(tx, ty)`, two
    /// tiles tall.
    pub fn highlight(&mut self, tx: i32, ty: i32, w: i32, selected: bool) {
        for dx in 0..w {
            let (top, bottom) = if !selected {
                (ui_tile::FILL, ui_tile::FILL)
            } else if dx == 0 {
                (ui_tile::PILL_TL, ui_tile::PILL_BL)
            } else if dx == w - 1 {
                (ui_tile::PILL_TR, ui_tile::PILL_BR)
            } else {
                (ui_tile::PILL_T, ui_tile::PILL_B)
            };
            self.ui.set(tx + dx, ty, top);
            self.ui.set(tx + dx, ty + 1, bottom);
        }
    }

    /// A type badge, [`BADGE_W`] tiles wide and two tall, with the type's name on it.
    pub fn type_badge(&mut self, tx: i32, ty: i32, t: engine::data::TypeId) {
        let base = ui_tile::TYPE_BADGE + 6 * t as usize;
        for dx in 0..BADGE_W {
            let col = if dx == 0 {
                0
            } else if dx == BADGE_W - 1 {
                2
            } else {
                1
            };
            self.ui.set(tx + dx, ty, base + col);
            self.ui.set(tx + dx, ty + 1, base + 3 + col);
        }
        let name = content::GAME.types[t as usize].name;
        let w = TextLayer::width(name);
        let inset = ((BADGE_W * 8 - w) / 2).max(0);
        self.text.print(tx * 8 + inset, ty * 8, w + 2, 12, name);
    }

    /// Shows `menu` until an option is chosen or it is left another way. `on_cursor` runs
    /// whenever the cursor lands on an option (including the first), to show details.
    pub fn pick(
        &mut self,
        menu: &Menu,
        scene: &mut dyn FnMut(&mut GraphicsFrame),
        on_cursor: &mut dyn FnMut(&mut Self, usize),
    ) -> Pick {
        let Menu {
            rect: r,
            options,
            cols,
            col_w,
            start,
            cancel,
            reorder,
            frame,
            exit_on,
        } = *menu;
        if frame {
            self.ui.draw_box(r);
            self.text
                .clear(Rect::new(r.x + 1, r.y + 1, r.w - 2, r.h - 2));
        }
        let pos = |i: usize| -> (i32, i32) {
            let (col, row) = ((i % cols) as i32, (i / cols) as i32);
            (r.x + 1 + col * col_w / 8, r.y + 1 + row * 2)
        };
        let tiles_wide = col_w / 8;
        // Draws option `i` plain, marked or selected: selected text is inverted inside a
        // rounded box, marked text is gold.
        let draw = |ctx: &mut Self, i: usize, selected: bool, marked: bool| {
            let (tx, ty) = pos(i);
            ctx.highlight(tx, ty, tiles_wide, selected);
            let palette = if selected {
                SELECTED_PALETTE
            } else if marked {
                MARKED_PALETTE
            } else {
                TEXT_PALETTE
            };
            ctx.text
                .print_in(palette, tx * 8 + 6, ty * 8, col_w - 10, 12, &options[i]);
        };
        let n = options.len();
        let mut cursor = start.min(n.saturating_sub(1));
        let mut marked: Option<usize> = None;
        for i in 0..n {
            draw(self, i, i == cursor, false);
        }
        on_cursor(self, cursor);
        loop {
            self.present(scene);
            let before = cursor;
            let before_mark = marked;
            if self.pressed(Button::A) {
                match marked {
                    Some(m) if m != cursor => return Pick::Swap(m, cursor),
                    Some(_) => marked = None,
                    None => return Pick::Chosen(cursor),
                }
            }
            if reorder && self.pressed(Button::Select) {
                marked = if marked == Some(cursor) {
                    None
                } else {
                    Some(cursor)
                };
            }
            if self.pressed(Button::B) {
                if marked.is_some() {
                    marked = None;
                } else if cancel {
                    return Pick::Cancelled;
                }
            }
            if let Some(&b) = exit_on.iter().find(|&&b| self.pressed(b)) {
                return Pick::Button(b, cursor);
            }
            if self.pressed(Button::Down) && cursor + cols < n {
                cursor += cols;
            }
            if self.pressed(Button::Up) && cursor >= cols {
                cursor -= cols;
            }
            if cols > 1 && self.pressed(Button::Right) && cursor % cols + 1 < cols && cursor + 1 < n
            {
                cursor += 1;
            }
            if cols > 1 && self.pressed(Button::Left) && !cursor.is_multiple_of(cols) {
                cursor -= 1;
            }
            if cursor != before || marked != before_mark {
                for i in [before, cursor]
                    .into_iter()
                    .chain(before_mark)
                    .chain(marked)
                {
                    draw(self, i, i == cursor, marked == Some(i));
                }
            }
            if cursor != before {
                on_cursor(self, cursor);
            }
        }
    }
}

/// Text helpers shared by menus.
pub fn mon_line(m: &engine::mon::Mon) -> String {
    let data = &content::GAME;
    let status = m.status.map_or("", engine::text::status_label);
    alloc::format!(
        "{}  Lv{}  {}/{} {status}",
        m.name(data),
        m.level,
        m.hp,
        m.max_hp(data)
    )
}

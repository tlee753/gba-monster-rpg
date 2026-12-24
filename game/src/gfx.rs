//! Shared graphics: assets, the UI and text layers, and the per-frame `Ctx`.
//!
//! Layer order, back to front:
//!   P3  battle backdrop          P2  overworld map, then sprites (objects) on P2
//!   P1  UI boxes and HP bars     P0  text

use alloc::{format, string::String, vec::Vec};

use agb::{
    display::{
        GraphicsFrame, Priority, Rgb,
        font::{ChangeColour, Font, Layout, LayoutSettings, LetterGroup},
        tiled::{DynamicTile16, RegularBackground, RegularBackgroundSize, TileEffect, TileFormat},
    },
    fixnum::{Vector2D, vec2},
    include_background_gfx, include_font,
    input::{Button, ButtonController},
};

// 256-colour mode: all background art shares one palette, filled from bank 0 upwards, which
// leaves the top two banks free for text. Keep the background art under 224 colours in total.
include_background_gfx!(mod bg,
    tileset => 256 deduplicate "../assets/tileset.png",
    ui => 256 deduplicate "../assets/ui.png",
    battle_bg => 256 deduplicate "../assets/battle_bg.png",
    battle_bg_mountain => 256 deduplicate "../assets/battle_bg_mountain.png",
    battle_bg_snow => 256 deduplicate "../assets/battle_bg_snow.png",
    battle_bg_beach => 256 deduplicate "../assets/battle_bg_beach.png",
    battle_bg_marsh => 256 deduplicate "../assets/battle_bg_marsh.png",
    battle_bg_desert => 256 deduplicate "../assets/battle_bg_desert.png",
    battle_bg_canyon => 256 deduplicate "../assets/battle_bg_canyon.png",
    battle_bg_dusk => 256 deduplicate "../assets/battle_bg_dusk.png",
    battle_bg_indoor => 256 deduplicate "../assets/battle_bg_indoor.png",
    region_map => 256 deduplicate "../assets/region_map.png",
);
pub use bg::{region_map as REGION_MAP, tileset as TILESET, ui as UI};

/// The battle backdrop for a map's scenery.
pub fn backdrop(b: engine::world::Backdrop) -> &'static agb::display::tile_data::TileData {
    use engine::world::Backdrop;
    match b {
        Backdrop::Grass => &bg::battle_bg,
        Backdrop::Mountain => &bg::battle_bg_mountain,
        Backdrop::Snow => &bg::battle_bg_snow,
        Backdrop::Beach => &bg::battle_bg_beach,
        Backdrop::Marsh => &bg::battle_bg_marsh,
        Backdrop::Desert => &bg::battle_bg_desert,
        Backdrop::Canyon => &bg::battle_bg_canyon,
        Backdrop::Dusk => &bg::battle_bg_dusk,
        Backdrop::Indoor => &bg::battle_bg_indoor,
    }
}

include!(concat!(env!("OUT_DIR"), "/sprites.rs"));

agb::include_aseprite!(mod portrait_sprite, "../assets/portrait.png");
/// The player's picture on the player card (64x64, drawn by tools/artgen).
pub static PORTRAIT: &agb::display::object::Tag = &portrait_sprite::PORTRAIT;

pub static FONT: Font = include_font!("../assets/font/ark-pixel-10px-proportional-ja.ttf", 10);

/// Background palette banks used by the (16-colour) text layer: normal text, the inverted
/// text of a selected menu option, and the gold text of an option marked for swapping.
pub const TEXT_PALETTE: u8 = 15;
pub const SELECTED_PALETTE: u8 = 14;
pub const MARKED_PALETTE: u8 = 13;

/// Colour indices within a text palette bank.
const TEXT_COLOUR: u32 = 1;
const SHADOW_COLOUR: u32 = 2;
/// Put these in a string to switch its colour: green, red, then back to the normal colour.
pub const GREEN: char = ChangeColour::new(3).to_char();
pub const RED: char = ChangeColour::new(4).to_char();
pub const NORMAL: char = ChangeColour::new(TEXT_COLOUR).to_char();
#[allow(dead_code)]
pub const GOLD: char = ChangeColour::new(5).to_char();
pub const DIM: char = ChangeColour::new(6).to_char();
pub const ORANGE: char = ChangeColour::new(7).to_char();
pub const CYAN: char = ChangeColour::new(8).to_char();
/// Light green and magenta: 4x and 1/4x effectiveness.
pub const LIME: char = ChangeColour::new(9).to_char();
pub const MAGENTA: char = ChangeColour::new(10).to_char();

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
    /// The player card's badge bar: per badge (red, orange, yellow, green, cyan, blue,
    /// violet, magenta), then for a badge not yet won, three tiles: left end, middle, right
    /// end.
    pub const BADGE_BAR: usize = 10;
    // 50..=58 hold an older thin exp bar, no longer used.
    pub const CLEAR: usize = 39;
    /// The rounded highlight behind a selected option: top row, then bottom row.
    pub const PILL_TL: usize = 40;
    pub const PILL_T: usize = 41;
    pub const PILL_TR: usize = 42;
    pub const PILL_BL: usize = 43;
    pub const PILL_B: usize = 44;
    pub const PILL_BR: usize = 45;
    /// The experience bar set into a box's bottom edge, filled 0..=8 px.
    pub const EDGE_EXP: usize = 60;
    /// The battle HP bar, two tiles tall: per colour (green, yellow, red), 9 top tiles filled
    /// 0..=8 px, then 9 bottom tiles.
    pub const BIG_HP: usize = 70;
    /// Ten tiles per type: a badge (top-left, top, top-right, then the bottom row) and a
    /// battle icon two tiles square (top-left, top-right, bottom-left, bottom-right).
    /// Region map town markers: visited, not visited, then both under the cursor.
    pub const TOWN: usize = 124;
    pub const TYPE_BADGE: usize = 130;
    /// After the type tiles (whose count depends on the game's types), the summary's stat
    /// bars: this many colours from red to bright green, each a 4 px band filled 0..=8 px in
    /// the top half of a tile (9 tiles), then the bottom half (9). Then the summary's blue exp
    /// bar, 18 tiles laid out like `BIG_HP`. Then the move category badges, six tiles each
    /// (see `Ctx::category_badge`).
    pub const STAT_TIERS: usize = 6;
    pub const TYPE_STRIDE: usize = 10;
    pub const TYPE_ICON: usize = TYPE_BADGE + 6;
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
    /// Whether options are centred in their column (otherwise left-aligned).
    pub centred: bool,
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
            centred: false,
        }
    }

    pub fn centred(self) -> Self {
        Self {
            centred: true,
            ..self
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

/// Where a scrolling list ([`Ctx::scroll_list`]) goes: `rows` options at once, two tiles
/// apart from tile `(x, y)`, each `w` tiles wide. The last `right_w` tiles of a row hold the
/// option's right-aligned second column. ▲ and ▼ show in the column just right of the rows
/// when there is more above or below.
#[derive(Clone, Copy, Debug)]
pub struct ScrollArea {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub rows: usize,
    pub right_w: i32,
}

/// Frames a direction is held before a list starts scrolling by itself, then frames per step.
pub const REPEAT_DELAY: u32 = 16;
pub const REPEAT_EVERY: u32 = 3;

fn new_layer(priority: Priority, format: TileFormat) -> RegularBackground {
    RegularBackground::new(priority, RegularBackgroundSize::Background32x32, format)
}

/// Window boxes, the cursor and HP bars, drawn from ui.png.
pub struct UiLayer {
    pub bg: RegularBackground,
    /// The background replaced by [`UiLayer::clear_all`], kept until the next commit.
    old: Option<RegularBackground>,
}

impl UiLayer {
    fn new() -> Self {
        Self {
            bg: new_layer(Priority::P1, UI.tiles.format()),
            old: None,
        }
    }

    /// Clears the whole layer by starting a new background.
    ///
    /// The old one is kept until just before the next frame is committed. Dropping it at once
    /// would free its screenblock while the screen still shows it, and the next text drawn
    /// could be given that memory, showing up as garbage (a black box in the top-left corner)
    /// until the frame is committed.
    pub fn clear_all(&mut self) {
        let old = core::mem::replace(&mut self.bg, new_layer(Priority::P1, UI.tiles.format()));
        self.old.get_or_insert(old);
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

    /// The battle HP bar: `w` tiles wide and two tall from tile `(x, y)`, with no frame. Its
    /// fill is 12 px tall, leaving room for text inside.
    pub fn big_hp_bar(&mut self, x: i32, y: i32, w: i32, hp: u16, max: u16) {
        let max = max.max(1) as i32;
        let hp = hp as i32;
        let px = if hp > 0 { (hp * w * 8 / max).max(1) } else { 0 };
        let colour = if hp * 2 > max {
            0
        } else if hp * 5 > max {
            1
        } else {
            2
        };
        self.tall_bar(x, y, w, ui_tile::BIG_HP + colour * 18, px);
    }

    /// First tile of the summary's stat bars, which follow the type tiles.
    fn stat_bar_tiles() -> usize {
        ui_tile::TYPE_BADGE + ui_tile::TYPE_STRIDE * content::GAME.types.len()
    }

    /// A summary stat bar: a 4 px band `w` tiles long whose top is at pixel row `band_y` (a
    /// multiple of 4), filled to `value` out of `max` over a grey track, coloured from red
    /// (low) to bright green (high).
    pub fn stat_bar(&mut self, x: i32, band_y: i32, w: i32, value: u32, max: u32) {
        let max = max.max(1);
        let px = ((value.min(max) * w as u32 * 8 / max) as i32).max(1);
        let tier = (value as usize * ui_tile::STAT_TIERS / (max as usize + 1))
            .min(ui_tile::STAT_TIERS - 1);
        let half = (band_y.rem_euclid(8) / 4) as usize;
        let first = Self::stat_bar_tiles() + tier * 18 + half * 9;
        for i in 0..w {
            self.set(x + i, band_y / 8, first + (px - i * 8).clamp(0, 8) as usize);
        }
    }

    /// The summary's exp bar: like [`UiLayer::big_hp_bar`] but blue, filled `px` pixels.
    pub fn big_exp_bar(&mut self, x: i32, y: i32, w: i32, px: i32) {
        let first = Self::stat_bar_tiles() + 18 * ui_tile::STAT_TIERS;
        self.tall_bar(x, y, w, first, px);
    }

    /// A two-tile-tall bar filled `px` pixels, from 18 tiles: the top row filled 0..=8 px,
    /// then the bottom row.
    fn tall_bar(&mut self, x: i32, y: i32, w: i32, first: usize, px: i32) {
        for i in 0..w {
            let fill = (px - i * 8).clamp(0, 8) as usize;
            self.set(x + i, y, first + fill);
            self.set(x + i, y + 1, first + 9 + fill);
        }
    }

    /// A type's battle icon (two tiles wide and two tall: a 12 px rounded square with a
    /// symbol) at tile `(x, y)`.
    pub fn type_icon(&mut self, x: i32, y: i32, t: engine::data::TypeId) {
        let i = ui_tile::TYPE_ICON + ui_tile::TYPE_STRIDE * t as usize;
        self.set(x, y, i);
        self.set(x + 1, y, i + 1);
        self.set(x, y + 1, i + 2);
        self.set(x + 1, y + 1, i + 3);
    }

    /// An experience bar `w` tiles wide set into the bottom edge of a box, filled `px` pixels.
    pub fn edge_exp_bar(&mut self, x: i32, y: i32, w: i32, px: i32) {
        self.bar(x, y, w, ui_tile::EDGE_EXP, px);
    }

    fn bar(&mut self, x: i32, y: i32, w: i32, first: usize, px: i32) {
        for i in 0..w {
            self.set(x + i, y, first + (px - i * 8).clamp(0, 8) as usize);
        }
    }
}

/// Text drawn onto its own background. Each piece of text owns a rectangle of tiles; clearing
/// a rectangle frees the text inside it.
pub struct TextLayer {
    pub bg: RegularBackground,
    /// The background replaced by [`TextLayer::clear_all`], kept until the next commit.
    old: Option<RegularBackground>,
    items: Vec<TextItem>,
    /// Text that has been cleared but may still be on screen. Its glyph tiles are freed just
    /// before the next frame is committed, when nothing else can be drawn into them while the
    /// old frame still shows them.
    retired: Vec<TextItem>,
    blank: DynamicTile16,
}

/// One piece of text on the layer: the tiles it owns, its renderer (which owns the glyph
/// tiles), and how to draw it again if a neighbour damages it.
struct TextItem {
    area: Rect,
    _renderer: TextRenderer,
    redraw: Option<Redraw>,
}

/// Draws laid-out text onto a background, like agb's `RegularBackgroundTextRenderer` (which
/// this follows), but with a shadow one pixel right, one down and one diagonally. agb's own
/// drop shadow is only the diagonal, which leaves one-pixel notches where it doesn't touch
/// the letters.
pub struct TextRenderer {
    origin: Vector2D<i32>,
    palette_id: u8,
    /// The glyph tiles this text owns, by tile row and column from the origin's tile.
    tiles: Vec<Vec<Option<DynamicTile16>>>,
}

impl TextRenderer {
    pub fn new(origin: (i32, i32), palette_id: u8) -> Self {
        Self {
            origin: vec2(origin.0, origin.1),
            palette_id,
            tiles: Vec::new(),
        }
    }

    pub fn show(&mut self, bg: &mut RegularBackground, group: &LetterGroup) {
        self.show_offset(bg, group, 0);
    }

    /// [`TextRenderer::show`], `dy` pixels lower (to put several layouts in one renderer).
    pub fn show_offset(&mut self, bg: &mut RegularBackground, group: &LetterGroup, dy: i32) {
        let inner = vec2(
            self.origin.x.rem_euclid(8),
            self.origin.y.rem_euclid(8) + dy,
        );
        let strips: Vec<(Vector2D<i32>, u32)> = group
            .pixels_packed()
            .map(|(p, px)| (p + inner + group.position(), px))
            .collect();
        // All of the group's shadow first, so it never covers its own letters.
        for &(pos, px) in &strips {
            let shadow = set_nibbles(px) * SHADOW_COLOUR;
            for d in [vec2(1, 0), vec2(0, 1), vec2(1, 1)] {
                self.blit(bg, pos + d, shadow);
            }
        }
        for &(pos, px) in &strips {
            self.blit(bg, pos, px);
        }
    }

    /// Draws 8 packed pixels with their left edge at `pos` (relative to the origin's tile).
    fn blit(&mut self, bg: &mut RegularBackground, pos: Vector2D<i32>, px: u32) {
        let (x, y) = (pos.x / 8, pos.y / 8);
        let shift = pos.x.rem_euclid(8) * 4;
        let row_in_tile = pos.y.rem_euclid(8) as usize;
        if px << shift != 0 {
            overlay(
                &mut self.tile(bg, x, y).data_mut()[row_in_tile],
                px << shift,
            );
        }
        if shift > 0 && px >> (32 - shift) != 0 {
            overlay(
                &mut self.tile(bg, x + 1, y).data_mut()[row_in_tile],
                px >> (32 - shift),
            );
        }
    }

    /// The glyph tile at `(col, row)` from the origin's tile, put on the background the first
    /// time something is drawn in it. Only tiles with pixels in them are claimed, so text
    /// never blanks out a neighbour's tiles with empty ones.
    fn tile(&mut self, bg: &mut RegularBackground, col: i32, row: i32) -> &mut DynamicTile16 {
        let (c, r) = (col as usize, row as usize);
        if self.tiles.len() <= r {
            self.tiles.resize_with(r + 1, Vec::new);
        }
        let cells = &mut self.tiles[r];
        if cells.len() <= c {
            cells.resize_with(c + 1, || None);
        }
        let origin_tile = vec2(self.origin.x / 8, self.origin.y / 8);
        let palette = self.palette_id;
        cells[c].get_or_insert_with(|| {
            let tile = DynamicTile16::new().fill_with(0);
            bg.set_tile_dynamic16(
                vec2(col, row) + origin_tile,
                &tile,
                TileEffect::default().palette(palette),
            );
            tile
        })
    }
}

/// 1 in every nibble of `px` that isn't 0 (a mask of the pixels drawn), as in agb's blitter.
fn set_nibbles(px: u32) -> u32 {
    let hi = px & 0x8888_8888;
    let lo = px & 0x7777_7777;
    (hi | ((lo + 0x7777_7777) & 0x8888_8888)) >> 3
}

/// Writes the pixels of `src` that aren't 0 over `target`.
fn overlay(target: &mut u32, src: u32) {
    let mask = set_nibbles(src) * 0xf;
    *target = (*target & !mask) | src;
}

struct Redraw {
    palette: u8,
    area: Rect,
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
            old: None,
            items: Vec::new(),
            retired: Vec::new(),
            blank: DynamicTile16::new().fill_with(0),
        }
    }

    /// Clears the whole layer by starting a new background. The old background and the text's
    /// glyph tiles are kept until the next commit, as in [`UiLayer::clear_all`].
    pub fn clear_all(&mut self) {
        let old = core::mem::replace(&mut self.bg, new_layer(Priority::P0, TileFormat::FourBpp));
        self.old.get_or_insert(old);
        self.retired.append(&mut self.items);
    }

    pub fn clear(&mut self, r: Rect) {
        let mut dropped = Vec::new();
        let mut i = 0;
        while i < self.items.len() {
            if self.items[i].area.overlaps(&r) {
                let item = self.items.swap_remove(i);
                dropped.push(item.area);
                self.retired.push(item);
            } else {
                i += 1;
            }
        }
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
            .with_palette_index(TEXT_COLOUR as u8)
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
            .map(|g| g.position().x + g.bounds().x + 1)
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
        self.print_owning(palette, Self::area(x, y, w, h), x, y, w, h, text);
    }

    /// Prints `lines` one under another, `pitch` pixels apart, as one piece of text. Lines
    /// closer than 16 px share tile rows, which separate prints would clear for each other.
    pub fn print_lines(&mut self, x: i32, y: i32, w: i32, pitch: i32, lines: &[&str]) {
        let area = Self::area(x, y, w, pitch * lines.len() as i32);
        self.clear(area);
        let mut renderer = TextRenderer::new((x, y), TEXT_PALETTE);
        for (i, line) in lines.iter().enumerate() {
            for group in Layout::new(&Self::padded(line), &FONT, &Self::settings(w)) {
                renderer.show_offset(&mut self.bg, &group, i as i32 * pitch);
            }
        }
        self.items.push(TextItem {
            area,
            _renderer: renderer,
            redraw: None,
        });
    }

    /// [`TextLayer::print_in`], owning the tiles in `area` rather than those under its line
    /// box: for text nudged a few pixels into a row it mustn't clear, when its pixels don't
    /// reach that row.
    #[allow(clippy::too_many_arguments)]
    pub fn print_owning(
        &mut self,
        palette: u8,
        area: Rect,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        text: &str,
    ) {
        self.clear(area);
        let mut renderer = TextRenderer::new((x, y), palette);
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
                area,
                x,
                y,
                w,
                h,
                text: String::from(text),
            }),
        });
        let mut redraws = Vec::new();
        for i in damaged.into_iter().rev() {
            let mut item = self.items.remove(i);
            redraws.extend(item.redraw.take());
            self.retired.push(item);
        }
        for r in redraws {
            self.print_owning(r.palette, r.area, r.x, r.y, r.w, r.h, &r.text);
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
    /// The PC box last looked at, where deposited and caught monsters go first.
    pub pc_box: usize,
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
        // Coloured words (see GREEN, RED, GOLD and DIM): bright on dark windows, deeper on the
        // light highlight.
        let colours = [
            (
                TEXT_PALETTE,
                [
                    (104, 224, 112),
                    (248, 104, 96),
                    (248, 204, 72),
                    (88, 96, 120),
                    (248, 152, 56),
                    (96, 216, 232),
                    (184, 255, 128),
                    (240, 96, 232),
                ],
            ),
            (
                SELECTED_PALETTE,
                [
                    (24, 136, 56),
                    (192, 40, 40),
                    (176, 120, 0),
                    (128, 136, 160),
                    (200, 96, 0),
                    (0, 128, 160),
                    (72, 176, 24),
                    (176, 24, 168),
                ],
            ),
        ];
        for (bank, list) in colours {
            for (k, (r, g, b)) in list.into_iter().enumerate() {
                gfx.set_background_palette_colour(bank as usize, 3 + k, Rgb::new(r, g, b).into());
            }
        }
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
        // Free what the last frame showed but this one doesn't. Nothing allocates video memory
        // between here and the commit, after which the screen no longer shows it.
        self.ui.old = None;
        self.text.old = None;
        self.text.retired.clear();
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
        let mut renderer = TextRenderer::new((x, y), TEXT_PALETTE);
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
        self.type_badge_raised(tx, ty, t, 0);
    }

    /// [`Ctx::type_badge`] with its name `raise` pixels higher.
    pub fn type_badge_raised(&mut self, tx: i32, ty: i32, t: engine::data::TypeId, raise: i32) {
        let base = ui_tile::TYPE_BADGE + ui_tile::TYPE_STRIDE * t as usize;
        self.badge(tx, ty, base, content::GAME.types[t as usize].name, raise);
    }

    /// A move category badge like a type badge: red-orange for physical, dark blue for
    /// special, light green for status. Its name is raised 1 px, as on the summary.
    pub fn category_badge(&mut self, tx: i32, ty: i32, category: engine::data::Category) {
        use engine::data::Category;
        let (k, name) = match category {
            Category::Physical => (0, "Physical"),
            Category::Special => (1, "Special"),
            Category::Status => (2, "Status"),
        };
        // After the stat bars (18 tiles a tier) and the 18 tiles of the exp bar.
        let base = UiLayer::stat_bar_tiles() + 18 * ui_tile::STAT_TIERS + 18 + 6 * k;
        self.badge(tx, ty, base, name, 1);
    }

    /// A badge from the six tiles at `base`, with `name` centred on it.
    fn badge(&mut self, tx: i32, ty: i32, base: usize, name: &str, raise: i32) {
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
        let w = TextLayer::width(name);
        let inset = ((BADGE_W * 8 - w) / 2).max(0);
        let area = Rect::new(tx, ty, BADGE_W, 2);
        self.text.print_owning(
            TEXT_PALETTE,
            area,
            tx * 8 + inset,
            ty * 8 - raise,
            w + 2,
            12,
            name,
        );
    }

    /// Shows a list of `(left, right)` options in `area`, scrolling to keep the cursor in view
    /// (UP/DOWN, held to repeat). Returns when one is chosen, B is pressed, or one of `exit_on`
    /// is. `on_cursor` runs whenever the cursor lands on an option, including the first. With
    /// no options, `empty` shows dimmed in the first row and only B and `exit_on` do anything.
    #[allow(clippy::too_many_arguments)]
    pub fn scroll_list(
        &mut self,
        area: ScrollArea,
        options: &[(String, String)],
        empty: &str,
        start: usize,
        exit_on: &[Button],
        scene: &mut dyn FnMut(&mut GraphicsFrame),
        on_cursor: &mut dyn FnMut(&mut Self, usize),
    ) -> Pick {
        let n = options.len();
        let rows = area.rows;
        let mut cursor = start.min(n.saturating_sub(1));
        let mut top = cursor.saturating_sub(rows - 1);
        let row_y = |top: usize, i: usize| area.y + 2 * (i - top) as i32;
        let draw_row = |ctx: &mut Self, top: usize, i: usize, selected: bool| {
            let ty = row_y(top, i);
            ctx.highlight(area.x, ty, area.w, selected);
            let palette = if selected {
                SELECTED_PALETTE
            } else {
                TEXT_PALETTE
            };
            let (left, right) = &options[i];
            let left_w = (area.w - area.right_w) * 8 - 8;
            ctx.text
                .print_in(palette, area.x * 8 + 6, ty * 8, left_w, 12, left);
            if !right.is_empty() {
                let w = TextLayer::width(right);
                let x = (area.x + area.w) * 8 - 4 - w;
                ctx.text.print_in(palette, x, ty * 8, w + 2, 12, right);
            }
        };
        let draw_all = |ctx: &mut Self, top: usize, cursor: usize| {
            let h = 2 * rows as i32;
            ctx.text.clear(Rect::new(area.x, area.y, area.w + 2, h));
            for k in 0..rows {
                ctx.highlight(area.x, area.y + 2 * k as i32, area.w, false);
            }
            for i in top..(top + rows).min(n) {
                draw_row(ctx, top, i, i == cursor);
            }
            if n == 0 {
                let text = format!("{DIM}{empty}");
                let w = (area.w - 1) * 8;
                ctx.text.print(area.x * 8 + 6, area.y * 8, w, 12, &text);
            }
            let mark_x = (area.x + area.w) * 8;
            if top > 0 {
                ctx.text.print(mark_x, area.y * 8, 10, 12, "▲");
            }
            if top + rows < n {
                ctx.text.print(mark_x, (area.y + h - 2) * 8, 10, 12, "▼");
            }
        };
        draw_all(self, top, cursor);
        if n > 0 {
            on_cursor(self, cursor);
        }
        let mut held = 0u32;
        loop {
            self.present(scene);
            if self.pressed(Button::A) && n > 0 {
                return Pick::Chosen(cursor);
            }
            if self.pressed(Button::B) {
                return Pick::Cancelled;
            }
            if let Some(&b) = exit_on.iter().find(|&&b| self.pressed(b)) {
                return Pick::Button(b, cursor);
            }
            let dir: isize = if self.input.is_pressed(Button::Up) {
                -1
            } else if self.input.is_pressed(Button::Down) {
                1
            } else {
                0
            };
            if dir == 0 {
                held = 0;
                continue;
            }
            held += 1;
            if !(held == 1 || (held > REPEAT_DELAY && held.is_multiple_of(REPEAT_EVERY))) {
                continue;
            }
            let next = cursor as isize + dir;
            if n == 0 || next < 0 || next >= n as isize {
                continue;
            }
            let before = cursor;
            cursor = next as usize;
            if cursor < top {
                top = cursor;
                draw_all(self, top, cursor);
            } else if cursor >= top + rows {
                top = cursor + 1 - rows;
                draw_all(self, top, cursor);
            } else {
                draw_row(self, top, before, false);
                draw_row(self, top, cursor, true);
            }
            on_cursor(self, cursor);
        }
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
            centred,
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
            if centred {
                let w = TextLayer::width(&options[i]);
                let x = tx * 8 + (tiles_wide * 8 - w) / 2;
                ctx.text
                    .print_in(palette, x, ty * 8, w + 2, 12, &options[i]);
            } else {
                ctx.text
                    .print_in(palette, tx * 8 + 6, ty * 8, col_w - 10, 12, &options[i]);
            }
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

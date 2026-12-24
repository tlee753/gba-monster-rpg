//! Town and interior tiles: a building kit for each town's style (roof, eave, wall, window,
//! door), new grounds, each town's decorations, and the walls, floors and furniture of the
//! buildings you can walk into.
//!
//! Tile names (in tileset.json) pick what is drawn:
//!   `<style>_roof|eave|wall|window|door`  a building part in a town's style (see `style`)
//!   `<thing>@<floor>`                     furniture on an interior floor (wood, tile, stone,
//!                                         marble), such as `bed_top@wood`
//!   `iwall_<kind>`, `iwallb_<kind>`, `iwindow_<kind>`   an interior back wall (top, base,
//!                                         top with a window) of kind wood, paper, stone, marble
//!   anything else here by its own name.

use super::*;

/// How a roof is drawn.
#[derive(Clone, Copy, PartialEq)]
enum RoofKind {
    /// Rounded shingles like fish scales.
    Shingle,
    /// Flat rectangular slates in offset rows.
    Slate,
    /// Barrel tiles in columns, like terracotta.
    Barrel,
    /// Corrugated metal: vertical ribs.
    Metal,
    /// Leafy moss and thatch.
    Leaf,
    /// Shingles under a thick layer of snow.
    Snowy,
}

/// How a wall is drawn.
#[derive(Clone, Copy, PartialEq)]
enum WallKind {
    Siding,
    Brick,
    Stone,
    Plaster,
    Log,
    Marble,
}

#[derive(Clone, Copy, PartialEq)]
enum WindowKind {
    Square,
    Shutters,
    Arched,
    Round,
}

#[derive(Clone, Copy)]
struct Style {
    roof: RoofKind,
    roof_colour: C,
    roof_dark: C,
    wall: WallKind,
    wall_colour: C,
    wall_light: C,
    wall_dark: C,
    /// Window and door frames.
    trim: C,
    door: C,
    door_dark: C,
    window: WindowKind,
    /// Window glass (most are sky blue; Gloamvale's glow).
    glass: C,
    glass_light: C,
    /// The footing along the bottom of the walls.
    footing: C,
    footing_light: C,
}

const GLASS: C = WINDOW;

fn style(name: &str) -> Option<Style> {
    let s = match name {
        // Ashbrook: red shingles over cream siding.
        "ash" => Style {
            roof: RoofKind::Shingle,
            roof_colour: ROOF,
            roof_dark: ROOF_DARK,
            wall: WallKind::Siding,
            wall_colour: WALL,
            wall_light: WALL_LIGHT,
            wall_dark: WALL_DARK,
            trim: TRUNK,
            door: WOOD_MID,
            door_dark: TRUNK,
            window: WindowKind::Shutters,
            glass: GLASS,
            glass_light: WINDOW_LIGHT,
            footing: STONE,
            footing_light: ROCK_LIGHT,
        },
        // Pinecrest: slate roofs on grey stone, for a mining town in the mountains.
        "pine" => Style {
            roof: RoofKind::Slate,
            roof_colour: rgb(92, 100, 124),
            roof_dark: rgb(60, 64, 88),
            wall: WallKind::Stone,
            wall_colour: STONE,
            wall_light: ROCK_LIGHT,
            wall_dark: ROCK_DARK,
            trim: WOOD_DARK,
            door: TRUNK,
            door_dark: WOOD_DARK,
            window: WindowKind::Square,
            glass: GLASS,
            glass_light: WINDOW_LIGHT,
            footing: ROCK_DARK,
            footing_light: ROCK,
        },
        // Tidewater: teal barrel tiles on whitewashed plaster with blue shutters.
        "tide" => Style {
            roof: RoofKind::Barrel,
            roof_colour: rgb(64, 176, 176),
            roof_dark: rgb(32, 116, 128),
            wall: WallKind::Plaster,
            wall_colour: rgb(244, 240, 228),
            wall_light: WHITE,
            wall_dark: rgb(212, 204, 188),
            trim: rgb(72, 136, 200),
            door: rgb(96, 168, 216),
            door_dark: rgb(56, 112, 168),
            window: WindowKind::Round,
            glass: GLASS,
            glass_light: WINDOW_LIGHT,
            footing: rgb(96, 168, 216),
            footing_light: WINDOW_LIGHT,
        },
        // Fernhollow: mossy, leafy roofs on warm timber, with green doors.
        "fern" => Style {
            roof: RoofKind::Leaf,
            roof_colour: rgb(104, 156, 72),
            roof_dark: rgb(64, 108, 52),
            wall: WallKind::Siding,
            wall_colour: WOOD_LIGHT,
            wall_light: rgb(216, 176, 128),
            wall_dark: WOOD_MID,
            trim: WOOD_DARK,
            door: rgb(96, 148, 80),
            door_dark: rgb(56, 100, 56),
            window: WindowKind::Round,
            glass: GLASS,
            glass_light: WINDOW_LIGHT,
            footing: STONE,
            footing_light: ROCK_LIGHT,
        },
        // Voltport: corrugated metal over red brick, for a port of factories and power lines.
        "volt" => Style {
            roof: RoofKind::Metal,
            roof_colour: rgb(128, 144, 168),
            roof_dark: rgb(84, 96, 120),
            wall: WallKind::Brick,
            wall_colour: rgb(168, 84, 64),
            wall_light: rgb(200, 116, 88),
            wall_dark: rgb(116, 56, 48),
            trim: rgb(84, 96, 120),
            door: rgb(120, 132, 152),
            door_dark: rgb(76, 84, 104),
            window: WindowKind::Square,
            glass: rgb(248, 224, 120),
            glass_light: rgb(252, 244, 192),
            footing: rgb(84, 96, 120),
            footing_light: rgb(128, 144, 168),
        },
        // Rimefall: log cabins with snow lying thick on the roofs.
        "rime" => Style {
            roof: RoofKind::Snowy,
            roof_colour: rgb(72, 88, 144),
            roof_dark: rgb(48, 56, 104),
            wall: WallKind::Log,
            wall_colour: WOOD_MID,
            wall_light: WOOD_LIGHT,
            wall_dark: TRUNK,
            trim: WOOD_DARK,
            door: rgb(176, 60, 56),
            door_dark: rgb(120, 36, 40),
            window: WindowKind::Shutters,
            glass: rgb(248, 216, 120),
            glass_light: rgb(252, 240, 184),
            footing: ROCK_DARK,
            footing_light: ROCK,
        },
        // Gloamvale: purple slate on dark stone, windows glowing green.
        "gloam" => Style {
            roof: RoofKind::Slate,
            roof_colour: rgb(116, 72, 152),
            roof_dark: rgb(76, 44, 108),
            wall: WallKind::Stone,
            wall_colour: rgb(104, 96, 120),
            wall_light: rgb(136, 128, 152),
            wall_dark: rgb(68, 60, 84),
            trim: rgb(48, 40, 60),
            door: rgb(88, 52, 96),
            door_dark: rgb(56, 32, 64),
            window: WindowKind::Arched,
            glass: rgb(176, 232, 120),
            glass_light: rgb(224, 252, 176),
            footing: rgb(68, 60, 84),
            footing_light: rgb(104, 96, 120),
        },
        // Skyreach: terracotta tiles on sun-baked adobe, turquoise doors.
        "sky" => Style {
            roof: RoofKind::Barrel,
            roof_colour: rgb(208, 120, 72),
            roof_dark: rgb(152, 80, 48),
            wall: WallKind::Plaster,
            wall_colour: rgb(228, 196, 148),
            wall_light: rgb(244, 220, 180),
            wall_dark: rgb(196, 160, 112),
            trim: WOOD_DARK,
            door: rgb(64, 160, 168),
            door_dark: rgb(32, 112, 120),
            window: WindowKind::Square,
            glass: GLASS,
            glass_light: WINDOW_LIGHT,
            footing: rgb(196, 160, 112),
            footing_light: rgb(228, 196, 148),
        },
        // Crestholm: black slate over red clay brick, iron-bound doors.
        "crest" => Style {
            roof: RoofKind::Slate,
            roof_colour: rgb(72, 60, 68),
            roof_dark: rgb(44, 36, 44),
            wall: WallKind::Brick,
            wall_colour: RED_ROCK,
            wall_light: RED_ROCK_LIGHT,
            wall_dark: RED_ROCK_DARK,
            trim: rgb(44, 36, 44),
            door: WOOD_DARK,
            door_dark: rgb(44, 36, 44),
            window: WindowKind::Arched,
            glass: rgb(248, 184, 88),
            glass_light: rgb(252, 224, 160),
            footing: rgb(72, 60, 68),
            footing_light: RED_ROCK_DARK,
        },
        // Crownhaven: royal blue shingles over white marble.
        "crown" => Style {
            roof: RoofKind::Shingle,
            roof_colour: rgb(64, 92, 192),
            roof_dark: rgb(40, 56, 136),
            wall: WallKind::Marble,
            wall_colour: rgb(232, 232, 240),
            wall_light: WHITE,
            wall_dark: rgb(192, 196, 216),
            trim: rgb(200, 160, 48),
            door: rgb(48, 64, 144),
            door_dark: rgb(32, 40, 96),
            window: WindowKind::Arched,
            glass: GLASS,
            glass_light: WINDOW_LIGHT,
            footing: rgb(192, 196, 216),
            footing_light: WHITE,
        },
        _ => return None,
    };
    Some(s)
}

// ---------------------------------------------------------------- building parts

/// Fills the tile with the roof's pattern.
fn roof_pattern(c: &mut Canvas, oy: i32, s: &Style) {
    let (col, dark) = (s.roof_colour, s.roof_dark);
    let light = shade(col, 36);
    match s.roof {
        RoofKind::Shingle => {
            roof(c, oy, col, dark);
        }
        RoofKind::Snowy => {
            roof(c, oy, col, dark);
            // Snow over the top two thirds with soft, dripping edges.
            for x in 0..16 {
                let depth = 9 + (hash(x / 2, 0, 5) % 3) as i32 + if x % 5 == 2 { 2 } else { 0 };
                c.rect(x, oy, 1, depth, SNOW);
                c.set(x, oy + depth, SNOW_SHADE);
            }
            for (x, y) in [(2, 2), (9, 1), (13, 4), (5, 5)] {
                c.rect(x, oy + y, 3, 1, WHITE);
            }
        }
        RoofKind::Slate => {
            c.rect(0, oy, 16, 16, col);
            // Rows of slates four tall, offset by half a slate, each lit on top and dark at
            // the bottom and between.
            for y in 0..16 {
                let row = y / 4;
                let off = if row % 2 == 0 { 0 } else { 3 };
                for x in 0..16 {
                    let edge_x = (x + off) % 6 == 0;
                    if y % 4 == 3 || edge_x {
                        c.set(x, oy + y, dark);
                    } else if y % 4 == 0 {
                        c.set(x, oy + y, light);
                    }
                }
            }
        }
        RoofKind::Barrel => {
            c.rect(0, oy, 16, 16, col);
            // Columns of curved tiles: lit down one side, shadowed between, with the lower
            // lip of each course.
            for y in 0..16 {
                for x in 0..16 {
                    let k = x % 4;
                    if k == 0 {
                        c.set(x, oy + y, dark);
                    } else if k == 1 {
                        c.set(x, oy + y, light);
                    }
                }
                if y % 5 == 4 {
                    for x in 0..16 {
                        if x % 4 != 0 {
                            c.set(x, oy + y, shade(col, -20));
                        }
                    }
                }
            }
        }
        RoofKind::Metal => {
            c.rect(0, oy, 16, 16, col);
            for x in 0..16 {
                match x % 4 {
                    0 => c.rect(x, oy, 1, 16, light),
                    2 => c.rect(x, oy, 1, 16, dark),
                    _ => {}
                }
            }
            // A seam across the middle with rivets.
            c.rect(0, oy + 8, 16, 1, dark);
            for x in [1, 5, 9, 13] {
                c.set(x, oy + 9, light);
            }
        }
        RoofKind::Leaf => {
            c.rect(0, oy, 16, 16, dark);
            // Overlapping clumps of moss and leaves in offset rows.
            for row in 0..4 {
                let y = row * 4 + 2;
                let off = if row % 2 == 0 { 0 } else { 2 };
                for k in -1..5 {
                    let x = k * 4 + off;
                    c.ellipse(x as f32 + 2.0, (oy + y) as f32, 2.6, 2.2, col);
                    c.set(x + 1, oy + y - 1, light);
                }
            }
            for (x, y) in [(3, 6), (11, 2), (7, 13), (14, 10)] {
                c.set(x, oy + y, YELLOW);
            }
        }
    }
}

/// The wall's pattern over the whole tile, then the footing along the bottom.
fn wall_pattern(c: &mut Canvas, oy: i32, s: &Style, seed: u32) {
    let (col, light, dark) = (s.wall_colour, s.wall_light, s.wall_dark);
    c.rect(0, oy, 16, 16, col);
    match s.wall {
        WallKind::Siding => {
            for y in [0, 4, 8, 12] {
                c.rect(0, oy + y, 16, 1, light);
                c.rect(0, oy + y + 3, 16, 1, dark);
            }
        }
        WallKind::Brick => {
            for y in 0..16 {
                let row = y / 4;
                let off = if row % 2 == 0 { 0 } else { 4 };
                for x in 0..16 {
                    if y % 4 == 3 || (x + off) % 8 == 0 {
                        c.set(x, oy + y, dark);
                    } else if y % 4 == 0 && (x + off) % 8 == 1 {
                        c.set(x, oy + y, light);
                    }
                }
            }
        }
        WallKind::Stone => {
            // Irregular blocks: rows of varying widths, lit along the top and left.
            let rows = [(0, 5), (5, 5), (10, 6)];
            for (i, (y0, h)) in rows.iter().enumerate() {
                let off = [0, 5, 2][i];
                let widths = [6, 5, 7, 4];
                let mut x = -off;
                let mut k = 0;
                while x < 16 {
                    let w = widths[(k + i) % 4];
                    c.rect(x, oy + y0, w, 1, light);
                    c.rect(x, oy + y0, 1, *h, light);
                    c.rect(x, oy + y0 + h - 1, w, 1, dark);
                    c.rect(x + w - 1, oy + y0, 1, *h, dark);
                    x += w;
                    k += 1;
                }
            }
        }
        WallKind::Plaster => {
            for y in 0..16 {
                for x in 0..16 {
                    match hash(x, y, seed) % 31 {
                        0 => c.set(x, oy + y, dark),
                        1 => c.set(x, oy + y, light),
                        _ => {}
                    }
                }
            }
            c.rect(0, oy, 16, 1, light);
        }
        WallKind::Log => {
            // Round logs stacked: each lit on top, dark underneath.
            for y in [0, 5, 10] {
                c.rect(0, oy + y, 16, 1, light);
                c.rect(0, oy + y + 1, 16, 2, col);
                c.rect(0, oy + y + 3, 16, 1, dark);
                c.rect(0, oy + y + 4, 16, 1, WOOD_DARK);
            }
            for (x, y) in [(4, 2), (11, 7), (7, 12)] {
                c.set(x, oy + y, dark);
            }
        }
        WallKind::Marble => {
            // Smooth stone with faint veins, between fluted pilasters.
            for k in 0..16 {
                let x = (k * 7 + seed as i32) % 16;
                c.set(x, oy + k, dark);
            }
            for x in [0, 15] {
                c.rect(x, oy, 1, 16, light);
            }
            c.rect(1, oy, 1, 16, dark);
            c.rect(14, oy, 1, 16, dark);
            c.rect(0, oy, 16, 1, s.trim);
        }
    }
    c.rect(0, oy + 14, 16, 2, s.footing);
    c.rect(0, oy + 14, 16, 1, s.footing_light);
}

fn window(c: &mut Canvas, oy: i32, s: &Style) {
    let (trim, glass, shine) = (s.trim, s.glass, s.glass_light);
    match s.window {
        WindowKind::Square | WindowKind::Shutters => {
            c.rect(4, oy + 3, 8, 9, trim);
            c.rect(5, oy + 4, 6, 7, glass);
            c.rect(5, oy + 4, 6, 1, shade(glass, -40));
            c.rect(7, oy + 4, 2, 7, trim);
            c.rect(5, oy + 7, 6, 1, trim);
            c.set(5, oy + 5, shine);
            c.set(10, oy + 8, shine);
            c.rect(3, oy + 12, 10, 1, shade(trim, 30));
            if s.window == WindowKind::Shutters {
                let sh = if s.wall == WallKind::Log {
                    rgb(56, 100, 56)
                } else {
                    rgb(72, 128, 80)
                };
                for x in [1, 12] {
                    c.rect(x, oy + 3, 3, 9, sh);
                    c.rect(x, oy + 3, 3, 1, shade(sh, 30));
                    for y in [5, 7, 9] {
                        c.rect(x, oy + y, 3, 1, shade(sh, -30));
                    }
                }
            }
        }
        WindowKind::Arched => {
            c.ellipse(8.0, oy as f32 + 6.0, 4.5, 4.0, trim);
            c.rect(4, oy + 6, 8, 7, trim);
            c.ellipse(8.0, oy as f32 + 6.5, 3.3, 3.0, glass);
            c.rect(5, oy + 6, 6, 6, glass);
            c.rect(8, oy + 3, 1, 9, trim);
            c.set(6, oy + 6, shine);
            c.set(6, oy + 7, shine);
            c.rect(3, oy + 12, 10, 1, shade(trim, 30));
        }
        WindowKind::Round => {
            c.ellipse(8.0, oy as f32 + 7.5, 5.0, 5.0, trim);
            c.ellipse(8.0, oy as f32 + 7.5, 3.6, 3.6, glass);
            c.rect(8, oy + 4, 1, 8, trim);
            c.rect(5, oy + 7, 7, 1, trim);
            c.set(6, oy + 5, shine);
            c.set(10, oy + 9, shine);
        }
    }
}

fn door(c: &mut Canvas, oy: i32, s: &Style) {
    let (trim, wood, dark) = (s.trim, s.door, s.door_dark);
    let light = shade(wood, 30);
    let arched = s.window == WindowKind::Arched;
    if arched {
        c.ellipse(8.0, oy as f32 + 5.0, 6.5, 4.5, trim);
        c.ellipse(8.0, oy as f32 + 5.5, 5.0, 3.5, wood);
    }
    c.rect(
        2,
        oy + if arched { 5 } else { 1 },
        12,
        if arched { 10 } else { 14 },
        trim,
    );
    c.rect(
        3,
        oy + if arched { 5 } else { 2 },
        10,
        if arched { 11 } else { 14 },
        wood,
    );
    if !arched {
        c.rect(3, oy + 2, 10, 1, light);
    }
    // Two panels and a knob.
    for y in [4, 9] {
        c.rect(5, oy + y, 6, 4, dark);
        c.rect(5, oy + y, 6, 1, shade(dark, -25));
        c.rect(6, oy + y + 1, 4, 2, shade(wood, -10));
    }
    c.set(11, oy + 9, YELLOW);
    c.set(11, oy + 10, shade(YELLOW, -60));
    // A step.
    c.rect(1, oy + 15, 14, 1, s.footing_light);
}

/// Draws `<style>_<part>`; false if the name isn't one.
fn building_part(c: &mut Canvas, oy: i32, name: &str) -> bool {
    let Some((style_name, part)) = name.split_once('_') else {
        return false;
    };
    let Some(s) = style(style_name) else {
        return false;
    };
    let seed = name_seed(name);
    match part {
        "roof" => roof_pattern(c, oy, &s),
        // The roof's lower edge: the roof, then a thick edge and its shadow on the wall.
        "eave" => {
            wall_pattern(c, oy, &s, seed);
            let mut roof_tile = Canvas::new(16, 16);
            roof_pattern(&mut roof_tile, 0, &s);
            for y in 0..12 {
                for x in 0..16 {
                    c.set(x, oy + y, roof_tile.get(x, y));
                }
            }
            c.rect(0, oy + 11, 16, 2, s.roof_dark);
            c.rect(0, oy + 11, 16, 1, shade(s.roof_colour, 20));
            for x in 0..16 {
                c.set(x, oy + 13, shade(c.get(x, oy + 13), -45));
                if x % 2 == 0 {
                    c.set(x, oy + 14, shade(c.get(x, oy + 14), -30));
                }
            }
        }
        "wall" => wall_pattern(c, oy, &s, seed),
        "window" => {
            wall_pattern(c, oy, &s, seed);
            window(c, oy, &s);
        }
        "door" => {
            wall_pattern(c, oy, &s, seed);
            door(c, oy, &s);
        }
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------- grounds

pub(crate) fn pavement_base(c: &mut Canvas, oy: i32, seed: u32) {
    speckle(
        c,
        oy,
        seed,
        rgb(124, 128, 140),
        rgb(100, 104, 116),
        rgb(148, 152, 164),
        13,
    );
    // Paving slabs: a joint every 8 pixels.
    for k in 0..16 {
        c.set(k, oy + 15, rgb(100, 104, 116));
        c.set(15, oy + k, rgb(100, 104, 116));
        c.set(k, oy + 7, rgb(108, 112, 124));
        c.set(7, oy + k, rgb(108, 112, 124));
    }
}

pub(crate) fn cobble_base(c: &mut Canvas, oy: i32, _seed: u32) {
    let (mortar, stone, light, dark) = (
        rgb(132, 124, 120),
        rgb(188, 180, 172),
        rgb(220, 212, 204),
        rgb(156, 148, 140),
    );
    c.rect(0, oy, 16, 16, mortar);
    // Rounded setts in offset rows.
    for row in 0..4 {
        let off = if row % 2 == 0 { 0 } else { 2 };
        for k in -1..4 {
            let x = k * 4 + off;
            let y = row * 4;
            c.rect(x + 1, oy + y + 1, 3, 3, stone);
            c.rect(x, oy + y + 1, 1, 2, stone);
            c.rect(x + 1, oy + y, 2, 1, stone);
            c.set(x + 1, oy + y + 1, light);
            c.set(x + 2, oy + y + 1, light);
            c.rect(x + 2, oy + y + 3, 2, 1, dark);
        }
    }
}

pub(crate) fn dusk_base(c: &mut Canvas, oy: i32, seed: u32) {
    let (base, dark, light) = (DUSK_GRASS, DUSK_DARK, DUSK_LIGHT);
    speckle(c, oy, seed, base, dark, light, 29);
    for (x, y) in [(3, 5), (11, 3), (7, 11), (13, 13)] {
        tuft(c, x, oy + y, 3, dark, light);
    }
}

pub(crate) const DUSK_GRASS: C = rgb(64, 100, 92);
pub(crate) const DUSK_DARK: C = rgb(44, 72, 72);
pub(crate) const DUSK_LIGHT: C = rgb(96, 136, 116);

fn planks(c: &mut Canvas, oy: i32, horizontal: bool) {
    c.rect(0, oy, 16, 16, WOOD_LIGHT);
    for k in [0, 4, 8, 12] {
        if horizontal {
            c.rect(0, oy + k, 16, 1, WOOD_DARK);
            c.rect(0, oy + k + 1, 16, 1, rgb(216, 176, 128));
            c.set((k * 5 + 3) % 16, oy + k + 2, WOOD_DARK);
            c.set((k * 5 + 11) % 16, oy + k + 2, WOOD_DARK);
        } else {
            c.rect(k, oy, 1, 16, WOOD_DARK);
            c.rect(k + 1, oy, 1, 16, rgb(216, 176, 128));
        }
    }
}

// ---------------------------------------------------------------- decorations

fn lamp(c: &mut Canvas, oy: i32, shadow: C, flame: C, metal: C) {
    c.ellipse(8.5, oy as f32 + 15.0, 4.0, 1.0, shadow);
    c.rect(7, oy + 5, 2, 10, metal);
    c.rect(7, oy + 5, 1, 10, shade(metal, 40));
    c.rect(6, oy + 14, 4, 1, metal);
    // The lantern: a cap, glass with a flame, a base.
    c.rect(5, oy + 1, 6, 1, metal);
    c.rect(4, oy + 2, 8, 1, metal);
    c.rect(5, oy + 3, 6, 4, shade(flame, -60));
    c.rect(6, oy + 3, 4, 4, flame);
    c.rect(7, oy + 4, 2, 2, WHITE);
    c.rect(5, oy + 7, 6, 1, metal);
}

fn crate_box(c: &mut Canvas, oy: i32, shadow: C) {
    c.ellipse(8.5, oy as f32 + 14.5, 7.0, 1.5, shadow);
    c.rect(2, oy + 3, 12, 11, WOOD_MID);
    c.rect(2, oy + 3, 12, 1, WOOD_LIGHT);
    c.rect(2, oy + 13, 12, 1, WOOD_DARK);
    for x in [2, 13] {
        c.rect(x, oy + 3, 1, 11, WOOD_DARK);
    }
    for k in 0..10 {
        c.set(3 + k, oy + 4 + k, WOOD_DARK);
        c.set(12 - k, oy + 4 + k, WOOD_DARK);
    }
}

fn bush(c: &mut Canvas, oy: i32, shadow: C, dark: C, mid: C, light: C) {
    c.ellipse(8.5, oy as f32 + 13.5, 7.5, 2.0, shadow);
    c.ellipse(8.0, oy as f32 + 9.0, 7.5, 6.0, LEAF_EDGE);
    c.ellipse(8.0, oy as f32 + 9.0, 6.8, 5.3, dark);
    for (x, y, r) in [(5.0, 8.0, 3.0), (10.5, 7.5, 3.0), (8.0, 11.0, 3.0)] {
        c.ellipse(x, oy as f32 + y, r, r * 0.85, mid);
        c.ellipse(x - 0.8, oy as f32 + y - 0.8, r * 0.5, r * 0.4, light);
    }
}

fn decoration(c: &mut Canvas, oy: i32, name: &str) -> bool {
    let seed = name_seed(name);
    match name {
        "pavement" => pavement_base(c, oy, seed),
        "cobble" => cobble_base(c, oy, seed),
        "dusk_grass" => dusk_base(c, oy, seed),
        "dusk_tall_grass" => {
            c.rect(0, oy, 16, 16, DUSK_DARK);
            tall_tufts(c, oy, rgb(40, 64, 64), DUSK_GRASS, DUSK_LIGHT, 7);
            c.rect(0, oy + 15, 16, 1, rgb(32, 52, 56));
        }
        "boardwalk" => planks(c, oy, true),
        // A wooden pier over the water: planks with the sea showing at the sides.
        "dock" => {
            draw_metatile(c, oy, "water");
            planks(c, oy, false);
            for y in [2, 13] {
                c.rect(0, oy + y, 16, 1, WOOD_DARK);
            }
        }
        // A crosswalk on the pavement.
        "crosswalk" => {
            pavement_base(c, oy, seed);
            for y in [1, 5, 9, 13] {
                c.rect(1, oy + y, 14, 2, rgb(232, 232, 236));
            }
        }
        "hedge" => {
            grass_base(c, oy, seed);
            bush(c, oy, GRASS_DARK, DEEP_GREEN, GRASS_DARK, GRASS);
            c.rect(0, oy + 6, 16, 6, DEEP_GREEN);
            for x in (0..16).step_by(3) {
                c.set(x, oy + 6, GRASS_DARK);
                c.set(x + 1, oy + 8, GRASS);
            }
        }
        // A topiary: a ball of clipped hedge on a stem, in a pot.
        "topiary" => {
            grass_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 15.0, 5.0, 1.0, GRASS_DARK);
            c.rect(5, oy + 11, 7, 4, rgb(184, 96, 64));
            c.rect(5, oy + 11, 7, 1, rgb(216, 132, 96));
            c.rect(8, oy + 8, 1, 3, TRUNK);
            c.ellipse(8.5, oy as f32 + 5.0, 5.0, 4.5, LEAF_EDGE);
            c.ellipse(8.5, oy as f32 + 5.0, 4.3, 3.8, GRASS_DARK);
            c.ellipse(7.5, oy as f32 + 4.0, 2.2, 1.8, GRASS);
        }
        "flowers2" => {
            grass_base(c, oy, seed);
            for (fx, fy, col) in [
                (3, 3, rgb(168, 112, 232)),
                (11, 4, rgb(240, 144, 192)),
                (6, 9, rgb(96, 152, 240)),
                (13, 11, rgb(168, 112, 232)),
                (3, 13, rgb(240, 144, 192)),
            ] {
                c.set(fx, oy + fy + 2, DEEP_GREEN);
                c.set(fx, oy + fy - 1, col);
                c.set(fx - 1, oy + fy, col);
                c.set(fx + 1, oy + fy, col);
                c.set(fx, oy + fy + 1, shade(col, -40));
                c.set(fx, oy + fy, WHITE);
            }
        }
        "mushrooms" => {
            grass_base(c, oy, seed);
            for (x, y, cap) in [(5, 9, RED), (11, 6, rgb(232, 160, 72)), (9, 13, RED)] {
                c.rect(x, oy + y, 2, 3, WALL_LIGHT);
                c.ellipse(x as f32 + 1.0, (oy + y) as f32, 3.0, 2.0, cap);
                c.set(x, oy + y - 1, WHITE);
                c.set(x + 2, oy + y, WHITE);
            }
        }
        "garden" => {
            // Rows of vegetables in tilled soil.
            c.rect(0, oy, 16, 16, MUD);
            for y in [1, 6, 11] {
                c.rect(0, oy + y + 3, 16, 1, MUD_DARK);
                for x in [2, 7, 12] {
                    c.ellipse(x as f32 + 0.5, (oy + y + 1) as f32, 2.0, 1.6, GRASS_DARK);
                    c.set(x, oy + y, GRASS_LIGHT);
                    c.set(x + 1, oy + y + 2, rgb(232, 128, 48));
                }
            }
        }
        "well" => {
            grass_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 7.0, 1.5, GRASS_DARK);
            c.rect(2, oy + 8, 12, 6, STONE);
            c.rect(2, oy + 8, 12, 1, ROCK_LIGHT);
            for x in [2, 6, 10] {
                c.rect(x, oy + 10, 1, 1, ROCK_DARK);
            }
            c.rect(3, oy + 7, 10, 2, rgb(40, 56, 88));
            for x in [3, 12] {
                c.rect(x, oy + 1, 1, 7, WOOD_DARK);
            }
            c.poly(
                &[
                    (1.0, oy as f32 + 3.0),
                    (8.0, oy as f32 - 0.5),
                    (15.0, oy as f32 + 3.0),
                ],
                ROOF,
            );
            c.rect(1, oy + 3, 14, 1, ROOF_DARK);
            c.rect(7, oy + 4, 1, 3, rgb(120, 120, 120));
            c.rect(6, oy + 6, 3, 2, WOOD_MID);
        }
        "mailbox" => {
            grass_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 3.0, 1.0, GRASS_DARK);
            c.rect(7, oy + 8, 2, 7, WOOD_DARK);
            c.rect(4, oy + 3, 9, 6, rgb(72, 112, 200));
            c.rect(4, oy + 3, 9, 1, rgb(120, 160, 232));
            c.rect(12, oy + 1, 1, 4, RED);
            c.rect(10, oy + 1, 2, 2, RED);
        }
        "pine_gravel" => {
            gravel_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 6.0, 1.5, GRAVEL_DARK);
            c.rect(7, oy + 12, 2, 4, TRUNK);
            for (top, half, bottom) in [(0, 3, 5), (3, 5, 9), (6, 7, 13)] {
                c.poly(
                    &[
                        (8.0, (oy + top) as f32),
                        (8.0 + half as f32 + 0.5, (oy + bottom) as f32),
                        (7.5 - half as f32, (oy + bottom) as f32),
                    ],
                    LEAF_EDGE,
                );
                c.poly(
                    &[
                        (8.0, (oy + top + 1) as f32),
                        (8.0 + half as f32 - 0.5, (oy + bottom - 1) as f32),
                        (8.5 - half as f32, (oy + bottom - 1) as f32),
                    ],
                    DEEP_GREEN,
                );
                c.rect(8 - half + 1, oy + bottom - 2, half - 1, 1, GRASS_DARK);
            }
        }
        "crate_gravel" => {
            gravel_base(c, oy, seed);
            crate_box(c, oy, GRAVEL_DARK);
        }
        "crate_pave" => {
            pavement_base(c, oy, seed);
            crate_box(c, oy, rgb(100, 104, 116));
        }
        "logpile" => {
            gravel_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 7.5, 1.5, GRAVEL_DARK);
            for (x, y) in [(3, 10), (8, 10), (13, 10), (5, 6), (10, 6), (8, 2)] {
                c.ellipse(x as f32, (oy + y) as f32 + 0.5, 2.6, 2.6, WOOD_DARK);
                c.ellipse(x as f32, (oy + y) as f32 + 0.5, 1.8, 1.8, WOOD_LIGHT);
                c.set(x, oy + y, WOOD_MID);
            }
        }
        "lantern_gravel" => {
            gravel_base(c, oy, seed);
            lamp(c, oy, GRAVEL_DARK, rgb(248, 200, 88), WOOD_DARK);
        }
        "minecart" => {
            gravel_base(c, oy, seed);
            // Rails, then a cart full of ore.
            c.rect(0, oy + 11, 16, 1, ROCK_DARK);
            c.rect(0, oy + 14, 16, 1, ROCK_DARK);
            for x in [1, 6, 11] {
                c.rect(x, oy + 10, 3, 6, WOOD_MID);
            }
            c.rect(2, oy + 4, 12, 7, ROCK_DARK);
            c.rect(3, oy + 5, 10, 5, ROCK);
            c.rect(2, oy + 4, 12, 1, ROCK_LIGHT);
            for (x, y) in [(4, 3), (7, 2), (10, 3), (6, 4)] {
                c.rect(x, oy + y, 3, 2, rgb(80, 72, 72));
                c.set(x, oy + y, rgb(232, 200, 72));
            }
            for x in [4, 11] {
                c.ellipse(x as f32 + 0.5, oy as f32 + 11.5, 1.6, 1.6, BLACK);
            }
        }
        "umbrella" => {
            sand_base(c, oy, seed);
            c.ellipse(9.5, oy as f32 + 14.5, 6.0, 1.3, PATH_DARK);
            c.rect(8, oy + 5, 1, 10, WOOD_DARK);
            c.poly(
                &[
                    (1.0, oy as f32 + 7.0),
                    (8.5, oy as f32 + 0.5),
                    (16.0, oy as f32 + 7.0),
                ],
                RED,
            );
            for (x0, x1) in [(4.0, 6.5), (10.5, 13.0)] {
                c.poly(
                    &[
                        (x0, oy as f32 + 6.5),
                        (8.5, oy as f32 + 1.0),
                        (x1, oy as f32 + 6.5),
                    ],
                    WHITE,
                );
            }
            c.rect(1, oy + 7, 15, 1, ROOF_DARK);
        }
        "boat" => {
            draw_metatile(c, oy, "water");
            c.poly(
                &[
                    (0.5, oy as f32 + 6.0),
                    (15.5, oy as f32 + 6.0),
                    (13.0, oy as f32 + 12.0),
                    (3.0, oy as f32 + 12.0),
                ],
                WOOD_MID,
            );
            c.rect(1, oy + 6, 14, 1, WOOD_LIGHT);
            c.rect(3, oy + 9, 10, 1, WHITE);
            c.rect(3, oy + 11, 10, 1, WOOD_DARK);
            c.rect(7, oy, 1, 6, WOOD_DARK);
            c.poly(
                &[
                    (8.0, oy as f32 + 0.5),
                    (13.0, oy as f32 + 5.0),
                    (8.0, oy as f32 + 5.0),
                ],
                WHITE,
            );
        }
        "sandcastle" => {
            sand_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 7.0, 1.3, PATH_DARK);
            c.rect(3, oy + 8, 11, 6, PATH);
            c.rect(3, oy + 8, 11, 1, PATH_LIGHT);
            for x in [2, 11] {
                c.rect(x, oy + 4, 4, 10, PATH);
                c.rect(x, oy + 4, 4, 1, PATH_LIGHT);
                c.set(x + 1, oy + 3, PATH);
                c.set(x + 3, oy + 3, PATH);
            }
            c.rect(7, oy + 11, 3, 3, PATH_DARK);
            c.rect(12, oy, 1, 4, WOOD_DARK);
            c.rect(13, oy, 2, 2, RED);
        }
        "lamp_pave" => {
            pavement_base(c, oy, seed);
            lamp(
                c,
                oy,
                rgb(100, 104, 116),
                rgb(248, 232, 136),
                rgb(72, 80, 96),
            );
        }
        "pylon" => {
            pavement_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 15.0, 3.0, 1.0, rgb(100, 104, 116));
            c.rect(7, oy + 1, 2, 14, WOOD_DARK);
            c.rect(7, oy + 1, 1, 14, WOOD_MID);
            c.rect(1, oy + 3, 14, 2, WOOD_DARK);
            for x in [1, 5, 10, 14] {
                c.rect(x, oy + 1, 1, 2, rgb(232, 232, 236));
            }
            // Wires running off both sides.
            for x in 0..16 {
                let sag = ((x as f32 - 7.5) / 7.5).powi(2) * 2.0;
                c.set(x, oy + 2 - sag as i32 + 2, BLACK);
            }
            c.rect(8, oy + 8, 4, 4, rgb(120, 132, 152));
            c.set(9, oy + 9, YELLOW);
            c.set(10, oy + 10, YELLOW);
        }
        "transformer" => {
            pavement_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 7.0, 1.5, rgb(100, 104, 116));
            c.rect(2, oy + 3, 12, 11, rgb(120, 132, 152));
            c.rect(2, oy + 3, 12, 1, rgb(168, 180, 200));
            c.rect(2, oy + 13, 12, 1, rgb(76, 84, 104));
            for y in [5, 7, 9, 11] {
                c.rect(3, oy + y, 3, 1, rgb(76, 84, 104));
            }
            // A warning plate with a bolt.
            c.rect(8, oy + 5, 5, 6, YELLOW);
            for (x, y) in [(11, 6), (10, 7), (9, 8), (10, 8), (11, 8), (10, 9), (9, 10)] {
                c.set(x, oy + y, BLACK);
            }
        }
        "pave_sign" => {
            pavement_base(c, oy, seed);
            sign(c, oy, rgb(100, 104, 116));
        }
        "snowman" => {
            snow_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 6.0, 1.5, SNOW_SHADE);
            c.ellipse(8.0, oy as f32 + 11.0, 5.0, 4.0, SNOW_SHADE);
            c.ellipse(7.5, oy as f32 + 10.5, 4.3, 3.4, WHITE);
            c.ellipse(8.0, oy as f32 + 5.0, 3.5, 3.2, SNOW_SHADE);
            c.ellipse(7.6, oy as f32 + 4.6, 3.0, 2.7, WHITE);
            c.set(7, oy + 4, BLACK);
            c.set(9, oy + 4, BLACK);
            c.rect(9, oy + 5, 3, 1, rgb(232, 128, 48));
            c.rect(4, oy + 7, 8, 1, RED);
            c.rect(5, oy, 6, 2, BLACK);
            c.rect(4, oy + 2, 8, 1, BLACK);
            for y in [9, 11] {
                c.set(8, oy + y, BLACK);
            }
        }
        "lantern_snow" => {
            snow_base(c, oy, seed);
            lamp(c, oy, SNOW_SHADE, rgb(248, 200, 88), WOOD_DARK);
            c.rect(4, oy + 1, 8, 1, WHITE);
        }
        "snow_bush" => {
            snow_base(c, oy, seed);
            bush(c, oy, SNOW_SHADE, DEEP_GREEN, GRASS_DARK, GRASS);
            for (x, y, w) in [(3, 4, 4), (8, 3, 5), (5, 8, 3), (10, 7, 3)] {
                c.rect(x, oy + y, w, 1, WHITE);
                c.rect(x, oy + y + 1, w - 1, 1, SNOW);
            }
        }
        "woodpile_snow" => {
            snow_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 7.5, 1.5, SNOW_SHADE);
            for (x, y) in [(3, 10), (8, 10), (13, 10), (5, 6), (10, 6)] {
                c.ellipse(x as f32, (oy + y) as f32 + 0.5, 2.6, 2.6, WOOD_DARK);
                c.ellipse(x as f32, (oy + y) as f32 + 0.5, 1.8, 1.8, WOOD_LIGHT);
            }
            c.rect(2, oy + 3, 12, 2, WHITE);
            c.rect(3, oy + 5, 10, 1, SNOW);
        }
        "gravestone" => {
            dusk_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 6.0, 1.5, DUSK_DARK);
            c.ellipse(8.0, oy as f32 + 5.0, 5.0, 4.0, ROCK_DARK);
            c.rect(3, oy + 5, 10, 9, ROCK_DARK);
            c.ellipse(7.6, oy as f32 + 5.0, 4.2, 3.4, ROCK);
            c.rect(4, oy + 5, 8, 8, ROCK);
            c.rect(4, oy + 4, 3, 1, ROCK_LIGHT);
            c.rect(7, oy + 5, 2, 6, ROCK_DARK);
            c.rect(5, oy + 7, 6, 2, ROCK_DARK);
            c.rect(2, oy + 13, 12, 1, DUSK_DARK);
        }
        "lantern_dusk" => {
            dusk_base(c, oy, seed);
            lamp(c, oy, DUSK_DARK, rgb(176, 232, 120), rgb(48, 40, 60));
        }
        "dusk_tree" => {
            dusk_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.0, 6.5, 2.0, DUSK_DARK);
            c.rect(6, oy + 9, 4, 7, rgb(64, 48, 56));
            c.rect(6, oy + 9, 1, 7, rgb(96, 72, 80));
            c.ellipse(8.0, oy as f32 + 6.0, 7.8, 6.5, rgb(32, 40, 56));
            c.ellipse(8.0, oy as f32 + 6.0, 7.0, 5.8, rgb(52, 60, 88));
            for (x, y, r) in [
                (5.0, 6.0, 3.3),
                (10.5, 5.0, 3.2),
                (8.0, 8.5, 3.2),
                (7.5, 3.0, 2.8),
            ] {
                c.ellipse(x, oy as f32 + y, r, r * 0.85, rgb(72, 76, 112));
                c.ellipse(
                    x - 0.8,
                    oy as f32 + y - 0.8,
                    r * 0.5,
                    r * 0.4,
                    rgb(104, 104, 144),
                );
            }
        }
        "glowshroom" => {
            dusk_base(c, oy, seed);
            for (x, y) in [(4, 10), (10, 7), (8, 13)] {
                c.rect(x, oy + y, 2, 3, rgb(200, 220, 232));
                c.ellipse(x as f32 + 1.0, (oy + y) as f32, 3.0, 2.0, rgb(96, 216, 232));
                c.set(x, oy + y - 1, rgb(208, 252, 252));
            }
        }
        "dusk_sign" => {
            dusk_base(c, oy, seed);
            sign(c, oy, DUSK_DARK);
        }
        "urn" => {
            gravel_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 5.5, 1.3, GRAVEL_DARK);
            let (clay, dark, light) = (rgb(208, 120, 72), rgb(152, 80, 48), rgb(236, 160, 112));
            c.ellipse(8.0, oy as f32 + 9.0, 5.5, 5.0, dark);
            c.ellipse(7.5, oy as f32 + 8.5, 4.8, 4.3, clay);
            c.ellipse(6.0, oy as f32 + 7.0, 1.8, 1.5, light);
            c.rect(5, oy + 2, 6, 2, dark);
            c.rect(6, oy + 2, 4, 1, clay);
            c.rect(3, oy + 9, 10, 1, rgb(64, 160, 168));
        }
        "banner" => {
            gravel_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 15.0, 3.0, 1.0, GRAVEL_DARK);
            c.rect(4, oy, 1, 15, WOOD_DARK);
            c.rect(3, oy + 14, 3, 1, WOOD_DARK);
            // A pennant streaming in the wind.
            c.poly(
                &[
                    (5.0, oy as f32 + 1.0),
                    (15.5, oy as f32 + 3.0),
                    (5.0, oy as f32 + 7.0),
                ],
                rgb(64, 160, 168),
            );
            c.poly(
                &[
                    (5.0, oy as f32 + 3.0),
                    (12.0, oy as f32 + 3.8),
                    (5.0, oy as f32 + 5.0),
                ],
                WHITE,
            );
        }
        "windmill" => {
            gravel_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 15.0, 4.0, 1.0, GRAVEL_DARK);
            c.poly(
                &[
                    (6.0, oy as f32 + 6.0),
                    (11.0, oy as f32 + 6.0),
                    (12.0, oy as f32 + 15.0),
                    (5.0, oy as f32 + 15.0),
                ],
                rgb(228, 196, 148),
            );
            c.rect(7, oy + 11, 3, 4, WOOD_DARK);
            // Sails.
            for (dx, dy) in [(-1i32, -1i32), (1, -1), (-1, 1), (1, 1)] {
                for k in 1..6 {
                    c.set(8 + dx * k, oy + 5 + dy * k, WOOD_LIGHT);
                    c.set(8 + dx * k + dx, oy + 5 + dy * k, WHITE);
                }
            }
            c.rect(7, oy + 4, 3, 3, WOOD_DARK);
        }
        "dragon_statue" => {
            red_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 15.0, 7.0, 1.3, RED_ROCK_DARK);
            c.rect(2, oy + 11, 12, 4, ROCK_DARK);
            c.rect(2, oy + 11, 12, 1, ROCK);
            // A rearing dragon in dark stone.
            let (st, lt) = (rgb(84, 76, 88), rgb(124, 116, 128));
            c.poly(
                &[
                    (5.0, oy as f32 + 11.0),
                    (6.0, oy as f32 + 4.0),
                    (9.0, oy as f32 + 2.0),
                    (11.0, oy as f32 + 11.0),
                ],
                st,
            );
            c.ellipse(9.5, oy as f32 + 2.5, 2.5, 2.0, st);
            c.poly(
                &[
                    (11.0, oy as f32 + 2.0),
                    (15.0, oy as f32 + 3.0),
                    (11.0, oy as f32 + 4.0),
                ],
                st,
            );
            c.poly(
                &[
                    (6.0, oy as f32 + 5.0),
                    (1.0, oy as f32 + 1.0),
                    (3.0, oy as f32 + 8.0),
                ],
                lt,
            );
            c.set(10, oy + 2, RED);
            c.rect(7, oy + 5, 1, 5, lt);
        }
        "brazier" => {
            red_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 15.0, 4.0, 1.0, RED_ROCK_DARK);
            c.rect(7, oy + 9, 2, 6, rgb(64, 56, 64));
            c.rect(5, oy + 14, 6, 1, rgb(64, 56, 64));
            c.poly(
                &[
                    (2.0, oy as f32 + 6.0),
                    (14.0, oy as f32 + 6.0),
                    (11.0, oy as f32 + 10.0),
                    (5.0, oy as f32 + 10.0),
                ],
                rgb(84, 76, 88),
            );
            c.rect(2, oy + 6, 12, 1, rgb(124, 116, 128));
            // Flames.
            c.poly(
                &[
                    (4.0, oy as f32 + 6.0),
                    (6.0, oy as f32 + 1.0),
                    (8.0, oy as f32 + 3.5),
                    (10.0, oy as f32 + 0.0),
                    (12.0, oy as f32 + 6.0),
                ],
                rgb(232, 96, 40),
            );
            c.poly(
                &[
                    (6.0, oy as f32 + 6.0),
                    (8.0, oy as f32 + 3.0),
                    (10.0, oy as f32 + 6.0),
                ],
                YELLOW,
            );
        }
        "fountain_tl" | "fountain_tr" | "fountain_bl" | "fountain_br" => {
            // A round fountain over four tiles: a stone rim, water, and a spout in the middle.
            cobble_base(c, oy, seed);
            let (cx, cy) = match name {
                "fountain_tl" => (16.0, 16.0),
                "fountain_tr" => (0.0, 16.0),
                "fountain_bl" => (16.0, 0.0),
                _ => (0.0, 0.0),
            };
            c.ellipse(cx, oy as f32 + cy + 1.0, 15.0, 13.0, rgb(120, 116, 116));
            c.ellipse(cx, oy as f32 + cy, 15.0, 13.0, rgb(200, 196, 192));
            c.ellipse(cx, oy as f32 + cy, 12.5, 10.5, WATER);
            for k in 0..16 {
                if (k + oy) % 5 == 0 {
                    c.set(k, oy + ((k * 3) % 16), WATER_LIGHT);
                }
            }
            c.ellipse(cx, oy as f32 + cy, 3.5, 3.0, rgb(200, 196, 192));
            c.ellipse(cx, oy as f32 + cy - 2.0, 1.5, 3.0, WATER_LIGHT);
            c.ellipse(cx, oy as f32 + cy - 3.0, 0.8, 1.5, WHITE);
        }
        "statue" => {
            cobble_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 15.0, 7.0, 1.3, rgb(132, 124, 120));
            c.rect(3, oy + 10, 10, 5, rgb(200, 196, 192));
            c.rect(3, oy + 10, 10, 1, WHITE);
            c.rect(3, oy + 14, 10, 1, rgb(156, 148, 140));
            // A figure holding up an orb.
            let (st, lt) = (rgb(176, 172, 180), rgb(224, 224, 232));
            c.rect(6, oy + 4, 4, 6, st);
            c.rect(6, oy + 4, 1, 6, lt);
            c.ellipse(8.0, oy as f32 + 3.0, 2.0, 2.0, st);
            c.rect(10, oy + 1, 1, 4, st);
            c.ellipse(10.5, oy as f32 + 1.0, 1.6, 1.6, rgb(232, 188, 48));
        }
        "planter" => {
            cobble_base(c, oy, seed);
            c.rect(1, oy + 8, 14, 7, rgb(200, 196, 192));
            c.rect(1, oy + 8, 14, 1, WHITE);
            c.rect(1, oy + 14, 14, 1, rgb(156, 148, 140));
            for (x, col) in [(3, RED), (7, YELLOW), (11, rgb(168, 112, 232))] {
                c.ellipse(x as f32 + 1.0, oy as f32 + 6.0, 2.5, 2.2, GRASS_DARK);
                c.set(x, oy + 4, col);
                c.set(x + 2, oy + 5, col);
                c.set(x + 1, oy + 6, shade(col, 30));
            }
        }
        "lamp_cobble" => {
            cobble_base(c, oy, seed);
            lamp(
                c,
                oy,
                rgb(132, 124, 120),
                rgb(248, 224, 120),
                rgb(48, 56, 96),
            );
        }
        "cobble_sign" => {
            cobble_base(c, oy, seed);
            sign(c, oy, rgb(132, 124, 120));
        }
        "flagpole" => {
            cobble_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 15.0, 3.0, 1.0, rgb(132, 124, 120));
            c.rect(4, oy, 1, 15, rgb(200, 160, 48));
            c.rect(5, oy + 1, 9, 6, rgb(64, 92, 192));
            c.rect(5, oy + 1, 9, 1, rgb(104, 132, 224));
            c.rect(8, oy + 3, 3, 2, rgb(232, 188, 48));
        }
        // The Healing Centre's roof, and its roof with the white disc and red cross on it.
        "center_roof" => roof(c, oy, rgb(232, 96, 120), rgb(176, 56, 80)),
        "center_sign" => {
            roof(c, oy, rgb(232, 96, 120), rgb(176, 56, 80));
            c.ellipse(8.0, oy as f32 + 8.0, 6.5, 6.5, rgb(176, 56, 80));
            c.ellipse(8.0, oy as f32 + 8.0, 5.5, 5.5, WHITE);
            c.rect(7, oy + 4, 2, 8, RED);
            c.rect(4, oy + 7, 8, 2, RED);
        }
        // The shop's roof with a white disc and a blue bag.
        "shop_sign" => {
            roof(c, oy, rgb(72, 128, 216), rgb(40, 80, 160));
            c.ellipse(8.0, oy as f32 + 8.0, 6.5, 6.5, rgb(40, 80, 160));
            c.ellipse(8.0, oy as f32 + 8.0, 5.5, 5.5, WHITE);
            c.rect(5, oy + 7, 6, 5, rgb(40, 80, 160));
            c.rect(6, oy + 5, 1, 2, rgb(40, 80, 160));
            c.rect(9, oy + 5, 1, 2, rgb(40, 80, 160));
            c.rect(6, oy + 5, 4, 1, rgb(40, 80, 160));
        }
        "gym_sign" => {
            roof(c, oy, rgb(236, 132, 40), rgb(176, 76, 24));
            c.ellipse(8.0, oy as f32 + 8.0, 6.5, 6.5, rgb(176, 76, 24));
            c.ellipse(8.0, oy as f32 + 8.0, 5.5, 5.5, WHITE);
            // A badge: a star.
            c.poly(
                &[
                    (8.0, oy as f32 + 3.5),
                    (9.3, oy as f32 + 6.8),
                    (12.5, oy as f32 + 7.0),
                    (10.0, oy as f32 + 9.0),
                    (11.0, oy as f32 + 12.5),
                    (8.0, oy as f32 + 10.5),
                    (5.0, oy as f32 + 12.5),
                    (6.0, oy as f32 + 9.0),
                    (3.5, oy as f32 + 7.0),
                    (6.7, oy as f32 + 6.8),
                ],
                rgb(236, 132, 40),
            );
        }
        // Outside the map in buildings.
        "void" => c.rect(0, oy, 16, 16, rgb(16, 16, 24)),
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------- interiors

fn floor(c: &mut Canvas, oy: i32, kind: &str) {
    match kind {
        "wood" => {
            c.rect(0, oy, 16, 16, rgb(196, 148, 96));
            for y in [0, 4, 8, 12] {
                c.rect(0, oy + y, 16, 1, rgb(160, 112, 72));
                c.rect(0, oy + y + 1, 16, 1, rgb(216, 172, 120));
                let joint = (y * 7) % 16;
                c.rect(joint, oy + y + 1, 1, 3, rgb(160, 112, 72));
            }
        }
        "tile" => {
            for y in 0..16 {
                for x in 0..16 {
                    let light = ((x / 8) + (y / 8)) % 2 == 0;
                    c.set(
                        x,
                        oy + y,
                        if light {
                            rgb(236, 236, 244)
                        } else {
                            rgb(208, 216, 232)
                        },
                    );
                }
            }
            for k in 0..16 {
                c.set(k, oy + 15, rgb(184, 192, 212));
                c.set(15, oy + k, rgb(184, 192, 212));
            }
        }
        "stone" => {
            c.rect(0, oy, 16, 16, rgb(132, 128, 140));
            for (x, y, w, h) in [(0, 0, 9, 7), (9, 0, 7, 7), (0, 7, 5, 9), (5, 7, 11, 9)] {
                c.rect(x, oy + y, w, 1, rgb(160, 156, 168));
                c.rect(x, oy + y, 1, h, rgb(160, 156, 168));
                c.rect(x, oy + y + h - 1, w, 1, rgb(100, 96, 112));
                c.rect(x + w - 1, oy + y, 1, h, rgb(100, 96, 112));
            }
        }
        _ => {
            // Marble: polished white with faint veins and a gold inlay at the corners.
            c.rect(0, oy, 16, 16, rgb(236, 236, 244));
            for k in 0..16 {
                c.set((k * 5 + 3) % 16, oy + k, rgb(208, 212, 228));
            }
            for (x, y) in [(0, 0), (15, 0), (0, 15), (15, 15)] {
                c.set(x, oy + y, rgb(200, 160, 48));
            }
            c.rect(0, oy + 15, 16, 1, rgb(208, 212, 228));
            c.rect(15, oy, 1, 16, rgb(208, 212, 228));
        }
    }
}

/// The interior's back wall: `part` is "top" (with a moulding), "base" (with a skirting
/// board) or "window".
fn interior_wall(c: &mut Canvas, oy: i32, kind: &str, part: &str) {
    let (col, light, dark, trim) = match kind {
        "wood" => (
            rgb(176, 124, 80),
            rgb(200, 152, 104),
            rgb(136, 92, 60),
            WOOD_DARK,
        ),
        "paper" => (
            rgb(240, 228, 200),
            rgb(252, 244, 224),
            rgb(220, 204, 172),
            rgb(176, 56, 80),
        ),
        "stone" => (
            rgb(120, 116, 132),
            rgb(148, 144, 160),
            rgb(88, 84, 100),
            rgb(64, 60, 76),
        ),
        _ => (
            rgb(232, 232, 240),
            WHITE,
            rgb(200, 204, 220),
            rgb(200, 160, 48),
        ),
    };
    c.rect(0, oy, 16, 16, col);
    match kind {
        "wood" => {
            for x in [0, 5, 10] {
                c.rect(x, oy, 1, 16, dark);
                c.rect(x + 1, oy, 1, 16, light);
            }
        }
        "paper" => {
            for x in (0..16).step_by(4) {
                c.rect(x, oy, 1, 16, dark);
            }
            for y in (2..16).step_by(6) {
                for x in (2..16).step_by(4) {
                    c.set(x, oy + y, rgb(232, 156, 168));
                }
            }
        }
        "stone" => {
            for (i, y) in [0, 5, 10].iter().enumerate() {
                c.rect(0, oy + y, 16, 1, light);
                c.rect(0, oy + y + 4, 16, 1, dark);
                let off = [0, 4, 2][i];
                for x in [(off) % 16, (off + 8) % 16] {
                    c.rect(x, oy + y, 1, 5, dark);
                }
            }
        }
        _ => {
            for k in 0..16 {
                c.set((k * 7 + 5) % 16, oy + k, dark);
            }
            c.rect(0, oy, 1, 16, light);
            c.rect(15, oy, 1, 16, dark);
        }
    }
    match part {
        "top" => {
            c.rect(0, oy, 16, 3, trim);
            c.rect(0, oy + 3, 16, 1, shade(trim, 40));
        }
        "base" => {
            // Wainscot below a rail, then a skirting board meeting the floor.
            c.rect(0, oy + 6, 16, 1, trim);
            c.rect(0, oy + 7, 16, 7, shade(col, -22));
            c.rect(0, oy + 7, 16, 1, shade(col, 10));
            c.rect(0, oy + 13, 16, 3, trim);
            c.rect(0, oy + 13, 16, 1, shade(trim, 40));
        }
        _ => {
            c.rect(0, oy, 16, 3, trim);
            c.rect(0, oy + 3, 16, 1, shade(trim, 40));
            c.rect(3, oy + 5, 10, 11, WOOD_DARK);
            c.rect(4, oy + 6, 8, 10, WINDOW);
            c.rect(4, oy + 6, 8, 2, WINDOW_LIGHT);
            c.rect(7, oy + 6, 2, 10, WOOD_DARK);
            c.set(5, oy + 9, WHITE);
        }
    }
}

/// Furniture on a floor; false if `thing` isn't any.
fn furniture(c: &mut Canvas, oy: i32, thing: &str, floor_kind: &str) -> bool {
    floor(c, oy, floor_kind);
    let shadow = shade(c.get(8, oy + 8), -40);
    match thing {
        "bed_top" => {
            c.rect(1, oy + 1, 14, 15, WOOD_DARK);
            c.rect(2, oy + 2, 12, 14, WHITE);
            c.rect(2, oy + 2, 12, 1, WOOD_MID);
            c.ellipse(8.0, oy as f32 + 6.0, 5.0, 2.5, rgb(216, 220, 236));
            c.ellipse(7.5, oy as f32 + 5.5, 4.0, 1.8, WHITE);
            c.rect(2, oy + 11, 12, 5, rgb(72, 112, 200));
            c.rect(2, oy + 11, 12, 1, rgb(120, 160, 232));
        }
        "bed_bottom" => {
            c.rect(1, oy, 14, 14, WOOD_DARK);
            c.rect(2, oy, 12, 13, rgb(72, 112, 200));
            for y in [3, 7] {
                c.rect(2, oy + y, 12, 1, rgb(56, 88, 168));
            }
            c.rect(1, oy + 13, 14, 2, WOOD_MID);
            c.rect(1, oy + 15, 14, 1, shadow);
        }
        "table" => {
            c.ellipse(8.5, oy as f32 + 14.0, 7.0, 1.5, shadow);
            c.rect(1, oy + 3, 14, 8, WOOD_DARK);
            c.rect(2, oy + 3, 12, 6, WOOD_LIGHT);
            c.rect(2, oy + 3, 12, 1, rgb(216, 176, 128));
            for x in [2, 12] {
                c.rect(x, oy + 11, 2, 3, WOOD_DARK);
            }
            // A vase of flowers.
            c.rect(7, oy + 2, 2, 4, rgb(96, 160, 216));
            c.set(6, oy + 1, RED);
            c.set(9, oy + 1, YELLOW);
            c.set(8, oy, RED);
        }
        "bookshelf" => {
            c.rect(1, oy, 14, 15, WOOD_DARK);
            c.rect(1, oy + 15, 14, 1, shadow);
            for (i, y) in [1, 6, 11].iter().enumerate() {
                c.rect(2, oy + y, 12, 4, rgb(56, 36, 28));
                let mut x = 2;
                let mut k = i;
                while x < 14 {
                    let w = 1 + (k % 2) as i32;
                    let col = [RED, rgb(72, 112, 200), GRASS_DARK, YELLOW, WALL][k % 5];
                    c.rect(x, oy + y + (k % 2) as i32, w, 4 - (k % 2) as i32, col);
                    x += w + 1;
                    k += 1;
                }
            }
        }
        "plant" => {
            c.ellipse(8.5, oy as f32 + 15.0, 5.0, 1.0, shadow);
            c.rect(5, oy + 10, 7, 5, rgb(184, 96, 64));
            c.rect(5, oy + 10, 7, 1, rgb(216, 132, 96));
            for (dx, dy) in [
                (-5.0, -4.0),
                (5.0, -4.0),
                (-3.0, -8.0),
                (3.0, -8.0),
                (0.0, -9.5),
            ] {
                c.ellipse(
                    8.5 + dx * 0.6,
                    oy as f32 + 9.0 + dy * 0.5,
                    2.6,
                    2.0,
                    GRASS_DARK,
                );
                c.ellipse(
                    8.5 + dx * 0.6 - 0.5,
                    oy as f32 + 8.5 + dy * 0.5,
                    1.4,
                    1.0,
                    GRASS,
                );
            }
        }
        "stove" => {
            c.rect(1, oy, 14, 15, rgb(120, 132, 152));
            c.rect(1, oy, 14, 2, rgb(168, 180, 200));
            c.rect(1, oy + 15, 14, 1, shadow);
            c.rect(3, oy + 7, 10, 6, BLACK);
            c.rect(4, oy + 8, 8, 1, rgb(232, 96, 40));
            for x in [3, 9] {
                c.ellipse(x as f32 + 2.0, oy as f32 + 3.5, 2.0, 1.2, BLACK);
            }
            c.rect(6, oy + 1, 4, 2, rgb(184, 192, 212));
        }
        "tv" => {
            c.rect(2, oy + 9, 12, 6, WOOD_MID);
            c.rect(2, oy + 9, 12, 1, WOOD_LIGHT);
            c.rect(2, oy + 15, 12, 1, shadow);
            c.rect(3, oy + 1, 10, 8, rgb(48, 48, 60));
            c.rect(4, oy + 2, 8, 6, rgb(96, 168, 216));
            c.rect(4, oy + 2, 8, 2, rgb(152, 216, 248));
            c.rect(6, oy + 6, 3, 1, rgb(248, 216, 72));
        }
        "fireplace" => {
            c.rect(1, oy, 14, 15, STONE);
            c.rect(1, oy, 14, 2, ROCK_LIGHT);
            c.rect(1, oy + 15, 14, 1, shadow);
            for x in [1, 6, 11] {
                c.set(x + 2, oy + 4, ROCK_DARK);
            }
            c.rect(4, oy + 6, 8, 9, rgb(40, 32, 36));
            c.poly(
                &[
                    (5.0, oy as f32 + 15.0),
                    (7.0, oy as f32 + 8.0),
                    (8.5, oy as f32 + 11.0),
                    (10.0, oy as f32 + 7.0),
                    (11.0, oy as f32 + 15.0),
                ],
                rgb(232, 96, 40),
            );
            c.poly(
                &[
                    (7.0, oy as f32 + 15.0),
                    (8.5, oy as f32 + 11.0),
                    (10.0, oy as f32 + 15.0),
                ],
                YELLOW,
            );
            c.rect(4, oy + 14, 8, 1, WOOD_DARK);
        }
        "crate" => crate_box(c, oy, shadow),
        "barrel" => {
            c.ellipse(8.5, oy as f32 + 14.5, 6.0, 1.3, shadow);
            c.rect(3, oy + 3, 10, 11, WOOD_MID);
            c.rect(3, oy + 3, 2, 11, WOOD_LIGHT);
            c.rect(11, oy + 3, 2, 11, WOOD_DARK);
            for y in [4, 12] {
                c.rect(3, oy + y, 10, 1, rgb(84, 76, 88));
            }
            c.ellipse(8.0, oy as f32 + 3.0, 5.0, 1.5, WOOD_DARK);
            c.ellipse(8.0, oy as f32 + 3.0, 4.0, 1.0, WOOD_LIGHT);
        }
        // A counter: the healer's and the shopkeeper's, a long top over a panelled front.
        "counter" => {
            c.rect(0, oy + 2, 16, 13, rgb(176, 56, 80));
            c.rect(0, oy + 2, 16, 4, rgb(240, 236, 228));
            c.rect(0, oy + 2, 16, 1, WHITE);
            c.rect(0, oy + 6, 16, 1, rgb(120, 36, 56));
            for x in [3, 11] {
                c.rect(x, oy + 8, 3, 5, rgb(208, 88, 112));
            }
            c.rect(0, oy + 15, 16, 1, shadow);
        }
        "heal_machine" => {
            c.rect(0, oy + 2, 16, 13, rgb(176, 56, 80));
            c.rect(0, oy + 2, 16, 4, rgb(240, 236, 228));
            c.rect(0, oy + 15, 16, 1, shadow);
            // Six orb slots on a tray.
            c.rect(2, oy, 12, 5, rgb(120, 132, 152));
            for (i, x) in [3, 7, 11].iter().enumerate() {
                for y in [1, 3] {
                    c.rect(
                        *x,
                        oy + y,
                        2,
                        1,
                        if (i + y as usize).is_multiple_of(2) {
                            RED
                        } else {
                            WHITE
                        },
                    );
                }
            }
            c.rect(6, oy + 8, 4, 4, rgb(96, 216, 120));
        }
        "shelf" => {
            c.rect(1, oy, 14, 15, rgb(120, 132, 152));
            c.rect(1, oy + 15, 14, 1, shadow);
            for (i, y) in [1, 6, 11].iter().enumerate() {
                c.rect(2, oy + y, 12, 4, rgb(76, 84, 104));
                for k in 0..4 {
                    let col = [RED, rgb(72, 112, 200), YELLOW, GRASS][(k + i) % 4];
                    c.rect(3 + k as i32 * 3, oy + y + 1, 2, 3, col);
                    c.set(3 + k as i32 * 3, oy + y + 1, WHITE);
                }
            }
        }
        "pillar" => {
            c.ellipse(8.5, oy as f32 + 15.0, 6.0, 1.0, shadow);
            c.rect(3, oy, 10, 2, rgb(200, 160, 48));
            c.rect(4, oy + 2, 8, 12, rgb(232, 232, 240));
            for x in [5, 8, 11] {
                c.rect(x, oy + 2, 1, 12, rgb(200, 204, 220));
            }
            c.rect(4, oy + 2, 1, 12, WHITE);
            c.rect(3, oy + 13, 10, 2, rgb(200, 160, 48));
        }
        "brazier" => {
            c.ellipse(8.5, oy as f32 + 15.0, 4.0, 1.0, shadow);
            c.rect(7, oy + 9, 2, 6, rgb(64, 56, 64));
            c.rect(5, oy + 14, 6, 1, rgb(64, 56, 64));
            c.poly(
                &[
                    (2.0, oy as f32 + 6.0),
                    (14.0, oy as f32 + 6.0),
                    (11.0, oy as f32 + 10.0),
                    (5.0, oy as f32 + 10.0),
                ],
                rgb(84, 76, 88),
            );
            c.poly(
                &[
                    (4.0, oy as f32 + 6.0),
                    (6.0, oy as f32 + 1.0),
                    (8.0, oy as f32 + 3.5),
                    (10.0, oy as f32 + 0.0),
                    (12.0, oy as f32 + 6.0),
                ],
                rgb(232, 96, 40),
            );
            c.poly(
                &[
                    (6.0, oy as f32 + 6.0),
                    (8.0, oy as f32 + 3.0),
                    (10.0, oy as f32 + 6.0),
                ],
                YELLOW,
            );
        }
        // A doormat by the way out.
        "mat" => {
            c.rect(2, oy + 4, 12, 10, rgb(176, 56, 80));
            c.rect(3, oy + 5, 10, 8, rgb(208, 88, 112));
            for x in (4..12).step_by(2) {
                c.rect(x, oy + 6, 1, 6, rgb(176, 56, 80));
            }
        }
        // A rug to walk on, tiling: red with a gold border along its top and bottom.
        "rug" => {
            c.rect(0, oy, 16, 16, rgb(176, 56, 80));
            c.rect(0, oy + 1, 16, 1, rgb(232, 188, 48));
            c.rect(0, oy + 14, 16, 1, rgb(232, 188, 48));
            for x in (2..16).step_by(4) {
                c.set(x, oy + 7, rgb(232, 188, 48));
                c.set(x + 1, oy + 8, rgb(232, 188, 48));
            }
        }
        _ => return false,
    }
    true
}

/// Draws one of this module's tiles; false if `name` isn't one.
pub fn draw(c: &mut Canvas, oy: i32, name: &str) -> bool {
    if let Some((thing, floor_kind)) = name.split_once('@') {
        return furniture(c, oy, thing, floor_kind);
    }
    if let Some(kind) = name.strip_prefix("floor_") {
        floor(c, oy, kind);
        return true;
    }
    for (prefix, part) in [
        ("iwall_", "top"),
        ("iwallb_", "base"),
        ("iwindow_", "window"),
    ] {
        if let Some(kind) = name.strip_prefix(prefix) {
            interior_wall(c, oy, kind, part);
            return true;
        }
    }
    decoration(c, oy, name) || building_part(c, oy, name)
}

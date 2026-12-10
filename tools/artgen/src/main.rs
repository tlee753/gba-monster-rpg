//! Draws the template's placeholder art.
//!
//!     cargo run --release -p artgen -- <repo root>
//!
//! Writes:
//!   assets/tileset.png              16x16 metatiles stacked vertically, in tileset.json order
//!   assets/ui.png                   8x8 UI tiles (text box frame, cursor, HP bar pieces)
//!   assets/battle_bg.png            240x160 battle backdrop
//!   assets/characters/<name>.gif    16x16, 8 frames: down, down-step, up, up-step, left, left-step, right, right-step
//!   assets/monsters/<name>_front.png and <name>_back.png   64x64
//!
//! Species and characters are read from content/data, so new ones get generic placeholder art.
//! Everything here is meant to be replaced by real art with the same sizes and file names.

use std::{
    fs,
    path::{Path, PathBuf},
};

use image::{
    Delay, Frame, Rgba, RgbaImage,
    codecs::gif::{GifEncoder, Repeat},
};

type C = [u8; 4];

const CLEAR: C = [0, 0, 0, 0];
const OUTLINE: C = [40, 40, 56, 255];
const WHITE: C = [248, 248, 248, 255];
const BLACK: C = [24, 24, 32, 255];

const fn rgb(r: u8, g: u8, b: u8) -> C {
    [r, g, b, 255]
}

fn shade(c: C, amount: i32) -> C {
    let f = |v: u8| (v as i32 + amount).clamp(0, 255) as u8;
    [f(c[0]), f(c[1]), f(c[2]), c[3]]
}

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

fn name_seed(name: &str) -> u32 {
    name.bytes().fold(2_166_136_261u32, |h, b| {
        (h ^ b as u32).wrapping_mul(16_777_619)
    })
}

struct Canvas {
    img: RgbaImage,
}

impl Canvas {
    fn new(w: u32, h: u32) -> Self {
        Self {
            img: RgbaImage::from_pixel(w, h, Rgba(CLEAR)),
        }
    }

    fn w(&self) -> i32 {
        self.img.width() as i32
    }

    fn h(&self) -> i32 {
        self.img.height() as i32
    }

    fn get(&self, x: i32, y: i32) -> C {
        if x < 0 || y < 0 || x >= self.w() || y >= self.h() {
            CLEAR
        } else {
            self.img.get_pixel(x as u32, y as u32).0
        }
    }

    fn set(&mut self, x: i32, y: i32, c: C) {
        if x >= 0 && y >= 0 && x < self.w() && y < self.h() {
            self.img.put_pixel(x as u32, y as u32, Rgba(c));
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: C) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }

    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: C) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, c);
                }
            }
        }
    }

    /// An ellipse with a lighter top-left and darker bottom-right.
    fn ball(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: C) {
        self.ellipse(cx, cy, rx, ry, shade(c, -40));
        self.ellipse(cx - rx * 0.12, cy - ry * 0.12, rx * 0.86, ry * 0.86, c);
        self.ellipse(
            cx - rx * 0.35,
            cy - ry * 0.4,
            rx * 0.3,
            ry * 0.25,
            shade(c, 40),
        );
    }

    fn poly(&mut self, points: &[(f32, f32)], c: C) {
        let (min_y, max_y) = points.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
            (lo.min(p.1), hi.max(p.1))
        });
        for y in min_y.floor() as i32..=max_y.ceil() as i32 {
            let py = y as f32 + 0.5;
            let mut xs = Vec::new();
            for i in 0..points.len() {
                let (a, b) = (points[i], points[(i + 1) % points.len()]);
                if (a.1 <= py) != (b.1 <= py) {
                    xs.push(a.0 + (py - a.1) / (b.1 - a.1) * (b.0 - a.0));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for pair in xs.chunks(2) {
                if let [x0, x1] = pair {
                    for x in x0.round() as i32..x1.round() as i32 {
                        self.set(x, y, c);
                    }
                }
            }
        }
    }

    /// Adds a dark outline around every opaque area.
    fn outline(&mut self) {
        let copy = self.img.clone();
        for y in 0..self.h() {
            for x in 0..self.w() {
                if copy.get_pixel(x as u32, y as u32).0[3] != 0 {
                    continue;
                }
                let near = [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx >= 0
                        && ny >= 0
                        && nx < self.w()
                        && ny < self.h()
                        && copy.get_pixel(nx as u32, ny as u32).0[3] != 0
                });
                if near {
                    self.set(x, y, OUTLINE);
                }
            }
        }
    }

    fn flipped(&self) -> Canvas {
        let mut out = Canvas::new(self.img.width(), self.img.height());
        for y in 0..self.h() {
            for x in 0..self.w() {
                out.set(self.w() - 1 - x, y, self.get(x, y));
            }
        }
        out
    }

    fn blit(&mut self, other: &Canvas, ox: i32, oy: i32) {
        for y in 0..other.h() {
            for x in 0..other.w() {
                self.set(ox + x, oy + y, other.get(x, y));
            }
        }
    }

    fn save(&self, path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        self.img
            .save(path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let colours: std::collections::HashSet<_> =
            self.img.pixels().filter(|p| p.0[3] == 255).collect();
        println!("wrote {} ({} colours)", path.display(), colours.len());
    }
}

// ---------------------------------------------------------------- tileset

const GRASS: C = rgb(112, 192, 96);
const GRASS_DARK: C = rgb(80, 152, 72);
const DEEP_GREEN: C = rgb(48, 112, 64);
const PATH: C = rgb(216, 192, 136);
const PATH_DARK: C = rgb(184, 160, 104);
const WATER: C = rgb(72, 136, 216);
const WATER_LIGHT: C = rgb(152, 200, 248);
const TRUNK: C = rgb(120, 80, 48);
const WALL: C = rgb(240, 224, 192);
const WALL_DARK: C = rgb(200, 176, 144);
const ROOF: C = rgb(200, 80, 72);
const ROOF_DARK: C = rgb(152, 56, 56);
const DOOR: C = rgb(136, 88, 56);
const WINDOW: C = rgb(120, 176, 224);
const SAND: C = rgb(232, 216, 160);
const ROCK: C = rgb(160, 160, 168);
const ROCK_DARK: C = rgb(112, 112, 128);
const RED: C = rgb(232, 88, 88);
const YELLOW: C = rgb(248, 216, 72);

fn grass_base(c: &mut Canvas, oy: i32, seed: u32) {
    for y in 0..16 {
        for x in 0..16 {
            let n = hash(x, y, seed) % 23;
            c.set(x, oy + y, if n == 0 { GRASS_DARK } else { GRASS });
        }
    }
}

fn draw_metatile(c: &mut Canvas, oy: i32, name: &str) {
    let seed = name_seed(name);
    match name {
        "grass_ground" => grass_base(c, oy, seed),
        "tall_grass" => {
            c.rect(0, oy, 16, 16, GRASS_DARK);
            for (bx, by) in [(0, 2), (8, 2), (4, 9), (12, 9), (-4, 9)] {
                for i in 0..5 {
                    let x = bx + i + 1;
                    let top = by + [3, 0, 2, 0, 3][i as usize];
                    for y in top..by + 6 {
                        c.set(x, oy + y, if i % 2 == 1 { DEEP_GREEN } else { GRASS });
                    }
                }
            }
        }
        "path" => {
            c.rect(0, oy, 16, 16, PATH);
            for y in 0..16 {
                for x in 0..16 {
                    if hash(x, y, seed).is_multiple_of(17) {
                        c.set(x, oy + y, PATH_DARK);
                    }
                }
            }
        }
        "flowers" => {
            grass_base(c, oy, seed);
            for (fx, fy, col) in [(3, 3, RED), (11, 5, YELLOW), (6, 11, YELLOW), (13, 12, RED)] {
                c.set(fx, oy + fy - 1, col);
                c.set(fx - 1, oy + fy, col);
                c.set(fx + 1, oy + fy, col);
                c.set(fx, oy + fy + 1, col);
                c.set(fx, oy + fy, WHITE);
            }
        }
        "tree" => {
            grass_base(c, oy, seed);
            c.rect(6, oy + 11, 4, 5, TRUNK);
            c.ellipse(8.0, oy as f32 + 7.0, 7.5, 6.5, DEEP_GREEN);
            c.ellipse(7.0, oy as f32 + 6.0, 6.0, 5.0, GRASS_DARK);
            c.ellipse(5.5, oy as f32 + 4.5, 2.5, 2.0, GRASS);
        }
        "water" => {
            c.rect(0, oy, 16, 16, WATER);
            for (wx, wy) in [(2, 3), (9, 7), (3, 12)] {
                for i in 0..4 {
                    c.set(
                        wx + i,
                        oy + wy + if i == 0 || i == 3 { 1 } else { 0 },
                        WATER_LIGHT,
                    );
                }
            }
        }
        "wall" => {
            c.rect(0, oy, 16, 16, WALL);
            c.rect(0, oy + 15, 16, 1, WALL_DARK);
            c.rect(4, oy + 4, 8, 7, WALL_DARK);
            c.rect(5, oy + 5, 6, 5, WINDOW);
            c.rect(7, oy + 5, 1, 5, WALL);
            c.rect(5, oy + 7, 6, 1, WALL);
        }
        "roof" => {
            c.rect(0, oy, 16, 16, ROOF);
            for y in (3..16).step_by(4) {
                c.rect(0, oy + y, 16, 1, ROOF_DARK);
                let off = if (y / 4) % 2 == 0 { 0 } else { 4 };
                for x in (off..16).step_by(8) {
                    c.rect(x, oy + y - 3, 1, 3, ROOF_DARK);
                }
            }
        }
        "door" => {
            c.rect(0, oy, 16, 16, WALL);
            c.rect(3, oy + 2, 10, 14, DOOR);
            c.rect(4, oy + 3, 8, 13, shade(DOOR, 24));
            c.set(10, oy + 9, YELLOW);
        }
        "fence" => {
            grass_base(c, oy, seed);
            c.rect(0, oy + 5, 16, 2, TRUNK);
            c.rect(0, oy + 10, 16, 2, TRUNK);
            for x in [2, 12] {
                c.rect(x, oy + 2, 3, 13, shade(TRUNK, 30));
            }
        }
        "sand" => {
            c.rect(0, oy, 16, 16, SAND);
            for y in 0..16 {
                for x in 0..16 {
                    if hash(x, y, seed).is_multiple_of(13) {
                        c.set(x, oy + y, PATH_DARK);
                    }
                }
            }
        }
        "sign" => {
            // A wooden board on a post, on grass.
            grass_base(c, oy, seed);
            let wood_dark = shade(TRUNK, -24);
            c.rect(7, oy + 10, 2, 5, wood_dark);
            c.rect(2, oy + 3, 12, 8, wood_dark);
            c.rect(3, oy + 4, 10, 6, shade(TRUNK, 40));
            for y in [6, 8] {
                c.rect(5, oy + y, 6, 1, TRUNK);
            }
        }
        "rock" => {
            grass_base(c, oy, seed);
            c.ellipse(8.0, oy as f32 + 9.0, 7.0, 6.0, ROCK_DARK);
            c.ellipse(7.0, oy as f32 + 8.0, 5.5, 4.5, ROCK);
            c.set(5, oy + 6, WHITE);
        }
        _ => {
            // Unknown tile: a checker so it's obvious in game.
            for y in 0..16 {
                for x in 0..16 {
                    c.set(
                        x,
                        oy + y,
                        if (x / 4 + y / 4) % 2 == 0 {
                            rgb(248, 0, 248)
                        } else {
                            BLACK
                        },
                    );
                }
            }
        }
    }
}

fn tileset(root: &Path) {
    let json = read_json(&root.join("content/data/tileset.json"));
    let names: Vec<String> = json["tiles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect();
    let mut c = Canvas::new(16, 16 * names.len() as u32);
    for (i, name) in names.iter().enumerate() {
        draw_metatile(&mut c, i as i32 * 16, name);
    }
    c.save(&root.join("assets/tileset.png"));
}

// ---------------------------------------------------------------- UI

// Dark mode windows. Keep PILL in step with the selected-text palette in game/src/gfx.rs.
const BOX: C = rgb(28, 32, 44);
const BOX_EDGE: C = rgb(92, 104, 136);
const BAR_BG: C = rgb(56, 60, 76);
const PILL: C = rgb(216, 222, 240);
const HP_GREEN: C = rgb(88, 208, 104);
const HP_YELLOW: C = rgb(240, 200, 56);
const HP_RED: C = rgb(232, 72, 64);
const EXP_BLUE: C = rgb(72, 160, 240);

/// Badge colours from content/data/types.json, in type order.
fn type_colours(root: &Path) -> Vec<C> {
    let json = read_json(&root.join("content/data/types.json"));
    let colours = &json["colors"];
    json["types"]
        .as_array()
        .expect("types.json: types")
        .iter()
        .map(|t| {
            let t = t.as_str().expect("type name");
            let hex = colours[t]
                .as_str()
                .unwrap_or_else(|| panic!("types.json: no colour for {t}"));
            let v = u32::from_str_radix(&hex[1..], 16).expect("colour like #rrggbb");
            rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
        })
        .collect()
}

/// Tile indices in ui.png (10 tiles wide; rows grow with the number of types). Keep in step with the game's `ui` module.
fn ui(root: &Path) {
    let types = type_colours(root).len() as i32;
    let rows = (60 + 6 * types + 9) / 10;
    let mut c = Canvas::new(80, rows as u32 * 8);
    let tile = |c: &mut Canvas, i: i32, f: &dyn Fn(i32, i32) -> C| {
        let (tx, ty) = ((i % 10) * 8, (i / 10) * 8);
        for y in 0..8 {
            for x in 0..8 {
                c.set(tx + x, ty + y, f(x, y));
            }
        }
    };
    // 0 fill, 1 TL, 2 T, 3 TR, 4 L, 5 R, 6 BL, 7 B, 8 BR. No border: the box is a flat
    // fill inset by MARGIN transparent pixels (a gap from the screen edge and from
    // neighbouring boxes), with its corners rounded to a 4px radius.
    const MARGIN: i32 = 2;
    let frame = |x: i32, y: i32, left: bool, right: bool, top: bool, bottom: bool| -> C {
        // Distance in from the box's visible edge, per axis (large away from edges).
        let cx = if left {
            x - MARGIN
        } else if right {
            7 - x - MARGIN
        } else {
            8
        };
        let cy = if top {
            y - MARGIN
        } else if bottom {
            7 - y - MARGIN
        } else {
            8
        };
        if cx < 0 || cy < 0 {
            return CLEAR;
        }
        let (dx, dy) = (4.0 - (cx as f32 + 0.5), 4.0 - (cy as f32 + 0.5));
        if cx < 4 && cy < 4 && dx * dx + dy * dy > 16.0 {
            return CLEAR;
        }
        BOX
    };
    tile(&mut c, 0, &|_, _| BOX);
    tile(&mut c, 1, &|x, y| frame(x, y, true, false, true, false));
    tile(&mut c, 2, &|x, y| frame(x, y, false, false, true, false));
    tile(&mut c, 3, &|x, y| frame(x, y, false, true, true, false));
    tile(&mut c, 4, &|x, y| frame(x, y, true, false, false, false));
    tile(&mut c, 5, &|x, y| frame(x, y, false, true, false, false));
    tile(&mut c, 6, &|x, y| frame(x, y, true, false, false, true));
    tile(&mut c, 7, &|x, y| frame(x, y, false, false, false, true));
    tile(&mut c, 8, &|x, y| frame(x, y, false, true, false, true));
    // 9: spare (plain fill).
    tile(&mut c, 9, &|_, _| BOX);
    // 10..=18 green bar filled 0..=8 px, 20..=28 yellow, 30..=38 red. Row 1 and 6 are the frame.
    for (row, col) in [(1, HP_GREEN), (2, HP_YELLOW), (3, HP_RED)] {
        for fill in 0..=8 {
            tile(&mut c, row * 10 + fill, &|x, y| match y {
                0 | 7 => BOX,
                1 | 6 => BOX_EDGE,
                _ if x < fill => {
                    if y == 2 {
                        shade(col, 40)
                    } else {
                        col
                    }
                }
                _ => BAR_BG,
            });
        }
    }
    // 19: solid edge colour (bar caps), 29: dark text-box shadow, 39: transparent.
    tile(&mut c, 19, &|_, y| {
        if y == 0 || y == 7 { BOX } else { BOX_EDGE }
    });
    tile(&mut c, 29, &|_, _| BOX_EDGE);
    // 40..=45: the rounded highlight behind a selected menu option, two tiles tall:
    // top-left, top, top-right, bottom-left, bottom, bottom-right.
    let pill = |x: i32, y: i32, left: bool, right: bool, top: bool| -> C {
        // Distance from the corner's circle centre at (4, 4), mirrored per corner.
        let cx = if left {
            x
        } else if right {
            7 - x
        } else {
            4
        };
        let cy = if top { y } else { 7 - y };
        let (dx, dy) = (4.0 - (cx as f32 + 0.5), 4.0 - (cy as f32 + 0.5));
        if (left || right) && cx < 4 && cy < 4 && dx * dx + dy * dy > 16.0 {
            BOX
        } else {
            PILL
        }
    };
    tile(&mut c, 40, &|x, y| pill(x, y, true, false, true));
    tile(&mut c, 41, &|x, y| pill(x, y, false, false, true));
    tile(&mut c, 42, &|x, y| pill(x, y, false, true, true));
    tile(&mut c, 43, &|x, y| pill(x, y, true, false, false));
    tile(&mut c, 44, &|x, y| pill(x, y, false, false, false));
    tile(&mut c, 45, &|x, y| pill(x, y, false, true, false));
    // 50..=58: the thin experience bar, filled 0..=8 px.
    for fill in 0..=8 {
        tile(&mut c, 50 + fill, &|x, y| match y {
            3..=5 if x < fill => {
                if y == 3 {
                    shade(EXP_BLUE, 40)
                } else {
                    EXP_BLUE
                }
            }
            3..=5 => BAR_BG,
            _ => BOX,
        });
    }
    // 60 + 6 * type: a type badge in that type's colour, two tiles tall like the pill:
    // top-left, top, top-right, bottom-left, bottom, bottom-right.
    for (t, colour) in type_colours(root).into_iter().enumerate() {
        let badge = |x: i32, y: i32, left: bool, right: bool, top: bool| -> C {
            let cx = if left {
                x
            } else if right {
                7 - x
            } else {
                4
            };
            let cy = if top { y } else { 7 - y };
            // One pixel of box colour above and below keeps stacked badges apart.
            if cy == 0 {
                return BOX;
            }
            let (dx, dy) = (4.0 - (cx as f32 + 0.5), 4.5 - (cy as f32 + 0.5));
            if (left || right) && cx < 4 && cy < 5 && dx * dx + dy * dy > 12.25 {
                BOX
            } else {
                colour
            }
        };
        let base = 60 + 6 * t as i32;
        tile(&mut c, base, &|x, y| badge(x, y, true, false, true));
        tile(&mut c, base + 1, &|x, y| badge(x, y, false, false, true));
        tile(&mut c, base + 2, &|x, y| badge(x, y, false, true, true));
        tile(&mut c, base + 3, &|x, y| badge(x, y, true, false, false));
        tile(&mut c, base + 4, &|x, y| badge(x, y, false, false, false));
        tile(&mut c, base + 5, &|x, y| badge(x, y, false, true, false));
    }
    c.save(&root.join("assets/ui.png"));
}

// ---------------------------------------------------------------- battle backdrop

fn battle_bg(root: &Path) {
    let mut c = Canvas::new(240, 160);
    let sky = [
        rgb(168, 216, 248),
        rgb(184, 224, 248),
        rgb(200, 232, 248),
        rgb(216, 240, 248),
    ];
    for y in 0..72 {
        c.rect(0, y, 240, 1, sky[(y / 18) as usize]);
    }
    // Distant hills.
    for x in 0..240 {
        let h = 10.0 + 6.0 * ((x as f32) / 23.0).sin() + 4.0 * ((x as f32) / 9.0).cos();
        for y in (64 - h as i32)..72 {
            c.set(x, y, rgb(136, 192, 136));
        }
    }
    c.rect(0, 72, 240, 88, GRASS);
    for y in 72..160 {
        for x in 0..240 {
            if hash(x / 2, y / 2, 7).is_multiple_of(19) {
                c.set(x, y, GRASS_DARK);
            }
        }
    }
    // Foe platform (upper right) and player platform (lower left).
    c.ellipse(176.0, 58.0, 44.0, 10.0, DEEP_GREEN);
    c.ellipse(176.0, 56.0, 42.0, 8.0, rgb(152, 208, 112));
    c.ellipse(56.0, 108.0, 52.0, 12.0, DEEP_GREEN);
    c.ellipse(56.0, 106.0, 50.0, 10.0, rgb(152, 208, 112));
    c.save(&root.join("assets/battle_bg.png"));
}

// ---------------------------------------------------------------- characters

struct Look {
    hair: C,
    skin: C,
    shirt: C,
    pants: C,
    hat: bool,
}

fn look(name: &str) -> Look {
    let skin = rgb(248, 208, 168);
    match name {
        "player" => Look {
            hair: rgb(208, 56, 56),
            skin,
            shirt: rgb(56, 112, 200),
            pants: rgb(56, 56, 80),
            hat: true,
        },
        "nurse" => Look {
            hair: rgb(240, 144, 184),
            skin,
            shirt: WHITE,
            pants: rgb(240, 144, 184),
            hat: false,
        },
        "rival" => Look {
            hair: rgb(72, 96, 176),
            skin,
            shirt: rgb(96, 168, 96),
            pants: rgb(64, 64, 72),
            hat: false,
        },
        "villager" => Look {
            hair: rgb(176, 176, 184),
            skin,
            shirt: rgb(168, 104, 64),
            pants: rgb(88, 72, 56),
            hat: false,
        },
        "camper" => Look {
            hair: rgb(120, 80, 40),
            skin,
            shirt: rgb(200, 184, 96),
            pants: rgb(104, 120, 64),
            hat: true,
        },
        "hiker" => Look {
            hair: rgb(72, 56, 40),
            skin: rgb(224, 176, 128),
            shirt: rgb(232, 128, 48),
            pants: rgb(88, 88, 120),
            hat: false,
        },
        other => {
            let s = name_seed(other);
            let pick = |k: u32| {
                rgb(
                    (s >> k) as u8 | 64,
                    (s >> (k + 8)) as u8 | 64,
                    (s >> (k + 16)) as u8 | 64,
                )
            };
            Look {
                hair: pick(0),
                skin,
                shirt: pick(3),
                pants: shade(pick(5), -60),
                hat: s.is_multiple_of(2),
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Dir {
    Down,
    Up,
    Side,
}

/// One 16x16 frame facing down, up, or left (right is the mirror).
fn character_frame(l: &Look, dir: Dir, step: bool) -> Canvas {
    let mut c = Canvas::new(16, 16);
    // Legs.
    let (ll, rl) = if step { (1, 0) } else { (0, 0) };
    if dir == Dir::Side {
        c.rect(6, 12, 2, 3 - ll, l.pants);
        c.rect(8, 12, 2, 3 - if step { 0 } else { 1 }, shade(l.pants, -20));
    } else {
        c.rect(5, 12, 2, 3 - ll, l.pants);
        c.rect(9, 12, 2, 3 - rl, l.pants);
        if step {
            c.rect(9, 12, 2, 2, l.pants);
        }
    }
    // Body and arms.
    let (bx, bw) = if dir == Dir::Side { (5, 6) } else { (4, 8) };
    c.rect(bx, 8, bw, 5, l.shirt);
    c.rect(bx, 12, bw, 1, shade(l.shirt, -40));
    if dir == Dir::Side {
        c.rect(7, 9, 2, 3, shade(l.shirt, -30));
        c.set(7, if step { 11 } else { 12 }, l.skin);
    } else {
        c.rect(3, 9, 1, 3, l.shirt);
        c.rect(12, 9, 1, 3, l.shirt);
        c.set(3, 12, l.skin);
        c.set(12, 12, l.skin);
    }
    // Head.
    c.ellipse(8.0, 5.0, 4.6, 4.2, l.skin);
    match dir {
        Dir::Down => {
            c.rect(4, 1, 8, 3, l.hair);
            c.set(4, 4, l.hair);
            c.set(11, 4, l.hair);
            c.set(6, 6, BLACK);
            c.set(9, 6, BLACK);
        }
        Dir::Up => {
            c.ellipse(8.0, 4.6, 4.6, 4.0, l.hair);
        }
        Dir::Side => {
            c.rect(5, 1, 7, 3, l.hair);
            c.rect(9, 3, 3, 4, l.hair);
            c.set(5, 6, BLACK);
        }
    }
    if l.hat {
        c.rect(4, 1, 8, 2, shade(l.hair, -30));
        match dir {
            Dir::Down => c.rect(4, 3, 8, 1, shade(l.hair, -50)),
            Dir::Side => c.rect(2, 3, 4, 1, shade(l.hair, -50)),
            Dir::Up => {}
        }
    }
    c.outline();
    c
}

fn characters(root: &Path) {
    let json = read_json(&root.join("content/data/characters.json"));
    for name in json["characters"].as_array().unwrap() {
        let name = name.as_str().unwrap();
        let l = look(name);
        let mut frames = Vec::new();
        for dir in [Dir::Down, Dir::Up] {
            frames.push(character_frame(&l, dir, false));
            frames.push(character_frame(&l, dir, true));
        }
        let left = [
            character_frame(&l, Dir::Side, false),
            character_frame(&l, Dir::Side, true),
        ];
        let right = [left[0].flipped(), left[1].flipped()];
        frames.extend(left);
        frames.extend(right);
        write_gif(&root.join(format!("assets/characters/{name}.gif")), &frames);
    }
}

fn write_gif(path: &Path, frames: &[Canvas]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = fs::File::create(path).unwrap();
    let mut enc = GifEncoder::new_with_speed(file, 1);
    enc.set_repeat(Repeat::Infinite).unwrap();
    for f in frames {
        enc.encode_frame(Frame::from_parts(
            f.img.clone(),
            0,
            0,
            Delay::from_numer_denom_ms(200, 1),
        ))
        .unwrap();
    }
    println!("wrote {}", path.display());
}

// ---------------------------------------------------------------- monsters

fn eye(c: &mut Canvas, x: f32, y: f32, r: f32) {
    c.ellipse(x, y, r, r * 1.15, WHITE);
    c.ellipse(x + r * 0.25, y + r * 0.1, r * 0.55, r * 0.7, BLACK);
    c.set(x as i32, (y - r * 0.4) as i32, WHITE);
}

/// Draws the monster facing left (towards the player's side). `face` is false for back sprites.
fn monster(name: &str, face: bool) -> Canvas {
    let mut c = Canvas::new(64, 64);
    match name {
        "Cindrake" => {
            // A low, four-legged ember newt with glowing spots along its back.
            let body = rgb(184, 72, 64);
            let belly = rgb(240, 176, 120);
            c.poly(
                &[(44.0, 40.0), (62.0, 46.0), (60.0, 50.0), (44.0, 48.0)],
                shade(body, -20),
            );
            c.ball(18.0, 52.0, 4.0, 5.0, shade(body, -30));
            c.ball(44.0, 52.0, 4.0, 5.0, shade(body, -30));
            c.ball(34.0, 42.0, 18.0, 10.0, body);
            c.ellipse(32.0, 48.0, 13.0, 4.0, belly);
            c.ball(26.0, 54.0, 4.0, 5.0, body);
            c.ball(50.0, 54.0, 4.0, 4.0, body);
            c.ball(14.0, 36.0, 11.0, 9.0, body);
            for (x, y, r) in [
                (26.0, 33.0, 3.0),
                (35.0, 32.0, 3.5),
                (44.0, 34.0, 3.0),
                (52.0, 38.0, 2.0),
            ] {
                c.ellipse(x, y, r, r * 0.8, rgb(248, 152, 48));
                c.ellipse(x - 0.5, y - 0.5, r * 0.5, r * 0.4, YELLOW);
            }
            if face {
                eye(&mut c, 10.0, 34.0, 3.0);
                c.rect(4, 41, 7, 1, shade(body, -80));
            }
        }
        "Puddlit" => {
            let body = rgb(80, 152, 232);
            c.poly(&[(32.0, 8.0), (16.0, 34.0), (48.0, 34.0)], body);
            c.ball(32.0, 42.0, 19.0, 16.0, body);
            c.poly(
                &[(36.0, 10.0), (50.0, 4.0), (44.0, 18.0)],
                rgb(152, 208, 248),
            );
            c.ellipse(32.0, 48.0, 10.0, 6.0, rgb(184, 224, 248));
            if face {
                eye(&mut c, 24.0, 36.0, 4.0);
                eye(&mut c, 38.0, 36.0, 4.0);
                c.rect(29, 45, 5, 1, shade(body, -80));
            }
        }
        "Mossback" => {
            let skin = rgb(176, 136, 88);
            c.ball(20.0, 54.0, 5.0, 4.0, skin);
            c.ball(44.0, 54.0, 5.0, 4.0, skin);
            c.ball(12.0, 38.0, 9.0, 8.0, skin);
            c.ball(34.0, 42.0, 22.0, 14.0, rgb(88, 152, 72));
            for (x, y) in [(26.0, 34.0), (40.0, 32.0), (34.0, 44.0), (46.0, 42.0)] {
                c.ellipse(x, y, 4.0, 3.0, DEEP_GREEN);
            }
            c.rect(14, 51, 40, 2, rgb(120, 96, 56));
            if face {
                eye(&mut c, 9.0, 36.0, 2.5);
                c.rect(5, 42, 5, 1, shade(skin, -80));
            }
        }
        "Voltwing" => {
            let body = rgb(248, 216, 64);
            let wing = rgb(216, 168, 32);
            c.poly(
                &[
                    (36.0, 30.0),
                    (58.0, 8.0),
                    (50.0, 24.0),
                    (62.0, 22.0),
                    (42.0, 42.0),
                ],
                wing,
            );
            c.ball(32.0, 38.0, 13.0, 15.0, body);
            c.ball(28.0, 20.0, 10.0, 9.0, body);
            c.poly(&[(30.0, 12.0), (24.0, 2.0), (34.0, 10.0)], wing);
            c.poly(
                &[
                    (36.0, 36.0),
                    (16.0, 24.0),
                    (22.0, 34.0),
                    (10.0, 36.0),
                    (30.0, 46.0),
                ],
                wing,
            );
            c.ball(26.0, 54.0, 3.0, 3.0, rgb(232, 136, 48));
            c.ball(38.0, 54.0, 3.0, 3.0, rgb(232, 136, 48));
            if face {
                eye(&mut c, 24.0, 19.0, 3.0);
                c.poly(
                    &[(18.0, 22.0), (10.0, 24.0), (18.0, 26.0)],
                    rgb(232, 136, 48),
                );
            }
        }
        "Pebblit" => {
            let rock = rgb(152, 144, 136);
            c.ball(12.0, 44.0, 7.0, 6.0, rock);
            c.ball(52.0, 44.0, 7.0, 6.0, rock);
            c.ball(32.0, 38.0, 18.0, 17.0, rock);
            c.poly(
                &[(36.0, 22.0), (40.0, 30.0), (38.0, 31.0), (34.0, 23.0)],
                shade(rock, -50),
            );
            c.poly(
                &[(22.0, 46.0), (28.0, 50.0), (27.0, 51.0), (21.0, 47.0)],
                shade(rock, -50),
            );
            if face {
                eye(&mut c, 26.0, 36.0, 3.0);
                eye(&mut c, 38.0, 36.0, 3.0);
                c.rect(22, 31, 7, 1, BLACK);
                c.rect(35, 31, 7, 1, BLACK);
            }
        }
        "Hootlet" => {
            let body = rgb(160, 112, 72);
            c.poly(&[(22.0, 14.0), (20.0, 4.0), (28.0, 12.0)], shade(body, -30));
            c.poly(&[(42.0, 14.0), (44.0, 4.0), (36.0, 12.0)], shade(body, -30));
            c.ball(32.0, 36.0, 18.0, 20.0, body);
            c.ball(16.0, 40.0, 5.0, 12.0, shade(body, -30));
            c.ball(48.0, 40.0, 5.0, 12.0, shade(body, -30));
            if face {
                c.ellipse(32.0, 30.0, 13.0, 10.0, rgb(240, 216, 176));
                eye(&mut c, 26.0, 29.0, 4.0);
                eye(&mut c, 38.0, 29.0, 4.0);
                c.poly(
                    &[(30.0, 34.0), (34.0, 34.0), (32.0, 38.0)],
                    rgb(232, 152, 48),
                );
            }
            c.ball(27.0, 56.0, 3.0, 2.0, rgb(232, 152, 48));
            c.ball(37.0, 56.0, 3.0, 2.0, rgb(232, 152, 48));
        }
        other => {
            // Generic blob in colours picked from the name.
            let s = name_seed(other);
            let body = rgb((s as u8) | 72, (s >> 8) as u8 | 72, (s >> 16) as u8 | 72);
            c.ball(32.0, 40.0, 18.0, 16.0, body);
            c.ball(20.0, 54.0, 4.0, 3.0, shade(body, -30));
            c.ball(44.0, 54.0, 4.0, 3.0, shade(body, -30));
            if face {
                eye(&mut c, 25.0, 36.0, 3.5);
                eye(&mut c, 39.0, 36.0, 3.5);
            }
        }
    }
    c.outline();
    c
}

fn monsters(root: &Path) {
    let json = read_json(&root.join("content/data/species.json"));
    for name in json.as_object().unwrap().keys() {
        let file = name.to_lowercase().replace(' ', "_");
        monster(name, true).save(&root.join(format!("assets/monsters/{file}_front.png")));
        // The back view faces away from the camera: no face, mirrored, nudged down so the
        // bottom of the sprite sits under the text box.
        let mut back = Canvas::new(64, 64);
        back.blit(&monster(name, false).flipped(), 0, 4);
        back.save(&root.join(format!("assets/monsters/{file}_back.png")));
    }
}

fn read_json(path: &Path) -> serde_json::Value {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn main() {
    let root: PathBuf = std::env::args()
        .nth(1)
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    assert!(
        root.join("content/data").is_dir(),
        "usage: artgen <repo root>  ({} has no content/data)",
        root.display()
    );
    tileset(&root);
    ui(&root);
    battle_bg(&root);
    characters(&root);
    monsters(&root);
}

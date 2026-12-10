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
//!   assets/portrait.png             64x64, the player on the player card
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

const GRAVEL: C = rgb(200, 184, 160);
const GRAVEL_DARK: C = rgb(160, 144, 124);
const CLIFF: C = rgb(148, 120, 96);
const CLIFF_DARK: C = rgb(104, 84, 68);
const CLIFF_LIGHT: C = rgb(188, 160, 128);

fn gravel_base(c: &mut Canvas, oy: i32, seed: u32) {
    c.rect(0, oy, 16, 16, GRAVEL);
    for y in 0..16 {
        for x in 0..16 {
            match hash(x, y, seed) % 19 {
                0 | 1 => c.set(x, oy + y, GRAVEL_DARK),
                2 => c.set(x, oy + y, shade(GRAVEL, 24)),
                _ => {}
            }
        }
    }
}

fn grass_base(c: &mut Canvas, oy: i32, seed: u32) {
    for y in 0..16 {
        for x in 0..16 {
            let n = hash(x, y, seed) % 23;
            c.set(x, oy + y, if n == 0 { GRASS_DARK } else { GRASS });
        }
    }
}

/// Roof tiles in rows of shingles, offset every other row.
fn roof(c: &mut Canvas, oy: i32, colour: C, dark: C) {
    c.rect(0, oy, 16, 16, colour);
    for y in (3..16).step_by(4) {
        c.rect(0, oy + y, 16, 1, dark);
        let off = if (y / 4) % 2 == 0 { 0 } else { 4 };
        for x in (off..16).step_by(8) {
            c.rect(x, oy + y - 3, 1, 3, dark);
        }
    }
}

/// Craggy rock for cliffs and mountains: two overlapping rows of jagged peaks, the lower in
/// front, each lit on the faces that rise to the right (towards a light at the top-left) and
/// shaded on those that fall away, with dark crevices between them. Each row's ends meet at
/// the same height, so tiles side by side join without a seam.
fn crag(c: &mut Canvas, oy: i32) {
    let darkest = rgb(80, 64, 56);
    let shadow = shade(CLIFF, -22);
    const ROWS: [&[(f32, f32)]; 3] = [
        &[
            (0.0, 3.0),
            (2.0, 1.0),
            (4.0, 2.5),
            (6.5, 0.0),
            (9.0, 3.0),
            (11.0, 1.5),
            (13.5, 4.5),
            (16.0, 3.0),
            (16.0, 10.0),
            (0.0, 10.0),
        ],
        &[
            (0.0, 11.0),
            (2.5, 7.0),
            (4.5, 9.0),
            (7.5, 5.5),
            (10.0, 9.5),
            (12.5, 6.0),
            (14.5, 8.5),
            (16.0, 11.0),
            (16.0, 16.0),
            (0.0, 16.0),
        ],
        // A boulder in front, for something that isn't a row.
        &[
            (3.0, 16.0),
            (3.5, 13.0),
            (5.5, 11.5),
            (8.0, 12.5),
            (9.0, 14.5),
            (8.5, 16.0),
        ],
    ];
    c.rect(0, oy, 16, 16, CLIFF_DARK);
    for points in ROWS {
        let mut mask = Canvas::new(16, 16);
        mask.poly(points, WHITE);
        let inside = |x: i32, y: i32| mask.get(x.rem_euclid(16), y)[3] != 0;
        // The top of the row in each column, to tell rising faces from falling ones.
        let top = |x: i32| (0..16).find(|&y| inside(x, y)).unwrap_or(16);
        for y in 0..16 {
            for x in 0..16 {
                if !inside(x, y) {
                    // A dark crevice just above the row's ridge line.
                    if y < 15 && inside(x, y + 1) {
                        c.set(x, oy + y, darkest);
                    }
                    continue;
                }
                let rising = top(x + 2) + top(x + 1) < top(x - 1) + top(x - 2);
                let col = if !inside(x, y - 1) {
                    if rising { CLIFF_LIGHT } else { CLIFF }
                } else if rising {
                    if y - top(x) < 4 { CLIFF_LIGHT } else { CLIFF }
                } else {
                    shadow
                };
                c.set(x, oy + y, col);
            }
        }
    }
    // A few chips in the rock.
    for (x, y) in [(5, 6), (12, 3), (2, 13), (13, 13)] {
        c.set(x, oy + y, darkest);
        c.set(x + 1, oy + y, CLIFF_LIGHT);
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
        "roof" => roof(c, oy, ROOF, ROOF_DARK),
        // The shop's roof is blue.
        "shop_roof" => roof(c, oy, rgb(72, 128, 216), rgb(40, 80, 160)),
        "pc" => {
            // A PC terminal: a grey cabinet with a glowing screen and a keyboard ledge.
            grass_base(c, oy, seed);
            let (case, case_dark) = (rgb(200, 204, 216), rgb(128, 132, 152));
            c.rect(2, oy + 1, 12, 14, case_dark);
            c.rect(3, oy + 2, 10, 11, case);
            c.rect(4, oy + 3, 8, 6, rgb(32, 40, 64));
            c.rect(5, oy + 4, 6, 4, rgb(96, 208, 232));
            c.rect(5, oy + 4, 6, 1, rgb(184, 240, 248));
            c.rect(6, oy + 6, 3, 1, rgb(32, 40, 64));
            c.rect(3, oy + 10, 10, 2, case_dark);
            c.set(4, oy + 13, rgb(88, 208, 104));
            c.set(6, oy + 13, RED);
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
        "sign" | "gravel_sign" => {
            // A wooden board on a post, on grass or gravel.
            if name == "sign" {
                grass_base(c, oy, seed);
            } else {
                gravel_base(c, oy, seed);
            }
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
        "gravel" => gravel_base(c, oy, seed),
        "rocky_grass" => {
            // Tufts of tall, dry grass on gravel.
            gravel_base(c, oy, seed);
            let (blade, dark) = (rgb(136, 168, 80), rgb(88, 120, 56));
            for (bx, by) in [(0, 1), (8, 1), (4, 8), (12, 8), (-4, 8)] {
                for i in 0..5 {
                    let x = bx + i + 1;
                    let top = by + [3, 0, 2, 0, 3][i as usize];
                    for y in top..by + 7 {
                        c.set(x, oy + y, if i % 2 == 1 { dark } else { blade });
                    }
                }
            }
        }
        "cliff" => crag(c, oy),
        "open_door" => {
            // A doorway standing open into a dark hall, with a mat in front.
            c.rect(0, oy, 16, 16, WALL);
            c.rect(3, oy + 2, 10, 14, DOOR);
            c.rect(4, oy + 3, 8, 13, rgb(40, 36, 48));
            c.rect(4, oy + 13, 8, 3, rgb(176, 64, 56));
        }
        "boulder" => {
            gravel_base(c, oy, seed);
            c.ellipse(8.0, oy as f32 + 9.0, 7.5, 6.5, CLIFF_DARK);
            c.ellipse(7.0, oy as f32 + 8.0, 6.0, 5.0, CLIFF);
            c.ellipse(5.5, oy as f32 + 6.0, 2.5, 1.5, CLIFF_LIGHT);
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
const BAR_BG: C = rgb(56, 60, 76);
const PILL: C = rgb(216, 222, 240);
const HP_GREEN: C = rgb(88, 208, 104);
const HP_YELLOW: C = rgb(240, 200, 56);
const HP_RED: C = rgb(232, 72, 64);
const EXP_BLUE: C = rgb(72, 160, 240);
/// The player card's badge bar, one colour per badge: red, orange, yellow, green, cyan, blue,
/// violet and magenta.
const BADGE_COLOURS: [C; 8] = [
    rgb(232, 72, 64),
    rgb(248, 144, 48),
    rgb(248, 216, 64),
    rgb(88, 200, 96),
    rgb(72, 208, 224),
    rgb(64, 112, 232),
    rgb(144, 88, 224),
    rgb(224, 72, 184),
];
/// The summary's base-stat bars, from low (red) to high (bright green). Keep the count in step
/// with `STAT_TIERS` in the game's `ui_tile` module.
const STAT_TIERS: [C; 6] = [
    rgb(224, 72, 64),
    rgb(236, 128, 56),
    rgb(232, 192, 56),
    rgb(176, 208, 64),
    rgb(96, 200, 80),
    rgb(48, 232, 112),
];

/// Type names from content/data/types.json, in type order.
fn type_names(root: &Path) -> Vec<String> {
    let json = read_json(&root.join("content/data/types.json"));
    json["types"]
        .as_array()
        .expect("types.json: types")
        .iter()
        .map(|t| t.as_str().expect("type name").to_owned())
        .collect()
}

/// The 8x8 symbol on a type's battle icon ('#' is drawn). Unknown types get a plain dot.
fn type_glyph(name: &str) -> [&'static str; 8] {
    match name {
        "Normal" => [
            "........", "..####..", ".######.", ".######.", ".######.", ".######.", "..####..",
            "........",
        ],
        "Fire" => [
            "..#.....", "..##..#.", ".###.##.", ".######.", "########", "########", ".######.",
            "..####..",
        ],
        "Water" => [
            "...##...", "...##...", "..####..", ".######.", ".######.", "########", ".######.",
            "..####..",
        ],
        "Grass" => [
            ".....###", "...#####", "..######", ".######.", ".#####..", ".####...", ".#......",
            "#.......",
        ],
        "Electric" => [
            "....###.", "...###..", "..###...", ".######.", "...###..", "..###...", ".##.....",
            ".#......",
        ],
        "Ground" => [
            "........", "########", "#.#.#.#.", "########", "........", "########", ".#.#.#.#",
            "########",
        ],
        "Flying" => [
            "#.......", "##......", "###.....", "####....", "#######.", "########", ".#######",
            "...####.",
        ],
        "Rock" => [
            "..###...", ".#####..", "##.#####", "###.####", "#####.##", "########", ".######.",
            "........",
        ],
        "Fighting" => [
            ".######.", "########", "#.#.#.##", "########", "########", ".######.", "..####..",
            "..####..",
        ],
        "Poison" => [
            ".######.", "########", "#..##..#", "#..##..#", "########", ".##..##.", "..####..",
            "..#..#..",
        ],
        "Bug" => [
            "#......#", ".#....#.", "..####..", ".######.", "###..###", "########", "###..###",
            ".######.",
        ],
        "Ghost" => [
            "..####..", ".######.", "##.##.##", "##.##.##", "########", "########", "########",
            "#.##.##.",
        ],
        "Steel" => [
            "..####..", ".######.", "###..###", "##....##", "##....##", "###..###", ".######.",
            "..####..",
        ],
        "Psychic" => [
            "........", "..####..", ".##..##.", "##.##.##", "##.##.##", ".##..##.", "..####..",
            "........",
        ],
        "Ice" => [
            "#..#..#.", ".#.#.#..", "..###...", "#######.", "..###...", ".#.#.#..", "#..#..#.",
            "........",
        ],
        "Dragon" => [
            "#.......", "##....#.", ".##..##.", ".######.", "..#####.", "..####..", "...###..",
            "....#...",
        ],
        "Dark" => [
            "..####..", ".###....", "###.....", "###.....", "###.....", "###.....", ".###....",
            "..####..",
        ],
        "Fairy" => [
            "...#....", "...#....", "..###...", "#######.", "..###...", "...#....", "...#....",
            "........",
        ],
        _ => [
            "........", "........", "...##...", "..####..", "..####..", "...##...", "........",
            "........",
        ],
    }
}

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
    let stat_bars = 130 + 10 * types;
    // After the stat bars: the summary's exp bar, like the HP bar but blue.
    let big_exp = stat_bars + 18 * STAT_TIERS.len() as i32;
    let rows = (big_exp + 18 + 9) / 10;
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
    // 10..=36: the player card's badge bar, eight segments in rainbow order, each three
    // tiles (left end, middle, right end) of a 6 px band with rounded ends. Then the same
    // three tiles in grey for a badge not yet won. 37 and 38 are spare; 39 is transparent.
    for (k, col) in BADGE_COLOURS.iter().copied().chain([BAR_BG]).enumerate() {
        let lit = col != BAR_BG;
        for part in 0..3 {
            tile(&mut c, 10 + 3 * k as i32 + part, &|x, y| {
                // Distance from the segment's end: one pixel of gap, then a rounded corner.
                let end = match part {
                    0 => x,
                    2 => 7 - x,
                    _ => 8,
                };
                if !(1..=6).contains(&y) || end == 0 || (end == 1 && (y == 1 || y == 6)) {
                    BOX
                } else if lit && y == 1 {
                    shade(col, 48)
                } else if lit && y == 6 {
                    shade(col, -40)
                } else {
                    col
                }
            });
        }
    }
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
    // 60..=68: the experience bar set into a box's bottom edge, filled 0..=8 px: a box-coloured
    // row, three rows of bar, box colour, then the edge's transparent margin.
    for fill in 0..=8 {
        tile(&mut c, 60 + fill, &|x, y| match y {
            1..=3 if x < fill => {
                if y == 1 {
                    shade(EXP_BLUE, 40)
                } else {
                    EXP_BLUE
                }
            }
            1..=3 => BAR_BG,
            0 | 4 | 5 => BOX,
            _ => CLEAR,
        });
    }
    // 70..=123: the battle HP bar, two tiles tall with no frame or track: for green, yellow
    // and red, the top row filled 0..=8 px then the bottom row filled 0..=8 px. The bar is
    // 12 px tall (y 3..=14 across the pair), tall enough for text inside it. The summary's
    // stat bars, after the type tiles, are drawn the same way in the STAT_TIERS colours.
    let hp_bars = [HP_GREEN, HP_YELLOW, HP_RED]
        .into_iter()
        .enumerate()
        .map(|(k, col)| (70 + k as i32 * 18, col));
    for (first, col) in hp_bars.chain([(big_exp, EXP_BLUE)]) {
        for half in 0..2 {
            for fill in 0..=8 {
                tile(&mut c, first + half * 9 + fill, &|x, y| {
                    let py = y + half * 8;
                    if x >= fill || !(3..=14).contains(&py) {
                        BOX
                    } else if py == 3 {
                        shade(col, 40)
                    } else if py == 14 {
                        shade(col, -40)
                    } else {
                        col
                    }
                });
            }
        }
    }
    // The summary's stat bars, after the type tiles: a 4 px band filled 0..=8 px in that tier's
    // colour over a grey track, in the top half of the tile (9 tiles) then the bottom half
    // (9 tiles), so rows 12 px apart can line up with them.
    for (k, col) in STAT_TIERS.into_iter().enumerate() {
        for half in 0..2 {
            for fill in 0..=8 {
                tile(
                    &mut c,
                    stat_bars + k as i32 * 18 + half * 9 + fill,
                    &|x, y| {
                        let band = y - half * 4;
                        if !(0..4).contains(&band) {
                            BOX
                        } else if x >= fill {
                            BAR_BG
                        } else if band == 0 {
                            shade(col, 40)
                        } else if band == 3 {
                            shade(col, -40)
                        } else {
                            col
                        }
                    },
                );
            }
        }
    }
    // From 130, ten tiles per type: its badge (six tiles, below), then its battle icon: a
    // 12 px rounded square with a symbol, two tiles wide and two tall (top-left, top-right,
    // bottom-left, bottom-right). The top row keeps a box's 2 px top margin so the icon can sit
    // in a box's top edge.
    let names = type_names(root);
    for (t, colour) in type_colours(root).into_iter().enumerate() {
        let glyph = type_glyph(&names[t]);
        let icon = |x: i32, y: i32| -> C {
            if y < 2 {
                return CLEAR;
            }
            let (x0, x1, y0, y1) = (0, 11, 4, 15);
            if x < x0 || x > x1 || y < y0 || y > y1 {
                return BOX;
            }
            let dx = (x - x0).min(x1 - x);
            let dy = (y - y0).min(y1 - y);
            if dx + dy < 2 {
                return BOX;
            }
            // The 8x8 symbol sits at (2, 6), with a one-pixel shadow down and right.
            let on = |gx: i32, gy: i32| {
                (0..8).contains(&gx)
                    && (0..8).contains(&gy)
                    && glyph[gy as usize].as_bytes()[gx as usize] == b'#'
            };
            let (gx, gy) = (x - 2, y - 6);
            if on(gx, gy) {
                WHITE
            } else if on(gx - 1, gy - 1) {
                shade(colour, -60)
            } else if y == y0 {
                shade(colour, 40)
            } else if y == y1 {
                shade(colour, -40)
            } else {
                colour
            }
        };
        let base = 130 + 10 * t as i32;
        for (i, (tx, ty)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
            tile(&mut c, base + 6 + i as i32, &|x, y| {
                icon(x + tx * 8, y + ty * 8)
            });
        }
    }
    // 130 + 10 * type: a type badge in that type's colour, two tiles tall like the pill:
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
        let base = 130 + 10 * t as i32;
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
        // The player is drawn by `player_frame` instead.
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
        "leader" => Look {
            hair: rgb(144, 144, 152),
            skin: rgb(224, 176, 128),
            shirt: rgb(120, 96, 72),
            pants: rgb(64, 56, 48),
            hat: false,
        },
        "clerk" => Look {
            hair: rgb(96, 64, 40),
            skin,
            shirt: rgb(64, 112, 208),
            pants: rgb(48, 56, 88),
            hat: true,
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

/// The player, Robin: spiky red hair, an open blue jacket over a white tee, a yellow
/// satchel on a strap, dark trousers and red shoes. Hand-placed pixels, one grid per pose.
fn player_frame(dir: Dir, step: bool) -> Canvas {
    let head: [&str; 9] = match dir {
        Dir::Down => [
            "................",
            "....H...H...H...",
            "...HH..hH..HH...",
            "..HHHhHHHhHHHH..",
            ".HHhHHHHhHHHHHH.",
            "..HHHHHHHHHHHH..",
            "..dHsHHsHHsHHd..",
            "..dssessssessd..",
            "...kssssssssk...",
        ],
        Dir::Up => [
            "................",
            "....H...H...H...",
            "...HH..hH..HH...",
            "..HHHhHHHhHHHH..",
            ".HHhHHHHhHHHHHH.",
            "..HHHHHHHHHHHH..",
            "..dHHhHHHhHHHd..",
            "..dHHHHHHHHHHd..",
            "...kdHHHHHHdk...",
        ],
        Dir::Side => [
            "................",
            "......H...H.....",
            ".....HH..hH...H.",
            "....HHHhHHHHHHH.",
            "...HHhHHHhHHHHHH",
            "...HHHHHHHHHHHH.",
            "..sHsHHHHHHHHd..",
            "..ssessskHHHd...",
            "...sssssdHd.....",
        ],
    };
    let body: [&str; 4] = match dir {
        Dir::Down => [
            "...jJbwwwwwJj...",
            "..jJJwbwwwwJJj..",
            "..sJJwwbwwwJJs..",
            "...jJJJJbbbbj...",
        ],
        Dir::Up => [
            "...jJJbbbbJJj...",
            "..jJJbbwwbbJJj..",
            "..sJJbbbbbbJJs..",
            "...jJJJJJJJJj...",
        ],
        Dir::Side => [
            ".....jJJJJb.....",
            "....jJwJJJbb....",
            "....sJJJJJbb....",
            ".....jJJJJj.....",
        ],
    };
    let legs: [&str; 2] = match (dir, step) {
        (Dir::Side, false) => [".....PPPP.......", "....ddddd......."],
        (Dir::Side, true) => ["....PP..PP......", "...dd...dd......"],
        (_, false) => ["....PPP..PPP....", "....ddd..ddd...."],
        (_, true) => ["....ddd..PPP....", ".........ddd...."],
    };
    let hair = rgb(216, 64, 56);
    let palette = [
        ('H', hair),
        ('h', rgb(248, 136, 96)),
        ('d', rgb(136, 32, 40)),
        ('s', rgb(248, 208, 168)),
        ('k', rgb(216, 160, 128)),
        ('e', BLACK),
        ('w', WHITE),
        ('J', rgb(56, 112, 200)),
        ('j', rgb(32, 72, 144)),
        ('b', rgb(240, 184, 64)),
        ('P', rgb(56, 56, 80)),
    ];
    let mut c = Canvas::new(16, 16);
    for (y, row) in head.iter().chain(&body).chain(&legs).enumerate() {
        assert_eq!(row.len(), 16, "player row {y}: {row:?}");
        for (x, ch) in row.chars().enumerate() {
            if let Some(&(_, col)) = palette.iter().find(|(k, _)| *k == ch) {
                c.set(x as i32, y as i32, col);
            }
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
        let frame = |dir: Dir, step: bool| {
            if name == "player" {
                player_frame(dir, step)
            } else {
                character_frame(&l, dir, step)
            }
        };
        let mut frames = Vec::new();
        for dir in [Dir::Down, Dir::Up] {
            frames.push(frame(dir, false));
            frames.push(frame(dir, true));
        }
        let left = [frame(Dir::Side, false), frame(Dir::Side, true)];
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
        "Brawnut" => {
            // A stocky acorn with a cap, stubby legs and big boxing-glove fists.
            let shell = rgb(176, 112, 64);
            let cap = rgb(120, 80, 48);
            let glove = rgb(216, 64, 56);
            c.ball(24.0, 56.0, 5.0, 4.0, shade(shell, -30));
            c.ball(40.0, 56.0, 5.0, 4.0, shade(shell, -30));
            c.ball(32.0, 40.0, 15.0, 16.0, shell);
            c.ellipse(32.0, 22.0, 17.0, 8.0, cap);
            for x in [20, 26, 32, 38, 44] {
                c.rect(x, 18, 2, 1, shade(cap, -30));
                c.rect(x - 2, 22, 2, 1, shade(cap, -30));
            }
            c.rect(31, 10, 3, 6, shade(cap, -30));
            c.ball(12.0, 40.0, 7.0, 7.0, glove);
            c.ball(52.0, 42.0, 7.0, 7.0, glove);
            c.rect(9, 46, 7, 2, WHITE);
            c.rect(49, 48, 7, 2, WHITE);
            if face {
                eye(&mut c, 26.0, 36.0, 3.0);
                eye(&mut c, 38.0, 36.0, 3.0);
                c.rect(22, 31, 7, 1, BLACK);
                c.rect(35, 31, 7, 1, BLACK);
                c.rect(29, 45, 7, 1, shade(shell, -90));
            }
        }
        "Mirebloat" => {
            // A round, puffed-up purple toad with warty spots and a pale throat.
            let skin = rgb(144, 88, 168);
            c.ball(16.0, 56.0, 7.0, 4.0, shade(skin, -30));
            c.ball(48.0, 56.0, 7.0, 4.0, shade(skin, -30));
            c.ball(32.0, 40.0, 22.0, 17.0, skin);
            c.ellipse(32.0, 48.0, 14.0, 7.0, rgb(216, 192, 120));
            for (x, y) in [
                (18.0, 34.0),
                (44.0, 30.0),
                (48.0, 42.0),
                (14.0, 44.0),
                (32.0, 27.0),
            ] {
                c.ellipse(x, y, 2.5, 2.0, rgb(184, 224, 72));
            }
            c.ball(22.0, 25.0, 6.0, 6.0, skin);
            c.ball(42.0, 25.0, 6.0, 6.0, skin);
            if face {
                eye(&mut c, 22.0, 24.0, 3.5);
                eye(&mut c, 42.0, 24.0, 3.5);
                c.rect(20, 38, 24, 1, shade(skin, -80));
            }
        }
        "Thimbug" => {
            // A little beetle whose shell is a dimpled thimble.
            let shell = rgb(176, 184, 64);
            let body = rgb(72, 64, 56);
            for x in [20, 30, 40] {
                c.rect(x, 50, 2, 8, body);
                c.rect(x - 2, 57, 3, 1, body);
            }
            c.ball(14.0, 44.0, 8.0, 7.0, body);
            c.poly(
                &[(20.0, 54.0), (24.0, 22.0), (48.0, 22.0), (54.0, 54.0)],
                shell,
            );
            c.ellipse(36.0, 22.0, 12.0, 4.0, shade(shell, 30));
            c.rect(20, 50, 34, 4, shade(shell, -40));
            for y in [28, 34, 40, 46] {
                for x in (26 + (y % 4)..50).step_by(5) {
                    c.set(x, y, shade(shell, -50));
                    c.set(x + 1, y, shade(shell, -50));
                }
            }
            c.poly(&[(10.0, 38.0), (4.0, 26.0), (12.0, 36.0)], body);
            c.poly(&[(14.0, 37.0), (12.0, 24.0), (16.0, 36.0)], body);
            if face {
                eye(&mut c, 10.0, 43.0, 2.5);
            }
        }
        "Wispurr" => {
            // A floating ghost cat whose body trails off into a wisp.
            let body = rgb(176, 168, 232);
            c.poly(
                &[
                    (20.0, 38.0),
                    (44.0, 38.0),
                    (50.0, 52.0),
                    (58.0, 60.0),
                    (42.0, 56.0),
                    (30.0, 54.0),
                ],
                shade(body, -30),
            );
            c.ball(32.0, 40.0, 13.0, 12.0, body);
            c.poly(&[(18.0, 22.0), (16.0, 6.0), (28.0, 16.0)], body);
            c.poly(&[(46.0, 22.0), (48.0, 6.0), (36.0, 16.0)], body);
            c.ball(32.0, 26.0, 15.0, 12.0, body);
            c.poly(
                &[(19.0, 18.0), (18.0, 10.0), (24.0, 16.0)],
                rgb(232, 168, 216),
            );
            c.poly(
                &[(45.0, 18.0), (46.0, 10.0), (40.0, 16.0)],
                rgb(232, 168, 216),
            );
            if face {
                c.ellipse(26.0, 26.0, 3.0, 4.0, rgb(96, 232, 216));
                c.ellipse(38.0, 26.0, 3.0, 4.0, rgb(96, 232, 216));
                c.rect(26, 24, 1, 5, BLACK);
                c.rect(38, 24, 1, 5, BLACK);
                c.rect(30, 32, 5, 1, shade(body, -90));
                for (y, dx) in [(31, 1), (34, 0)] {
                    c.rect(12 + dx, y, 7, 1, shade(body, -60));
                    c.rect(46 - dx, y, 7, 1, shade(body, -60));
                }
            }
        }
        "Rivetail" => {
            // A curled steel armadillo with banded plates and rivets.
            let steel = rgb(152, 164, 184);
            c.ball(18.0, 54.0, 4.0, 4.0, shade(steel, -40));
            c.ball(44.0, 54.0, 4.0, 4.0, shade(steel, -40));
            c.poly(
                &[(50.0, 44.0), (62.0, 52.0), (60.0, 55.0), (48.0, 50.0)],
                shade(steel, -30),
            );
            c.ball(34.0, 40.0, 19.0, 15.0, steel);
            for x in [26, 34, 42] {
                c.rect(x, 27, 2, 26, shade(steel, -40));
                for y in [32, 40, 48] {
                    c.set(x - 2, y, WHITE);
                }
            }
            c.ball(14.0, 44.0, 8.0, 7.0, rgb(200, 176, 144));
            c.poly(
                &[(14.0, 37.0), (16.0, 30.0), (18.0, 38.0)],
                rgb(200, 176, 144),
            );
            if face {
                eye(&mut c, 11.0, 43.0, 2.5);
                c.set(7, 47, BLACK);
            }
        }
        "Glimmeye" => {
            // A floating crystal orb with one big eye and dangling ribbons.
            let orb = rgb(232, 120, 168);
            for (x, len) in [(22, 14), (30, 18), (38, 16), (44, 12)] {
                for y in 0..len {
                    let wobble = if (y / 3) % 2 == 0 { 0 } else { 1 };
                    c.rect(x + wobble, 44 + y, 2, 1, rgb(176, 136, 232));
                }
            }
            c.ball(32.0, 30.0, 18.0, 18.0, orb);
            c.ellipse(32.0, 30.0, 13.0, 13.0, shade(orb, 20));
            c.poly(
                &[(32.0, 4.0), (28.0, 12.0), (36.0, 12.0)],
                rgb(248, 232, 120),
            );
            if face {
                c.ellipse(32.0, 31.0, 9.0, 8.0, WHITE);
                c.ellipse(33.0, 31.0, 5.0, 5.0, rgb(96, 64, 168));
                c.ellipse(33.0, 31.0, 2.5, 2.5, BLACK);
                c.set(31, 28, WHITE);
            } else {
                c.ellipse(32.0, 30.0, 6.0, 6.0, shade(orb, -30));
            }
        }
        "Shiverling" => {
            // A round snow seal pup with flippers and a frosty tuft.
            let fur = rgb(224, 240, 248);
            let shadow = rgb(160, 200, 224);
            c.poly(
                &[(44.0, 46.0), (60.0, 42.0), (58.0, 54.0), (44.0, 54.0)],
                shadow,
            );
            c.ball(32.0, 44.0, 20.0, 13.0, fur);
            c.ball(16.0, 34.0, 12.0, 11.0, fur);
            c.ellipse(20.0, 56.0, 6.0, 2.5, shadow);
            c.ellipse(38.0, 56.0, 6.0, 2.5, shadow);
            for (x, y) in [(14.0, 24.0), (18.0, 22.0), (22.0, 25.0)] {
                c.ellipse(x, y, 3.0, 3.0, rgb(120, 200, 232));
            }
            if face {
                eye(&mut c, 11.0, 33.0, 3.0);
                eye(&mut c, 20.0, 33.0, 3.0);
                c.ellipse(15.0, 39.0, 2.0, 1.5, BLACK);
                c.ellipse(9.0, 38.0, 2.0, 1.2, rgb(240, 176, 192));
                c.ellipse(22.0, 38.0, 2.0, 1.2, rgb(240, 176, 192));
            }
        }
        "Wyrmlet" => {
            // A young dragon: horns, little wings, a spiked tail and a cream belly.
            let scale = rgb(96, 104, 216);
            let belly = rgb(240, 224, 160);
            c.poly(
                &[(40.0, 46.0), (60.0, 38.0), (62.0, 42.0), (44.0, 54.0)],
                scale,
            );
            c.poly(
                &[(56.0, 36.0), (62.0, 32.0), (60.0, 40.0)],
                rgb(232, 120, 72),
            );
            c.poly(
                &[(32.0, 38.0), (50.0, 14.0), (56.0, 26.0), (40.0, 42.0)],
                rgb(144, 96, 200),
            );
            c.ball(22.0, 56.0, 4.0, 4.0, shade(scale, -30));
            c.ball(38.0, 56.0, 4.0, 4.0, shade(scale, -30));
            c.ball(30.0, 44.0, 13.0, 13.0, scale);
            c.ellipse(28.0, 47.0, 7.0, 9.0, belly);
            c.ball(24.0, 24.0, 11.0, 10.0, scale);
            c.poly(&[(20.0, 16.0), (16.0, 4.0), (24.0, 14.0)], belly);
            c.poly(&[(30.0, 15.0), (32.0, 3.0), (34.0, 16.0)], belly);
            c.ball(14.0, 28.0, 6.0, 5.0, scale);
            if face {
                eye(&mut c, 20.0, 22.0, 3.0);
                c.set(10, 27, BLACK);
                c.rect(10, 31, 8, 1, shade(scale, -80));
            }
        }
        "Snatchet" => {
            // A sly masked ferret with a ringed, bushy tail.
            let fur = rgb(104, 88, 80);
            let pale = rgb(208, 192, 176);
            c.poly(
                &[(40.0, 46.0), (52.0, 26.0), (62.0, 30.0), (50.0, 52.0)],
                fur,
            );
            for (x0, y0) in [(48.0, 32.0), (52.0, 40.0)] {
                c.poly(
                    &[
                        (x0, y0),
                        (x0 + 10.0, y0 - 2.0),
                        (x0 + 8.0, y0 + 3.0),
                        (x0 - 2.0, y0 + 5.0),
                    ],
                    shade(fur, -40),
                );
            }
            c.ball(20.0, 56.0, 4.0, 3.0, shade(fur, -30));
            c.ball(42.0, 56.0, 4.0, 3.0, shade(fur, -30));
            c.ball(30.0, 46.0, 15.0, 10.0, fur);
            c.ball(16.0, 32.0, 11.0, 9.0, fur);
            c.poly(&[(10.0, 26.0), (8.0, 16.0), (16.0, 24.0)], fur);
            c.poly(&[(22.0, 25.0), (24.0, 15.0), (26.0, 25.0)], fur);
            c.ellipse(12.0, 37.0, 6.0, 4.0, pale);
            if face {
                c.rect(5, 29, 20, 5, rgb(40, 32, 40));
                c.ellipse(10.0, 31.0, 2.5, 2.5, rgb(248, 200, 72));
                c.ellipse(19.0, 31.0, 2.5, 2.5, rgb(248, 200, 72));
                c.set(10, 31, BLACK);
                c.set(19, 31, BLACK);
                c.set(7, 38, BLACK);
            }
        }
        "Fluffae" => {
            // A floating cotton puff with tiny butterfly wings and a star tip.
            let puff = rgb(248, 224, 240);
            c.poly(
                &[(30.0, 30.0), (6.0, 12.0), (10.0, 34.0)],
                rgb(200, 232, 248),
            );
            c.poly(
                &[(34.0, 30.0), (58.0, 12.0), (54.0, 34.0)],
                rgb(200, 232, 248),
            );
            for (x, y, r) in [
                (20.0, 38.0, 9.0),
                (44.0, 38.0, 9.0),
                (32.0, 28.0, 10.0),
                (24.0, 46.0, 8.0),
                (40.0, 46.0, 8.0),
            ] {
                c.ball(x, y, r, r, puff);
            }
            c.ball(32.0, 40.0, 12.0, 11.0, puff);
            c.rect(31, 10, 2, 9, rgb(152, 200, 120));
            c.poly(
                &[
                    (32.0, 3.0),
                    (34.0, 8.0),
                    (38.0, 8.0),
                    (34.0, 11.0),
                    (32.0, 15.0),
                    (30.0, 11.0),
                    (26.0, 8.0),
                    (30.0, 8.0),
                ],
                YELLOW,
            );
            if face {
                c.rect(25, 38, 4, 1, BLACK);
                c.rect(35, 38, 4, 1, BLACK);
                c.ellipse(22.0, 43.0, 2.5, 1.5, rgb(240, 152, 184));
                c.ellipse(42.0, 43.0, 2.5, 1.5, rgb(240, 152, 184));
                c.rect(31, 44, 2, 1, shade(puff, -120));
            }
        }
        "Infernewt" => {
            // Cindrake grown up: a long-bodied newt with a flame crest and a burning tail tip.
            let body = rgb(168, 56, 48);
            let belly = rgb(240, 176, 120);
            let flame = rgb(248, 152, 48);
            c.poly(
                &[(46.0, 34.0), (62.0, 22.0), (60.0, 30.0), (50.0, 44.0)],
                shade(body, -20),
            );
            c.ellipse(60.0, 20.0, 4.0, 6.0, flame);
            c.ellipse(60.0, 21.0, 2.0, 3.5, YELLOW);
            c.ball(16.0, 54.0, 5.0, 6.0, shade(body, -30));
            c.ball(44.0, 54.0, 5.0, 6.0, shade(body, -30));
            c.ball(32.0, 40.0, 20.0, 13.0, body);
            c.ellipse(30.0, 48.0, 15.0, 4.5, belly);
            c.ball(24.0, 56.0, 5.0, 6.0, body);
            c.ball(50.0, 56.0, 5.0, 5.0, body);
            c.ball(12.0, 30.0, 12.0, 10.0, body);
            // The crest: a row of flames from the head down the back.
            for (x, y, h) in [
                (10.0, 20.0, 9.0),
                (18.0, 21.0, 8.0),
                (27.0, 27.0, 8.0),
                (36.0, 27.0, 7.0),
                (45.0, 30.0, 5.0),
            ] {
                c.poly(&[(x - 4.0, y + 3.0), (x, y - h), (x + 4.0, y + 3.0)], flame);
                c.poly(
                    &[(x - 2.0, y + 3.0), (x, y - h * 0.5), (x + 2.0, y + 3.0)],
                    YELLOW,
                );
            }
            if face {
                eye(&mut c, 8.0, 28.0, 3.0);
                c.rect(1, 36, 9, 1, shade(body, -80));
            }
        }
        "Tidalisk" => {
            // Puddlit grown up: a coiled water serpent with a fin crest and a droplet tail.
            let body = rgb(64, 128, 216);
            let belly = rgb(184, 224, 248);
            let fin = rgb(152, 208, 248);
            c.ball(36.0, 50.0, 22.0, 10.0, shade(body, -10));
            c.ellipse(36.0, 54.0, 16.0, 3.0, belly);
            c.poly(&[(54.0, 44.0), (62.0, 30.0), (58.0, 48.0)], fin);
            c.ball(26.0, 34.0, 10.0, 14.0, body);
            c.ellipse(22.0, 38.0, 4.0, 9.0, belly);
            c.ball(20.0, 18.0, 12.0, 10.0, body);
            c.poly(
                &[
                    (22.0, 8.0),
                    (36.0, 2.0),
                    (32.0, 12.0),
                    (40.0, 14.0),
                    (28.0, 20.0),
                ],
                fin,
            );
            c.poly(&[(34.0, 26.0), (42.0, 24.0), (36.0, 36.0)], fin);
            if face {
                eye(&mut c, 14.0, 17.0, 3.5);
                eye(&mut c, 24.0, 17.0, 3.0);
                c.rect(10, 24, 7, 1, shade(body, -80));
            }
        }
        "Bouldrum" => {
            // Pebblit grown up: a hulking boulder with rocky fists and crystal growths.
            let rock = rgb(136, 128, 120);
            let crystal = rgb(200, 168, 96);
            c.ball(20.0, 58.0, 7.0, 5.0, shade(rock, -30));
            c.ball(44.0, 58.0, 7.0, 5.0, shade(rock, -30));
            c.ball(32.0, 36.0, 22.0, 21.0, rock);
            c.ball(8.0, 44.0, 8.0, 9.0, shade(rock, 10));
            c.ball(56.0, 44.0, 8.0, 9.0, shade(rock, 10));
            for (x, y, h) in [(22.0, 18.0, 10.0), (32.0, 15.0, 13.0), (42.0, 18.0, 9.0)] {
                c.poly(
                    &[(x - 4.0, y + 2.0), (x, y - h), (x + 4.0, y + 2.0)],
                    crystal,
                );
                c.poly(
                    &[(x, y + 2.0), (x, y - h), (x + 4.0, y + 2.0)],
                    shade(crystal, -40),
                );
            }
            c.poly(
                &[(44.0, 34.0), (50.0, 44.0), (48.0, 45.0), (42.0, 35.0)],
                shade(rock, -50),
            );
            c.poly(
                &[(18.0, 46.0), (26.0, 52.0), (25.0, 53.0), (17.0, 47.0)],
                shade(rock, -50),
            );
            if face {
                eye(&mut c, 25.0, 34.0, 3.0);
                eye(&mut c, 37.0, 34.0, 3.0);
                c.rect(20, 28, 8, 2, BLACK);
                c.rect(34, 28, 8, 2, BLACK);
                c.rect(27, 42, 8, 1, BLACK);
            }
        }
        "Hootstorm" => {
            // Hootlet grown up: a tall owl with wings half spread and a swept crest.
            let body = rgb(136, 96, 64);
            let wing = shade(body, -30);
            let face_c = rgb(240, 216, 176);
            c.poly(&[(20.0, 12.0), (14.0, 0.0), (28.0, 10.0)], wing);
            c.poly(&[(44.0, 12.0), (50.0, 0.0), (36.0, 10.0)], wing);
            c.poly(
                &[
                    (18.0, 26.0),
                    (0.0, 34.0),
                    (6.0, 40.0),
                    (2.0, 48.0),
                    (18.0, 50.0),
                ],
                wing,
            );
            c.poly(
                &[
                    (46.0, 26.0),
                    (64.0, 34.0),
                    (58.0, 40.0),
                    (62.0, 48.0),
                    (46.0, 50.0),
                ],
                wing,
            );
            c.ball(32.0, 34.0, 18.0, 22.0, body);
            c.ellipse(32.0, 44.0, 10.0, 9.0, face_c);
            for y in [40, 44, 48] {
                c.rect(28, y, 2, 1, shade(body, -10));
                c.rect(34, y + 1, 2, 1, shade(body, -10));
            }
            if face {
                c.ellipse(32.0, 24.0, 14.0, 10.0, face_c);
                eye(&mut c, 26.0, 23.0, 4.0);
                eye(&mut c, 38.0, 23.0, 4.0);
                c.rect(20, 17, 9, 1, BLACK);
                c.rect(35, 17, 9, 1, BLACK);
                c.poly(
                    &[(30.0, 28.0), (34.0, 28.0), (32.0, 33.0)],
                    rgb(232, 152, 48),
                );
            }
            c.ball(26.0, 58.0, 3.0, 2.0, rgb(232, 152, 48));
            c.ball(38.0, 58.0, 3.0, 2.0, rgb(232, 152, 48));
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

/// The player on the player card: the overworld sprite facing down, four times the size.
fn portrait(root: &Path) {
    let sprite = player_frame(Dir::Down, false);
    let mut c = Canvas::new(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            c.set(x, y, sprite.get(x / 4, y / 4));
        }
    }
    c.save(&root.join("assets/portrait.png"));
}

/// The background art shares one 256-colour palette, of which the game keeps the top three
/// banks for text (see game/src/gfx.rs), so the three images may use 208 colours between them.
fn check_background_colours(root: &Path) {
    let mut all = std::collections::HashSet::new();
    for name in ["tileset", "ui", "battle_bg"] {
        let img = image::open(root.join(format!("assets/{name}.png")))
            .unwrap()
            .to_rgba8();
        all.extend(img.pixels().filter(|p| p.0[3] == 255).map(|p| p.0));
    }
    println!("background art: {} colours (at most 208)", all.len());
    assert!(all.len() < 208, "too many background colours");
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
    check_background_colours(&root);
    characters(&root);
    monsters(&root);
    portrait(&root);
}

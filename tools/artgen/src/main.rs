//! Draws the template's placeholder art.
//!
//!     cargo run --release -p artgen -- <repo root>
//!
//! Writes:
//!   assets/tileset.png              16x16 metatiles stacked vertically, in tileset.json order
//!   assets/ui.png                   8x8 UI tiles (text box frame, cursor, HP bar pieces)
//!   assets/battle_bg.png            240x160 battle backdrop
//!   assets/battle_bg_mountain.png   240x160 battle backdrop for mountain maps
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

mod backdrops;
mod scifi;
mod town;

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

const GRASS_LIGHT: C = rgb(152, 216, 112);
const LEAF_EDGE: C = rgb(32, 84, 52);
const PATH_LIGHT: C = rgb(236, 216, 168);
const WATER_DEEP: C = rgb(56, 112, 192);
const WALL_LIGHT: C = rgb(252, 244, 220);
const WINDOW_LIGHT: C = rgb(200, 232, 248);
const STONE: C = rgb(168, 160, 152);
const ROCK_LIGHT: C = rgb(204, 204, 212);
const GRAVEL_LIGHT: C = rgb(224, 212, 188);
/// One set of wood colours for trunks, doors, window frames, fences and signs.
const WOOD_DARK: C = rgb(88, 56, 36);
// Biomes: snow and ice, red rock, and marsh. Everything else reuses the colours above.
const SNOW: C = rgb(224, 232, 244);
const SNOW_SHADE: C = rgb(184, 200, 228);
const RED_ROCK: C = rgb(200, 108, 72);
const RED_ROCK_DARK: C = rgb(144, 68, 52);
const RED_ROCK_LIGHT: C = rgb(232, 156, 108);
const MUD: C = rgb(116, 108, 76);
const MUD_DARK: C = rgb(84, 76, 56);
const BOG: C = rgb(68, 100, 88);
const BOG_LIGHT: C = rgb(104, 140, 120);
const WOOD_MID: C = rgb(152, 108, 72);
const WOOD_LIGHT: C = rgb(192, 148, 104);

/// A tuft of three grass blades with its base at `(x, y)`: the middle blade `h` tall, the
/// outer ones shorter and leaning out, lit on top.
fn tuft(c: &mut Canvas, x: i32, y: i32, h: i32, dark: C, light: C) {
    for k in 0..h {
        c.set(x, y - k, if k == h - 1 { light } else { dark });
    }
    for k in 0..h - 1 {
        c.set(x - 1 - k / 2, y - k, if k == h - 2 { light } else { dark });
        c.set(x + 1 + k / 2, y - k, if k == h - 2 { light } else { dark });
    }
}

fn grass_base(c: &mut Canvas, oy: i32, seed: u32) {
    c.rect(0, oy, 16, 16, GRASS);
    // Speckles of darker and lighter grass, then a few small tufts.
    for y in 0..16 {
        for x in 0..16 {
            match hash(x, y, seed) % 29 {
                0 | 1 => c.set(x, oy + y, GRASS_DARK),
                2 => c.set(x, oy + y, GRASS_LIGHT),
                _ => {}
            }
        }
    }
    for (x, y) in [(3, 5), (11, 3), (7, 11), (13, 13)] {
        tuft(c, x, oy + y, 3, GRASS_DARK, GRASS_LIGHT);
    }
}

fn gravel_base(c: &mut Canvas, oy: i32, seed: u32) {
    c.rect(0, oy, 16, 16, GRAVEL);
    for y in 0..16 {
        for x in 0..16 {
            match hash(x, y, seed) % 23 {
                0 => c.set(x, oy + y, GRAVEL_DARK),
                1 => c.set(x, oy + y, GRAVEL_LIGHT),
                _ => {}
            }
        }
    }
    // Small stones: lit on top, shadowed underneath.
    for (x, y) in [(2, 3), (9, 1), (13, 7), (5, 9), (10, 13), (1, 14)] {
        c.rect(x, oy + y, 2, 1, GRAVEL_LIGHT);
        c.rect(x, oy + y + 1, 2, 1, GRAVEL_DARK);
    }
}

/// Roof tiles as rows of rounded shingles like fish scales, each row offset by half a
/// shingle, lit along the top of each and with a dark rounded lower edge. A dark ridge runs
/// along the top.
fn roof(c: &mut Canvas, oy: i32, colour: C, dark: C) {
    let light = shade(colour, 36);
    c.rect(0, oy, 16, 16, colour);
    // One shingle, 4 wide and 4 tall: L lit, D its rounded edge, '.' the plain colour.
    const SCALE: [&str; 4] = [".LL.", "....", "D..D", ".DD."];
    for y in 0..16 {
        for x in 0..16 {
            let off = if (y / 4) % 2 == 0 { 0 } else { 2 };
            let ch = SCALE[(y % 4) as usize].as_bytes()[((x + off) % 4) as usize];
            match ch {
                b'L' => c.set(x, oy + y, light),
                b'D' => c.set(x, oy + y, dark),
                _ => {}
            }
        }
    }
    c.rect(0, oy, 16, 1, dark);
}

/// Craggy rock for cliffs and mountains: two overlapping rows of jagged peaks, the lower in
/// front, each lit on the faces that rise to the right (towards a light at the top-left) and
/// shaded on those that fall away, with dark crevices between them. Each row's ends meet at
/// the same height, so tiles side by side join without a seam.
fn crag(c: &mut Canvas, oy: i32) {
    crag_in(
        c,
        oy,
        [
            rgb(80, 64, 56),
            CLIFF_DARK,
            shade(CLIFF, -22),
            CLIFF,
            CLIFF_LIGHT,
        ],
    );
}

/// `crag` in other colours: darkest (crevices), dark, shadow, mid, light.
fn crag_in(c: &mut Canvas, oy: i32, [darkest, dark, shadow, mid, light]: [C; 5]) {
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
    c.rect(0, oy, 16, 16, dark);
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
                    if rising { light } else { mid }
                } else if rising {
                    if y - top(x) < 4 { light } else { mid }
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
        c.set(x + 1, oy + y, light);
    }
}

/// A plain ground: one colour speckled with a darker and a lighter one.
fn speckle(c: &mut Canvas, oy: i32, seed: u32, base: C, dark: C, light: C, every: u32) {
    c.rect(0, oy, 16, 16, base);
    for y in 0..16 {
        for x in 0..16 {
            match hash(x, y, seed) % every {
                0 => c.set(x, oy + y, dark),
                1 => c.set(x, oy + y, light),
                _ => {}
            }
        }
    }
}

fn snow_base(c: &mut Canvas, oy: i32, seed: u32) {
    speckle(c, oy, seed, SNOW, SNOW_SHADE, WHITE, 23);
    // Soft drifts: a shaded lower edge under a bright top.
    for (x, y, w) in [(2, 4, 4), (10, 2, 3), (7, 10, 5), (1, 13, 3), (12, 12, 3)] {
        c.rect(x, oy + y, w, 1, WHITE);
        c.rect(x + 1, oy + y + 1, w, 1, SNOW_SHADE);
    }
}

fn red_base(c: &mut Canvas, oy: i32, seed: u32) {
    speckle(c, oy, seed, RED_ROCK_LIGHT, RED_ROCK, PATH_LIGHT, 19);
    for (x, y) in [(3, 3), (11, 5), (6, 11), (13, 13), (1, 8)] {
        c.rect(x, oy + y, 2, 1, PATH_LIGHT);
        c.rect(x, oy + y + 1, 2, 1, RED_ROCK);
    }
}

fn mud_base(c: &mut Canvas, oy: i32, seed: u32) {
    speckle(c, oy, seed, MUD, MUD_DARK, GRAVEL_DARK, 17);
    // Puddles.
    for (x, y) in [(3.0, 4.0), (11.5, 11.0)] {
        c.ellipse(x, oy as f32 + y, 2.2, 1.0, BOG);
        c.set(x as i32 - 1, oy + y as i32, BOG_LIGHT);
    }
}

fn sand_base(c: &mut Canvas, oy: i32, seed: u32) {
    c.rect(0, oy, 16, 16, SAND);
    // Wind ripples, repeating every 16 pixels, and grains.
    for y in 0..16 {
        for x in 0..16 {
            let t = (x as f32 / 16.0 * std::f32::consts::TAU).sin();
            let band = (y as f32 + t * 2.0).rem_euclid(5.0);
            if band < 1.0 {
                c.set(x, oy + y, PATH);
            } else if hash(x, y, seed) % 17 == 0 {
                c.set(x, oy + y, PATH_DARK);
            }
        }
    }
}

/// Two rows of tall blades over a ground, like tall grass.
fn tall_tufts(c: &mut Canvas, oy: i32, back: C, front: C, tip: C, h: i32) {
    for (row, base) in [(0, 8), (1, 15)] {
        for k in 0..4 {
            let x = k * 4 + if row == 0 { 1 } else { 3 };
            tuft(
                c,
                x % 16,
                oy + base,
                h,
                if row == 0 { back } else { front },
                tip,
            );
        }
    }
}

/// A rounded boulder with a lit top-left, a shadowed bottom-right, a crack, and its shadow on
/// the ground.
fn stone(c: &mut Canvas, oy: i32, ground_shadow: C, dark: C, mid: C, light: C) {
    c.ellipse(8.5, oy as f32 + 13.0, 7.0, 2.5, ground_shadow);
    c.ellipse(8.0, oy as f32 + 9.0, 7.0, 6.0, dark);
    c.ellipse(7.3, oy as f32 + 8.2, 6.0, 5.0, mid);
    c.ellipse(5.8, oy as f32 + 6.5, 3.2, 2.2, light);
    c.set(4, oy + 5, WHITE);
    // A crack down the face.
    for (x, y) in [(9, 6), (9, 7), (10, 8), (10, 9), (11, 10)] {
        c.set(x, oy + y, dark);
    }
}

/// A wooden sign: two posts and a board with a frame and lines of writing.
fn sign(c: &mut Canvas, oy: i32, ground_shadow: C) {
    let (wood, wood_dark, wood_light) = (WOOD_MID, WOOD_DARK, WOOD_LIGHT);
    c.ellipse(8.0, oy as f32 + 14.5, 6.0, 1.5, ground_shadow);
    for x in [4, 11] {
        c.rect(x, oy + 9, 1, 6, wood_dark);
    }
    c.rect(1, oy + 2, 14, 9, wood_dark);
    c.rect(2, oy + 3, 12, 7, wood);
    c.rect(2, oy + 3, 12, 1, wood_light);
    for (x, y, w) in [(4, 5, 8), (4, 7, 6)] {
        c.rect(x, oy + y, w, 1, TRUNK);
    }
}

fn draw_metatile(c: &mut Canvas, oy: i32, name: &str) {
    let seed = name_seed(name);
    match name {
        "grass_ground" => grass_base(c, oy, seed),
        "tall_grass" => {
            // Two rows of tall blades, the back row darker, over a deep base.
            c.rect(0, oy, 16, 16, DEEP_GREEN);
            for (row, base, dark) in [(0, 8, GRASS_DARK), (1, 15, GRASS)] {
                for k in 0..4 {
                    let x = k * 4 + if row == 0 { 1 } else { 3 };
                    tuft(c, x % 16, oy + base, 7, dark, GRASS_LIGHT);
                    // The far side of each tuft in shadow.
                    c.set((x + 1) % 16, oy + base, DEEP_GREEN);
                }
            }
            c.rect(0, oy + 15, 16, 1, LEAF_EDGE);
        }
        "path" => {
            c.rect(0, oy, 16, 16, PATH);
            for y in 0..16 {
                for x in 0..16 {
                    match hash(x, y, seed) % 19 {
                        0 => c.set(x, oy + y, PATH_DARK),
                        1 => c.set(x, oy + y, PATH_LIGHT),
                        _ => {}
                    }
                }
            }
            // Pebbles.
            for (x, y) in [(3, 2), (11, 6), (6, 12), (13, 13)] {
                c.rect(x, oy + y, 2, 1, PATH_LIGHT);
                c.rect(x, oy + y + 1, 2, 1, PATH_DARK);
            }
        }
        "flowers" => {
            grass_base(c, oy, seed);
            for (fx, fy, col) in [(4, 3, RED), (12, 5, YELLOW), (7, 11, WHITE), (13, 13, RED)] {
                // Leaves, then four petals around a centre.
                c.set(fx - 1, oy + fy + 2, GRASS_DARK);
                c.set(fx + 1, oy + fy + 2, GRASS_DARK);
                c.set(fx, oy + fy + 2, DEEP_GREEN);
                c.set(fx, oy + fy - 1, col);
                c.set(fx - 1, oy + fy, col);
                c.set(fx + 1, oy + fy, col);
                c.set(fx, oy + fy + 1, shade(col, -40));
                c.set(fx, oy + fy, if col == YELLOW { WHITE } else { YELLOW });
            }
        }
        "tree" => {
            grass_base(c, oy, seed);
            // Shadow on the grass, a trunk with bark, then a canopy of leafy clumps lit from
            // the top-left.
            c.ellipse(8.5, oy as f32 + 14.0, 6.5, 2.0, GRASS_DARK);
            c.rect(6, oy + 10, 4, 6, TRUNK);
            c.rect(6, oy + 10, 1, 6, WOOD_MID);
            c.rect(9, oy + 10, 1, 6, WOOD_DARK);
            c.set(7, oy + 13, WOOD_DARK);
            c.ellipse(8.0, oy as f32 + 6.5, 7.8, 6.8, LEAF_EDGE);
            c.ellipse(8.0, oy as f32 + 6.5, 7.0, 6.0, DEEP_GREEN);
            for (x, y, r) in [
                (5.0, 6.0, 3.6),
                (10.5, 5.0, 3.4),
                (8.0, 9.0, 3.5),
                (7.5, 3.5, 3.0),
            ] {
                c.ellipse(x, oy as f32 + y, r, r * 0.85, GRASS_DARK);
                c.ellipse(x - 0.8, oy as f32 + y - 0.8, r * 0.6, r * 0.5, GRASS);
            }
            for (x, y) in [(4, 4), (6, 2), (9, 3), (3, 6)] {
                c.set(x, oy + y, GRASS_LIGHT);
            }
        }
        "water" => {
            c.rect(0, oy, 16, 16, WATER);
            // Gentle swells that repeat every 16 pixels, with light crests and a sparkle.
            for y in 0..16 {
                for x in 0..16 {
                    let t = (x as f32 / 16.0 * std::f32::consts::TAU).sin();
                    let band = (y as f32 + t * 1.5).rem_euclid(8.0);
                    if band < 1.0 {
                        c.set(x, oy + y, WATER_DEEP);
                    } else if (6.5..7.5).contains(&band) && hash(x / 3, y, seed) % 3 != 0 {
                        c.set(x, oy + y, WATER_LIGHT);
                    }
                }
            }
            c.set(4, oy + 4, WHITE);
            c.set(12, oy + 12, WHITE);
        }
        "wall" => {
            // Wooden siding, a window with a frame, shine and sill, and a stone footing.
            c.rect(0, oy, 16, 16, WALL);
            for y in [0, 4, 8, 12] {
                c.rect(0, oy + y, 16, 1, WALL_LIGHT);
                c.rect(0, oy + y + 3, 16, 1, WALL_DARK);
            }
            c.rect(0, oy + 14, 16, 2, STONE);
            c.rect(0, oy + 14, 16, 1, ROCK_LIGHT);
            c.rect(3, oy + 3, 10, 9, TRUNK);
            c.rect(4, oy + 4, 8, 7, WINDOW);
            c.rect(4, oy + 4, 8, 1, WATER_DEEP);
            c.rect(7, oy + 4, 2, 7, TRUNK);
            c.rect(4, oy + 7, 8, 1, TRUNK);
            c.set(5, oy + 5, WINDOW_LIGHT);
            c.set(10, oy + 8, WINDOW_LIGHT);
            c.set(11, oy + 5, WINDOW_LIGHT);
            c.rect(2, oy + 12, 12, 1, WOOD_MID);
        }
        "roof" => roof(c, oy, ROOF, ROOF_DARK),
        // The shop's roof is blue.
        "shop_roof" => roof(c, oy, rgb(72, 128, 216), rgb(40, 80, 160)),
        // Gyms' roofs are orange.
        "gym_roof" => roof(c, oy, rgb(236, 132, 40), rgb(176, 76, 24)),
        // The League hall's roof is gold.
        "gold_roof" => roof(c, oy, rgb(232, 188, 48), rgb(164, 116, 24)),
        "door" => {
            c.rect(0, oy, 16, 16, WALL);
            for y in [0, 4, 8, 12] {
                c.rect(0, oy + y, 16, 1, WALL_LIGHT);
                c.rect(0, oy + y + 3, 16, 1, WALL_DARK);
            }
            // Frame, door with two panels and a knob, and a stone step.
            c.rect(2, oy + 1, 12, 14, WOOD_DARK);
            c.rect(3, oy + 2, 10, 13, WOOD_MID);
            c.rect(3, oy + 2, 10, 1, WOOD_LIGHT);
            for y in [4, 9] {
                c.rect(5, oy + y, 6, 4, TRUNK);
                c.rect(5, oy + y, 6, 1, WOOD_DARK);
            }
            c.set(11, oy + 9, YELLOW);
            c.rect(1, oy + 15, 14, 1, STONE);
        }
        "fence" => {
            grass_base(c, oy, seed);
            let (wood, light, dark) = (WOOD_MID, WOOD_LIGHT, TRUNK);
            c.rect(0, oy + 13, 16, 1, GRASS_DARK);
            for y in [5, 10] {
                c.rect(0, oy + y, 16, 2, wood);
                c.rect(0, oy + y, 16, 1, light);
                c.rect(0, oy + y + 2, 16, 1, GRASS_DARK);
            }
            for x in [2, 12] {
                c.rect(x, oy + 2, 3, 12, wood);
                c.rect(x, oy + 2, 1, 12, light);
                c.rect(x + 2, oy + 2, 1, 12, dark);
                c.set(x + 1, oy + 1, wood);
            }
        }
        "sand" => sand_base(c, oy, seed),
        "sign" => {
            grass_base(c, oy, seed);
            sign(c, oy, GRASS_DARK);
        }
        // A trophy on a stone plinth, on the path floor of the League's trophy room. Its name
        // ends in "sign" so it can be read like one.
        "trophy_sign" => {
            draw_metatile(c, oy, "path");
            let gold = rgb(232, 188, 48);
            let gold_dark = rgb(164, 116, 24);
            c.rect(3, oy + 11, 10, 5, STONE);
            c.rect(3, oy + 11, 10, 1, ROCK_LIGHT);
            c.rect(3, oy + 15, 10, 1, ROCK_DARK);
            c.rect(12, oy + 12, 1, 3, ROCK_DARK);
            c.rect(5, oy + 10, 6, 1, gold_dark);
            c.rect(7, oy + 8, 2, 2, gold_dark);
            c.ellipse(8.0, oy as f32 + 4.0, 4.5, 4.5, gold_dark);
            c.ellipse(7.5, oy as f32 + 3.5, 3.5, 3.8, gold);
            c.rect(4, oy + 1, 8, 1, YELLOW);
            c.rect(2, oy + 3, 2, 1, gold_dark);
            c.rect(2, oy + 3, 1, 3, gold_dark);
            c.rect(12, oy + 3, 2, 1, gold_dark);
            c.rect(13, oy + 3, 1, 3, gold_dark);
            c.set(6, oy + 3, WHITE);
            c.set(6, oy + 4, YELLOW);
        }
        "gravel_sign" => {
            gravel_base(c, oy, seed);
            sign(c, oy, GRAVEL_DARK);
        }
        "rock" => {
            grass_base(c, oy, seed);
            stone(c, oy, GRASS_DARK, ROCK_DARK, ROCK, ROCK_LIGHT);
        }
        "gravel" => gravel_base(c, oy, seed),
        "rocky_grass" => {
            // Tufts of tall, dry grass on gravel.
            gravel_base(c, oy, seed);
            let (blade, dark, tip) = (rgb(136, 168, 80), rgb(88, 120, 56), rgb(184, 200, 112));
            for (row, base) in [(0, 8), (1, 15)] {
                for k in 0..4 {
                    let x = k * 4 + if row == 0 { 1 } else { 3 };
                    tuft(
                        c,
                        x % 16,
                        oy + base,
                        6,
                        if row == 0 { dark } else { blade },
                        tip,
                    );
                }
            }
        }
        "cliff" => crag(c, oy),
        "open_door" => {
            // A doorway standing open onto a dim hall, with light on the floor and a mat.
            c.rect(0, oy, 16, 16, WALL);
            for y in [0, 4, 8, 12] {
                c.rect(0, oy + y, 16, 1, WALL_LIGHT);
                c.rect(0, oy + y + 3, 16, 1, WALL_DARK);
            }
            c.rect(2, oy + 1, 12, 15, WOOD_DARK);
            c.rect(3, oy + 2, 10, 14, rgb(40, 36, 48));
            c.rect(3, oy + 2, 10, 4, BLACK);
            c.rect(3, oy + 13, 10, 3, ROOF_DARK);
            c.rect(3, oy + 14, 10, 1, ROOF);
        }
        "boulder" => {
            gravel_base(c, oy, seed);
            stone(c, oy, GRAVEL_DARK, CLIFF_DARK, CLIFF, CLIFF_LIGHT);
        }
        "pc" => {
            // A PC terminal on a stone slab (it stands on any ground): a grey cabinet with a
            // glowing screen and a keyboard ledge.
            c.rect(0, oy, 16, 16, STONE);
            c.rect(0, oy, 16, 1, ROCK_LIGHT);
            c.rect(0, oy + 15, 16, 1, ROCK_DARK);
            c.rect(0, oy, 1, 16, ROCK_LIGHT);
            c.rect(15, oy, 1, 16, ROCK_DARK);
            let (case, case_dark) = (ROCK_LIGHT, ROCK_DARK);
            c.ellipse(8.5, oy as f32 + 14.5, 7.0, 1.5, ROCK_DARK);
            c.rect(2, oy + 1, 12, 14, case_dark);
            c.rect(3, oy + 2, 10, 11, case);
            c.rect(3, oy + 2, 10, 1, WHITE);
            c.rect(4, oy + 3, 8, 6, BLACK);
            c.rect(5, oy + 4, 6, 4, WINDOW);
            c.rect(5, oy + 4, 6, 1, WINDOW_LIGHT);
            c.rect(6, oy + 6, 3, 1, BLACK);
            c.rect(3, oy + 10, 10, 2, case_dark);
            for x in [4, 6, 8, 10] {
                c.set(x, oy + 10, case);
            }
            c.set(4, oy + 13, GRASS_LIGHT);
            c.set(6, oy + 13, RED);
        }
        "snow" => snow_base(c, oy, seed),
        "snow_grass" => {
            // Frosted tall grass poking through the snow.
            snow_base(c, oy, seed);
            tall_tufts(c, oy, DEEP_GREEN, GRASS_DARK, WHITE, 7);
        }
        "ice" => {
            // Smooth ice: pale blue with long diagonal glints and a crack.
            c.rect(0, oy, 16, 16, WATER_LIGHT);
            for k in 0..16 {
                c.set(k, oy + (k + 5) % 16, WINDOW_LIGHT);
                c.set((k + 9) % 16, oy + k, WINDOW_LIGHT);
            }
            for (x, y) in [(3, 11), (4, 12), (5, 12), (6, 13), (12, 3), (13, 4)] {
                c.set(x, oy + y, WINDOW);
            }
            c.set(11, oy + 8, WHITE);
            c.set(2, oy + 4, WHITE);
        }
        "snow_tree" => {
            // A pine, three tiers of needles with snow on each.
            snow_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 6.0, 1.5, SNOW_SHADE);
            c.rect(7, oy + 12, 2, 4, TRUNK);
            for (top, half, bottom) in [(0, 3, 5), (3, 5, 9), (6, 7, 13)] {
                let pts = [
                    (8.0, (oy + top) as f32),
                    (8.0 + half as f32 + 0.5, (oy + bottom) as f32),
                    (7.5 - half as f32, (oy + bottom) as f32),
                ];
                c.poly(&pts, LEAF_EDGE);
                let inner = [
                    (8.0, (oy + top + 1) as f32),
                    (8.0 + half as f32 - 0.5, (oy + bottom - 1) as f32),
                    (8.5 - half as f32, (oy + bottom - 1) as f32),
                ];
                c.poly(&inner, DEEP_GREEN);
                c.rect(8 - half + 1, oy + bottom - 1, half, 1, WHITE);
                c.rect(8 - half + 1, oy + bottom, half - 1, 1, SNOW_SHADE);
            }
            c.set(8, oy, WHITE);
        }
        "snow_cliff" => crag_in(c, oy, [rgb(72, 76, 100), ROCK_DARK, ROCK, SNOW_SHADE, SNOW]),
        "snow_sign" => {
            snow_base(c, oy, seed);
            sign(c, oy, SNOW_SHADE);
        }
        "dry_grass" => {
            // Dry desert scrub on sand.
            sand_base(c, oy, seed);
            tall_tufts(c, oy, WOOD_MID, WOOD_LIGHT, PATH_LIGHT, 6);
        }
        "cactus" => {
            sand_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 5.0, 1.3, PATH_DARK);
            // A trunk and two arms, ribbed, lit on the left.
            for (x, y, w, h) in [
                (6, 2, 4, 13),
                (2, 6, 3, 5),
                (11, 4, 3, 5),
                (4, 9, 2, 2),
                (10, 7, 2, 2),
            ] {
                c.rect(x, oy + y, w, h, GRASS_DARK);
                c.rect(x, oy + y, 1, h, GRASS);
                c.rect(x + w - 1, oy + y, 1, h, DEEP_GREEN);
            }
            for (x, y) in [(7, 1), (8, 1), (3, 5), (12, 3)] {
                c.set(x, oy + y, GRASS_DARK);
            }
            for (x, y) in [(8, 4), (7, 8), (8, 12), (3, 8), (12, 6)] {
                c.set(x, oy + y, GRASS_LIGHT);
            }
            c.set(8, oy + 1, RED);
        }
        "sand_sign" => {
            sand_base(c, oy, seed);
            sign(c, oy, PATH_DARK);
        }
        "palm" => {
            sand_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 6.0, 1.3, PATH_DARK);
            // A curved, ringed trunk, fronds fanning out from the top, and coconuts.
            for y in 3..15 {
                let x = 7 + (15 - y) / 5;
                c.rect(
                    x,
                    oy + y,
                    2,
                    1,
                    if y % 2 == 0 { WOOD_MID } else { WOOD_LIGHT },
                );
                c.set(x + 2, oy + y, WOOD_DARK);
            }
            for (dx, dy) in [
                (-7.0f32, 2.0f32),
                (7.0, 2.5),
                (-5.0, -3.0),
                (5.0, -3.5),
                (0.0, -4.5),
                (-7.5, 5.5),
                (7.5, 6.0),
            ] {
                let (x0, y0) = (9.0f32, 3.0f32);
                for k in 0..=8 {
                    let t = k as f32 / 8.0;
                    let x = x0 + dx * t;
                    let y = y0 + dy * t + 2.5 * t * t;
                    c.set(
                        x.round() as i32,
                        oy + y.round() as i32,
                        if k < 3 { GRASS_DARK } else { GRASS },
                    );
                    c.set(x.round() as i32, oy + y.round() as i32 + 1, DEEP_GREEN);
                }
            }
            c.set(9, oy + 2, GRASS_LIGHT);
            for (x, y) in [(8, 4), (10, 4)] {
                c.set(x, oy + y, WOOD_DARK);
            }
        }
        "shallows" => {
            // Clear shallow water over sand, with foam lines.
            c.rect(0, oy, 16, 16, WATER_LIGHT);
            for y in 0..16 {
                for x in 0..16 {
                    let t = (x as f32 / 16.0 * std::f32::consts::TAU).sin();
                    let band = (y as f32 + t * 1.5).rem_euclid(8.0);
                    if band < 1.0 {
                        c.set(x, oy + y, WINDOW_LIGHT);
                    } else if (4.0..5.0).contains(&band) && hash(x / 2, y, seed) % 3 == 0 {
                        c.set(x, oy + y, WATER);
                    }
                }
            }
            c.set(5, oy + 9, WHITE);
            c.set(13, oy + 3, WHITE);
        }
        "red_ground" => red_base(c, oy, seed),
        "red_grass" => {
            // Sage brush on red earth.
            red_base(c, oy, seed);
            tall_tufts(
                c,
                oy,
                rgb(88, 120, 56),
                rgb(136, 168, 80),
                rgb(184, 200, 112),
                6,
            );
        }
        "red_cliff" => crag_in(
            c,
            oy,
            [
                rgb(96, 44, 40),
                RED_ROCK_DARK,
                shade(RED_ROCK, -22),
                RED_ROCK,
                RED_ROCK_LIGHT,
            ],
        ),
        "red_sign" => {
            red_base(c, oy, seed);
            sign(c, oy, RED_ROCK);
        }
        "mud" => mud_base(c, oy, seed),
        "reeds" => {
            // Reeds and cattails in the mud.
            mud_base(c, oy, seed);
            tall_tufts(c, oy, DEEP_GREEN, GRASS_DARK, GRASS, 8);
            for (x, y) in [(5, 1), (13, 8), (9, 3)] {
                c.rect(x, oy + y, 1, 3, WOOD_DARK);
                c.set(x, oy + y + 3, DEEP_GREEN);
            }
        }
        "bog" => {
            // Still, murky water with lily pads.
            c.rect(0, oy, 16, 16, BOG);
            for y in 0..16 {
                for x in 0..16 {
                    if hash(x / 3, y, seed) % 11 == 0 && y % 4 == 1 {
                        c.set(x, oy + y, BOG_LIGHT);
                    }
                }
            }
            for (x, y) in [(4.0, 4.0), (11.0, 11.0)] {
                c.ellipse(x, oy as f32 + y, 2.2, 1.5, GRASS_DARK);
                c.set(x as i32, oy + y as i32, BOG);
                c.set(x as i32 - 1, oy + y as i32 - 1, GRASS);
            }
        }
        "dead_tree" => {
            // A bare, crooked swamp tree.
            mud_base(c, oy, seed);
            c.ellipse(8.5, oy as f32 + 14.5, 6.0, 1.5, MUD_DARK);
            c.rect(6, oy + 6, 4, 9, WOOD_DARK);
            c.rect(7, oy + 6, 1, 9, WOOD_MID);
            for (x, y) in [
                (5, 5),
                (4, 4),
                (3, 3),
                (3, 2),
                (10, 5),
                (11, 4),
                (12, 3),
                (12, 2),
                (13, 1),
                (7, 5),
                (8, 4),
                (8, 3),
                (8, 2),
                (9, 1),
                (5, 2),
                (11, 1),
            ] {
                c.set(x, oy + y, WOOD_DARK);
            }
            // Hanging moss.
            for (x, y) in [(3, 4), (3, 5), (12, 4), (12, 5), (12, 6), (8, 5)] {
                c.set(x, oy + y, GRASS_DARK);
            }
        }
        "mud_sign" => {
            mud_base(c, oy, seed);
            sign(c, oy, MUD_DARK);
        }
        other if scifi::draw(c, oy, other) => {}
        other if town::draw(c, oy, other) => {}
        other => {
            eprintln!("artgen: no art for tile \"{other}\"");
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
/// The move category badges in ui.png after the summary's exp bar: physical (red-orange),
/// special (dark blue), then status (light green). `Ctx::category_badge` in the game reads
/// them in this order.
const CATEGORY_COLOURS: [C; 3] = [rgb(216, 84, 48), rgb(40, 64, 160), rgb(120, 192, 104)];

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
    // Then the move category badges (physical, special, status), six tiles each like a type's.
    let categories = big_exp + 18;
    let rows = (categories + 6 * CATEGORY_COLOURS.len() as i32 + 9) / 10;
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
    // three tiles in grey for a badge not yet won. 37 and 38 are the team orbs; 39 is transparent.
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
    // 70..=123: the battle HP bar, two tiles tall with no frame, over a dim track: for green, yellow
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
                    if !(3..=14).contains(&py) {
                        BOX
                    } else if x >= fill {
                        // The empty part of the bar: a dim track, so an empty bar still shows.
                        BAR_BG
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
    // top-left, top, top-right, bottom-left, bottom, bottom-right. The move category badges
    // after the exp bar are drawn the same way.
    let badges = type_colours(root)
        .into_iter()
        .enumerate()
        .map(|(t, colour)| (130 + 10 * t as i32, colour))
        .chain(
            CATEGORY_COLOURS
                .into_iter()
                .enumerate()
                .map(|(k, colour)| (categories + 6 * k as i32, colour)),
        )
        .collect::<Vec<_>>();
    for (base, colour) in badges {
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
        tile(&mut c, base, &|x, y| badge(x, y, true, false, true));
        tile(&mut c, base + 1, &|x, y| badge(x, y, false, false, true));
        tile(&mut c, base + 2, &|x, y| badge(x, y, false, true, true));
        tile(&mut c, base + 3, &|x, y| badge(x, y, true, false, false));
        tile(&mut c, base + 4, &|x, y| badge(x, y, false, false, false));
        tile(&mut c, base + 5, &|x, y| badge(x, y, false, true, false));
    }
    // 124..=127: region map town markers, a rounded square: visited (red), not yet visited
    // (grey), then the same two with a gold ring for the cursor.
    for (k, (fill, ring)) in [
        (RED, None),
        (ROCK, None),
        (YELLOW, Some(WHITE)),
        (WHITE, Some(YELLOW)),
    ]
    .into_iter()
    .enumerate()
    {
        tile(&mut c, 124 + k as i32, &|x, y| {
            let (dx, dy) = ((x as f32 - 3.5).abs(), (y as f32 - 3.5).abs());
            // Rounded square "radius" in a squarish norm.
            let r = (dx.powi(4) + dy.powi(4)).powf(0.25);
            let lit = ring.is_none() && x <= 3 && y <= 3 && x + y >= 3 && x + y <= 4;
            match ring {
                Some(edge) if r > 3.3 => edge,
                Some(_) if r > 2.5 => BOX,
                None if r > 3.3 => CLEAR,
                None if r > 2.5 => BOX,
                _ if lit => WHITE,
                _ => fill,
            }
        });
    }
    // 37, 38: the opposing trainer's team, a glowing orb per monster still standing (37)
    // and a dark one per monster fainted (38), on a strip of box colour; 128 and 129 are
    // the strip's rounded left and right ends.
    for (i, lit) in [(37, true), (38, false)] {
        tile(&mut c, i, &|x, y| {
            let (dx, dy) = (x as f32 - 3.5, y as f32 - 3.5);
            let d = (dx * dx + dy * dy).sqrt();
            if d > 3.0 {
                BOX
            } else if lit {
                if d < 1.2 && dx < 0.5 && dy < 0.5 {
                    WHITE
                } else if d > 2.2 {
                    rgb(40, 150, 200)
                } else {
                    rgb(110, 220, 255)
                }
            } else if d > 2.2 {
                rgb(84, 90, 108)
            } else {
                rgb(44, 48, 60)
            }
        });
    }
    for (i, left) in [(128, true), (129, false)] {
        tile(&mut c, i, &|x, y| {
            // Mirrored for the right end: the strip starts 2 px in, like a box's edge.
            let x = if left { x } else { 7 - x };
            let (cx, cy) = (5.0, if y < 4 { 3.0 } else { 4.0 });
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let round = x < 5 && (dx * dx + dy * dy).sqrt() > 3.0 && !(3..=4).contains(&y);
            if x < 2 || round { CLEAR } else { BOX }
        });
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
            // Noise repeats every 16 px so the ground is only a few distinct tiles (video
            // memory holds about 500 256-colour tiles in all).
            if hash((x % 16) / 2, (y % 16) / 2, 7).is_multiple_of(19) {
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

/// The battle backdrop for mountain maps: snowy peaks against the sky, a ridge of crags,
/// and rocky ledges to stand on over gravel.
fn battle_bg_mountain(root: &Path) {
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
    // Far peaks, lit on their left faces, with snow on top.
    let (far, far_shadow) = (rgb(152, 168, 200), rgb(120, 136, 176));
    let peaks = [
        (20.0, 18.0),
        (70.0, 6.0),
        (118.0, 22.0),
        (168.0, 4.0),
        (222.0, 16.0),
    ];
    for x in 0..240 {
        let xf = x as f32;
        // The highest of the peaks' slopes at this column.
        let (top, apex) = peaks
            .iter()
            .map(|&(px, py)| (py + (xf - px).abs() * 0.9, px))
            .fold((f32::MAX, 0.0), |a, b| if b.0 < a.0 { b } else { a });
        for y in top as i32..72 {
            let col = if (y as f32) < top + 6.0 && top < 30.0 {
                if xf < apex { WHITE } else { ROCK_LIGHT }
            } else if xf < apex {
                far
            } else {
                far_shadow
            };
            c.set(x, y, col);
        }
    }
    // A nearer ridge of jagged crags along the horizon: two sawtooth waves, lit where the
    // ridge rises to the right, with a few cracks.
    let tri = |x: i32, p: f32, amp: f32| ((x as f32 / p).fract() - 0.5).abs() * 2.0 * amp;
    let ridge = |x: i32| 46.0 + tri(x, 40.0, 12.0) + tri(x, 8.0, 2.5);
    for x in 0..240 {
        let h = ridge(x);
        // Lit on the big peaks' left faces; the small teeth only roughen the top.
        let rising = tri(x + 1, 40.0, 12.0) < tri(x, 40.0, 12.0);
        for y in h as i32..80 {
            let col = if y == h as i32 {
                CLIFF_LIGHT
            } else if hash(x % 16, y, 13).is_multiple_of(37)
                || hash((x + 1) % 16, y + 1, 13).is_multiple_of(37)
            {
                CLIFF_DARK
            } else if rising {
                CLIFF
            } else {
                shade(CLIFF, -22)
            };
            c.set(x, y, col);
        }
    }
    // Gravel ground.
    c.rect(0, 72, 240, 88, GRAVEL);
    for y in 72..160 {
        for x in 0..240 {
            match hash((x % 16) / 2, (y % 16) / 2, 9) % 23 {
                0 => c.set(x, y, GRAVEL_DARK),
                1 => c.set(x, y, GRAVEL_LIGHT),
                _ => {}
            }
        }
    }
    // Rocky ledges for the foe (upper right) and the player (lower left).
    for (cx, cy, rx, ry) in [(176.0, 58.0, 44.0, 10.0), (56.0, 108.0, 52.0, 12.0)] {
        c.ellipse(cx, cy + 3.0, rx, ry, CLIFF_DARK);
        c.ellipse(cx, cy, rx, ry, CLIFF);
        c.ellipse(cx - 2.0, cy - 2.0, rx - 4.0, ry - 4.0, CLIFF_LIGHT);
        for k in 0..6 {
            let x = cx - rx * 0.7 + k as f32 * rx * 0.28;
            c.set(x as i32, (cy + ry * 0.4) as i32, CLIFF_DARK);
            c.set(x as i32 + 1, (cy + ry * 0.4) as i32, CLIFF_DARK);
        }
    }
    c.save(&root.join("assets/battle_bg_mountain.png"));
}

// ---------------------------------------------------------------- characters

/// How a character is drawn: a hair style and an outfit, in their own colours. Every
/// character shares one face (eight pixels wide, a little smaller than Robin's spiky head),
/// then the hair, the outfit and the legs are laid over it.
struct Look {
    hair: Hair,
    outfit: Outfit,
    /// Skirt instead of trousers.
    skirt: bool,
    /// Colours by role: H/h/d hair (main, light, dark), s/k skin, J/j top, w undershirt,
    /// b trim, c/C hat or headband, m/M backpack, g glasses, P trousers, S shoes.
    palette: Vec<(char, C)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Hair {
    Short,
    /// Swept to one side, long over the left eye.
    Swept,
    /// Hair to the shoulders, with a bun on top.
    Bun,
    Cap,
    /// A bandana, and a beard.
    Bandana,
    /// Cropped, with a headband and a short beard.
    Buzz,
    /// Bald on top, grey at the sides, with glasses and a moustache.
    Elder,
    /// Straight to the shoulders with a full fringe.
    Long,
    /// Soft spikes all over (Robin).
    Spiky,
}

#[derive(Clone, Copy, PartialEq)]
enum Outfit {
    Shirt,
    Cardigan,
    /// An open hoodie jacket over a shirt, with the hood down at the back.
    Hoodie,
    /// A nurse's dress with a cross.
    Dress,
    Apron,
    /// Shoulder straps in front, a big pack behind.
    Pack,
    /// Sleeveless, with a belt.
    Vest,
    /// An open jacket over a tee, with a satchel strap across it (Robin).
    Jacket,
    /// A long robe with a sash down the front.
    Robe,
    /// An open jacket over a white tee, nothing slung across it (Robin).
    Bomber,
}

fn look(name: &str) -> Look {
    let skin = rgb(248, 208, 168);
    let tan = rgb(224, 176, 128);
    // Hair main, light and dark from one colour.
    let hair = |c: C| [('H', c), ('h', shade(c, 48)), ('d', shade(c, -48))];
    let mut palette: Vec<(char, C)> = Vec::new();
    let mut add = |list: &[(char, C)]| palette.extend_from_slice(list);
    let (hair_style, outfit, skirt) = match name {
        // Wren: blue hair swept over one eye, a black leather hoodie jacket over a white
        // shirt, blue jeans.
        "rival" => {
            add(&hair(rgb(72, 104, 200)));
            add(&[
                ('s', skin),
                ('J', rgb(64, 64, 76)),
                ('j', rgb(36, 36, 46)),
                ('b', rgb(140, 140, 156)),
                ('w', WHITE),
                ('P', rgb(72, 112, 192)),
                ('S', rgb(232, 232, 240)),
            ]);
            (Hair::Swept, Outfit::Hoodie, false)
        }
        // Nurse Pell: pink hair in a bun, a white dress with a pink cross.
        "nurse" => {
            add(&hair(rgb(240, 144, 184)));
            add(&[
                ('s', skin),
                ('J', WHITE),
                ('j', rgb(200, 204, 224)),
                ('b', rgb(232, 80, 120)),
                ('S', rgb(232, 80, 120)),
            ]);
            (Hair::Bun, Outfit::Dress, true)
        }
        // Oda: an old man in a cardigan, with glasses.
        "villager" => {
            add(&hair(rgb(184, 184, 192)));
            add(&[
                ('s', skin),
                ('g', rgb(72, 72, 88)),
                ('J', rgb(176, 112, 64)),
                ('j', rgb(128, 76, 44)),
                ('w', rgb(236, 228, 204)),
                ('b', rgb(96, 64, 40)),
                ('P', rgb(96, 80, 64)),
                ('S', rgb(64, 48, 40)),
            ]);
            (Hair::Elder, Outfit::Cardigan, false)
        }
        // A camper in a green cap and a khaki shirt.
        "camper" => {
            add(&hair(rgb(128, 84, 44)));
            add(&[
                ('s', skin),
                ('c', rgb(72, 144, 72)),
                ('C', rgb(40, 100, 48)),
                ('J', rgb(208, 192, 104)),
                ('j', rgb(160, 144, 64)),
                ('w', rgb(236, 228, 184)),
                ('P', rgb(104, 120, 64)),
                ('S', rgb(104, 68, 40)),
            ]);
            (Hair::Cap, Outfit::Shirt, false)
        }
        // A hiker: red bandana, beard, orange shirt and a big green pack.
        "hiker" => {
            add(&hair(rgb(88, 64, 40)));
            add(&[
                ('s', tan),
                ('c', rgb(208, 64, 48)),
                ('C', rgb(152, 40, 32)),
                ('J', rgb(232, 128, 48)),
                ('j', rgb(184, 92, 32)),
                ('b', rgb(96, 76, 56)),
                ('m', rgb(104, 136, 80)),
                ('M', rgb(68, 96, 56)),
                ('P', rgb(88, 88, 120)),
                ('S', rgb(80, 60, 48)),
            ]);
            (Hair::Bandana, Outfit::Pack, false)
        }
        // Garrick, the rock-solid gym leader: grey crop, red headband, a leather vest.
        "leader" => {
            add(&hair(rgb(152, 152, 160)));
            add(&[
                ('s', tan),
                ('c', rgb(200, 64, 56)),
                ('C', rgb(144, 40, 36)),
                ('J', rgb(128, 100, 72)),
                ('j', rgb(92, 70, 52)),
                ('w', rgb(236, 228, 204)),
                ('b', rgb(56, 48, 44)),
                ('P', rgb(72, 64, 56)),
                ('S', rgb(44, 40, 40)),
            ]);
            (Hair::Buzz, Outfit::Vest, false)
        }
        // The shop clerk: a blue cap and a blue apron over a white shirt.
        "clerk" => {
            add(&hair(rgb(104, 72, 44)));
            add(&[
                ('s', skin),
                ('c', rgb(64, 120, 216)),
                ('C', rgb(40, 80, 168)),
                ('J', rgb(240, 240, 248)),
                ('j', rgb(196, 200, 220)),
                ('b', rgb(64, 120, 216)),
                ('P', rgb(52, 60, 92)),
                ('S', rgb(44, 44, 60)),
            ]);
            (Hair::Cap, Outfit::Apron, false)
        }
        // Robin: black spiky hair brushed to one side (a shade lighter than the outline, with
        // blue-grey highlights on the spikes so they read), a black bomber jacket over a
        // white tee, jeans and black shoes.
        "player" => {
            add(&[
                ('H', rgb(62, 64, 84)),
                ('h', rgb(120, 128, 164)),
                ('d', rgb(30, 30, 42)),
                ('s', skin),
                ('J', rgb(60, 60, 72)),
                ('j', rgb(36, 36, 46)),
                ('w', WHITE),
                ('b', rgb(92, 92, 108)),
                ('P', rgb(72, 112, 192)),
                ('S', rgb(28, 28, 34)),
            ]);
            (Hair::Spiky, Outfit::Bomber, false)
        }
        // Marina, the Tide leader: long teal hair, a navy dress with a white sash.
        "marina" => {
            add(&hair(rgb(64, 176, 184)));
            add(&[
                ('s', tan),
                ('J', rgb(48, 80, 160)),
                ('j', rgb(32, 52, 112)),
                ('b', WHITE),
                ('S', rgb(232, 232, 240)),
            ]);
            (Hair::Long, Outfit::Dress, true)
        }
        // Sorrel, the Bloom leader: a gardener in a green apron.
        "sorrel" => {
            add(&hair(rgb(176, 112, 56)));
            add(&[
                ('s', skin),
                ('J', rgb(248, 232, 200)),
                ('j', rgb(208, 184, 152)),
                ('b', rgb(88, 160, 72)),
                ('P', rgb(112, 88, 64)),
                ('S', rgb(80, 56, 40)),
            ]);
            (Hair::Bun, Outfit::Apron, false)
        }
        // Pike, the Spark leader: yellow spikes and an orange jacket.
        "pike" => {
            add(&hair(rgb(240, 200, 56)));
            add(&[
                ('s', skin),
                ('J', rgb(232, 128, 40)),
                ('j', rgb(176, 88, 24)),
                ('w', rgb(48, 48, 60)),
                ('b', rgb(48, 48, 60)),
                ('P', rgb(48, 48, 60)),
                ('S', rgb(232, 200, 56)),
            ]);
            (Hair::Spiky, Outfit::Jacket, false)
        }
        // Neve, the Frost leader: long white hair and a pale blue parka.
        "neve" => {
            add(&hair(rgb(224, 232, 248)));
            add(&[
                ('s', skin),
                ('J', rgb(136, 192, 232)),
                ('j', rgb(88, 144, 200)),
                ('w', WHITE),
                ('b', WHITE),
                ('S', rgb(88, 144, 200)),
            ]);
            (Hair::Long, Outfit::Hoodie, true)
        }
        // Morrow, the Shade leader: violet hair over one eye and a dark robe.
        "morrow" => {
            add(&hair(rgb(144, 96, 200)));
            add(&[
                ('s', rgb(232, 216, 224)),
                ('J', rgb(56, 44, 80)),
                ('j', rgb(36, 28, 56)),
                ('w', rgb(200, 120, 232)),
                ('b', rgb(200, 120, 232)),
                ('P', rgb(36, 28, 56)),
                ('S', rgb(36, 28, 56)),
            ]);
            (Hair::Swept, Outfit::Robe, false)
        }
        // Kestrel, the Gale leader: a pilot's cap and a sky-blue vest.
        "kestrel" => {
            add(&hair(rgb(120, 80, 48)));
            add(&[
                ('s', tan),
                ('c', rgb(104, 72, 48)),
                ('C', rgb(72, 48, 32)),
                ('J', rgb(112, 176, 232)),
                ('j', rgb(72, 128, 192)),
                ('w', WHITE),
                ('b', rgb(72, 48, 32)),
                ('P', rgb(88, 88, 104)),
                ('S', rgb(72, 48, 32)),
            ]);
            (Hair::Cap, Outfit::Vest, false)
        }
        // Sable, the Crest leader: long black hair and a crimson robe.
        "sable" => {
            add(&hair(rgb(48, 44, 56)));
            add(&[
                ('s', skin),
                ('J', rgb(184, 40, 56)),
                ('j', rgb(128, 24, 40)),
                ('w', rgb(240, 200, 72)),
                ('b', rgb(240, 200, 72)),
                ('P', rgb(48, 44, 56)),
                ('S', rgb(48, 44, 56)),
            ]);
            (Hair::Long, Outfit::Robe, false)
        }
        // The Elites: Brigid (red crop, steel vest), Corvin (black hair, dark hoodie),
        // Seraphine (lavender bun, pink dress) and Torvald (bearded, in a lava-red vest).
        "brigid" => {
            add(&hair(rgb(216, 72, 48)));
            add(&[
                ('s', tan),
                ('c', rgb(144, 156, 176)),
                ('C', rgb(96, 104, 124)),
                ('J', rgb(144, 156, 176)),
                ('j', rgb(96, 104, 124)),
                ('w', rgb(48, 48, 60)),
                ('b', rgb(48, 48, 60)),
                ('P', rgb(64, 64, 80)),
                ('S', rgb(40, 40, 48)),
            ]);
            (Hair::Buzz, Outfit::Vest, false)
        }
        "corvin" => {
            add(&hair(rgb(52, 48, 64)));
            add(&[
                ('s', skin),
                ('J', rgb(80, 56, 104)),
                ('j', rgb(52, 36, 72)),
                ('b', rgb(144, 208, 72)),
                ('w', rgb(144, 208, 72)),
                ('P', rgb(40, 36, 52)),
                ('S', rgb(144, 208, 72)),
            ]);
            (Hair::Swept, Outfit::Hoodie, false)
        }
        "seraphine" => {
            add(&hair(rgb(200, 176, 240)));
            add(&[
                ('s', skin),
                ('J', rgb(240, 176, 208)),
                ('j', rgb(208, 128, 168)),
                ('b', rgb(160, 120, 232)),
                ('S', rgb(160, 120, 232)),
            ]);
            (Hair::Bun, Outfit::Dress, true)
        }
        "torvald" => {
            add(&hair(rgb(232, 120, 48)));
            add(&[
                ('s', tan),
                ('c', rgb(96, 64, 48)),
                ('C', rgb(64, 40, 32)),
                ('J', rgb(192, 64, 40)),
                ('j', rgb(136, 40, 24)),
                ('w', rgb(248, 176, 64)),
                ('b', rgb(64, 40, 32)),
                ('P', rgb(88, 64, 48)),
                ('S', rgb(64, 40, 32)),
            ]);
            (Hair::Bandana, Outfit::Vest, false)
        }
        // Trainer classes.
        "swimmer" => {
            add(&hair(rgb(232, 184, 72)));
            add(&[
                ('s', tan),
                ('J', rgb(232, 88, 88)),
                ('j', rgb(176, 56, 64)),
                ('w', WHITE),
                ('P', tan),
                ('S', tan),
            ]);
            (Hair::Short, Outfit::Shirt, false)
        }
        "lass" => {
            add(&hair(rgb(160, 96, 56)));
            add(&[
                ('s', skin),
                ('J', rgb(248, 200, 96)),
                ('j', rgb(216, 152, 56)),
                ('b', WHITE),
                ('S', rgb(200, 72, 96)),
            ]);
            (Hair::Long, Outfit::Dress, true)
        }
        "ace" => {
            add(&hair(rgb(40, 40, 52)));
            add(&[
                ('s', skin),
                ('J', rgb(232, 232, 240)),
                ('j', rgb(184, 184, 200)),
                ('w', rgb(200, 56, 56)),
                ('b', rgb(200, 56, 56)),
                ('P', rgb(48, 56, 96)),
                ('S', rgb(200, 56, 56)),
            ]);
            (Hair::Swept, Outfit::Jacket, false)
        }
        "mystic" => {
            add(&hair(rgb(232, 232, 240)));
            add(&[
                ('s', skin),
                ('J', rgb(96, 72, 160)),
                ('j', rgb(64, 48, 112)),
                ('w', rgb(240, 200, 72)),
                ('b', rgb(240, 200, 72)),
                ('P', rgb(64, 48, 112)),
                ('S', rgb(64, 48, 112)),
            ]);
            (Hair::Bun, Outfit::Robe, false)
        }
        "guard" => {
            add(&hair(rgb(72, 56, 40)));
            add(&[
                ('s', skin),
                ('c', rgb(48, 64, 128)),
                ('C', rgb(32, 40, 88)),
                ('J', rgb(64, 88, 160)),
                ('j', rgb(40, 56, 112)),
                ('w', rgb(232, 200, 72)),
                ('b', rgb(232, 200, 72)),
                ('P', rgb(40, 48, 80)),
                ('S', rgb(32, 32, 40)),
            ]);
            (Hair::Cap, Outfit::Vest, false)
        }
        other => {
            let s = name_seed(other);
            let pick = |k: u32| {
                rgb(
                    (s >> k) as u8 | 64,
                    (s >> (k + 8)) as u8 | 64,
                    (s >> (k + 16)) as u8 | 64,
                )
            };
            add(&hair(pick(0)));
            add(&[
                ('s', skin),
                ('J', pick(3)),
                ('j', shade(pick(3), -40)),
                ('w', WHITE),
                ('P', shade(pick(5), -60)),
                ('S', shade(pick(7), -90)),
            ]);
            (Hair::Short, Outfit::Shirt, false)
        }
    };
    let skin = palette
        .iter()
        .find(|(k, _)| *k == 's')
        .map_or(skin, |p| p.1);
    palette.push(('k', shade(skin, -40)));
    palette.push(('r', rgb(248, 152, 152)));
    palette.push(('e', BLACK));
    palette.push(('W', WHITE));
    Look {
        hair: hair_style,
        outfit,
        skirt,
        palette,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Dir {
    Down,
    Up,
    Side,
}

/// The face every character shares, rows 0 to 9: facing down, away (no eyes), or left.
/// The head is the same round shape from every side (6, 8, 10, then 12 pixels wide for four
/// rows, then 10 and 8), with eyes two pixels tall and a little blush under them.
fn face(dir: Dir) -> [&'static str; 10] {
    const E: &str = "................";
    const TOP: [&str; 6] = [
        E,
        ".....ssssss.....",
        "....ssssssss....",
        "...ssssssssss...",
        "..ssssssssssss..",
        "..ssssssssssss..",
    ];
    let lower: [&str; 4] = match dir {
        Dir::Down => [
            "..sssessssesss..",
            "..sssessssesss..",
            "...srssssssrs...",
            "....kssssssk....",
        ],
        Dir::Up => [
            "..ssssssssssss..",
            "..ssssssssssss..",
            "...ssssssssss...",
            "....kssssssk....",
        ],
        // The same round head as from the front.
        Dir::Side => [
            "..ssesssssssss..",
            "..ssesssssssss..",
            "...rsssssssss...",
            "....ssssssss....",
        ],
    };
    [
        TOP[0], TOP[1], TOP[2], TOP[3], TOP[4], TOP[5], lower[0], lower[1], lower[2], lower[3],
    ]
}

/// A hair style over the face, rows 0 to 9 ('.' shows the face through).
fn hair(style: Hair, dir: Dir) -> [&'static str; 10] {
    const E: &str = "................";
    match (style, dir) {
        (Hair::Short, Dir::Down) => [
            E,
            ".....HHHHHH.....",
            "...HHhhHHHHHH...",
            "..HHhHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HH.HH..HH.HH..",
            "..H..........H..",
            E,
            E,
            E,
        ],
        (Hair::Short, Dir::Up) => [
            E,
            ".....HHHHHH.....",
            "...HHhhHHHHHH...",
            "..HHhHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..dHHHHHHHHHHd..",
            E,
        ],
        (Hair::Short, Dir::Side) => [
            E,
            ".....HHHHHH.....",
            "...HHHHHHhhHH...",
            "..HHHHHHHHHhHH..",
            "..HHHHHHHHHHHH..",
            "..H.HH.HHHHHHH..",
            "......HHHHHHHH..",
            ".......HHHHHHH..",
            "........HHHHHd..",
            "..........dd....",
        ],
        (Hair::Swept, Dir::Down) => [
            E,
            ".....HHHHHH.....",
            "...HhhHHHHHHd...",
            "..HHhHHHHHHHHd..",
            "..HHHHHHHHHHHd..",
            "..HHHHHHHHH.Hd..",
            "..HHHHHH.....d..",
            "..HH.........d..",
            E,
            E,
        ],
        (Hair::Swept, Dir::Up) => [
            E,
            ".....HHHHHH.....",
            "...HhhHHHHHHd...",
            "..HHhHHHHHHHHd..",
            "..HHHHHHHHHHHd..",
            "..HHHHHHHHHHHd..",
            "..HHHHHHHHHHHd..",
            "..HHHHHHHHHHHd..",
            "..dHHHHHHHHHdd..",
            E,
        ],
        (Hair::Swept, Dir::Side) => [
            E,
            ".....HHHHHH.....",
            "...HhhHHHHHHd...",
            ".HHHhHHHHHHHHd..",
            ".HHHHHHHHHHHHd..",
            "..HHHHHHHHHHHd..",
            "...H..HHHHHHHd..",
            ".......HHHHHd...",
            "........HHHd....",
            E,
        ],
        (Hair::Bun, Dir::Down) => [
            "......hHHd......",
            ".....HHHHHH.....",
            "...HHhhHHHHHH...",
            "..HHhHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHH....HHHH..",
            "..HH........HH..",
            "..HH........HH..",
            "..HH........HH..",
            "..dH........Hd..",
        ],
        (Hair::Bun, Dir::Up) => [
            "......hHHd......",
            ".....HHHHHH.....",
            "...HHhhHHHHHH...",
            "..HHhHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..dHHHHHHHHHHd..",
        ],
        (Hair::Bun, Dir::Side) => [
            ".........hHHd...",
            ".....HHHHHHH....",
            "...HHhhHHHHHH...",
            "..HHhHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..H..HHHHHHHHH..",
            "......HHHHHHHH..",
            "......HHHHHHHH..",
            "......HHHHHHHH..",
            "......dHHHHHHd..",
        ],
        (Hair::Long, Dir::Down) => [
            E,
            ".....HHHHHH.....",
            "...HHhhHHHHHH...",
            "..HHhHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HH........HH..",
            "..HH........HH..",
            "..HH........HH..",
            "..dH........Hd..",
        ],
        (Hair::Long, Dir::Up) => [
            E,
            ".....HHHHHH.....",
            "...HHhhHHHHHH...",
            "..HHhHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..dHHHHHHHHHHd..",
        ],
        (Hair::Long, Dir::Side) => [
            E,
            ".....HHHHHH.....",
            "...HHhhHHHHHH...",
            "..HHhHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "......HHHHHHHH..",
            "......HHHHHHHH..",
            ".......HHHHHHH..",
            ".......dHHHHHd..",
        ],
        // Spikes brushed over to one side (the wearer's left): two tips lean that way, the
        // mass sweeps past the head there with jagged ends, and the fringe falls across the
        // brow from the other side. Drawn to fit the round head, so it isn't clipped.
        (Hair::Spiky, Dir::Down) => [
            ".......h...h....",
            ".....HHhHHHhH...",
            "....HhHHHhHHHhh.",
            "...HhHHHhHHHHH..",
            "..HHHHHHHHHHHhh.",
            "..HH..dHHHHHHd..",
            "..d..........d..",
            E,
            E,
            E,
        ],
        (Hair::Spiky, Dir::Up) => [
            "....h...h.......",
            "...HhHHHhHH.....",
            ".hhHHHhHHHhH....",
            "..HHHHHhHHHhH...",
            ".hhHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "...dHHHHHHHHd...",
            "....dHdHHdHd....",
        ],
        // Facing left: the fringe in front, the face open, and the spikes swept back over the
        // round back of the head.
        (Hair::Spiky, Dir::Side) => [
            ".......h...h....",
            ".....HHhHHHhH...",
            "....HhHHHhHHHhh.",
            "...HhHHHhHHHHH..",
            "..H.HHHHHHHHHhh.",
            "........HHHHHH..",
            ".........HHHHH..",
            "..........HHHH..",
            "..........dHd...",
            E,
        ],
        (Hair::Cap, Dir::Down) => [
            E,
            ".....cccccc.....",
            "...ccccWWcccc...",
            "..cccccccccccc..",
            "..CCCCCCCCCCCC..",
            "..HH........HH..",
            "..H..........H..",
            E,
            E,
            E,
        ],
        (Hair::Cap, Dir::Up) => [
            E,
            ".....cccccc.....",
            "...cccccccccc...",
            "..cccccccccccc..",
            "..CccccccccccC..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..dHHHHHHHHHHd..",
            E,
        ],
        (Hair::Cap, Dir::Side) => [
            E,
            ".....cccccc.....",
            "...cccccWcccc...",
            "..cccccccccccc..",
            ".CCCCCcccccccc..",
            "......HHHHHHHH..",
            ".......HHHHHHH..",
            "........HHHHHd..",
            "..........dd....",
            E,
        ],
        (Hair::Bandana, Dir::Down) => [
            E,
            ".....cccccc.....",
            "...cccccccccc...",
            "..ccCccccccccc..",
            "..cccccccccccc..",
            "..H..........H..",
            "..H..........H..",
            "..H..........H..",
            "..HHH......HHH..",
            "...HHHHhHHHHH...",
        ],
        (Hair::Bandana, Dir::Up) => [
            E,
            ".....cccccc.....",
            "...cccccccccc...",
            "..cccccccccccc..",
            "..ccccCCcccccc..",
            "..HHHHCCHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..dHHHHHHHHHHd..",
            E,
        ],
        (Hair::Bandana, Dir::Side) => [
            E,
            ".....cccccc.....",
            "...cccccccccc...",
            "..cccccccccccC..",
            "..cccccccccccCC.",
            "......HHHHHHHH..",
            ".......HHHHHHH..",
            "........HHHHHd..",
            "..HHHHH.........",
            "...HHHH.........",
        ],
        (Hair::Buzz, Dir::Down) => [
            E,
            ".....HHHHHH.....",
            "...HHhHHHHHHH...",
            "..HHHHHHHHHHHH..",
            "..cccccccccccc..",
            "..H..........H..",
            "..H..........H..",
            E,
            "..d..........d..",
            "...dHHHHHHHHd...",
        ],
        (Hair::Buzz, Dir::Up) => [
            E,
            ".....HHHHHH.....",
            "...HHhHHHHHHH...",
            "..HHHHHHHHHHHH..",
            "..cccccccccccc..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..dHHHHHHHHHHd..",
            E,
        ],
        (Hair::Buzz, Dir::Side) => [
            E,
            ".....HHHHHH.....",
            "...HHhHHHHHHH...",
            "..HHHHHHHHHHHH..",
            "..ccccccccccccC.",
            "......HHHHHHH.C.",
            ".......HHHHHH...",
            "........HHHHd...",
            "..d.......d.....",
            "...ddHHHd.......",
        ],
        (Hair::Elder, Dir::Down) => [
            E,
            E,
            E,
            E,
            "..HH........HH..",
            "..HH........HH..",
            "..H.geggggeg.H..",
            "..H.geg..geg.H..",
            "..H...HHHH...H..",
            E,
        ],
        (Hair::Elder, Dir::Up) => [
            E,
            E,
            E,
            E,
            "..HH........HH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..HHHHHHHHHHHH..",
            "..dHHHHHHHHHHd..",
            E,
        ],
        (Hair::Elder, Dir::Side) => [
            E,
            E,
            E,
            E,
            "........HHHHHH..",
            "........HHHHHH..",
            "...geg..HHHHHH..",
            "...geg..HHHHHd..",
            "..HHH....HHd....",
            E,
        ],
    }
}

/// The body, rows 10 to 12: short and round, arms at the sides.
fn outfit(o: Outfit, dir: Dir) -> [&'static str; 3] {
    match (o, dir) {
        (Outfit::Shirt, Dir::Down) => ["....jJJwwJJj....", "...sJJJJJJJJs...", "....jJJJJJJj...."],
        (Outfit::Shirt | Outfit::Cardigan | Outfit::Dress, Dir::Up) => {
            ["....jJJJJJJj....", "...sJJJJJJJJs...", "....jJJJJJJj...."]
        }
        (Outfit::Shirt | Outfit::Dress, Dir::Side) => {
            [".....jJJJJj.....", "....sJJJJJj.....", ".....jJJJJj....."]
        }
        (Outfit::Cardigan, Dir::Down) => {
            ["....jJwwwwJj....", "...sJJJwwJJJs...", "....jJJbbJJj...."]
        }
        (Outfit::Cardigan, Dir::Side) => {
            [".....wJJJJj.....", "....sJJJJJj.....", ".....bJJJJj....."]
        }
        (Outfit::Hoodie, Dir::Down) => ["...jJJwwwwJJj...", "..sJJbwwwwbJJs..", "...jJJJJJJJJj..."],
        (Outfit::Hoodie, Dir::Up) => ["...jjJJJJJJjj...", "..sJJjjjjjjJJs..", "...jJJJJJJJJj..."],
        (Outfit::Hoodie, Dir::Side) => [".....jJJJJjj....", "....sJwbJJJj....", ".....jJJJJj....."],
        (Outfit::Dress, Dir::Down) => ["....jJJbbJJj....", "...sJJbbbbJJs...", "....jJJbbJJj...."],
        (Outfit::Apron, Dir::Down) => ["....jJbbbbJj....", "...sJbbbbbbJs...", "....jbbbbbbj...."],
        (Outfit::Apron, Dir::Up) => ["....jJJbbJJj....", "...sbbbbbbbbs...", "....jJJJJJJj...."],
        (Outfit::Apron, Dir::Side) => [".....bbJJJj.....", "....sbbJJJj.....", ".....bbJJJj....."],
        (Outfit::Pack, Dir::Down) => ["....jbJJJJbj....", "...sJbJJJJbJs...", "....jJJJJJJj...."],
        (Outfit::Pack, Dir::Up) => ["...MmmmmmmmmM...", "...smmMMMMmms...", "...MmmmmmmmmM..."],
        (Outfit::Pack, Dir::Side) => [".....jJJJmmm....", "....sJJJJmmmM...", ".....jJJjMMM...."],
        (Outfit::Vest, Dir::Down) => ["....jJJwwJJj....", "...sJJwwwwJJs...", "....bbbbbbbb...."],
        (Outfit::Vest, Dir::Up) => ["....jJJJJJJj....", "...sJJJJJJJJs...", "....bbbbbbbb...."],
        (Outfit::Vest, Dir::Side) => [".....jJJJJj.....", "....sJJJJJj.....", ".....bbbbbb....."],
        (Outfit::Jacket, Dir::Down) => ["....jbwwwwJj....", "...sJwbwwwJJs...", "....jJJJbbbj...."],
        (Outfit::Jacket, Dir::Up) => ["....jJJJJbJj....", "...sJJJJbJJJs...", "....jJJbJJJj...."],
        (Outfit::Jacket, Dir::Side) => [".....jJJJJb.....", "....sJwJJJbb....", ".....jJJJJbb...."],
        (Outfit::Robe, Dir::Down) => ["....jJbwwbJj....", "...sJJJbbJJJs...", "...jJJJbbJJJj..."],
        (Outfit::Robe, Dir::Up) => ["....jJJJJJJj....", "...sJJJJJJJJs...", "...jJJJJJJJJj..."],
        (Outfit::Bomber, Dir::Down) => ["....jJbwwbJj....", "...sJJbwwbJJs...", "....jJbwwbJj...."],
        (Outfit::Bomber, Dir::Up) => ["....jJJJJJJj....", "...sJJJJJJJJs...", "....jJJJJJJj...."],
        (Outfit::Bomber, Dir::Side) => [".....jJJJJj.....", "....sJwbJJj.....", ".....jJJJJj....."],
        (Outfit::Robe, Dir::Side) => [".....jJbJJj.....", "....sJJbJJj.....", "....jJJbJJJj...."],
    }
}

/// The legs, rows 13 and 14, standing or mid-step: short and stubby.
fn legs(skirt: bool, dir: Dir, step: bool) -> [&'static str; 2] {
    match (skirt, dir == Dir::Side, step) {
        (false, true, false) => ["......PPPP......", ".....SSSSS......"],
        (false, true, true) => [".....PP..PP.....", "....SS...SS....."],
        (false, false, false) => [".....PP..PP.....", "....SSS..SSS...."],
        (false, false, true) => ["....SSS..PP.....", ".........SSS...."],
        (true, true, false) => [".....JJJJJJ.....", ".....SS.SS......"],
        (true, true, true) => [".....JJJJJJ.....", "....SS...SS....."],
        (true, false, false) => ["...JJJJJJJJJJ...", ".....SS..SS....."],
        (true, false, true) => ["...JJJJJJJJJJ...", ".....SS...SS...."],
    }
}

/// Pixels just outside the round head that a squarer head used to fill: hair there is
/// left out so the head stays round.
const HEAD_CORNERS_TOP: [(usize, usize); 4] = [(3, 2), (12, 2), (2, 3), (13, 3)];
const HEAD_CORNERS_BOTTOM: [(usize, usize); 4] = [(2, 8), (13, 8), (3, 9), (12, 9)];

/// One 16x16 frame facing down, up, or left (right is the mirror). `other_foot` mirrors just
/// the legs, for the step with the other foot (mirroring the whole frame would flip
/// lopsided hair from side to side).
fn character_frame(l: &Look, dir: Dir, step: bool, other_foot: bool) -> Canvas {
    let mut c = Canvas::new(16, 16);
    // Long hair and buns hang past the face on purpose, so only their top corners go.
    // Spiky hair is drawn to fit the round head already.
    let hangs = matches!(l.hair, Hair::Long | Hair::Bun);
    let corners = l.hair != Hair::Spiky;
    let mut paint = |rows: &[&str], top: usize, clip: bool| {
        for (y, row) in rows.iter().enumerate() {
            assert_eq!(row.len(), 16, "character row {}: {row:?}", top + y);
            for (x, ch) in row.chars().enumerate() {
                let at = (x, top + y);
                let cornered = corners
                    && (HEAD_CORNERS_TOP.contains(&at)
                        || (!hangs && HEAD_CORNERS_BOTTOM.contains(&at)));
                if clip && cornered {
                    continue;
                }
                if let Some(&(_, col)) = l.palette.iter().find(|(k, _)| *k == ch) {
                    c.set(x as i32, (top + y) as i32, col);
                }
            }
        }
    };
    paint(&face(dir), 0, false);
    paint(&hair(l.hair, dir), 0, true);
    paint(&outfit(l.outfit, dir), 10, false);
    let legs = legs(l.skirt, dir, step);
    let mirrored: [String; 2] = legs.map(|row| row.chars().rev().collect());
    if other_foot {
        paint(&[mirrored[0].as_str(), mirrored[1].as_str()], 13, false);
    } else {
        paint(&legs, 13, false);
    }
    c.outline();
    c
}

fn characters(root: &Path) {
    let json = read_json(&root.join("content/data/characters.json"));
    for name in json["characters"].as_array().unwrap() {
        let name = name.as_str().unwrap();
        let l = look(name);
        let frame = |dir: Dir, step: bool| character_frame(&l, dir, step, false);
        let mut frames = Vec::new();
        for dir in [Dir::Down, Dir::Up] {
            frames.push(frame(dir, false));
            frames.push(frame(dir, true));
        }
        let left = [frame(Dir::Side, false), frame(Dir::Side, true)];
        let right = [left[0].flipped(), left[1].flipped()];
        frames.extend(left);
        frames.extend(right);
        // Then the down and up steps on the other foot.
        frames.push(character_frame(&l, Dir::Down, true, true));
        frames.push(character_frame(&l, Dir::Up, true, true));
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
        "Lumifluff" => {
            // Fluffae grown: a floating cotton puff with butterfly wings and a star on a stalk.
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
        "Drakoryn" => {
            // Wyrmlet grown up: broad wings, a long neck and horns swept back.
            let scale = rgb(80, 88, 200);
            let belly = rgb(240, 224, 160);
            let wing = rgb(136, 88, 192);
            c.poly(
                &[
                    (30.0, 30.0),
                    (58.0, 4.0),
                    (62.0, 20.0),
                    (56.0, 22.0),
                    (60.0, 34.0),
                    (42.0, 40.0),
                ],
                shade(wing, -30),
            );
            c.poly(
                &[(40.0, 48.0), (62.0, 50.0), (60.0, 56.0), (40.0, 56.0)],
                scale,
            );
            c.poly(
                &[(57.0, 46.0), (63.0, 44.0), (62.0, 56.0)],
                rgb(232, 120, 72),
            );
            c.ball(22.0, 58.0, 5.0, 4.0, shade(scale, -30));
            c.ball(40.0, 58.0, 5.0, 4.0, shade(scale, -30));
            c.ball(32.0, 44.0, 15.0, 14.0, scale);
            c.ellipse(29.0, 47.0, 8.0, 10.0, belly);
            c.poly(
                &[(18.0, 36.0), (14.0, 20.0), (26.0, 18.0), (30.0, 34.0)],
                scale,
            );
            c.ball(18.0, 16.0, 10.0, 8.0, scale);
            c.ball(9.0, 19.0, 6.0, 4.0, scale);
            c.poly(&[(20.0, 10.0), (30.0, 2.0), (26.0, 12.0)], belly);
            c.poly(&[(14.0, 10.0), (18.0, 1.0), (19.0, 10.0)], belly);
            c.poly(
                &[
                    (34.0, 34.0),
                    (54.0, 12.0),
                    (56.0, 24.0),
                    (50.0, 26.0),
                    (52.0, 36.0),
                    (40.0, 42.0),
                ],
                wing,
            );
            if face {
                eye(&mut c, 15.0, 15.0, 2.5);
                c.set(5, 18, BLACK);
                c.rect(4, 22, 8, 1, shade(scale, -80));
            }
        }
        "Glacirn" => {
            // Shiverling grown into a great tusked seal with ice crystals along its back.
            let fur = rgb(208, 228, 244);
            let shadow = rgb(144, 184, 216);
            let ice = rgb(120, 200, 232);
            for (x, h) in [(30.0, 14.0), (38.0, 18.0), (46.0, 14.0), (53.0, 10.0)] {
                c.poly(&[(x - 5.0, 30.0), (x, 30.0 - h), (x + 5.0, 30.0)], ice);
            }
            c.poly(
                &[(46.0, 44.0), (62.0, 38.0), (62.0, 52.0), (46.0, 54.0)],
                shadow,
            );
            c.ball(34.0, 42.0, 24.0, 16.0, fur);
            c.ball(16.0, 32.0, 13.0, 12.0, fur);
            c.ellipse(20.0, 57.0, 7.0, 3.0, shadow);
            c.ellipse(42.0, 57.0, 7.0, 3.0, shadow);
            if face {
                c.poly(&[(10.0, 38.0), (13.0, 38.0), (11.0, 50.0)], WHITE);
                c.poly(&[(19.0, 38.0), (22.0, 38.0), (21.0, 50.0)], WHITE);
                eye(&mut c, 10.0, 29.0, 3.0);
                eye(&mut c, 21.0, 29.0, 3.0);
                c.ellipse(15.5, 36.0, 3.0, 2.0, BLACK);
            }
        }
        "Stormkite" => {
            // Voltwing grown sleek: long swept wings, a forked tail and a crest.
            let body = rgb(248, 216, 64);
            let wing = rgb(64, 88, 168);
            c.poly(
                &[
                    (34.0, 30.0),
                    (62.0, 4.0),
                    (56.0, 22.0),
                    (62.0, 26.0),
                    (40.0, 40.0),
                ],
                shade(wing, -20),
            );
            c.poly(
                &[
                    (36.0, 46.0),
                    (48.0, 62.0),
                    (42.0, 54.0),
                    (36.0, 62.0),
                    (30.0, 50.0),
                ],
                wing,
            );
            c.ball(32.0, 38.0, 12.0, 15.0, body);
            c.ball(26.0, 20.0, 9.0, 8.0, body);
            c.poly(
                &[
                    (28.0, 13.0),
                    (20.0, 2.0),
                    (26.0, 4.0),
                    (30.0, 0.0),
                    (32.0, 12.0),
                ],
                wing,
            );
            c.poly(
                &[
                    (30.0, 34.0),
                    (4.0, 20.0),
                    (12.0, 32.0),
                    (2.0, 38.0),
                    (26.0, 46.0),
                ],
                wing,
            );
            c.poly(&[(14.0, 28.0), (22.0, 32.0), (12.0, 34.0)], body);
            if face {
                eye(&mut c, 22.0, 19.0, 3.0);
                c.poly(
                    &[(17.0, 21.0), (8.0, 23.0), (17.0, 25.0)],
                    rgb(232, 136, 48),
                );
            }
        }
        "Shadepaw" => {
            // Wispurr grown into a lean shadow cat whose tail trails off into smoke.
            let fur = rgb(88, 72, 128);
            let dark = rgb(56, 44, 88);
            let glow = rgb(200, 120, 232);
            c.poly(
                &[
                    (44.0, 40.0),
                    (58.0, 22.0),
                    (60.0, 8.0),
                    (62.0, 24.0),
                    (48.0, 46.0),
                ],
                dark,
            );
            c.ellipse(60.0, 8.0, 3.0, 3.0, glow);
            for (x, top) in [(18, 46), (28, 48), (40, 48), (48, 46)] {
                c.rect(x, top, 4, 58 - top, fur);
                c.rect(x, 57, 4, 2, dark);
            }
            c.ball(34.0, 42.0, 15.0, 10.0, fur);
            c.ball(18.0, 28.0, 11.0, 10.0, fur);
            c.poly(&[(9.0, 22.0), (8.0, 9.0), (16.0, 19.0)], fur);
            c.poly(&[(21.0, 19.0), (28.0, 8.0), (28.0, 23.0)], fur);
            c.poly(&[(10.0, 19.0), (10.0, 13.0), (13.0, 18.0)], glow);
            c.poly(&[(24.0, 19.0), (27.0, 12.0), (27.0, 20.0)], glow);
            if face {
                c.ellipse(13.0, 28.0, 2.5, 2.0, glow);
                c.ellipse(23.0, 28.0, 2.5, 2.0, glow);
                c.set(13, 28, WHITE);
                c.set(23, 28, WHITE);
                c.rect(16, 33, 4, 1, dark);
            }
        }
        "Thimblade" => {
            // Thimbug grown a steel shell and two blade-like forelegs.
            let shell = rgb(168, 176, 196);
            let body = rgb(120, 160, 64);
            let blade = rgb(220, 228, 240);
            for x in [26, 36, 46] {
                c.rect(x, 48, 2, 10, shade(body, -30));
            }
            c.ball(36.0, 40.0, 18.0, 13.0, shell);
            c.rect(36, 28, 1, 24, shade(shell, -50));
            c.ball(16.0, 38.0, 9.0, 8.0, body);
            c.poly(&[(14.0, 31.0), (8.0, 20.0), (16.0, 30.0)], body);
            c.poly(&[(20.0, 31.0), (22.0, 18.0), (23.0, 31.0)], body);
            c.poly(
                &[(8.0, 46.0), (0.0, 26.0), (4.0, 25.0), (12.0, 44.0)],
                blade,
            );
            c.poly(
                &[(22.0, 48.0), (18.0, 28.0), (22.0, 27.0), (26.0, 46.0)],
                blade,
            );
            if face {
                eye(&mut c, 12.0, 37.0, 2.5);
                eye(&mut c, 19.0, 37.0, 2.5);
            }
        }
        "Toxigulp" => {
            // Mirebloat grown into a great swamp toad, its throat sac swollen with venom.
            let skin = rgb(136, 88, 168);
            let sac = rgb(176, 232, 96);
            c.ball(14.0, 56.0, 7.0, 4.0, shade(skin, -30));
            c.ball(50.0, 56.0, 7.0, 4.0, shade(skin, -30));
            c.ball(32.0, 42.0, 24.0, 17.0, skin);
            c.ball(20.0, 24.0, 7.0, 7.0, skin);
            c.ball(44.0, 24.0, 7.0, 7.0, skin);
            for (x, y) in [(46.0, 34.0), (52.0, 42.0), (12.0, 40.0), (40.0, 30.0)] {
                c.ellipse(x, y, 2.0, 2.0, shade(skin, -45));
            }
            if face {
                c.ellipse(32.0, 48.0, 14.0, 8.0, sac);
                c.ellipse(29.0, 46.0, 5.0, 3.0, shade(sac, 40));
                eye(&mut c, 20.0, 23.0, 3.5);
                eye(&mut c, 44.0, 23.0, 3.5);
                c.rect(22, 36, 20, 1, shade(skin, -70));
            }
        }
        "Crackernut" => {
            // Brawnut grown huge, its shell split down the front and its fists wrapped.
            let shell = rgb(168, 112, 64);
            let dark = rgb(112, 72, 40);
            let wrap = rgb(232, 72, 64);
            let skin = rgb(232, 192, 140);
            c.ball(22.0, 58.0, 6.0, 4.0, dark);
            c.ball(42.0, 58.0, 6.0, 4.0, dark);
            c.ball(32.0, 36.0, 19.0, 21.0, shell);
            for (x, y) in [(31, 16), (33, 22), (31, 28), (33, 34)] {
                c.rect(x, y, 2, 6, dark);
            }
            c.poly(
                &[(14.0, 34.0), (4.0, 40.0), (8.0, 46.0), (16.0, 42.0)],
                skin,
            );
            c.ball(6.0, 45.0, 6.0, 6.0, wrap);
            c.poly(
                &[(50.0, 34.0), (60.0, 40.0), (56.0, 46.0), (48.0, 42.0)],
                skin,
            );
            c.ball(58.0, 45.0, 5.0, 6.0, wrap);
            if face {
                eye(&mut c, 24.0, 30.0, 3.0);
                eye(&mut c, 41.0, 30.0, 3.0);
                c.rect(21, 25, 7, 1, BLACK);
                c.rect(38, 25, 7, 1, BLACK);
                c.rect(28, 41, 9, 1, BLACK);
            }
        }
        "Girderon" => {
            // Rivetail grown into a low, riveted digger with a plated back and big claws.
            let plate = rgb(144, 156, 176);
            let dark = rgb(96, 104, 124);
            let claw = rgb(232, 232, 240);
            c.poly(
                &[(48.0, 44.0), (62.0, 36.0), (62.0, 42.0), (50.0, 52.0)],
                dark,
            );
            c.ball(16.0, 56.0, 6.0, 5.0, dark);
            c.ball(46.0, 56.0, 6.0, 5.0, dark);
            c.ball(34.0, 40.0, 22.0, 15.0, plate);
            for x in [26, 36, 46] {
                c.rect(x, 28, 2, 22, dark);
            }
            for (x, y) in [(21.0, 34.0), (31.0, 31.0), (41.0, 31.0), (51.0, 36.0)] {
                c.ellipse(x, y, 1.5, 1.5, claw);
            }
            c.ball(13.0, 40.0, 10.0, 9.0, plate);
            c.poly(&[(4.0, 40.0), (0.0, 46.0), (8.0, 45.0)], claw);
            c.poly(&[(12.0, 58.0), (6.0, 62.0), (16.0, 61.0)], claw);
            c.poly(&[(42.0, 58.0), (36.0, 62.0), (46.0, 61.0)], claw);
            if face {
                eye(&mut c, 10.0, 37.0, 2.5);
                c.set(4, 42, BLACK);
            }
        }
        "Oracleye" => {
            // Glimmeye grown a ring of orbiting crystals and gauzy wings.
            let body = rgb(232, 136, 184);
            let wing = rgb(248, 216, 240);
            let gem = rgb(160, 120, 232);
            c.poly(&[(30.0, 30.0), (4.0, 10.0), (8.0, 36.0)], wing);
            c.poly(&[(34.0, 30.0), (60.0, 10.0), (56.0, 36.0)], wing);
            c.poly(
                &[(26.0, 46.0), (32.0, 60.0), (38.0, 46.0)],
                shade(body, -30),
            );
            c.ball(32.0, 34.0, 16.0, 16.0, body);
            for (x, y) in [
                (12.0, 46.0),
                (20.0, 56.0),
                (44.0, 56.0),
                (52.0, 46.0),
                (32.0, 11.0),
            ] {
                c.ball(x, y, 3.0, 3.0, gem);
            }
            if face {
                c.ellipse(32.0, 34.0, 9.0, 8.0, WHITE);
                c.ellipse(33.0, 35.0, 5.0, 5.5, rgb(120, 64, 176));
                c.ellipse(33.0, 35.0, 2.5, 3.0, BLACK);
                c.set(31, 32, WHITE);
            }
        }
        "Nightrook" => {
            // Snatchet grown into a hooded night crow with a ragged cape of feathers.
            let feather = rgb(64, 56, 88);
            let light = rgb(104, 96, 136);
            let beak = rgb(232, 184, 72);
            c.poly(
                &[
                    (36.0, 30.0),
                    (62.0, 14.0),
                    (56.0, 30.0),
                    (62.0, 34.0),
                    (42.0, 48.0),
                ],
                shade(feather, -20),
            );
            c.poly(
                &[(34.0, 50.0), (48.0, 62.0), (38.0, 58.0), (30.0, 62.0)],
                feather,
            );
            c.ball(32.0, 40.0, 14.0, 15.0, feather);
            c.ellipse(28.0, 44.0, 7.0, 8.0, light);
            c.ball(26.0, 22.0, 10.0, 9.0, feather);
            c.poly(&[(24.0, 14.0), (30.0, 2.0), (32.0, 14.0)], feather);
            c.ball(26.0, 58.0, 3.0, 2.0, beak);
            c.ball(36.0, 58.0, 3.0, 2.0, beak);
            if face {
                c.poly(&[(18.0, 22.0), (6.0, 25.0), (18.0, 28.0)], beak);
                c.ellipse(22.0, 20.0, 3.0, 2.5, rgb(232, 64, 64));
                c.set(21, 20, BLACK);
                c.rect(18, 16, 8, 1, BLACK);
            }
        }
        "Fluffae" => {
            // A drifting puff of soft down, with a little star on its brow.
            let fluff = rgb(248, 232, 240);
            let pink = rgb(240, 176, 208);
            for (x, y, r) in [
                (16.0, 38.0, 11.0),
                (48.0, 38.0, 11.0),
                (22.0, 26.0, 10.0),
                (42.0, 26.0, 10.0),
                (32.0, 48.0, 13.0),
            ] {
                c.ball(x, y, r, r, fluff);
            }
            c.ball(32.0, 34.0, 16.0, 15.0, fluff);
            c.poly(
                &[
                    (32.0, 14.0),
                    (35.0, 20.0),
                    (41.0, 20.0),
                    (36.0, 24.0),
                    (38.0, 30.0),
                    (32.0, 26.0),
                    (26.0, 30.0),
                    (28.0, 24.0),
                    (23.0, 20.0),
                    (29.0, 20.0),
                ],
                YELLOW,
            );
            if face {
                eye(&mut c, 26.0, 37.0, 3.0);
                eye(&mut c, 38.0, 37.0, 3.0);
                c.ellipse(21.0, 43.0, 2.5, 1.5, pink);
                c.ellipse(43.0, 43.0, 2.5, 1.5, pink);
                c.rect(30, 44, 4, 1, shade(pink, -60));
            }
        }
        "Groveshell" => {
            // Mossback grown so old that a little grove has taken root on its shell.
            let shell = rgb(120, 96, 64);
            let skin = rgb(144, 168, 96);
            let leaf = rgb(72, 152, 72);
            c.ball(16.0, 56.0, 6.0, 5.0, skin);
            c.ball(46.0, 56.0, 6.0, 5.0, skin);
            for (x, top) in [(24, 16), (36, 8), (48, 18)] {
                c.rect(x - 1, top + 8, 3, 34 - (top + 8), WOOD_DARK);
            }
            c.ball(34.0, 44.0, 24.0, 13.0, shell);
            c.ellipse(34.0, 49.0, 20.0, 5.0, shade(shell, -25));
            for (x, top) in [(24.0, 16.0), (36.0, 8.0), (48.0, 18.0)] {
                c.ball(x, top + 6.0, 7.0, 7.0, leaf);
            }
            c.ball(10.0, 40.0, 9.0, 8.0, skin);
            if face {
                eye(&mut c, 7.0, 38.0, 2.5);
                c.rect(2, 44, 6, 1, shade(skin, -70));
            }
        }
        "Kelpup" => {
            // A sea pup with floppy kelp ears and a fin tail.
            let fur = rgb(88, 160, 216);
            let kelp = rgb(72, 144, 96);
            let belly = rgb(200, 232, 248);
            c.poly(
                &[(44.0, 44.0), (58.0, 34.0), (56.0, 48.0), (46.0, 52.0)],
                shade(fur, -20),
            );
            c.ball(22.0, 56.0, 4.0, 4.0, shade(fur, -30));
            c.ball(40.0, 56.0, 4.0, 4.0, shade(fur, -30));
            c.ball(32.0, 46.0, 15.0, 11.0, fur);
            c.ellipse(30.0, 50.0, 8.0, 5.0, belly);
            c.ball(22.0, 32.0, 12.0, 11.0, fur);
            c.poly(
                &[(12.0, 26.0), (4.0, 40.0), (10.0, 42.0), (15.0, 30.0)],
                kelp,
            );
            c.poly(
                &[(30.0, 24.0), (38.0, 38.0), (32.0, 40.0), (27.0, 28.0)],
                kelp,
            );
            if face {
                eye(&mut c, 17.0, 31.0, 3.0);
                eye(&mut c, 26.0, 31.0, 3.0);
                c.ellipse(21.5, 37.0, 2.0, 1.5, BLACK);
            }
        }
        "Kelphound" => {
            // Kelpup grown into a lean sea hound with a dorsal fin and a mane of kelp.
            let fur = rgb(48, 96, 160);
            let kelp = rgb(56, 120, 80);
            let belly = rgb(168, 208, 232);
            c.poly(
                &[(46.0, 38.0), (62.0, 26.0), (60.0, 44.0), (48.0, 48.0)],
                shade(fur, -20),
            );
            c.rect(18, 46, 5, 12, shade(fur, -25));
            c.rect(42, 46, 5, 12, shade(fur, -25));
            c.poly(
                &[(30.0, 32.0), (40.0, 16.0), (44.0, 32.0)],
                rgb(120, 184, 232),
            );
            c.ball(34.0, 40.0, 18.0, 11.0, fur);
            c.ellipse(32.0, 46.0, 10.0, 4.0, belly);
            c.ball(16.0, 28.0, 11.0, 9.0, fur);
            c.ball(6.0, 32.0, 6.0, 4.0, fur);
            for (x, y) in [(22.0, 20.0), (26.0, 27.0), (24.0, 34.0)] {
                c.poly(&[(x, y), (x + 10.0, y + 4.0), (x + 2.0, y + 6.0)], kelp);
            }
            if face {
                eye(&mut c, 14.0, 26.0, 2.8);
                c.set(1, 31, BLACK);
                c.rect(2, 35, 8, 1, shade(fur, -70));
            }
        }
        "Sprigle" => {
            // A round seedling with two leaves on its head and stubby root feet.
            let body = rgb(144, 208, 112);
            let leaf = rgb(72, 160, 72);
            c.ball(24.0, 56.0, 4.0, 3.0, WOOD_MID);
            c.ball(40.0, 56.0, 4.0, 3.0, WOOD_MID);
            c.ball(32.0, 42.0, 16.0, 15.0, body);
            c.rect(31, 18, 2, 10, leaf);
            c.poly(&[(32.0, 20.0), (18.0, 12.0), (22.0, 22.0)], leaf);
            c.poly(&[(32.0, 18.0), (46.0, 8.0), (44.0, 20.0)], leaf);
            if face {
                eye(&mut c, 26.0, 40.0, 3.0);
                eye(&mut c, 38.0, 40.0, 3.0);
                c.ellipse(21.0, 46.0, 2.0, 1.2, rgb(240, 160, 176));
                c.ellipse(43.0, 46.0, 2.0, 1.2, rgb(240, 160, 176));
            }
        }
        "Petalynx" => {
            // Sprigle grown into a lynx with a ruff of petals and leaf-tufted ears.
            let fur = rgb(120, 192, 104);
            let petal = rgb(240, 144, 184);
            let leaf = rgb(56, 136, 64);
            c.poly(
                &[(46.0, 40.0), (60.0, 28.0), (62.0, 34.0), (50.0, 48.0)],
                fur,
            );
            c.rect(20, 46, 5, 12, shade(fur, -25));
            c.rect(42, 46, 5, 12, shade(fur, -25));
            c.ball(34.0, 40.0, 17.0, 11.0, fur);
            for k in 0..8 {
                let a = k as f32 * core::f32::consts::FRAC_PI_4;
                c.ellipse(
                    18.0 + a.cos() * 12.0,
                    30.0 + a.sin() * 11.0,
                    5.0,
                    5.0,
                    petal,
                );
            }
            c.ball(18.0, 30.0, 10.0, 9.0, fur);
            c.poly(&[(10.0, 24.0), (8.0, 8.0), (16.0, 20.0)], fur);
            c.poly(&[(21.0, 20.0), (28.0, 6.0), (28.0, 23.0)], fur);
            c.poly(&[(9.0, 12.0), (8.0, 4.0), (12.0, 10.0)], leaf);
            c.poly(&[(27.0, 10.0), (30.0, 2.0), (29.0, 12.0)], leaf);
            if face {
                eye(&mut c, 14.0, 29.0, 2.8);
                eye(&mut c, 23.0, 29.0, 2.8);
                c.ellipse(18.5, 35.0, 1.5, 1.0, rgb(176, 72, 96));
            }
        }
        "Frostbun" => {
            // A snow hare with frost-tipped ears and a powder-puff tail.
            let fur = rgb(240, 244, 252);
            let blue = rgb(136, 192, 232);
            c.ball(48.0, 46.0, 6.0, 6.0, fur);
            c.ball(22.0, 58.0, 6.0, 3.0, shade(fur, -30));
            c.ball(40.0, 58.0, 6.0, 3.0, shade(fur, -30));
            c.ball(32.0, 46.0, 14.0, 12.0, fur);
            c.ellipse(20.0, 14.0, 4.0, 10.0, fur);
            c.ellipse(31.0, 12.0, 4.0, 10.0, fur);
            c.ellipse(20.0, 7.0, 3.0, 3.5, blue);
            c.ellipse(31.0, 5.0, 3.0, 3.5, blue);
            c.ball(26.0, 30.0, 11.0, 10.0, fur);
            if face {
                eye(&mut c, 21.0, 29.0, 3.0);
                eye(&mut c, 31.0, 29.0, 3.0);
                c.ellipse(26.0, 35.0, 1.5, 1.0, rgb(232, 136, 160));
                c.ellipse(16.0, 34.0, 2.0, 1.2, rgb(240, 184, 200));
                c.ellipse(36.0, 34.0, 2.0, 1.2, rgb(240, 184, 200));
            }
        }
        "Joltoad" => {
            // A pond toad that stores lightning in the yellow sacs on its cheeks.
            let skin = rgb(64, 144, 200);
            let belly = rgb(200, 232, 240);
            let volt = rgb(248, 224, 72);
            c.ball(14.0, 56.0, 7.0, 4.0, shade(skin, -30));
            c.ball(50.0, 56.0, 7.0, 4.0, shade(skin, -30));
            c.ball(32.0, 44.0, 22.0, 14.0, skin);
            c.ellipse(32.0, 50.0, 13.0, 6.0, belly);
            c.ball(22.0, 28.0, 7.0, 7.0, skin);
            c.ball(42.0, 28.0, 7.0, 7.0, skin);
            c.ball(12.0, 40.0, 5.0, 4.0, volt);
            c.ball(52.0, 40.0, 5.0, 4.0, volt);
            c.poly(
                &[
                    (44.0, 34.0),
                    (50.0, 40.0),
                    (45.0, 41.0),
                    (49.0, 48.0),
                    (41.0, 40.0),
                    (46.0, 39.0),
                ],
                volt,
            );
            if face {
                eye(&mut c, 22.0, 27.0, 3.5);
                eye(&mut c, 42.0, 27.0, 3.5);
                c.rect(24, 38, 16, 1, shade(skin, -70));
            }
        }
        "Emberam" => {
            // A ram with curled stone horns and a fleece that smoulders like coals.
            let wool = rgb(216, 96, 56);
            let ember = rgb(248, 176, 64);
            let horn = rgb(168, 144, 120);
            let hide = rgb(96, 64, 56);
            for (x, top) in [(20, 48), (28, 50), (40, 50), (48, 48)] {
                c.rect(x, top, 4, 58 - top, hide);
            }
            for (x, y, r) in [
                (22.0, 36.0, 9.0),
                (34.0, 32.0, 10.0),
                (46.0, 36.0, 9.0),
                (28.0, 44.0, 9.0),
                (42.0, 44.0, 9.0),
            ] {
                c.ball(x, y, r, r, wool);
            }
            for (x, y) in [(26.0, 30.0), (38.0, 28.0), (47.0, 34.0), (33.0, 42.0)] {
                c.ellipse(x, y, 2.5, 2.0, ember);
            }
            c.ball(14.0, 34.0, 8.0, 9.0, hide);
            c.ellipse(19.0, 26.0, 7.0, 6.0, horn);
            c.ellipse(19.0, 26.0, 3.5, 3.0, shade(horn, -40));
            if face {
                eye(&mut c, 11.0, 33.0, 2.5);
                c.set(7, 39, BLACK);
            }
        }
        "Salamagma" => {
            // Infernewt fully grown: a great fire drake-newt rearing up on its hind legs, with
            // leathery wings, horns, a blazing tail tip and magma glowing through its hide.
            let body = rgb(152, 48, 44);
            let belly = rgb(240, 176, 120);
            let flame = rgb(248, 152, 48);
            let wing = rgb(96, 40, 56);
            c.poly(
                &[
                    (36.0, 24.0),
                    (60.0, 6.0),
                    (57.0, 18.0),
                    (63.0, 24.0),
                    (53.0, 29.0),
                    (57.0, 35.0),
                    (42.0, 38.0),
                ],
                wing,
            );
            c.poly(
                &[
                    (40.0, 48.0),
                    (56.0, 46.0),
                    (61.0, 36.0),
                    (60.0, 52.0),
                    (44.0, 57.0),
                ],
                shade(body, -20),
            );
            c.ellipse(61.0, 32.0, 3.0, 6.0, flame);
            c.ellipse(61.0, 33.0, 1.5, 3.5, YELLOW);
            c.ball(24.0, 56.0, 7.0, 6.0, shade(body, -30));
            c.ball(42.0, 56.0, 7.0, 6.0, shade(body, -30));
            c.ball(32.0, 40.0, 15.0, 17.0, body);
            c.ellipse(28.0, 44.0, 8.0, 11.0, belly);
            c.ball(19.0, 44.0, 4.0, 6.0, body);
            c.ball(18.0, 18.0, 12.0, 10.0, body);
            c.poly(&[(20.0, 10.0), (30.0, 0.0), (26.0, 12.0)], belly);
            c.poly(&[(11.0, 10.0), (15.0, 1.0), (18.0, 11.0)], belly);
            for (x, y, r) in [
                (41.0, 30.0, 2.5),
                (44.0, 41.0, 2.0),
                (38.0, 51.0, 2.0),
                (26.0, 22.0, 2.0),
            ] {
                c.ellipse(x, y, r, r * 0.8, flame);
                c.ellipse(x - 0.5, y - 0.5, r * 0.45, r * 0.4, YELLOW);
            }
            if face {
                eye(&mut c, 13.0, 17.0, 3.0);
                c.rect(6, 24, 9, 1, shade(body, -80));
            }
        }
        "Tempestide" => {
            // Tidalisk fully grown: a great sea serpent in heavy coils, crowned with ice
            // crystals, with an icy tail fin and a frosted belly.
            let body = rgb(48, 104, 192);
            let belly = rgb(200, 232, 248);
            let ice = rgb(152, 216, 240);
            c.ball(38.0, 52.0, 24.0, 10.0, shade(body, -10));
            c.ellipse(38.0, 56.0, 18.0, 3.0, belly);
            c.ball(45.0, 40.0, 14.0, 9.0, body);
            c.poly(&[(56.0, 46.0), (63.0, 26.0), (60.0, 50.0)], ice);
            c.ball(26.0, 32.0, 10.0, 15.0, body);
            c.ellipse(22.0, 36.0, 4.0, 10.0, belly);
            c.ball(20.0, 14.0, 13.0, 10.0, body);
            for (x, y, h) in [(22.0, 6.0, 7.0), (30.0, 7.0, 8.0), (38.0, 12.0, 7.0)] {
                c.poly(
                    &[(x - 3.0, y + 3.0), (x + 2.0, y - h), (x + 4.0, y + 3.0)],
                    ice,
                );
                c.poly(
                    &[(x + 1.0, y + 3.0), (x + 2.0, y - h), (x + 4.0, y + 3.0)],
                    WHITE,
                );
            }
            c.poly(&[(34.0, 24.0), (44.0, 20.0), (38.0, 32.0)], ice);
            if face {
                eye(&mut c, 14.0, 13.0, 3.5);
                eye(&mut c, 25.0, 13.0, 3.0);
                c.rect(9, 20, 8, 1, shade(body, -80));
            }
        }
        "Montolith" => {
            // Bouldrum fully grown: a walking mountain, a snow-capped peak rising from its
            // back, moss in its cracks and fists like boulders.
            let rock = rgb(120, 112, 108);
            let moss = rgb(96, 136, 72);
            let snow = rgb(232, 240, 248);
            c.ball(18.0, 58.0, 9.0, 6.0, shade(rock, -30));
            c.ball(46.0, 58.0, 9.0, 6.0, shade(rock, -30));
            c.poly(&[(18.0, 28.0), (40.0, 1.0), (62.0, 30.0)], shade(rock, -20));
            c.poly(
                &[
                    (33.0, 10.0),
                    (40.0, 1.0),
                    (47.0, 10.0),
                    (43.0, 8.0),
                    (40.0, 11.0),
                    (37.0, 8.0),
                ],
                snow,
            );
            c.ball(32.0, 39.0, 23.0, 19.0, rock);
            c.ellipse(46.0, 30.0, 5.0, 2.5, moss);
            c.ellipse(22.0, 50.0, 5.0, 2.0, moss);
            c.ball(7.0, 46.0, 7.0, 9.0, shade(rock, 10));
            c.ball(57.0, 46.0, 7.0, 9.0, shade(rock, 10));
            c.poly(
                &[(44.0, 36.0), (50.0, 46.0), (48.0, 47.0), (42.0, 37.0)],
                shade(rock, -50),
            );
            if face {
                eye(&mut c, 25.0, 36.0, 3.0);
                eye(&mut c, 37.0, 36.0, 3.0);
                c.rect(20, 30, 8, 2, BLACK);
                c.rect(34, 30, 8, 2, BLACK);
                c.rect(26, 44, 10, 1, BLACK);
            }
        }
        "Forestudo" => {
            // Groveshell fully grown: a tortoise as big as a hill, a forest of three trees on
            // its shell and rocky plates on its legs.
            let shell = rgb(112, 88, 60);
            let skin = rgb(136, 160, 92);
            let leaf = rgb(64, 140, 68);
            c.ball(14.0, 57.0, 7.0, 6.0, skin);
            c.ball(48.0, 57.0, 7.0, 6.0, skin);
            for (x, top) in [(18, 10), (32, 2), (46, 8), (56, 18)] {
                c.rect(x - 1, top + 8, 3, 34 - (top + 8), WOOD_DARK);
            }
            c.ball(34.0, 44.0, 27.0, 14.0, shell);
            c.ellipse(34.0, 50.0, 22.0, 5.0, shade(shell, -25));
            for (x, top, r) in [
                (18.0, 10.0, 8.0),
                (32.0, 2.0, 9.0),
                (46.0, 8.0, 8.0),
                (56.0, 18.0, 6.0),
            ] {
                c.ball(x, top + 6.0, r, r, leaf);
            }
            c.ball(8.0, 40.0, 9.0, 8.0, skin);
            if face {
                eye(&mut c, 5.0, 38.0, 2.5);
                c.rect(0, 44, 6, 1, shade(skin, -70));
            }
        }
        "Galvanox" => {
            // Stormkite fully grown: a thunderbird with wide jagged wings, a crest of
            // lightning and a long forked tail.
            let body = rgb(248, 216, 64);
            let wing = rgb(48, 64, 144);
            let bolt = rgb(248, 248, 168);
            c.poly(
                &[
                    (34.0, 28.0),
                    (62.0, 0.0),
                    (58.0, 14.0),
                    (64.0, 16.0),
                    (56.0, 26.0),
                    (62.0, 30.0),
                    (40.0, 40.0),
                ],
                shade(wing, -20),
            );
            c.poly(
                &[
                    (36.0, 46.0),
                    (54.0, 63.0),
                    (44.0, 56.0),
                    (36.0, 63.0),
                    (30.0, 50.0),
                ],
                wing,
            );
            c.ball(32.0, 38.0, 13.0, 16.0, body);
            c.ellipse(30.0, 42.0, 6.0, 9.0, bolt);
            c.ball(24.0, 18.0, 10.0, 9.0, body);
            c.poly(
                &[
                    (28.0, 11.0),
                    (22.0, 0.0),
                    (28.0, 3.0),
                    (34.0, 0.0),
                    (32.0, 6.0),
                    (38.0, 4.0),
                    (32.0, 12.0),
                ],
                bolt,
            );
            c.poly(
                &[
                    (30.0, 32.0),
                    (2.0, 14.0),
                    (10.0, 28.0),
                    (0.0, 32.0),
                    (8.0, 38.0),
                    (2.0, 44.0),
                    (26.0, 46.0),
                ],
                wing,
            );
            c.poly(&[(12.0, 26.0), (22.0, 32.0), (10.0, 34.0)], body);
            if face {
                eye(&mut c, 20.0, 17.0, 3.0);
                c.poly(
                    &[(15.0, 19.0), (5.0, 21.0), (15.0, 24.0)],
                    rgb(232, 136, 48),
                );
            }
        }
        "Drakonarch" => {
            // Drakoryn fully grown: a dragon king with vast wings, a crown of horns, a long
            // tail ending in a flame and a golden chest.
            let scale = rgb(64, 72, 184);
            let belly = rgb(240, 216, 120);
            let wing = rgb(120, 72, 176);
            c.poly(
                &[
                    (28.0, 26.0),
                    (60.0, 0.0),
                    (64.0, 18.0),
                    (58.0, 20.0),
                    (63.0, 32.0),
                    (44.0, 40.0),
                ],
                shade(wing, -30),
            );
            c.poly(
                &[(40.0, 46.0), (62.0, 44.0), (62.0, 54.0), (40.0, 56.0)],
                scale,
            );
            c.poly(
                &[(58.0, 38.0), (64.0, 40.0), (63.0, 50.0)],
                rgb(232, 120, 72),
            );
            c.ball(22.0, 58.0, 6.0, 5.0, shade(scale, -30));
            c.ball(42.0, 58.0, 6.0, 5.0, shade(scale, -30));
            c.ball(32.0, 42.0, 17.0, 16.0, scale);
            c.ellipse(29.0, 46.0, 9.0, 11.0, belly);
            c.poly(
                &[(16.0, 34.0), (12.0, 18.0), (24.0, 16.0), (30.0, 32.0)],
                scale,
            );
            c.ball(17.0, 14.0, 11.0, 8.0, scale);
            c.ball(7.0, 17.0, 6.0, 4.0, scale);
            for (bx, tx, ty) in [(12.0, 10.0, 0.0), (18.0, 20.0, 0.0), (24.0, 32.0, 2.0)] {
                c.poly(&[(bx - 3.0, 9.0), (tx, ty), (bx + 3.0, 9.0)], belly);
            }
            c.poly(
                &[
                    (34.0, 32.0),
                    (56.0, 8.0),
                    (58.0, 22.0),
                    (52.0, 24.0),
                    (55.0, 36.0),
                    (40.0, 42.0),
                ],
                wing,
            );
            if face {
                eye(&mut c, 14.0, 13.0, 2.5);
                c.set(3, 16, BLACK);
                c.rect(2, 20, 9, 1, shade(scale, -80));
            }
        }
        "Panoptis" => {
            // Oracleye fully grown: a great eye in a crown of petal-wings, with six crystals
            // circling it.
            let body = rgb(216, 120, 176);
            let wing = rgb(248, 216, 240);
            let gem = rgb(152, 112, 232);
            c.poly(&[(30.0, 30.0), (0.0, 4.0), (6.0, 40.0)], wing);
            c.poly(&[(34.0, 30.0), (64.0, 4.0), (58.0, 40.0)], wing);
            c.poly(&[(28.0, 26.0), (20.0, 2.0), (36.0, 22.0)], shade(wing, -20));
            c.poly(&[(36.0, 26.0), (44.0, 2.0), (28.0, 22.0)], shade(wing, -20));
            c.poly(
                &[(26.0, 48.0), (32.0, 63.0), (38.0, 48.0)],
                shade(body, -30),
            );
            c.ball(32.0, 34.0, 18.0, 18.0, body);
            for (x, y) in [
                (8.0, 46.0),
                (16.0, 56.0),
                (32.0, 60.0),
                (48.0, 56.0),
                (56.0, 46.0),
                (32.0, 8.0),
            ] {
                c.ball(x, y, 3.5, 3.5, gem);
            }
            if face {
                c.ellipse(32.0, 34.0, 11.0, 10.0, WHITE);
                c.ellipse(33.0, 35.0, 6.5, 7.0, rgb(112, 56, 168));
                c.ellipse(33.0, 35.0, 3.0, 3.5, BLACK);
                c.set(30, 31, WHITE);
                c.set(31, 31, WHITE);
            }
        }
        "Rimecrown" => {
            // Glacirn fully grown: a walrus-like ice king with steel-plated tusks and a crown
            // of glacier spikes.
            let fur = rgb(200, 220, 240);
            let shadow = rgb(136, 176, 208);
            let ice = rgb(112, 192, 228);
            let steel = rgb(176, 184, 200);
            for (x, h) in [
                (24.0, 16.0),
                (32.0, 22.0),
                (40.0, 26.0),
                (48.0, 20.0),
                (55.0, 14.0),
            ] {
                c.poly(&[(x - 5.0, 28.0), (x, 28.0 - h), (x + 5.0, 28.0)], ice);
                c.poly(
                    &[(x, 28.0), (x, 28.0 - h), (x + 5.0, 28.0)],
                    shade(ice, -30),
                );
            }
            c.poly(
                &[(46.0, 44.0), (63.0, 36.0), (63.0, 54.0), (46.0, 56.0)],
                shadow,
            );
            c.ball(34.0, 42.0, 26.0, 17.0, fur);
            c.ball(15.0, 32.0, 14.0, 12.0, fur);
            c.ellipse(20.0, 58.0, 8.0, 3.0, shadow);
            c.ellipse(44.0, 58.0, 8.0, 3.0, shadow);
            if face {
                c.poly(&[(7.0, 38.0), (11.0, 38.0), (9.0, 54.0)], steel);
                c.poly(&[(18.0, 38.0), (22.0, 38.0), (20.0, 54.0)], steel);
                eye(&mut c, 9.0, 29.0, 3.0);
                eye(&mut c, 20.0, 29.0, 3.0);
                c.ellipse(14.5, 36.0, 3.0, 2.0, BLACK);
            }
        }
        "Umbravyn" => {
            // Nightrook fully grown: a great raven of the dark with a crown of plumes, a long
            // tattered cape and red eyes.
            let feather = rgb(52, 44, 76);
            let light = rgb(96, 84, 128);
            let beak = rgb(232, 184, 72);
            c.poly(
                &[
                    (34.0, 28.0),
                    (64.0, 8.0),
                    (58.0, 22.0),
                    (64.0, 28.0),
                    (56.0, 36.0),
                    (62.0, 42.0),
                    (40.0, 50.0),
                ],
                shade(feather, -20),
            );
            c.poly(
                &[
                    (32.0, 50.0),
                    (52.0, 63.0),
                    (40.0, 60.0),
                    (30.0, 63.0),
                    (24.0, 56.0),
                ],
                feather,
            );
            c.ball(32.0, 40.0, 15.0, 16.0, feather);
            c.ellipse(28.0, 44.0, 7.0, 9.0, light);
            c.ball(24.0, 20.0, 11.0, 10.0, feather);
            for (bx, tx, ty) in [(22.0, 24.0, 0.0), (28.0, 34.0, 2.0), (32.0, 42.0, 8.0)] {
                c.poly(&[(bx - 3.0, 14.0), (tx, ty), (bx + 3.0, 14.0)], feather);
            }
            c.ball(26.0, 59.0, 3.0, 2.0, beak);
            c.ball(36.0, 59.0, 3.0, 2.0, beak);
            if face {
                c.poly(&[(15.0, 20.0), (2.0, 24.0), (15.0, 27.0)], beak);
                c.ellipse(20.0, 18.0, 3.0, 2.5, rgb(232, 64, 64));
                c.set(19, 18, BLACK);
                c.rect(15, 14, 9, 1, BLACK);
            }
        }
        "Bladewasp" => {
            // Thimblade fully grown: a steel-armoured hornet with four blade wings, sabre
            // forelegs and a stinger.
            let shell = rgb(160, 168, 192);
            let body = rgb(112, 152, 56);
            let blade = rgb(220, 228, 240);
            let stripe = rgb(56, 64, 88);
            c.poly(
                &[(30.0, 26.0), (50.0, 0.0), (54.0, 6.0), (36.0, 30.0)],
                blade,
            );
            c.poly(
                &[(36.0, 28.0), (62.0, 10.0), (63.0, 16.0), (40.0, 32.0)],
                shade(blade, -30),
            );
            c.poly(&[(52.0, 48.0), (63.0, 56.0), (50.0, 54.0)], stripe);
            c.ball(42.0, 44.0, 14.0, 10.0, shell);
            for x in [38, 44, 50] {
                c.rect(x, 36, 2, 17, stripe);
            }
            c.ball(26.0, 38.0, 9.0, 10.0, shell);
            for x in [20, 28, 36] {
                c.rect(x, 48, 2, 12, shade(body, -30));
            }
            c.ball(14.0, 28.0, 9.0, 8.0, body);
            c.poly(&[(12.0, 21.0), (6.0, 10.0), (14.0, 20.0)], body);
            c.poly(&[(18.0, 21.0), (20.0, 8.0), (21.0, 21.0)], body);
            c.poly(
                &[(6.0, 44.0), (0.0, 20.0), (4.0, 19.0), (10.0, 42.0)],
                blade,
            );
            c.poly(
                &[(20.0, 46.0), (14.0, 22.0), (18.0, 21.0), (24.0, 44.0)],
                blade,
            );
            if face {
                eye(&mut c, 10.0, 27.0, 2.5);
                eye(&mut c, 17.0, 27.0, 2.5);
            }
        }
        "Abyssound" => {
            // Kelphound fully grown: a great hound of the deep, with a mane of dark kelp, a
            // tall fin, a fish tail and glowing marks.
            let fur = rgb(36, 64, 128);
            let kelp = rgb(48, 104, 72);
            let belly = rgb(152, 192, 224);
            let glow = rgb(120, 232, 216);
            c.poly(
                &[(46.0, 36.0), (64.0, 20.0), (62.0, 46.0), (48.0, 50.0)],
                shade(fur, -20),
            );
            c.rect(16, 46, 6, 13, shade(fur, -25));
            c.rect(42, 46, 6, 13, shade(fur, -25));
            c.poly(
                &[(28.0, 32.0), (40.0, 8.0), (46.0, 32.0)],
                rgb(96, 160, 216),
            );
            c.ball(34.0, 40.0, 20.0, 12.0, fur);
            c.ellipse(32.0, 47.0, 11.0, 4.0, belly);
            for (x, y) in [(36.0, 36.0), (44.0, 40.0), (28.0, 38.0)] {
                c.ellipse(x, y, 2.0, 1.5, glow);
            }
            c.ball(14.0, 26.0, 12.0, 10.0, fur);
            c.ball(4.0, 30.0, 6.0, 4.0, fur);
            for (x, y) in [(20.0, 14.0), (24.0, 21.0), (26.0, 28.0), (22.0, 35.0)] {
                c.poly(&[(x, y), (x + 12.0, y + 4.0), (x + 2.0, y + 7.0)], kelp);
            }
            if face {
                eye(&mut c, 12.0, 24.0, 2.8);
                c.set(0, 29, BLACK);
                c.rect(1, 33, 9, 1, shade(fur, -70));
                c.set(4, 34, WHITE);
                c.set(7, 34, WHITE);
            }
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
    let sprite = character_frame(&look("player"), Dir::Down, false, false);
    let mut c = Canvas::new(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            c.set(x, y, sprite.get(x / 4, y / 4));
        }
    }
    c.save(&root.join("assets/portrait.png"));
}

// ---------------------------------------------------------------- region map

/// The region map behind the start menu's Map: land around game.json's `region_map` pins,
/// coloured by each pin's biome, with roads joining the pins in order, all in the sea. It is
/// built from whole 8x8 tiles that repeat, so it needs few distinct tiles. The game puts the
/// town markers over it.
fn region_map(root: &Path) {
    let json = read_json(&root.join("content/data/game.json"));
    let pins: Vec<(i32, i32, String)> = json["region_map"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["x"].as_i64().unwrap() as i32,
                p["y"].as_i64().unwrap() as i32,
                p["biome"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    const W: i32 = 30;
    const H: i32 = 20;
    // Road connections per tile: 1 up, 2 right, 4 down, 8 left.
    let mut road = vec![0u8; (W * H) as usize];
    let link = |road: &mut Vec<u8>, (x, y): (i32, i32), (nx, ny): (i32, i32)| {
        let (a, b) = match (nx - x, ny - y) {
            (0, -1) => (1, 4),
            (1, 0) => (2, 8),
            (0, 1) => (4, 1),
            _ => (8, 2),
        };
        road[(y * W + x) as usize] |= a;
        road[(ny * W + nx) as usize] |= b;
    };
    for pair in pins.windows(2) {
        let (mut x, mut y) = (pair[0].0, pair[0].1);
        let (bx, by) = (pair[1].0, pair[1].1);
        // Across, then up or down.
        while x != bx {
            let nx = x + (bx - x).signum();
            link(&mut road, (x, y), (nx, y));
            x = nx;
        }
        while y != by {
            let ny = y + (by - y).signum();
            link(&mut road, (x, y), (x, ny));
            y = ny;
        }
    }
    // Each tile's biome: the nearest pin's, or the sea beyond a ragged coast.
    let biome_at = |x: i32, y: i32| -> Option<&str> {
        let (d, b) = pins
            .iter()
            .map(|(px, py, b)| {
                let (dx, dy) = ((x - px) as f32, (y - py) as f32);
                ((dx * dx + dy * dy).sqrt(), b.as_str())
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        let reach = 2.4 + (hash(x, y, 7) % 4) as f32 * 0.35;
        (y < 16 && (d <= reach || road[(y * W + x) as usize] != 0)).then_some(b)
    };
    let ground = |b: Option<&str>, x: i32, y: i32| -> C {
        // Small repeating patterns, the same in every tile.
        let dot = |pts: &[(i32, i32)]| pts.contains(&(x, y));
        match b {
            None => {
                if dot(&[(1, 2), (2, 2), (5, 6), (6, 6)]) {
                    WATER_LIGHT
                } else {
                    WATER
                }
            }
            Some("forest") => {
                if dot(&[
                    (2, 1),
                    (1, 2),
                    (2, 2),
                    (3, 2),
                    (6, 5),
                    (5, 6),
                    (6, 6),
                    (7, 6),
                ]) {
                    GRASS_DARK
                } else if dot(&[(2, 3), (6, 7)]) {
                    WOOD_DARK
                } else {
                    DEEP_GREEN
                }
            }
            Some("mountain") => {
                if dot(&[(3, 2), (2, 3), (6, 6)]) {
                    CLIFF_LIGHT
                } else if dot(&[(4, 3), (1, 4), (5, 4), (7, 7)]) {
                    CLIFF_DARK
                } else {
                    CLIFF
                }
            }
            Some("snow") => {
                if dot(&[(2, 2), (6, 5)]) {
                    SNOW_SHADE
                } else if dot(&[(1, 1), (5, 4)]) {
                    WHITE
                } else {
                    SNOW
                }
            }
            Some("beach") => {
                if dot(&[(2, 2), (6, 6)]) {
                    PATH
                } else {
                    SAND
                }
            }
            Some("marsh") => {
                if dot(&[(1, 2), (2, 2), (3, 2), (5, 6), (6, 6)]) {
                    BOG
                } else if dot(&[(6, 1), (1, 5)]) {
                    GRASS_DARK
                } else {
                    MUD
                }
            }
            Some("desert") => {
                if dot(&[
                    (0, 3),
                    (1, 2),
                    (2, 2),
                    (3, 3),
                    (4, 7),
                    (5, 6),
                    (6, 6),
                    (7, 7),
                ]) {
                    PATH
                } else {
                    PATH_LIGHT
                }
            }
            Some("red") => {
                if dot(&[(2, 2), (3, 2), (6, 6)]) {
                    RED_ROCK
                } else if dot(&[(2, 1)]) {
                    PATH_LIGHT
                } else {
                    RED_ROCK_LIGHT
                }
            }
            _ => {
                if dot(&[(2, 1), (6, 5)]) {
                    GRASS_DARK
                } else if dot(&[(1, 5)]) {
                    GRASS_LIGHT
                } else {
                    GRASS
                }
            }
        }
    };
    let mut c = Canvas::new(W as u32 * 8, H as u32 * 8);
    for ty in 0..H {
        for tx in 0..W {
            let b = biome_at(tx, ty);
            let mask = road[(ty * W + tx) as usize];
            // Sea next to land gets a line of surf along that side.
            let land = |dx: i32, dy: i32| {
                let (nx, ny) = (tx + dx, ty + dy);
                (0..W).contains(&nx) && (0..H).contains(&ny) && biome_at(nx, ny).is_some()
            };
            let surf = [land(0, -1), land(1, 0), land(0, 1), land(-1, 0)];
            for y in 0..8 {
                for x in 0..8 {
                    let mut col = ground(b, x, y);
                    if b.is_none()
                        && ((surf[0] && y == 0)
                            || (surf[1] && x == 7)
                            || (surf[2] && y == 7)
                            || (surf[3] && x == 0))
                    {
                        col = WATER_LIGHT;
                    }
                    // A road two pixels wide with dark edges, from the middle out to each
                    // connected side.
                    let reach = |dir: u8| mask & dir != 0;
                    let along_v = (2..=5).contains(&x)
                        && ((y <= 4 && reach(1)) || (y >= 3 && reach(4)) || (3..=4).contains(&y));
                    let along_h = (2..=5).contains(&y)
                        && ((x >= 3 && reach(2)) || (x <= 4 && reach(8)) || (3..=4).contains(&x));
                    if mask != 0 && (along_v || along_h) {
                        let core_v = (3..=4).contains(&x)
                            && ((y <= 4 && reach(1))
                                || (y >= 3 && reach(4))
                                || (3..=4).contains(&y));
                        let core_h = (3..=4).contains(&y)
                            && ((x >= 3 && reach(2))
                                || (x <= 4 && reach(8))
                                || (3..=4).contains(&x));
                        col = if core_v || core_h {
                            WALL_LIGHT
                        } else {
                            WOOD_MID
                        };
                    }
                    c.set(tx * 8 + x, ty * 8 + y, col);
                }
            }
        }
    }
    c.save(&root.join("assets/region_map.png"));
}

/// The background art shares one 256-colour palette, of which the game keeps the top three
/// banks for text (see game/src/gfx.rs), so the images may use 208 colours between them.
/// The background images, which share one 256-colour palette in the game.
/// The battle backdrops. Each has a palette of its own with ui.png (`include_background_gfx!`
/// in game/src/gfx.rs), as does the region map; each area of the overworld has one too (see
/// `area_tilesets`).
const BACKDROPS: [&str; 18] = [
    "battle_bg",
    "battle_bg_mountain",
    "battle_bg_snow",
    "battle_bg_beach",
    "battle_bg_marsh",
    "battle_bg_desert",
    "battle_bg_canyon",
    "battle_bg_dusk",
    "battle_bg_indoor",
    "battle_bg_neon_orange",
    "battle_bg_neon_cyan",
    "battle_bg_neon_violet",
    "battle_bg_neon_pink",
    "battle_bg_neon_red",
    "battle_bg_neon_gold",
    "battle_bg_neon_green",
    "battle_bg_neon_blue",
    "battle_bg_neon_ice",
];

/// Each palette's images (besides ui.png, which is in all of them and keeps its colours).
fn palettes() -> Vec<(&'static str, &'static str)> {
    let mut v = vec![("menu", "region_map")];
    v.extend(BACKDROPS.iter().map(|b| (*b, *b)));
    v
}

/// The weighted distance between two colours that colour merging minimises.
fn colour_distance(a: C, b: C) -> u64 {
    let d = |i: usize| (a[i] as i64 - b[i] as i64).pow(2) as u64;
    2 * d(0) + 4 * d(1) + 3 * d(2)
}

/// Writes `assets/tilesets/<pin>.png` for each region-map pin: assets/tileset.png (which keeps
/// every colour) reduced to a palette of its own that, with ui.png's colours, fits in 207.
/// A colour's weight is how often it shows on that area's maps (a map's pin is the pin whose
/// map id is the longest prefix of the map's id, as in content/build.rs), so colours only in
/// tiles the area never uses go first, and the rest merge where it shows least.
fn area_tilesets(root: &Path) {
    use std::collections::{HashMap, HashSet};
    let tiles_json = read_json(&root.join("content/data/tileset.json"));
    let tiles = tiles_json["tiles"].as_array().unwrap();
    let char_of: HashMap<char, usize> = tiles
        .iter()
        .enumerate()
        .map(|(i, t)| (t["char"].as_str().unwrap().chars().next().unwrap(), i))
        .collect();
    let name_of: HashMap<&str, usize> = tiles
        .iter()
        .enumerate()
        .map(|(i, t)| (t["name"].as_str().unwrap(), i))
        .collect();
    let game = read_json(&root.join("content/data/game.json"));
    let pins: Vec<String> = game["region_map"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["map"].as_str().unwrap().to_owned())
        .collect();
    let mut usage = vec![vec![0u64; tiles.len()]; pins.len()];
    for map in game["maps"].as_array().unwrap() {
        let id = map.as_str().unwrap();
        let Some(pin) = pins
            .iter()
            .enumerate()
            .filter(|(_, p)| id.starts_with(p.as_str()))
            .max_by_key(|(_, p)| p.len())
            .map(|(i, _)| i)
        else {
            continue;
        };
        let m = read_json(&root.join(format!("content/data/maps/{id}.json")));
        for row in m["layout"].as_array().unwrap() {
            for c in row.as_str().unwrap().chars() {
                usage[pin][char_of[&c]] += 1;
            }
        }
        // The border fills the screen beyond the map's edges.
        let border = m["border"].as_str().unwrap_or("T");
        let b = name_of
            .get(border)
            .copied()
            .unwrap_or_else(|| char_of[&border.chars().next().unwrap()]);
        usage[pin][b] += 300;
    }
    let master = image::open(root.join("assets/tileset.png"))
        .unwrap()
        .to_rgba8();
    // Only the UI drawn over the map keeps its colours in an area's palette: boxes, the
    // highlight, the exp and HP bars. Pages with type badges and the like switch to the
    // battle palette (`Ctx::full_ui` in the game), so their colours may merge away here.
    let ui_img = image::open(root.join("assets/ui.png")).unwrap().to_rgba8();
    let over_map = |t: u32| t < 10 || (39..124).contains(&t);
    let ui: HashSet<C> = ui_img
        .enumerate_pixels()
        .filter(|(x, y, p)| p.0[3] == 255 && over_map(y / 8 * 10 + x / 8))
        .map(|(.., p)| p.0)
        .collect();
    let ui_rest: HashSet<C> = ui_img
        .pixels()
        .filter(|p| p.0[3] == 255 && !ui.contains(&p.0))
        .map(|p| p.0)
        .collect();
    // Each tile's colours, with their pixel counts.
    let tile_colours: Vec<HashMap<C, u64>> = (0..tiles.len() as u32)
        .map(|t| {
            let mut m = HashMap::new();
            for y in t * 16..t * 16 + 16 {
                for x in 0..16 {
                    let p = master.get_pixel(x, y).0;
                    if p[3] == 255 {
                        *m.entry(p).or_default() += 1;
                    }
                }
            }
            m
        })
        .collect();
    fs::create_dir_all(root.join("assets/tilesets")).unwrap();
    for (pin, name) in pins.iter().enumerate() {
        let mut weight: HashMap<C, u64> = HashMap::new();
        for (t, colours) in tile_colours.iter().enumerate() {
            for (&c, &n) in colours {
                *weight.entry(c).or_default() += n * usage[pin][t];
            }
        }
        for &c in &ui_rest {
            weight.entry(c).or_insert(0);
        }
        for &c in &ui {
            weight.insert(c, u64::MAX / 4);
        }
        let mut into: HashMap<C, C> = HashMap::new();
        let mut colours: Vec<C> = weight.keys().copied().collect();
        // Colours this area never shows go first, straight into the nearest colour it does.
        let (shown, unseen): (Vec<C>, Vec<C>) = colours.iter().partition(|c| weight[*c] > 0);
        if colours.len() > 207 {
            for c in unseen {
                let to = *shown
                    .iter()
                    .min_by_key(|&&s| colour_distance(c, s))
                    .unwrap();
                into.insert(c, to);
            }
            colours = shown;
        }
        // Then the colour that costs least to lose, into its nearest, until they fit.
        while colours.len() > 207 {
            let mut best: Option<(u64, usize, usize)> = None;
            for (i, &a) in colours.iter().enumerate() {
                if ui.contains(&a) {
                    continue;
                }
                let (j, d) = colours
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != i)
                    .map(|(j, &b)| (j, colour_distance(a, b)))
                    .min_by_key(|&(_, d)| d)
                    .unwrap();
                let cost = weight[&a].saturating_mul(d);
                if best.is_none_or(|(c, ..)| cost < c) {
                    best = Some((cost, i, j));
                }
            }
            let (_, i, j) = best.expect("only the UI's colours are left");
            let (a, b) = (colours[i], colours[j]);
            let w = weight[&a];
            *weight.get_mut(&b).unwrap() = weight[&b].saturating_add(w);
            into.insert(a, b);
            colours.swap_remove(i);
        }
        let resolve = |mut c: C| {
            while let Some(&n) = into.get(&c) {
                c = n;
            }
            c
        };
        let mut img = master.clone();
        for p in img.pixels_mut().filter(|p| p.0[3] == 255) {
            p.0 = resolve(p.0);
        }
        // The area's own copy of ui.png, in the same palette: the UI over the map is exact,
        // the rest (only shown with the battle palette) is crushed.
        let mut ui_copy = ui_img.clone();
        for p in ui_copy.pixels_mut().filter(|p| p.0[3] == 255) {
            p.0 = resolve(p.0);
        }
        ui_copy
            .save(root.join(format!("assets/tilesets/{name}_ui.png")))
            .unwrap();
        img.save(root.join(format!("assets/tilesets/{name}.png")))
            .unwrap();
        let used: usize = tile_colours
            .iter()
            .enumerate()
            .filter(|(t, _)| usage[pin][*t] > 0)
            .flat_map(|(_, m)| m.keys())
            .collect::<HashSet<_>>()
            .len();
        println!(
            "{name}: {} colours on its maps, {} in its palette",
            used,
            colours.len()
        );
    }
}

/// Merges colours across the background images until they fit the palette (fewer than 208;
/// the top banks are the text's). Each step folds the colour that costs least to lose (its
/// pixel count times its distance from the nearest other colour) into that nearest colour.
/// The UI's colours are kept exactly. This lets the art use any colours it likes.
fn reduce_background_colours(root: &Path, label: &str, names: &[&str]) {
    use std::collections::HashMap;
    let mut images: Vec<(PathBuf, RgbaImage)> = names
        .iter()
        .map(|name| {
            let path = root.join(format!("assets/{name}.png"));
            let img = image::open(&path).unwrap().to_rgba8();
            (path, img)
        })
        .collect();
    let mut counts: HashMap<C, u64> = HashMap::new();
    for (_, img) in &images {
        for p in img.pixels().filter(|p| p.0[3] == 255) {
            *counts.entry(p.0).or_default() += 1;
        }
    }
    // ui.png is first in each group.
    let pinned: std::collections::HashSet<C> = images[0]
        .1
        .pixels()
        .filter(|p| p.0[3] == 255)
        .map(|p| p.0)
        .collect();
    let before = counts.len();
    let dist = |a: C, b: C| -> u64 {
        let d = |i: usize| (a[i] as i64 - b[i] as i64).pow(2) as u64;
        2 * d(0) + 4 * d(1) + 3 * d(2)
    };
    let mut colours: Vec<C> = counts.keys().copied().collect();
    let mut into: HashMap<C, C> = HashMap::new();
    while colours.len() > 207 {
        let mut best: Option<(u64, usize, usize)> = None;
        for (i, &a) in colours.iter().enumerate() {
            if pinned.contains(&a) {
                continue;
            }
            let (j, d) = colours
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .map(|(j, &b)| (j, dist(a, b)))
                .min_by_key(|&(_, d)| d)
                .unwrap();
            let cost = counts[&a] * d;
            if best.is_none_or(|(c, ..)| cost < c) {
                best = Some((cost, i, j));
            }
        }
        let (_, i, j) = best.expect("only pinned colours are left");
        let (a, b) = (colours[i], colours[j]);
        *counts.get_mut(&b).unwrap() += counts[&a];
        into.insert(a, b);
        colours.swap_remove(i);
    }
    if into.is_empty() {
        return;
    }
    let resolve = |mut c: C| {
        while let Some(&n) = into.get(&c) {
            c = n;
        }
        c
    };
    for (path, img) in &mut images {
        for p in img.pixels_mut().filter(|p| p.0[3] == 255) {
            p.0 = resolve(p.0);
        }
        img.save(&*path).unwrap();
    }
    println!(
        "{label} palette: merged {before} colours into {}",
        colours.len()
    );
}

fn check_background_colours(root: &Path) {
    for (label, image) in palettes() {
        let mut all = std::collections::HashSet::new();
        for name in ["ui", image] {
            let img = image::open(root.join(format!("assets/{name}.png")))
                .unwrap()
                .to_rgba8();
            all.extend(img.pixels().filter(|p| p.0[3] == 255).map(|p| p.0));
        }
        println!("{label} palette: {} colours (at most 207)", all.len());
        assert!(all.len() < 208, "too many colours in the {label} palette");
    }
    // Video memory holds 512 256-colour tiles, shared by the backdrop, the overworld map, the
    // UI and the text, so a battle backdrop must repeat itself.
    for name in BACKDROPS.iter().chain(&["region_map"]) {
        let img = image::open(root.join(format!("assets/{name}.png")))
            .unwrap()
            .to_rgba8();
        let mut tiles = std::collections::HashSet::new();
        for ty in 0..img.height() / 8 {
            for tx in 0..img.width() / 8 {
                let t: Vec<[u8; 4]> = (0..64)
                    .map(|i| img.get_pixel(tx * 8 + i % 8, ty * 8 + i / 8).0)
                    .collect();
                tiles.insert(t);
            }
        }
        println!("{name}: {} distinct tiles (at most 200)", tiles.len());
        assert!(tiles.len() <= 200, "{name} has too many distinct tiles");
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
    // `artgen <root> --preview <layout> <out.png>` draws a scene from tile names (one row per
    // line, names separated by spaces) without touching the assets, to try out new tiles.
    let args: Vec<String> = std::env::args().collect();
    if args.get(2).map(String::as_str) == Some("--preview") {
        let text = fs::read_to_string(&args[3]).unwrap();
        let rows: Vec<Vec<&str>> = text
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
            .map(|l| l.split_whitespace().collect())
            .collect();
        let w = rows.iter().map(Vec::len).max().unwrap_or(0) as u32;
        let mut out = Canvas::new(w * 16, rows.len() as u32 * 16);
        for (ty, row) in rows.iter().enumerate() {
            for (tx, name) in row.iter().enumerate() {
                let mut t = Canvas::new(16, 16);
                draw_metatile(&mut t, 0, name);
                for y in 0..16 {
                    for x in 0..16 {
                        out.set(tx as i32 * 16 + x, ty as i32 * 16 + y, t.get(x, y));
                    }
                }
            }
        }
        out.save(Path::new(&args[4]));
        return;
    }
    tileset(&root);
    ui(&root);
    battle_bg(&root);
    battle_bg_mountain(&root);
    backdrops::all(&root);
    region_map(&root);
    for (label, image) in palettes() {
        reduce_background_colours(&root, label, &["ui", image]);
    }
    area_tilesets(&root);
    check_background_colours(&root);
    characters(&root);
    monsters(&root);
    portrait(&root);
}

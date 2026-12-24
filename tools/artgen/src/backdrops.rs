//! Battle backdrops for each biome (the grass and mountain ones are in main.rs): a sky, a far
//! layer of scenery, a ground that repeats every 16 pixels, and two platforms. Scenery repeats
//! too (every 48 or 80 pixels), since a backdrop must stay under 200 distinct 8x8 tiles.

use super::*;

const W: i32 = 240;
const HORIZON: i32 = 72;

fn sky(c: &mut Canvas, bands: [C; 4]) {
    for y in 0..HORIZON {
        c.rect(0, y, W, 1, bands[(y / 18) as usize]);
    }
}

/// Fills from `top` down with `f(x mod 16, y mod 16)`.
fn ground(c: &mut Canvas, top: i32, f: impl Fn(i32, i32) -> C) {
    ground_every(c, top, 16, 16, f);
}

/// [`ground`] repeating every `px` by `py` pixels.
fn ground_every(c: &mut Canvas, top: i32, px: i32, py: i32, f: impl Fn(i32, i32) -> C) {
    for y in top..160 {
        for x in 0..W {
            c.set(x, y, f(x % px, (y - top) % py));
        }
    }
}

/// The foe's platform (upper right) and the player's (lower left): a rim, a top and a lit
/// patch.
fn platforms(c: &mut Canvas, rim: C, top: C, light: C) {
    for (cx, cy, rx, ry) in [(176.0, 58.0, 44.0, 10.0), (56.0, 108.0, 52.0, 12.0)] {
        c.ellipse(cx, cy + 3.0, rx, ry, rim);
        c.ellipse(cx, cy, rx, ry, top);
        c.ellipse(cx - 6.0, cy - 2.0, rx * 0.6, ry * 0.5, light);
    }
}

/// A silhouette filling from `height(x)` down to `bottom`, lit where `lit(x)`.
fn ridge(
    c: &mut Canvas,
    bottom: i32,
    height: impl Fn(i32) -> f32,
    lit: impl Fn(i32) -> bool,
    light: C,
    dark: C,
) {
    for x in 0..W {
        for y in height(x) as i32..bottom {
            c.set(x, y, if lit(x) { light } else { dark });
        }
    }
}

/// A triangle wave with period `p` and amplitude `amp`.
fn tri(x: i32, p: f32, amp: f32) -> f32 {
    ((x as f32 / p).fract() - 0.5).abs() * 2.0 * amp
}

fn snow(root: &Path) {
    let mut c = Canvas::new(240, 160);
    sky(
        &mut c,
        [
            rgb(184, 204, 232),
            rgb(200, 216, 238),
            rgb(216, 228, 244),
            rgb(228, 236, 248),
        ],
    );
    // Snowy peaks, lit on their left faces.
    ridge(
        &mut c,
        HORIZON,
        |x| 30.0 + tri(x, 80.0, 22.0) + tri(x, 16.0, 3.0),
        |x| (x % 80) >= 40,
        WHITE,
        SNOW_SHADE,
    );
    // A row of snowy pines along the horizon.
    for k in 0..(W / 16) {
        let x0 = k as f32 * 16.0 + 8.0;
        c.poly(&[(x0, 50.0), (x0 + 6.0, 70.0), (x0 - 6.0, 70.0)], LEAF_EDGE);
        c.poly(
            &[(x0, 53.0), (x0 + 4.0, 66.0), (x0 - 4.0, 66.0)],
            DEEP_GREEN,
        );
        c.rect(x0 as i32 - 3, 62, 6, 1, WHITE);
    }
    ground(&mut c, HORIZON, |x, y| match hash(x / 2, y / 2, 3) % 23 {
        0 => SNOW_SHADE,
        1 => WHITE,
        _ => SNOW,
    });
    platforms(&mut c, SNOW_SHADE, SNOW, WHITE);
    c.save(&root.join("assets/battle_bg_snow.png"));
}

fn beach(root: &Path) {
    let mut c = Canvas::new(240, 160);
    sky(
        &mut c,
        [
            rgb(112, 184, 248),
            rgb(136, 200, 248),
            rgb(160, 212, 248),
            rgb(188, 228, 248),
        ],
    );
    // Clouds.
    for (x, y) in [(40.0, 16.0), (88.0, 10.0), (168.0, 18.0), (216.0, 8.0)] {
        c.ellipse(x, y, 14.0, 4.0, WHITE);
        c.ellipse(x - 6.0, y - 2.0, 7.0, 3.0, WHITE);
    }
    // The sea along the horizon, with bands of foam.
    for y in 50..HORIZON {
        for x in 0..W {
            let band = (y + (x % 16) / 8) % 6;
            c.set(
                x,
                y,
                match band {
                    0 => WATER_LIGHT,
                    1 | 2 => WATER,
                    _ => WATER_DEEP,
                },
            );
        }
    }
    c.rect(0, 50, W, 1, WATER_LIGHT);
    ground(&mut c, HORIZON, |x, y| {
        let t = (x as f32 / 16.0 * std::f32::consts::TAU).sin();
        let band = (y as f32 + t * 2.0).rem_euclid(8.0);
        if band < 1.0 {
            PATH
        } else if hash(x, y, 4).is_multiple_of(23) {
            PATH_DARK
        } else {
            SAND
        }
    });
    c.rect(0, HORIZON, W, 2, WINDOW_LIGHT);
    platforms(&mut c, PATH_DARK, PATH, PATH_LIGHT);
    c.save(&root.join("assets/battle_bg_beach.png"));
}

fn marsh(root: &Path) {
    let mut c = Canvas::new(240, 160);
    sky(
        &mut c,
        [
            rgb(148, 164, 160),
            rgb(164, 180, 172),
            rgb(180, 192, 184),
            rgb(196, 206, 196),
        ],
    );
    // Dead trees in the mist.
    let tree = rgb(88, 96, 88);
    for k in 0..(W / 48) {
        let x = k * 48 + 20;
        c.rect(x, 40, 3, 32, tree);
        for (dx, dy) in [
            (-1, 0),
            (-2, -1),
            (-3, -2),
            (-4, -3),
            (3, -2),
            (4, -3),
            (5, -4),
            (6, -5),
        ] {
            c.set(x + dx, 44 + dy, tree);
            c.set(x + dx, 45 + dy, tree);
        }
        for (dx, dy) in [(1, -1), (2, -3), (1, -5), (3, -7)] {
            c.set(x + dx, 40 + dy, tree);
        }
    }
    c.rect(0, 64, W, 8, rgb(208, 216, 204));
    // Puddles scattered over a 48x32 patch that repeats.
    let puddles = [(8, 6, 5), (30, 14, 7), (14, 25, 6), (40, 28, 4)];
    ground_every(&mut c, HORIZON, 48, 32, |x, y| {
        let puddle = puddles
            .iter()
            .any(|&(px, py, r)| ((x - px) * (x - px)) / 4 + (y - py) * (y - py) < r * r / 2);
        if puddle {
            BOG
        } else {
            match hash(x / 2, y / 2, 5) % 17 {
                0 => MUD_DARK,
                1 => GRAVEL_DARK,
                _ => MUD,
            }
        }
    });
    platforms(&mut c, DEEP_GREEN, BOG_LIGHT, GRASS_DARK);
    c.save(&root.join("assets/battle_bg_marsh.png"));
}

fn desert(root: &Path) {
    let mut c = Canvas::new(240, 160);
    sky(
        &mut c,
        [
            rgb(152, 200, 240),
            rgb(184, 212, 236),
            rgb(220, 224, 216),
            rgb(244, 228, 192),
        ],
    );
    // A sun, flat-topped mesas, then dunes.
    c.ellipse(200.0, 18.0, 9.0, 9.0, rgb(252, 244, 200));
    let (mesa, mesa_dark) = (rgb(212, 164, 112), rgb(172, 124, 84));
    for (x0, w, top) in [(10, 40, 40), (96, 56, 34), (176, 36, 44)] {
        c.rect(x0, top, w, HORIZON - top, mesa);
        c.rect(x0 + w - 8, top, 8, HORIZON - top, mesa_dark);
        c.rect(x0, top, w, 2, rgb(232, 196, 148));
    }
    ridge(
        &mut c,
        HORIZON,
        |x| 60.0 + 6.0 * ((x as f32) / 80.0 * std::f32::consts::TAU).sin(),
        |x| (x % 80) < 40,
        PATH_LIGHT,
        PATH,
    );
    ground(&mut c, HORIZON, |x, y| {
        let t = (x as f32 / 16.0 * std::f32::consts::TAU).sin();
        let band = (y as f32 + t * 2.0).rem_euclid(6.0);
        if band < 1.0 {
            PATH
        } else if hash(x, y, 6).is_multiple_of(19) {
            PATH_DARK
        } else {
            SAND
        }
    });
    platforms(&mut c, mesa_dark, mesa, rgb(232, 196, 148));
    c.save(&root.join("assets/battle_bg_desert.png"));
}

fn canyon(root: &Path) {
    let mut c = Canvas::new(240, 160);
    sky(
        &mut c,
        [
            rgb(240, 176, 136),
            rgb(244, 192, 152),
            rgb(248, 208, 168),
            rgb(252, 224, 188),
        ],
    );
    // Tall banded red mesas, lit on their left faces.
    for (x0, w, top) in [(0, 48, 18), (64, 40, 30), (120, 64, 12), (200, 40, 26)] {
        for y in top..HORIZON {
            let band = ((y - top) / 6) % 3;
            let col = match band {
                0 => RED_ROCK,
                1 => RED_ROCK_LIGHT,
                _ => shade(RED_ROCK, -16),
            };
            c.rect(x0, y, w, 1, col);
            c.rect(x0 + w - 10, y, 10, 1, RED_ROCK_DARK);
        }
    }
    ground(&mut c, HORIZON, |x, y| match hash(x / 2, y / 2, 7) % 19 {
        0 => RED_ROCK,
        1 => PATH_LIGHT,
        _ => RED_ROCK_LIGHT,
    });
    platforms(&mut c, RED_ROCK_DARK, RED_ROCK, RED_ROCK_LIGHT);
    c.save(&root.join("assets/battle_bg_canyon.png"));
}

fn dusk(root: &Path) {
    let mut c = Canvas::new(240, 160);
    sky(
        &mut c,
        [
            rgb(56, 40, 96),
            rgb(88, 56, 120),
            rgb(128, 80, 136),
            rgb(176, 112, 144),
        ],
    );
    // A big moon and a few stars.
    c.ellipse(184.0, 20.0, 12.0, 12.0, rgb(240, 236, 208));
    c.ellipse(188.0, 17.0, 3.0, 3.0, rgb(216, 212, 188));
    for (x, y) in [(20, 8), (60, 20), (100, 6), (140, 14), (228, 30)] {
        c.set(x, y, WHITE);
    }
    // A dark wood along the horizon: rounded tree tops repeating every 48 pixels.
    let (far, near) = (rgb(40, 40, 72), rgb(28, 32, 52));
    ridge(
        &mut c,
        HORIZON,
        |x| 44.0 + ((x % 24) as f32 - 12.0).powi(2) / 14.0,
        |_| true,
        far,
        far,
    );
    ridge(
        &mut c,
        HORIZON,
        |x| 54.0 + (((x + 12) % 48) as f32 - 24.0).powi(2) / 40.0,
        |_| true,
        near,
        near,
    );
    ground(&mut c, HORIZON, |x, y| match hash(x / 2, y / 2, 8) % 23 {
        0 => town::DUSK_DARK,
        1 => town::DUSK_LIGHT,
        _ => town::DUSK_GRASS,
    });
    platforms(&mut c, town::DUSK_DARK, rgb(80, 120, 104), town::DUSK_LIGHT);
    c.save(&root.join("assets/battle_bg_dusk.png"));
}

fn indoor(root: &Path) {
    let mut c = Canvas::new(240, 160);
    // A stone hall: block wall with pillars and banners.
    let (wall, light, dark) = (rgb(120, 116, 132), rgb(148, 144, 160), rgb(88, 84, 100));
    for y in 0..HORIZON {
        for x in 0..W {
            let row = y / 12;
            let off = if row % 2 == 0 { 0 } else { 12 };
            let col = if y % 12 == 11 || (x + off) % 24 == 0 {
                dark
            } else if y % 12 == 0 {
                light
            } else {
                wall
            };
            c.set(x, y, col);
        }
    }
    for k in 0..(W / 80) {
        let x = k * 80 + 20;
        c.rect(x, 0, 12, HORIZON, rgb(200, 196, 208));
        c.rect(x, 0, 2, HORIZON, WHITE);
        c.rect(x + 10, 0, 2, HORIZON, rgb(160, 156, 172));
        c.rect(x + 40, 8, 16, 34, rgb(176, 56, 80));
        c.poly(
            &[
                (x as f32 + 40.0, 42.0),
                (x as f32 + 48.0, 50.0),
                (x as f32 + 56.0, 42.0),
            ],
            rgb(176, 56, 80),
        );
        c.rect(x + 44, 16, 8, 8, rgb(232, 188, 48));
    }
    c.rect(0, HORIZON - 4, W, 4, rgb(64, 60, 76));
    // A polished floor of large tiles.
    ground(&mut c, HORIZON, |x, y| {
        if x == 15 || y == 15 {
            rgb(160, 164, 184)
        } else if x + y < 6 {
            rgb(236, 236, 244)
        } else {
            rgb(208, 212, 228)
        }
    });
    // Arena circles.
    for (cx, cy, rx, ry) in [(176.0, 58.0, 44.0, 10.0), (56.0, 108.0, 52.0, 12.0)] {
        c.ellipse(cx, cy + 2.0, rx, ry, rgb(160, 164, 184));
        c.ellipse(cx, cy, rx, ry, WHITE);
        c.ellipse(cx, cy, rx - 3.0, ry - 2.0, rgb(176, 56, 80));
        c.ellipse(cx, cy, rx - 6.0, ry - 4.0, rgb(232, 236, 244));
    }
    c.save(&root.join("assets/battle_bg_indoor.png"));
}

pub fn all(root: &Path) {
    snow(root);
    beach(root);
    marsh(root);
    desert(root);
    canyon(root);
    dusk(root);
    indoor(root);
}

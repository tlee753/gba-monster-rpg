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

/// The accent colours of the neon halls (gyms and the League), by backdrop name, with a
/// second colour for small lights.
pub const NEON: [(&str, C, C); 9] = [
    ("orange", rgb(255, 150, 56), rgb(255, 220, 120)),
    ("cyan", rgb(72, 224, 255), rgb(255, 232, 96)),
    ("violet", rgb(176, 112, 255), rgb(88, 232, 255)),
    ("pink", rgb(255, 112, 196), rgb(255, 230, 250)),
    ("red", rgb(255, 84, 56), rgb(255, 184, 64)),
    ("gold", rgb(255, 208, 80), rgb(255, 248, 210)),
    ("green", rgb(96, 240, 136), rgb(232, 255, 140)),
    ("blue", rgb(72, 140, 255), rgb(120, 240, 255)),
    ("ice", rgb(150, 230, 255), rgb(255, 255, 255)),
];

/// A hall seen from its floor: wall panels with light strips and windows onto the stars,
/// a floor of large tiles with glowing seams, and two lit platforms. `pale` makes it the
/// bright clinic-white room used by every other interior.
fn hall(c: &mut Canvas, accent: C, spark: C, pale: bool) {
    let (wall, seam, floor_a, floor_b) = if pale {
        (
            rgb(226, 230, 238),
            rgb(196, 202, 214),
            rgb(214, 218, 228),
            rgb(200, 206, 218),
        )
    } else {
        let tint = |base: C, k: f32| {
            rgb(
                (base[0] as f32 + accent[0] as f32 * k) as u8,
                (base[1] as f32 + accent[1] as f32 * k) as u8,
                (base[2] as f32 + accent[2] as f32 * k) as u8,
            )
        };
        (
            tint(rgb(22, 24, 40), 0.06),
            tint(rgb(14, 16, 28), 0.04),
            tint(rgb(30, 30, 48), 0.10),
            tint(rgb(22, 22, 38), 0.08),
        )
    };
    let glow = shade(accent, -90);
    c.rect(0, 0, W, HORIZON, wall);
    // Panels 40 px wide, with a light strip high up and a thin one low down.
    for x in (0..W).step_by(40) {
        c.rect(x, 0, 1, HORIZON, seam);
        c.rect(x + 1, 0, 1, HORIZON, shade(wall, 12));
    }
    for (y, h) in [(12, 2), (HORIZON - 14, 1)] {
        c.rect(0, y - 1, W, 1, glow);
        c.rect(0, y, W, h, accent);
        c.rect(0, y + h, W, 1, glow);
    }
    // Windows onto a starry sky every 80 px (or screens, in the pale room).
    for k in 0..W / 80 {
        let x = k * 80 + 14;
        c.rect(x - 2, 20, 56, 32, seam);
        let inside = if pale { rgb(40, 48, 72) } else { rgb(8, 8, 18) };
        c.rect(x, 22, 52, 28, inside);
        if pale {
            for (j, len) in [(26, 30), (31, 40), (36, 22), (41, 34)] {
                c.rect(x + 4, j, len, 2, accent);
            }
        } else {
            for (sx, sy) in [
                (5, 4),
                (17, 11),
                (29, 3),
                (41, 15),
                (11, 20),
                (36, 23),
                (47, 7),
                (23, 17),
            ] {
                c.set(x + sx, 22 + sy, WHITE);
            }
            c.ellipse(x as f32 + 40.0, 31.0, 5.0, 5.0, shade(accent, -40));
            c.ellipse(x as f32 + 38.5, 29.5, 2.5, 2.0, shade(accent, 10));
        }
        // Small lights between windows.
        c.rect(x + 60, 30, 2, 2, spark);
        c.rect(x + 60, 38, 2, 2, accent);
    }
    // The skirting, glowing along its top.
    c.rect(0, HORIZON - 6, W, 6, seam);
    c.rect(0, HORIZON - 6, W, 1, accent);
    // Floor tiles 32 px square with glowing seams.
    ground_every(c, HORIZON, 32, 32, |x, y| {
        if x == 0 || y == 0 {
            if pale { rgb(176, 184, 200) } else { glow }
        } else if x == 16 && y == 16 {
            accent
        } else if (x / 16 + y / 16) % 2 == 0 {
            floor_a
        } else {
            floor_b
        }
    });
    // Platforms: dark discs with a glowing rim and an inner ring.
    for (cx, cy, rx, ry) in [(176.0, 58.0, 44.0, 10.0), (56.0, 108.0, 52.0, 12.0)] {
        let top = if pale {
            rgb(236, 240, 246)
        } else {
            shade(floor_a, 10)
        };
        c.ellipse(
            cx,
            cy + 3.0,
            rx,
            ry,
            if pale {
                rgb(160, 168, 186)
            } else {
                rgb(10, 10, 18)
            },
        );
        c.ellipse(cx, cy, rx, ry, accent);
        c.ellipse(cx, cy, rx - 2.0, ry - 1.5, top);
        c.ellipse(cx, cy, rx - 10.0, ry - 3.5, glow);
        c.ellipse(cx, cy, rx - 12.0, ry - 4.5, top);
    }
}

fn indoor(root: &Path) {
    let mut c = Canvas::new(240, 160);
    hall(&mut c, rgb(72, 196, 236), rgb(255, 156, 188), true);
    c.save(&root.join("assets/battle_bg_indoor.png"));
}

fn neon(root: &Path) {
    for (name, accent, spark) in NEON {
        let mut c = Canvas::new(240, 160);
        hall(&mut c, accent, spark, false);
        c.save(&root.join(format!("assets/battle_bg_neon_{name}.png")));
    }
}

pub fn all(root: &Path) {
    snow(root);
    beach(root);
    marsh(root);
    desert(root);
    canyon(root);
    dusk(root);
    indoor(root);
    neon(root);
}

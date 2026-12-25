//! The towns' sci-fi tiles: a building kit per style, each town's paving, interior walls and
//! floors, and objects (street furniture, furniture, machines) drawn over any other tile.
//!
//! Tile names (in tileset.json) pick what is drawn:
//!   `<kit>_<part>`     a building part (see `kit` and `building`): parts roof_l, roof, roof_r,
//!                      edge_l, edge, edge_r, wall_l, wall, wall_r, window, door and panel
//!   `<town>_road`      a town's paving; `<town>_floor` an interior floor
//!   `<room>_iwall`, `_iwallb`, `_iwindow`, `_iscreen`   an interior back wall (see `room`)
//!   `<object>@<tile>`  an object (see `object`) standing on any other tile, e.g.
//!                      `bench@ash_road` or `sofa@ash_floor`
//!   anything else here by its own name.
//!
//! Light comes from the top left, as in the rest of the art.

use super::*;

// ---------------------------------------------------------------- building kits

#[derive(Clone, Copy, PartialEq)]
enum Roof {
    /// Solar cells in a silver grid.
    Solar,
    /// A flat membrane with vents and pipes.
    Vents,
    /// Glass panels in a lattice.
    Dome,
    /// A living roof of moss and small plants.
    Moss,
    /// Dark plates with antennas and blinking lights.
    Antenna,
    /// Snow piled on insulated panels.
    Snow,
    /// Dark slate tiles with glowing joints.
    Slate,
    /// Standing-seam metal sheets in the roof colour.
    Seam,
    /// Riveted iron plates with glowing seams.
    Iron,
}

#[derive(Clone, Copy, PartialEq)]
enum Wall {
    /// Smooth composite panels with fine seams.
    Panels,
    /// Corrugated metal ribs.
    Ribbed,
    /// White hull plating with a stripe and rivets.
    Hull,
    /// Glass panes in frames with plants inside.
    Greenhouse,
    /// Dark panels with a neon line.
    Neon,
    /// Quilted insulation.
    Quilted,
    /// Dark slate panels with a glowing joint.
    Slate,
    /// Smooth sandstone with a copper band.
    Adobe,
    /// Basalt blocks with glowing cracks.
    Basalt,
    /// Marble with a gold band.
    Marble,
}

#[derive(Clone, Copy, PartialEq)]
enum Window {
    Square,
    Porthole,
    Wide,
    Glow,
    Arch,
}

#[derive(Clone, Copy, PartialEq)]
enum Door {
    Slide,
    Hatch,
    Blast,
}

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Leaf,
    Hazard,
    Wave,
    Vine,
    Neon,
    Vent,
    Crystal,
    Wind,
    Furnace,
    Crown,
    Cross,
    Bag,
    Emblem,
    Star,
}

#[derive(Clone, Copy)]
struct Kit {
    roof: Roof,
    roof_c: C,
    wall: Wall,
    wall_c: C,
    trim: C,
    accent: C,
    glass: C,
    window: Window,
    door: Door,
    panel: Panel,
}

fn kit(name: &str) -> Option<Kit> {
    use {Door as D, Panel as P, Roof as R, Wall as W, Window as Wi};
    let k = |roof, roof_c, wall, wall_c, trim, accent, glass, window, door, panel| Kit {
        roof,
        roof_c,
        wall,
        wall_c,
        trim,
        accent,
        glass,
        window,
        door,
        panel,
    };
    Some(match name {
        // Ashbrook: an eco suburb of white homes under solar roofs, with mint trim.
        "ash" => k(
            R::Solar,
            rgb(44, 64, 116),
            W::Panels,
            rgb(232, 236, 230),
            rgb(84, 184, 136),
            rgb(128, 232, 176),
            rgb(104, 184, 176),
            Wi::Wide,
            D::Slide,
            P::Leaf,
        ),
        // Pinecrest: a mining colony of corrugated steel, hazard stripes and blast doors.
        "pine" => k(
            R::Vents,
            rgb(116, 120, 128),
            W::Ribbed,
            rgb(120, 136, 152),
            rgb(232, 140, 48),
            rgb(255, 196, 80),
            rgb(72, 88, 108),
            Wi::Square,
            D::Blast,
            P::Hazard,
        ),
        // Tidewater: ocean research labs in white hull plating under glass domes.
        "tide" => k(
            R::Dome,
            rgb(120, 208, 228),
            W::Hull,
            rgb(240, 244, 248),
            rgb(36, 164, 176),
            rgb(96, 232, 240),
            rgb(56, 144, 200),
            Wi::Porthole,
            D::Hatch,
            P::Wave,
        ),
        // Fernhollow: greenhouse homes with living roofs.
        "fern" => k(
            R::Moss,
            rgb(96, 156, 72),
            W::Greenhouse,
            rgb(72, 120, 84),
            rgb(196, 176, 112),
            rgb(255, 216, 112),
            rgb(176, 224, 196),
            Wi::Arch,
            D::Slide,
            P::Vine,
        ),
        // Voltport: a neon port city of dark towers.
        "volt" => k(
            R::Antenna,
            rgb(44, 48, 68),
            W::Neon,
            rgb(48, 54, 82),
            rgb(232, 72, 184),
            rgb(88, 232, 255),
            rgb(72, 120, 208),
            Wi::Glow,
            D::Slide,
            P::Neon,
        ),
        // Rimefall: arctic research pods, snowed over, with warm windows.
        "rime" => k(
            R::Snow,
            rgb(236, 242, 250),
            W::Quilted,
            rgb(228, 232, 238),
            rgb(240, 116, 56),
            rgb(255, 200, 120),
            rgb(255, 196, 112),
            Wi::Porthole,
            D::Hatch,
            P::Vent,
        ),
        // Gloamvale: twilight observatories of dark slate and violet light.
        "gloam" => k(
            R::Slate,
            rgb(72, 58, 100),
            W::Slate,
            rgb(62, 54, 88),
            rgb(40, 34, 60),
            rgb(200, 140, 255),
            rgb(152, 112, 224),
            Wi::Glow,
            D::Slide,
            P::Crystal,
        ),
        // Skyreach: a sky port of sandstone and copper.
        "sky" => k(
            R::Seam,
            rgb(200, 118, 64),
            W::Adobe,
            rgb(228, 206, 162),
            rgb(184, 108, 60),
            rgb(88, 208, 196),
            rgb(88, 168, 184),
            Wi::Wide,
            D::Slide,
            P::Wind,
        ),
        // Crestholm: a volcanic forge city of basalt and iron, glowing at the seams.
        "crest" => k(
            R::Iron,
            rgb(60, 52, 52),
            W::Basalt,
            rgb(70, 62, 64),
            rgb(36, 30, 32),
            rgb(255, 128, 40),
            rgb(248, 152, 64),
            Wi::Glow,
            D::Blast,
            P::Furnace,
        ),
        // Crownhaven: the capital, white marble and gold under blue-white roofs.
        "crown" => k(
            R::Seam,
            rgb(184, 200, 232),
            W::Marble,
            rgb(244, 242, 236),
            rgb(216, 176, 64),
            rgb(255, 224, 120),
            rgb(104, 152, 224),
            Wi::Arch,
            D::Slide,
            P::Crown,
        ),
        // The Healing Centres: white with a rose roof and a holographic cross.
        "center" => k(
            R::Seam,
            rgb(232, 96, 128),
            W::Panels,
            rgb(244, 244, 248),
            rgb(232, 96, 128),
            rgb(255, 156, 188),
            rgb(120, 188, 232),
            Wi::Wide,
            D::Slide,
            P::Cross,
        ),
        // The shops: white with a blue roof.
        "mart" => k(
            R::Seam,
            rgb(64, 120, 220),
            W::Panels,
            rgb(244, 244, 248),
            rgb(64, 120, 220),
            rgb(120, 200, 255),
            rgb(120, 188, 232),
            Wi::Wide,
            D::Slide,
            P::Bag,
        ),
        // Gyms: orange roofs over steel.
        "gym" => k(
            R::Seam,
            rgb(236, 128, 48),
            W::Ribbed,
            rgb(208, 204, 200),
            rgb(236, 128, 48),
            rgb(255, 184, 88),
            rgb(96, 152, 208),
            Wi::Wide,
            D::Slide,
            P::Emblem,
        ),
        // The League hall: gold roofs over marble.
        "hall" => k(
            R::Seam,
            rgb(232, 184, 64),
            W::Marble,
            rgb(248, 246, 240),
            rgb(216, 168, 48),
            rgb(255, 232, 144),
            rgb(104, 152, 224),
            Wi::Arch,
            D::Slide,
            P::Star,
        ),
        _ => return None,
    })
}

fn roof_surface(c: &mut Canvas, oy: i32, k: &Kit, seed: u32) {
    let base = k.roof_c;
    let (light, dark) = (shade(base, 36), shade(base, -36));
    match k.roof {
        Roof::Solar => {
            // Cells in a silver frame, two by two per tile.
            let frame = rgb(176, 184, 196);
            c.rect(0, oy, 16, 16, frame);
            for (x0, y0) in [(1, 1), (9, 1), (1, 9), (9, 9)] {
                c.rect(x0, oy + y0, 6, 6, base);
                c.rect(x0, oy + y0 + 2, 6, 1, dark);
                c.rect(x0 + 3, oy + y0, 1, 6, dark);
                // A glint across each cell.
                c.set(x0, oy + y0, light);
                c.set(x0 + 1, oy + y0, shade(light, 40));
            }
            c.rect(0, oy + 15, 16, 1, shade(frame, -40));
        }
        Roof::Vents => {
            speckle(c, oy, seed, base, dark, light, 17);
            for k2 in [0, 8] {
                c.rect(0, oy + k2 + 7, 16, 1, dark);
            }
            if seed.is_multiple_of(3) {
                // A vent box.
                c.rect(4, oy + 3, 8, 6, shade(base, 20));
                c.rect(4, oy + 9, 8, 2, dark);
                for x in [5, 7, 9] {
                    c.rect(x, oy + 4, 1, 4, dark);
                }
            } else {
                // A pipe across.
                c.rect(0, oy + 11, 16, 2, shade(base, -20));
                c.rect(0, oy + 11, 16, 1, light);
            }
        }
        Roof::Dome => {
            c.rect(0, oy, 16, 16, base);
            let frame = rgb(232, 240, 248);
            // A diamond lattice of frames with highlights in each pane.
            for i in 0..16 {
                c.set(i, oy + i, frame);
                c.set(15 - i, oy + i, frame);
            }
            for (x, y) in [(7, 3), (3, 7), (11, 7), (7, 11)] {
                c.set(x, oy + y, shade(base, 60));
                c.set(x + 1, oy + y, shade(base, 40));
            }
            for (x, y) in [(0, 6), (6, 0), (15, 9), (9, 15)] {
                c.set(x, oy + y, dark);
            }
        }
        Roof::Moss => {
            speckle(c, oy, seed, base, dark, light, 7);
            for (x, y) in [(3, 4), (11, 2), (7, 10), (13, 12), (2, 13)] {
                tuft(c, x, oy + y, 3, dark, shade(light, 20));
            }
            // Tiny flowers.
            for (x, y) in [(9, 5), (4, 9)] {
                c.set(x, oy + y, rgb(248, 232, 120));
            }
        }
        Roof::Antenna => {
            c.rect(0, oy, 16, 16, base);
            for y in [0, 8] {
                c.rect(0, oy + y, 16, 1, dark);
            }
            for x in [0, 8] {
                c.rect(x, oy, 1, 16, dark);
            }
            c.set(1, oy + 1, light);
            c.set(9, oy + 9, light);
            if seed.is_multiple_of(2) {
                // An antenna mast with a red light.
                c.rect(11, oy + 2, 1, 9, rgb(150, 156, 176));
                c.rect(9, oy + 4, 5, 1, rgb(150, 156, 176));
                c.set(11, oy + 1, rgb(255, 72, 72));
                c.rect(10, oy + 11, 3, 1, dark);
            } else {
                // A glowing hatch.
                c.rect(3, oy + 10, 5, 3, dark);
                c.rect(4, oy + 11, 3, 1, k.accent);
            }
        }
        Roof::Snow => {
            c.rect(0, oy, 16, 16, base);
            // Drifts.
            for (x, y, w) in [(1, 3, 6), (8, 7, 7), (2, 11, 5)] {
                c.rect(x, oy + y, w, 1, rgb(200, 212, 236));
                c.rect(x + 1, oy + y - 1, w - 2, 1, WHITE);
            }
            c.set(12, oy + 2, rgb(200, 212, 236));
        }
        Roof::Slate => {
            c.rect(0, oy, 16, 16, base);
            for row in 0..4 {
                let y = row * 4;
                let off = if row % 2 == 0 { 0 } else { 4 };
                c.rect(0, oy + y + 3, 16, 1, dark);
                for x in (off..16).step_by(8) {
                    c.rect(x, oy + y, 1, 3, dark);
                }
                c.rect(0, oy + y, 16, 1, light);
            }
            // A faint glow in one joint.
            c.rect(2 + (seed % 8) as i32, oy + 7, 3, 1, shade(k.accent, -60));
        }
        Roof::Seam => {
            c.rect(0, oy, 16, 16, base);
            for x in [0, 4, 8, 12] {
                c.rect(x, oy, 1, 16, light);
                c.rect(x + 3, oy, 1, 16, dark);
            }
            c.rect(0, oy + 15, 16, 1, dark);
        }
        Roof::Iron => {
            c.rect(0, oy, 16, 16, base);
            for y in [0, 8] {
                c.rect(0, oy + y + 7, 16, 1, dark);
                c.rect(0, oy + y, 16, 1, light);
            }
            for (x, y) in [(2, 2), (13, 2), (2, 10), (13, 10)] {
                c.set(x, oy + y, light);
                c.set(x + 1, oy + y + 1, dark);
            }
            // A glowing seam.
            c.rect(6, oy + 7, 4, 1, k.accent);
        }
    }
}

fn wall_surface(c: &mut Canvas, oy: i32, k: &Kit, seed: u32) {
    let base = k.wall_c;
    let (light, dark) = (shade(base, 24), shade(base, -28));
    match k.wall {
        Wall::Panels => {
            c.rect(0, oy, 16, 16, base);
            c.rect(0, oy + 7, 16, 1, dark);
            c.rect(7, oy, 1, 7, dark);
            c.rect(15, oy + 8, 1, 8, dark);
            c.rect(0, oy, 16, 1, light);
            c.rect(0, oy + 8, 16, 1, light);
        }
        Wall::Ribbed => {
            for x in 0..16 {
                let col = match x % 4 {
                    0 => light,
                    3 => dark,
                    _ => base,
                };
                c.rect(x, oy, 1, 16, col);
            }
            c.rect(0, oy + 15, 16, 1, shade(dark, -20));
        }
        Wall::Hull => {
            c.rect(0, oy, 16, 16, base);
            c.rect(0, oy + 10, 16, 2, k.trim);
            c.rect(0, oy + 12, 16, 1, shade(k.trim, -40));
            for x in [3, 11] {
                c.set(x, oy + 2, dark);
                c.set(x, oy + 14, dark);
            }
            c.rect(0, oy + 5, 16, 1, light);
        }
        Wall::Greenhouse => {
            // Frames around glass with leaves behind it.
            c.rect(0, oy, 16, 16, k.glass);
            for (x, y) in [(2, 9), (5, 11), (10, 10), (13, 12), (7, 13)] {
                c.ellipse(x as f32, (oy + y) as f32, 2.5, 2.0, rgb(96, 168, 96));
                c.set(x - 1, oy + y - 1, rgb(136, 200, 120));
            }
            c.rect(0, oy + 14, 16, 2, rgb(80, 140, 80));
            for x in [0, 8] {
                c.rect(x, oy, 1, 16, base);
            }
            c.rect(0, oy, 16, 1, base);
            c.rect(0, oy + 8, 16, 1, base);
            c.set(2, oy + 2, WHITE);
            c.set(3, oy + 3, shade(k.glass, 40));
            c.set(10, oy + 2, WHITE);
        }
        Wall::Neon => {
            c.rect(0, oy, 16, 16, base);
            c.rect(0, oy + 5, 16, 1, k.accent);
            c.rect(0, oy + 4, 16, 1, shade(k.accent, -90));
            c.rect(0, oy + 6, 16, 1, shade(k.accent, -90));
            c.rect(7, oy + 7, 1, 9, dark);
            c.rect(0, oy + 15, 16, 1, dark);
            if seed.is_multiple_of(4) {
                c.rect(10, oy + 10, 3, 2, k.trim);
            }
        }
        Wall::Quilted => {
            c.rect(0, oy, 16, 16, base);
            for y in [3, 11] {
                for x in [3, 11] {
                    c.set(x, oy + y, dark);
                    c.set(x + 1, oy + y + 1, light);
                }
            }
            for (x, y) in [(7, 7), (15, 7), (7, 15), (15, 15)] {
                c.set(x, oy + y, dark);
            }
            c.rect(0, oy + 13, 16, 2, k.trim);
            c.rect(0, oy + 15, 16, 1, shade(k.trim, -50));
        }
        Wall::Slate => {
            c.rect(0, oy, 16, 16, base);
            c.rect(0, oy + 7, 16, 1, k.trim);
            c.rect(0, oy + 8, 16, 1, shade(k.accent, -70));
            c.rect(5, oy, 1, 7, dark);
            c.rect(12, oy + 9, 1, 7, dark);
            c.rect(0, oy, 16, 1, light);
        }
        Wall::Adobe => {
            speckle(c, oy, seed, base, shade(base, -14), shade(base, 12), 23);
            c.rect(0, oy + 11, 16, 2, k.trim);
            c.rect(0, oy + 11, 16, 1, shade(k.trim, 40));
            c.rect(0, oy + 13, 16, 1, shade(base, -30));
        }
        Wall::Basalt => {
            c.rect(0, oy, 16, 16, base);
            for row in 0..2 {
                let y = row * 8;
                let off = if row == 0 { 0 } else { 6 };
                c.rect(0, oy + y + 7, 16, 1, k.trim);
                for x in (off..16).step_by(12) {
                    c.rect(x, oy + y, 1, 7, k.trim);
                }
                c.rect(0, oy + y, 16, 1, light);
            }
            // A glowing crack.
            let x = 3 + (seed % 9) as i32;
            c.set(x, oy + 3, k.accent);
            c.set(x + 1, oy + 4, k.accent);
            c.set(x + 1, oy + 5, shade(k.accent, -50));
        }
        Wall::Marble => {
            c.rect(0, oy, 16, 16, base);
            for (x, y) in [(2, 3), (3, 4), (4, 4), (11, 9), (12, 10)] {
                c.set(x, oy + y, shade(base, -16));
            }
            c.rect(0, oy + 12, 16, 1, k.trim);
            c.rect(0, oy + 13, 16, 1, shade(k.trim, -40));
            c.rect(0, oy, 16, 1, WHITE);
        }
    }
}

fn window(c: &mut Canvas, oy: i32, k: &Kit) {
    let frame = shade(k.wall_c, -60);
    let g = k.glass;
    match k.window {
        Window::Square => {
            for x0 in [2, 9] {
                c.rect(x0, oy + 3, 5, 6, frame);
                c.rect(x0 + 1, oy + 4, 3, 4, g);
                // The amber light of the room inside.
                c.rect(x0 + 1, oy + 6, 3, 2, k.accent);
                c.set(x0 + 1, oy + 4, shade(g, 60));
            }
        }
        Window::Porthole => {
            for cx in [4.5, 11.5] {
                c.ellipse(cx, oy as f32 + 6.5, 3.5, 3.5, frame);
                c.ellipse(cx, oy as f32 + 6.5, 2.5, 2.5, g);
                c.set(cx as i32 - 1, oy + 5, shade(g, 70));
                c.set(cx as i32, oy + 5, shade(g, 40));
            }
        }
        Window::Wide => {
            c.rect(1, oy + 2, 14, 8, frame);
            c.rect(2, oy + 3, 12, 6, g);
            c.rect(8, oy + 3, 1, 6, frame);
            // Reflections.
            for i in 0..3 {
                c.set(3 + i, oy + 7 - i, shade(g, 60));
                c.set(10 + i, oy + 7 - i, shade(g, 50));
            }
            c.rect(1, oy + 10, 14, 1, shade(k.wall_c, -30));
        }
        Window::Glow => {
            c.rect(2, oy + 2, 12, 8, frame);
            c.rect(3, oy + 3, 10, 6, shade(g, -30));
            c.rect(3, oy + 6, 10, 3, g);
            c.rect(3, oy + 8, 10, 1, k.accent);
            c.rect(8, oy + 3, 1, 6, frame);
        }
        Window::Arch => {
            for x0 in [2, 9] {
                c.rect(x0, oy + 4, 5, 7, frame);
                c.rect(x0 + 1, oy + 3, 3, 1, frame);
                c.rect(x0 + 1, oy + 4, 3, 6, g);
                c.set(x0 + 1, oy + 4, shade(g, 60));
                c.set(x0 + 1, oy + 5, shade(g, 40));
            }
        }
    }
}

fn door(c: &mut Canvas, oy: i32, k: &Kit) {
    let frame = shade(k.wall_c, -70);
    match k.door {
        Door::Slide => {
            c.rect(2, oy + 1, 12, 15, frame);
            c.rect(3, oy + 2, 10, 14, shade(k.glass, -20));
            c.rect(3, oy + 2, 10, 1, k.accent);
            c.rect(7, oy + 3, 2, 13, frame);
            for i in 0..4 {
                c.set(4 + i, oy + 9 - i, shade(k.glass, 50));
                c.set(10 + i / 2, oy + 9 - i, shade(k.glass, 30));
            }
        }
        Door::Hatch => {
            c.rect(3, oy + 2, 10, 14, frame);
            c.ellipse(8.0, oy as f32 + 6.0, 5.0, 4.0, frame);
            c.rect(4, oy + 4, 8, 12, shade(k.wall_c, -20));
            c.ellipse(8.0, oy as f32 + 6.5, 2.0, 2.0, k.glass);
            c.rect(5, oy + 11, 6, 1, k.trim);
            c.rect(11, oy + 9, 1, 2, k.accent);
        }
        Door::Blast => {
            c.rect(2, oy + 1, 12, 15, frame);
            c.rect(3, oy + 2, 10, 14, rgb(92, 96, 104));
            // Hazard stripes along the bottom.
            for x in 3..13 {
                for y in 12..16 {
                    let stripe = ((x + y) / 2) % 2 == 0;
                    c.set(
                        x,
                        oy + y,
                        if stripe {
                            rgb(240, 192, 40)
                        } else {
                            rgb(40, 40, 48)
                        },
                    );
                }
            }
            c.rect(8, oy + 2, 1, 10, rgb(64, 68, 76));
            c.rect(3, oy + 2, 10, 1, k.accent);
        }
    }
}

fn panel(c: &mut Canvas, oy: i32, k: &Kit) {
    let (a, dark) = (k.accent, shade(k.accent, -90));
    let plate = |c: &mut Canvas| {
        c.rect(3, oy + 2, 10, 10, rgb(36, 40, 52));
        c.rect(3, oy + 2, 10, 1, shade(k.trim, 20));
    };
    match k.panel {
        Panel::Leaf => {
            plate(c);
            c.ellipse(8.0, oy as f32 + 7.0, 3.0, 4.0, a);
            c.rect(8, oy + 4, 1, 7, dark);
        }
        Panel::Hazard => {
            for x in 2..14 {
                for y in 3..11 {
                    let stripe = ((x + y) / 2) % 2 == 0;
                    c.set(x, oy + y, if stripe { k.trim } else { rgb(40, 40, 48) });
                }
            }
        }
        Panel::Wave => {
            plate(c);
            for x in 4..12 {
                let y = 7 + if (x / 2) % 2 == 0 { 0 } else { 1 };
                c.set(x, oy + y, a);
                c.set(x, oy + y + 2, shade(a, -40));
            }
        }
        Panel::Vine => {
            for y in 0..14 {
                let x = 4 + ((y / 3) % 2) * 2;
                c.set(x, oy + y, rgb(72, 144, 72));
                c.set(x + 8, oy + y, rgb(72, 144, 72));
            }
            for (x, y) in [(5, 3), (13, 6), (6, 9), (11, 12)] {
                c.rect(x, oy + y, 2, 2, rgb(120, 192, 96));
            }
            c.set(6, oy + 4, rgb(248, 120, 160));
        }
        Panel::Neon => {
            // A neon sign: a bright outline of a lightning bolt.
            c.rect(2, oy + 2, 12, 11, rgb(24, 26, 40));
            let bolt = [
                (9, 3),
                (8, 4),
                (7, 5),
                (6, 6),
                (7, 7),
                (8, 7),
                (9, 7),
                (8, 8),
                (7, 9),
                (6, 10),
                (5, 11),
            ];
            for (x, y) in bolt {
                c.set(x, oy + y, k.trim);
                c.set(x + 1, oy + y, shade(k.trim, 50));
            }
            c.rect(2, oy + 12, 12, 1, a);
        }
        Panel::Vent => {
            c.rect(3, oy + 3, 10, 8, shade(k.wall_c, -40));
            for y in [4, 6, 8] {
                c.rect(4, oy + y, 8, 1, shade(k.wall_c, -80));
            }
            c.rect(3, oy + 11, 10, 1, k.trim);
        }
        Panel::Crystal => {
            plate(c);
            c.poly(
                &[
                    (8.0, oy as f32 + 3.0),
                    (11.0, oy as f32 + 8.0),
                    (8.0, oy as f32 + 12.0),
                    (5.0, oy as f32 + 8.0),
                ],
                a,
            );
            c.poly(
                &[
                    (8.0, oy as f32 + 3.0),
                    (11.0, oy as f32 + 8.0),
                    (8.0, oy as f32 + 8.0),
                ],
                shade(a, 50),
            );
        }
        Panel::Wind => {
            plate(c);
            c.ellipse(8.0, oy as f32 + 7.0, 1.5, 1.5, a);
            for (dx, dy) in [(0, -3), (3, 2), (-3, 2)] {
                c.set(8 + dx, oy + 7 + dy, a);
                c.set(8 + dx / 2, oy + 7 + dy / 2, a);
            }
        }
        Panel::Furnace => {
            c.rect(3, oy + 3, 10, 9, rgb(32, 28, 30));
            c.rect(4, oy + 8, 8, 3, a);
            c.rect(5, oy + 9, 6, 1, rgb(255, 232, 160));
            for x in [4, 7, 10] {
                c.rect(x, oy + 4, 2, 3, shade(a, -60));
            }
        }
        Panel::Crown => {
            c.rect(3, oy + 3, 10, 9, shade(k.wall_c, -12));
            c.poly(
                &[
                    (4.0, oy as f32 + 10.0),
                    (4.0, oy as f32 + 5.0),
                    (6.0, oy as f32 + 7.0),
                    (8.0, oy as f32 + 4.0),
                    (10.0, oy as f32 + 7.0),
                    (12.0, oy as f32 + 5.0),
                    (12.0, oy as f32 + 10.0),
                ],
                k.trim,
            );
            c.rect(4, oy + 9, 8, 1, shade(k.trim, 40));
        }
        Panel::Cross => {
            c.rect(2, oy + 2, 12, 11, rgb(250, 250, 252));
            c.rect(2, oy + 12, 12, 1, shade(k.trim, -30));
            c.rect(6, oy + 3, 4, 9, k.trim);
            c.rect(4, oy + 5, 8, 4, k.trim);
            c.rect(6, oy + 5, 4, 4, a);
        }
        Panel::Bag => {
            c.rect(2, oy + 2, 12, 11, rgb(250, 250, 252));
            c.rect(2, oy + 12, 12, 1, shade(k.trim, -30));
            c.rect(4, oy + 6, 8, 6, k.trim);
            c.rect(6, oy + 4, 4, 1, k.trim);
            c.rect(5, oy + 5, 1, 1, k.trim);
            c.rect(10, oy + 5, 1, 1, k.trim);
            c.rect(5, oy + 7, 6, 1, a);
        }
        Panel::Emblem => {
            c.ellipse(8.0, oy as f32 + 7.0, 5.5, 5.5, rgb(40, 40, 52));
            c.ellipse(8.0, oy as f32 + 7.0, 4.5, 4.5, k.trim);
            c.ellipse(8.0, oy as f32 + 7.0, 2.0, 2.0, rgb(255, 240, 200));
            c.rect(3, oy + 7, 10, 1, rgb(40, 40, 52));
        }
        Panel::Star => {
            c.rect(2, oy + 2, 12, 11, shade(k.wall_c, -10));
            let pts: Vec<(f32, f32)> = (0..10)
                .map(|i| {
                    let a = i as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
                    let r = if i % 2 == 0 { 5.0 } else { 2.2 };
                    (8.0 + r * a.cos(), oy as f32 + 7.5 + r * a.sin())
                })
                .collect();
            c.poly(&pts, k.trim);
            c.set(7, oy + 5, a);
        }
    }
}

/// Draws a building part; false if `name` isn't one.
fn building(c: &mut Canvas, oy: i32, name: &str) -> bool {
    let Some((kit_name, part)) = name.split_once('_') else {
        return false;
    };
    let Some(k) = kit(kit_name) else {
        return false;
    };
    let seed = name_seed(name);
    let side = |c: &mut Canvas, left: bool, col: C| {
        let (x, edge) = if left { (0, 0) } else { (13, 15) };
        c.rect(x, oy, 3, 16, col);
        c.rect(x + 1, oy, 1, 16, shade(col, 30));
        c.rect(edge, oy, 1, 16, shade(col, -50));
    };
    let frame = shade(k.wall_c, -45);
    match part {
        "roof" | "roof_l" | "roof_r" => {
            roof_surface(c, oy, &k, seed);
            if part != "roof" {
                side(c, part == "roof_l", shade(k.roof_c, -30));
            }
        }
        // The front of the roof: the roof, a fascia in the trim colour, and the top of the
        // wall in its shadow.
        "edge" | "edge_l" | "edge_r" => {
            wall_surface(c, oy, &k, seed);
            let mut roof = Canvas::new(16, 16);
            roof_surface(&mut roof, 0, &k, seed);
            for y in 0..8 {
                for x in 0..16 {
                    c.set(x, oy + y, roof.get(x, y));
                }
            }
            c.rect(0, oy + 8, 16, 3, k.trim);
            c.rect(0, oy + 8, 16, 1, shade(k.trim, 40));
            c.rect(0, oy + 10, 16, 1, shade(k.trim, -40));
            // A light strip in the accent colour along the fascia.
            for x in (1..16).step_by(3) {
                c.set(x, oy + 9, k.accent);
            }
            for x in 0..16 {
                for y in 11..13 {
                    c.set(x, oy + y, shade(c.get(x, oy + y), -40 + (y - 11) * 15));
                }
            }
            if part != "edge" {
                let left = part == "edge_l";
                let mut col = Canvas::new(16, 16);
                side(&mut col, left, shade(k.roof_c, -30));
                for y in 0..8 {
                    for x in 0..16 {
                        let p = col.get(x, y);
                        if p[3] == 255 {
                            c.set(x, oy + y, p);
                        }
                    }
                }
                let x = if left { 0 } else { 13 };
                c.rect(x, oy + 8, 3, 8, frame);
                c.rect(x + 1, oy + 8, 1, 8, shade(frame, 30));
            }
        }
        "wall" | "wall_l" | "wall_r" => {
            wall_surface(c, oy, &k, seed);
            if part != "wall" {
                side(c, part == "wall_l", frame);
            }
        }
        "window" => {
            wall_surface(c, oy, &k, seed);
            window(c, oy, &k);
        }
        "door" => {
            wall_surface(c, oy, &k, seed);
            door(c, oy, &k);
        }
        "panel" => {
            wall_surface(c, oy, &k, seed);
            panel(c, oy, &k);
        }
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------- town paving

/// Draws a town's paving; false if `name` isn't one.
fn road(c: &mut Canvas, oy: i32, name: &str) -> bool {
    let seed = name_seed(name);
    match name {
        // Voltport's pavements: lighter slabs with a cyan edge.
        "volt_walk" => {
            c.rect(0, oy, 16, 16, rgb(84, 90, 116));
            c.rect(0, oy + 15, 16, 1, rgb(60, 64, 86));
            c.rect(15, oy, 1, 16, rgb(60, 64, 86));
            c.rect(0, oy, 16, 1, rgb(100, 106, 134));
            c.rect(0, oy, 1, 16, rgb(100, 106, 134));
            c.set(7, oy + 7, rgb(96, 102, 130));
            return true;
        }
        // The towers around Voltport, seen from above: dark roofs with lit windows below.
        "volt_tower" => {
            c.rect(0, oy, 16, 16, rgb(36, 38, 58));
            for y in [2, 6, 10, 14] {
                for x in (1..16).step_by(3) {
                    let lit = (x as u32 * 7 + y as u32 * 3 + seed) % 8;
                    let col = match lit {
                        0 => rgb(88, 232, 255),
                        1 => rgb(232, 72, 184),
                        2 => rgb(255, 216, 120),
                        _ => rgb(52, 56, 80),
                    };
                    c.rect(x, oy + y, 2, 2, col);
                }
            }
            c.rect(0, oy, 16, 1, rgb(60, 64, 92));
            return true;
        }
        _ => {}
    }
    let Some(town) = name.strip_suffix("_road") else {
        return false;
    };
    match town {
        // Pale slabs with green light seams.
        "ash" => {
            speckle(
                c,
                oy,
                seed,
                rgb(214, 216, 206),
                rgb(196, 198, 188),
                rgb(228, 230, 222),
                19,
            );
            c.rect(0, oy + 15, 16, 1, rgb(176, 180, 170));
            c.rect(15, oy, 1, 16, rgb(176, 180, 170));
            c.rect(0, oy + 7, 16, 1, rgb(144, 216, 176));
            c.rect(0, oy + 8, 16, 1, rgb(186, 190, 180));
        }
        // Diamond-plate steel.
        "pine" => {
            c.rect(0, oy, 16, 16, rgb(112, 118, 126));
            for y in (0..16).step_by(4) {
                for x in (0..16).step_by(4) {
                    let o = if (y / 4) % 2 == 0 { 0 } else { 2 };
                    c.set((x + o) % 16, oy + y + 1, rgb(152, 158, 166));
                    c.set((x + o + 1) % 16, oy + y, rgb(152, 158, 166));
                    c.set((x + o + 1) % 16, oy + y + 1, rgb(84, 90, 98));
                }
            }
            c.rect(0, oy + 15, 16, 1, rgb(80, 84, 92));
            c.rect(15, oy, 1, 16, rgb(80, 84, 92));
        }
        // White deck boards with teal gaps.
        "tide" => {
            c.rect(0, oy, 16, 16, rgb(236, 240, 240));
            for y in [3, 7, 11, 15] {
                c.rect(0, oy + y, 16, 1, rgb(112, 184, 192));
            }
            for y in [0, 4, 8, 12] {
                c.rect(0, oy + y, 16, 1, WHITE);
            }
            c.set((seed % 16) as i32, oy + 5, rgb(208, 216, 220));
        }
        // Hexagonal pavers with moss between them.
        "fern" => {
            c.rect(0, oy, 16, 16, rgb(96, 148, 80));
            for (cx, cy) in [
                (4.0, 4.0),
                (12.0, 4.0),
                (0.0, 12.0),
                (8.0, 12.0),
                (16.0, 12.0),
            ] {
                c.ellipse(cx, oy as f32 + cy, 3.6, 3.4, rgb(196, 184, 148));
                c.ellipse(cx - 0.8, oy as f32 + cy - 0.8, 2.0, 1.6, rgb(216, 206, 172));
            }
        }
        // Dark asphalt with neon lane dots.
        "volt" => {
            speckle(
                c,
                oy,
                seed,
                rgb(52, 56, 72),
                rgb(44, 48, 62),
                rgb(64, 68, 86),
                11,
            );
            if seed.is_multiple_of(3) {
                c.set(15, oy + 15, rgb(64, 150, 190));
            }
        }
        // Heated metal walkway: blue-grey plates with warm lines.
        "rime" => {
            c.rect(0, oy, 16, 16, rgb(150, 162, 180));
            c.rect(0, oy + 7, 16, 2, rgb(124, 136, 156));
            c.rect(0, oy, 16, 1, rgb(176, 188, 204));
            c.rect(0, oy + 9, 16, 1, rgb(176, 188, 204));
            for x in [3, 11] {
                c.rect(x, oy + 3, 2, 1, rgb(240, 136, 80));
                c.rect(x, oy + 12, 2, 1, rgb(240, 136, 80));
            }
        }
        // Dark stone with violet glowing joints.
        "gloam" => {
            c.rect(0, oy, 16, 16, rgb(60, 56, 76));
            c.rect(0, oy + 7, 16, 1, rgb(140, 96, 200));
            c.rect(7, oy, 1, 7, rgb(140, 96, 200));
            c.rect(15, oy + 8, 1, 8, rgb(140, 96, 200));
            c.rect(0, oy, 16, 1, rgb(76, 72, 96));
            c.rect(0, oy + 8, 16, 1, rgb(76, 72, 96));
            c.set(3, oy + 3, rgb(84, 80, 104));
        }
        // Sandstone slabs with copper inlay.
        "sky" => {
            speckle(
                c,
                oy,
                seed,
                rgb(222, 200, 156),
                rgb(204, 182, 140),
                rgb(236, 218, 178),
                21,
            );
            c.rect(0, oy + 7, 16, 1, rgb(196, 120, 72));
            c.rect(0, oy + 15, 16, 1, rgb(196, 176, 134));
            c.rect(15, oy, 1, 16, rgb(196, 176, 134));
        }
        // Basalt slabs with glowing cracks.
        "crest" => {
            c.rect(0, oy, 16, 16, rgb(56, 50, 52));
            c.rect(0, oy + 7, 16, 1, rgb(36, 30, 32));
            c.rect(0, oy + 15, 16, 1, rgb(36, 30, 32));
            c.rect(9, oy, 1, 7, rgb(36, 30, 32));
            c.rect(3, oy + 8, 1, 7, rgb(36, 30, 32));
            let x = 2 + (seed % 5) as i32;
            for (dx, dy) in [(0, 2), (1, 3), (2, 3), (3, 4)] {
                c.set(x + dx, oy + dy, rgb(255, 128, 40));
            }
            c.rect(0, oy, 16, 1, rgb(72, 66, 68));
        }
        // Polished white tiles with gold lines.
        "crown" => {
            c.rect(0, oy, 16, 16, rgb(240, 240, 236));
            c.rect(0, oy + 15, 16, 1, rgb(216, 176, 64));
            c.rect(15, oy, 1, 16, rgb(216, 176, 64));
            c.rect(0, oy + 7, 16, 1, rgb(220, 220, 216));
            c.rect(7, oy, 1, 16, rgb(220, 220, 216));
            c.set(2, oy + 2, WHITE);
            c.set(3, oy + 2, WHITE);
        }
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------- interiors

/// An interior's look: wall colour, trim, light strip and wall pattern, and its floor.
#[derive(Clone, Copy)]
struct Room {
    wall: C,
    trim: C,
    light: C,
    pattern: u8,
    floor: Floor,
    outside: C,
}

#[derive(Clone, Copy, PartialEq)]
enum Floor {
    Wood(C),
    Deck(C),
    Tiles(C, C),
    Carpet(C),
    Hex(C),
    Glow(C, C),
}

fn room(name: &str) -> Option<Room> {
    let r = |wall, trim, light, pattern, floor, outside| Room {
        wall,
        trim,
        light,
        pattern,
        floor,
        outside,
    };
    let sky = rgb(150, 200, 240);
    // The neon halls (gyms and the League): dark navy panels trimmed in the accent, lit in
    // its second colour, over a dark checkered floor tinted with the accent.
    if let Some(accent_name) = name.strip_prefix("neon_") {
        let &(_, accent, spark) = crate::backdrops::NEON.iter().find(|n| n.0 == accent_name)?;
        let tint = |base: C, k: f32| {
            rgb(
                (base[0] as f32 + accent[0] as f32 * k) as u8,
                (base[1] as f32 + accent[1] as f32 * k) as u8,
                (base[2] as f32 + accent[2] as f32 * k) as u8,
            )
        };
        return Some(r(
            tint(rgb(36, 40, 62), 0.05),
            accent,
            spark,
            4,
            Floor::Tiles(tint(rgb(38, 36, 56), 0.20), tint(rgb(30, 28, 46), 0.14)),
            rgb(10, 10, 24),
        ));
    }
    Some(match name {
        "ash" => r(
            rgb(236, 238, 230),
            rgb(84, 184, 136),
            rgb(176, 240, 200),
            0,
            Floor::Wood(rgb(212, 172, 120)),
            sky,
        ),
        "pine" => r(
            rgb(124, 136, 150),
            rgb(232, 140, 48),
            rgb(255, 196, 80),
            1,
            Floor::Deck(rgb(108, 114, 124)),
            rgb(176, 168, 152),
        ),
        "tide" => r(
            rgb(240, 244, 248),
            rgb(36, 164, 176),
            rgb(120, 232, 240),
            2,
            Floor::Tiles(rgb(176, 224, 228), rgb(144, 204, 212)),
            rgb(64, 144, 208),
        ),
        "fern" => r(
            rgb(212, 224, 196),
            rgb(96, 148, 80),
            rgb(255, 224, 140),
            3,
            Floor::Wood(rgb(168, 128, 88)),
            rgb(140, 210, 150),
        ),
        "volt" => r(
            rgb(48, 54, 80),
            rgb(232, 72, 184),
            rgb(88, 232, 255),
            4,
            Floor::Glow(rgb(40, 44, 60), rgb(88, 232, 255)),
            rgb(40, 40, 72),
        ),
        "rime" => r(
            rgb(226, 230, 238),
            rgb(240, 116, 56),
            rgb(255, 200, 120),
            5,
            Floor::Carpet(rgb(112, 132, 168)),
            rgb(220, 232, 248),
        ),
        "gloam" => r(
            rgb(68, 60, 96),
            rgb(40, 34, 60),
            rgb(200, 140, 255),
            4,
            Floor::Tiles(rgb(84, 72, 112), rgb(68, 58, 92)),
            rgb(48, 40, 88),
        ),
        "sky" => r(
            rgb(236, 220, 186),
            rgb(184, 108, 60),
            rgb(88, 208, 196),
            0,
            Floor::Tiles(rgb(226, 204, 160), rgb(210, 186, 142)),
            rgb(136, 200, 240),
        ),
        "crest" => r(
            rgb(74, 66, 68),
            rgb(36, 30, 32),
            rgb(255, 128, 40),
            1,
            Floor::Glow(rgb(56, 50, 52), rgb(255, 128, 40)),
            rgb(120, 60, 48),
        ),
        "crown" => r(
            rgb(246, 244, 238),
            rgb(216, 176, 64),
            rgb(255, 232, 150),
            0,
            Floor::Tiles(rgb(244, 242, 236), rgb(228, 224, 214)),
            sky,
        ),
        // Healing Centres, shops and labs.
        "clinic" => r(
            rgb(248, 246, 248),
            rgb(232, 96, 128),
            rgb(255, 176, 200),
            0,
            Floor::Tiles(rgb(248, 236, 240), rgb(236, 216, 224)),
            sky,
        ),
        "mart" => r(
            rgb(244, 246, 250),
            rgb(64, 120, 220),
            rgb(140, 210, 255),
            0,
            Floor::Tiles(rgb(236, 240, 248), rgb(216, 224, 240)),
            sky,
        ),
        "lab" => r(
            rgb(232, 236, 244),
            rgb(80, 96, 128),
            rgb(120, 220, 255),
            2,
            Floor::Hex(rgb(196, 204, 220)),
            sky,
        ),
        // Gyms and League rooms: dark steel halls with coloured light.
        "arena" => r(
            rgb(64, 70, 88),
            rgb(36, 40, 52),
            rgb(255, 184, 88),
            4,
            Floor::Deck(rgb(84, 90, 104)),
            rgb(40, 44, 60),
        ),
        "league" => r(
            rgb(244, 242, 236),
            rgb(216, 176, 64),
            rgb(255, 232, 150),
            0,
            Floor::Tiles(rgb(240, 238, 232), rgb(222, 218, 208)),
            rgb(48, 56, 96),
        ),
        _ => return None,
    })
}

fn floor(c: &mut Canvas, oy: i32, f: Floor, seed: u32) {
    match f {
        Floor::Wood(base) => {
            c.rect(0, oy, 16, 16, base);
            for (k, y) in [0, 4, 8, 12].into_iter().enumerate() {
                c.rect(0, oy + y + 3, 16, 1, shade(base, -34));
                c.rect(0, oy + y, 16, 1, shade(base, 16));
                let x = ((k as u32 * 7 + seed) % 16) as i32;
                c.rect(x, oy + y, 1, 3, shade(base, -34));
            }
        }
        Floor::Deck(base) => {
            c.rect(0, oy, 16, 16, base);
            c.rect(0, oy + 7, 16, 2, shade(base, -24));
            c.rect(7, oy, 2, 16, shade(base, -24));
            c.rect(0, oy, 16, 1, shade(base, 20));
            c.rect(0, oy + 9, 16, 1, shade(base, 20));
            for (x, y) in [(2, 2), (12, 2), (2, 12), (12, 12)] {
                c.set(x, oy + y, shade(base, 40));
            }
        }
        Floor::Tiles(a, b) => {
            for y in 0..16 {
                for x in 0..16 {
                    let on = (x / 8 + y / 8) % 2 == 0;
                    c.set(x, oy + y, if on { a } else { b });
                }
            }
            c.rect(0, oy, 16, 1, shade(a, 10));
            c.set(1, oy + 1, shade(a, 20));
        }
        Floor::Carpet(base) => {
            speckle(c, oy, seed, base, shade(base, -14), shade(base, 12), 5);
        }
        Floor::Hex(base) => {
            c.rect(0, oy, 16, 16, shade(base, -30));
            for (cx, cy) in [
                (4.0, 4.0),
                (12.0, 4.0),
                (0.0, 12.0),
                (8.0, 12.0),
                (16.0, 12.0),
            ] {
                c.ellipse(cx, oy as f32 + cy, 3.7, 3.5, base);
                c.set(cx as i32 - 1, oy + cy as i32 - 2, shade(base, 20));
            }
        }
        Floor::Glow(base, glow) => {
            c.rect(0, oy, 16, 16, base);
            c.rect(0, oy + 15, 16, 1, shade(glow, -100));
            c.rect(15, oy, 1, 16, shade(glow, -100));
            c.set(15, oy + 15, shade(glow, -40));
            c.rect(0, oy, 16, 1, shade(base, 14));
        }
    }
}

fn interior_wall(c: &mut Canvas, oy: i32, r: &Room, part: &str, seed: u32) {
    let (w, light, dark) = (r.wall, shade(r.wall, 18), shade(r.wall, -26));
    c.rect(0, oy, 16, 16, w);
    match r.pattern {
        // Vertical panels.
        0 => {
            for x in [0, 8] {
                c.rect(x, oy, 1, 16, dark);
                c.rect(x + 1, oy, 1, 16, light);
            }
        }
        // Riveted plates.
        1 => {
            c.rect(0, oy + 7, 16, 1, dark);
            for (x, y) in [(2, 2), (13, 2), (2, 11), (13, 11)] {
                c.set(x, oy + y, light);
                c.set(x + 1, oy + y + 1, dark);
            }
        }
        // Curved hull ribs.
        2 => {
            for x in [3, 11] {
                c.rect(x, oy, 2, 16, dark);
                c.rect(x, oy, 1, 16, light);
            }
        }
        // Lattice with leaves.
        3 => {
            for i in 0..16 {
                c.set(i, oy + (i % 8), dark);
                c.set(15 - i, oy + (i % 8) + 8, dark);
            }
            c.rect(4, oy + 5, 2, 2, rgb(104, 168, 88));
            c.rect(11, oy + 11, 2, 2, rgb(104, 168, 88));
        }
        // Dark panels with a light strip.
        4 => {
            c.rect(0, oy + 3, 16, 1, shade(r.light, -60));
            c.rect(0, oy + 4, 16, 1, r.light);
            c.rect(7, oy + 5, 1, 11, dark);
        }
        // Quilted padding.
        _ => {
            for (x, y) in [(3, 3), (11, 3), (7, 9), (15, 9), (3, 15), (11, 15)] {
                c.set(x, oy + y, dark);
                c.set(x + 1, oy + y - 1, light);
            }
        }
    }
    match part {
        "iwall" => {}
        "iwindow" => {
            c.rect(3, oy + 3, 10, 10, r.trim);
            c.rect(4, oy + 4, 8, 8, r.outside);
            c.rect(4, oy + 9, 8, 3, shade(r.outside, -30));
            c.rect(7, oy + 4, 2, 8, r.trim);
            c.set(5, oy + 5, shade(r.outside, 50));
            c.set(5, oy + 6, shade(r.outside, 30));
        }
        "idoor" => {
            // A sliding door in the back wall, lit along its top.
            c.rect(2, oy + 1, 12, 15, r.trim);
            c.rect(3, oy + 2, 10, 14, shade(r.wall, -50));
            c.rect(3, oy + 2, 10, 1, r.light);
            c.rect(7, oy + 3, 2, 13, shade(r.wall, -80));
            c.rect(4, oy + 8, 2, 1, r.light);
            c.rect(10, oy + 8, 2, 1, r.light);
        }
        "iart" => {
            // Framed art: hills under a sky in the room's light colour.
            c.rect(3, oy + 2, 10, 9, r.trim);
            c.rect(4, oy + 3, 8, 7, shade(r.light, 40));
            c.poly(
                &[
                    (4.0, oy as f32 + 10.0),
                    (7.0, oy as f32 + 6.0),
                    (10.0, oy as f32 + 10.0),
                ],
                rgb(96, 168, 120),
            );
            c.poly(
                &[
                    (7.0, oy as f32 + 10.0),
                    (10.0, oy as f32 + 7.0),
                    (12.0, oy as f32 + 10.0),
                ],
                rgb(72, 136, 104),
            );
            c.set(10, oy + 4, rgb(255, 232, 140));
        }
        "ishelf" => {
            // A wall shelf with things on it.
            c.rect(1, oy + 9, 14, 2, r.trim);
            c.rect(1, oy + 9, 14, 1, shade(r.trim, 40));
            c.rect(2, oy + 5, 2, 4, rgb(88, 160, 232));
            c.rect(5, oy + 6, 2, 3, rgb(232, 96, 128));
            c.ellipse(10.5, oy as f32 + 7.0, 2.0, 2.0, LEAF);
            c.rect(10, oy + 8, 2, 1, PLASTIC);
            c.rect(13, oy + 4, 1, 5, rgb(248, 200, 72));
        }
        "iscreen" => {
            // A wall display.
            c.rect(2, oy + 3, 12, 9, rgb(24, 26, 36));
            c.rect(3, oy + 4, 10, 7, shade(r.light, -70));
            for (k, y) in [5, 7, 9].into_iter().enumerate() {
                let len = 3 + ((seed as usize + k * 3) % 6) as i32;
                c.rect(4, oy + y, len, 1, r.light);
            }
            c.rect(2, oy + 12, 12, 1, r.trim);
        }
        // The base of the wall: a skirting strip and the wall's shadow on the floor below.
        "iwallb" => {
            c.rect(0, oy + 10, 16, 1, r.light);
            c.rect(0, oy + 11, 16, 5, r.trim);
            c.rect(0, oy + 11, 16, 1, shade(r.trim, 30));
            c.rect(0, oy + 15, 16, 1, shade(r.trim, -40));
        }
        _ => {}
    }
}

fn room_tile(c: &mut Canvas, oy: i32, name: &str) -> bool {
    let seed = name_seed(name);
    if let Some(town) = name.strip_suffix("_floor") {
        let Some(r) = room(town) else { return false };
        floor(c, oy, r.floor, seed);
        return true;
    }
    for part in [
        "iwallb", "iwall", "iwindow", "iscreen", "iart", "ishelf", "idoor",
    ] {
        if let Some(town) = name.strip_suffix(&format!("_{part}")) {
            let Some(r) = room(town) else { return false };
            interior_wall(c, oy, &r, part, seed);
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------- objects

/// A soft shadow on the ground under an object.
fn shadow(c: &mut Canvas, oy: i32, cx: f32, y: f32, rx: f32) {
    for py in (y - 1.5) as i32..=(y + 1.5) as i32 {
        for px in (cx - rx) as i32..=(cx + rx) as i32 {
            let dx = (px as f32 + 0.5 - cx) / rx;
            let dy = (py as f32 + 0.5 - y) / 1.6;
            if dx * dx + dy * dy <= 1.0 {
                let p = c.get(px, oy + py);
                c.set(px, oy + py, shade(p, -36));
            }
        }
    }
}

/// A box seen from above and in front: its top face, then its front face below.
#[allow(clippy::too_many_arguments)]
fn block(c: &mut Canvas, oy: i32, x: i32, y: i32, w: i32, top_h: i32, front_h: i32, col: C) {
    c.rect(x, oy + y, w, top_h, shade(col, 26));
    c.rect(x, oy + y + top_h, w, front_h, col);
    c.rect(x, oy + y + top_h, w, 1, shade(col, -20));
    c.rect(x, oy + y + top_h + front_h - 1, w, 1, shade(col, -50));
    c.rect(x, oy + y, 1, top_h + front_h, shade(col, -30));
    c.rect(x + w - 1, oy + y, 1, top_h + front_h, shade(col, -45));
}

fn screen_lines(c: &mut Canvas, oy: i32, x: i32, y: i32, w: i32, h: i32, glow: C) {
    c.rect(x, oy + y, w, h, shade(glow, -110));
    for k in (0..h).step_by(2) {
        let len = (w - 2).min(2 + (k * 5 % w.max(1)));
        c.rect(x + 1, oy + y + k, len, 1, glow);
    }
}

const METAL: C = rgb(168, 176, 188);
const METAL_DARK: C = rgb(104, 112, 128);
const PLASTIC: C = rgb(236, 238, 242);
const LEAF: C = rgb(88, 168, 88);
const LEAF_LIGHT: C = rgb(140, 208, 112);
const SCREEN: C = rgb(110, 220, 255);

/// Draws an object over whatever is already in the tile; false if `thing` isn't one.
fn object(c: &mut Canvas, oy: i32, thing: &str) -> bool {
    let o = oy as f32;
    match thing {
        // ---- street furniture
        "lamp" | "lamp_green" | "lamp_amber" | "lamp_cyan" | "lamp_violet" | "lamp_warm"
        | "lamp_gold" | "lamp_lava" | "lamp_pink" => {
            let light = match thing {
                "lamp_green" => rgb(144, 240, 184),
                "lamp_amber" => rgb(255, 200, 96),
                "lamp_violet" => rgb(208, 156, 255),
                "lamp_warm" => rgb(255, 216, 150),
                "lamp_gold" => rgb(255, 228, 140),
                "lamp_lava" => rgb(255, 144, 64),
                "lamp_pink" => rgb(255, 120, 200),
                _ => SCREEN,
            };
            shadow(c, oy, 8.5, 14.5, 3.5);
            c.rect(7, oy + 3, 2, 12, METAL_DARK);
            c.rect(7, oy + 3, 1, 12, METAL);
            c.rect(6, oy + 14, 4, 1, METAL_DARK);
            // A slim LED head over the path.
            c.rect(4, oy + 1, 8, 2, METAL_DARK);
            c.rect(5, oy + 3, 6, 1, light);
            c.rect(6, oy + 4, 4, 1, shade(light, -40));
        }
        "bench" => {
            shadow(c, oy, 8.0, 13.5, 7.0);
            c.rect(1, oy + 6, 14, 3, PLASTIC);
            c.rect(1, oy + 6, 14, 1, WHITE);
            c.rect(1, oy + 9, 14, 2, METAL_DARK);
            c.rect(2, oy + 11, 2, 3, METAL_DARK);
            c.rect(12, oy + 11, 2, 3, METAL_DARK);
            c.rect(1, oy + 4, 14, 2, METAL);
        }
        "planter" | "planter_gold" => {
            let rim = if thing == "planter_gold" {
                rgb(216, 176, 64)
            } else {
                METAL
            };
            shadow(c, oy, 8.0, 14.5, 6.0);
            block(c, oy, 2, 9, 12, 2, 4, rim);
            c.rect(3, oy + 9, 10, 1, rgb(96, 72, 56));
            // A small tree.
            c.rect(7, oy + 5, 2, 5, TRUNK);
            c.ellipse(8.0, o + 4.5, 5.0, 4.0, LEAF_EDGE);
            c.ellipse(8.0, o + 4.0, 4.2, 3.2, LEAF);
            c.ellipse(6.5, o + 3.0, 2.0, 1.4, LEAF_LIGHT);
        }
        "flowerbox" => {
            shadow(c, oy, 8.0, 14.0, 7.0);
            block(c, oy, 1, 9, 14, 2, 4, METAL);
            for (x, col) in [
                (3, rgb(248, 120, 160)),
                (6, rgb(248, 216, 72)),
                (9, rgb(160, 120, 248)),
                (12, rgb(248, 120, 160)),
            ] {
                c.rect(x, oy + 8, 1, 2, LEAF);
                c.rect(x - 1, oy + 6, 3, 2, col);
                c.set(x, oy + 6, WHITE);
            }
        }
        "bin" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            block(c, oy, 5, 6, 6, 2, 7, rgb(72, 168, 112));
            c.rect(6, oy + 10, 4, 1, WHITE);
        }
        "kiosk" => {
            shadow(c, oy, 8.0, 14.5, 4.5);
            c.rect(6, oy + 9, 4, 6, METAL_DARK);
            c.rect(3, oy + 1, 10, 9, METAL_DARK);
            screen_lines(c, oy, 4, 2, 8, 7, SCREEN);
            c.rect(3, oy + 1, 10, 1, METAL);
        }
        "vending" => {
            shadow(c, oy, 8.0, 15.0, 6.0);
            block(c, oy, 2, 0, 12, 2, 14, rgb(216, 64, 88));
            c.rect(3, oy + 3, 7, 9, rgb(40, 48, 72));
            for y in [4, 7, 10] {
                for x in [4, 6, 8] {
                    c.set(x, oy + y, rgb(248, 216, 72));
                    c.set(x, oy + y + 1, rgb(120, 220, 255));
                }
            }
            c.rect(11, oy + 4, 2, 2, SCREEN);
            c.rect(11, oy + 8, 2, 1, BLACK);
        }
        "solar" => {
            shadow(c, oy, 8.0, 14.0, 7.0);
            c.rect(7, oy + 10, 2, 4, METAL_DARK);
            c.poly(
                &[
                    (1.0, o + 10.0),
                    (15.0, o + 10.0),
                    (13.0, o + 3.0),
                    (3.0, o + 3.0),
                ],
                rgb(176, 184, 196),
            );
            c.poly(
                &[
                    (2.0, o + 9.5),
                    (14.0, o + 9.5),
                    (12.5, o + 3.5),
                    (3.5, o + 3.5),
                ],
                rgb(44, 64, 116),
            );
            for x in [5, 8, 11] {
                c.rect(x, oy + 4, 1, 6, rgb(80, 104, 156));
            }
            c.rect(3, oy + 6, 10, 1, rgb(80, 104, 156));
            c.set(4, oy + 4, rgb(176, 200, 240));
        }
        "dish" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            c.rect(7, oy + 9, 2, 5, METAL_DARK);
            c.rect(5, oy + 13, 6, 2, METAL_DARK);
            c.ellipse(8.0, o + 6.0, 6.0, 5.0, METAL_DARK);
            c.ellipse(7.5, o + 5.5, 5.0, 4.0, PLASTIC);
            c.ellipse(9.0, o + 6.5, 2.5, 2.0, METAL);
            c.rect(8, oy + 3, 1, 4, METAL_DARK);
            c.set(8, oy + 2, rgb(255, 72, 72));
        }
        "antenna" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(7, oy + 1, 2, 14, METAL_DARK);
            c.rect(7, oy + 1, 1, 14, METAL);
            for y in [3, 7] {
                c.rect(4, oy + y, 8, 1, METAL);
            }
            c.set(8, oy, rgb(255, 72, 72));
            c.rect(5, oy + 14, 6, 1, METAL_DARK);
        }
        "holosign" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(7, oy + 10, 2, 5, METAL_DARK);
            c.rect(5, oy + 14, 6, 1, METAL_DARK);
            c.rect(2, oy + 1, 12, 9, shade(SCREEN, -100));
            c.rect(2, oy + 1, 12, 1, SCREEN);
            c.rect(2, oy + 9, 12, 1, SCREEN);
            for y in [3, 5, 7] {
                c.rect(4, oy + y, 8, 1, shade(SCREEN, -20));
            }
        }
        "hovercar" | "hovercar_red" | "hovercar_white" => {
            let body = match thing {
                "hovercar_red" => rgb(216, 72, 72),
                "hovercar_white" => rgb(232, 236, 240),
                _ => rgb(72, 120, 216),
            };
            shadow(c, oy, 8.0, 14.0, 7.5);
            c.rect(1, oy + 4, 14, 8, shade(body, -40));
            c.rect(1, oy + 4, 14, 7, body);
            c.rect(3, oy + 5, 10, 4, rgb(48, 64, 96));
            c.rect(4, oy + 5, 4, 1, rgb(176, 220, 248));
            c.rect(1, oy + 11, 14, 1, SCREEN);
            c.set(1, oy + 8, rgb(255, 232, 140));
            c.set(14, oy + 8, rgb(255, 80, 80));
        }
        "crate" => {
            shadow(c, oy, 8.0, 14.5, 6.5);
            block(c, oy, 2, 3, 12, 3, 9, rgb(148, 156, 168));
            c.rect(4, oy + 8, 8, 1, METAL_DARK);
            c.rect(4, oy + 10, 8, 1, METAL_DARK);
            c.rect(3, oy + 6, 1, 8, rgb(240, 168, 64));
        }
        "container" | "container_blue" => {
            let col = if thing == "container" {
                rgb(208, 104, 64)
            } else {
                rgb(64, 120, 192)
            };
            shadow(c, oy, 8.0, 15.0, 7.5);
            block(c, oy, 0, 1, 16, 3, 12, col);
            for x in (2..15).step_by(3) {
                c.rect(x, oy + 5, 1, 9, shade(col, -30));
            }
        }
        "barrel" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            c.rect(4, oy + 4, 8, 10, rgb(232, 176, 48));
            c.ellipse(8.0, o + 4.0, 4.0, 1.6, rgb(248, 208, 96));
            c.rect(4, oy + 7, 8, 1, rgb(176, 120, 32));
            c.rect(4, oy + 11, 8, 1, rgb(176, 120, 32));
            c.rect(4, oy + 4, 1, 10, rgb(176, 120, 32));
            c.rect(6, oy + 8, 3, 2, BLACK);
        }
        "orecart" => {
            shadow(c, oy, 8.0, 14.5, 7.0);
            c.rect(0, oy + 13, 16, 1, METAL_DARK);
            c.rect(2, oy + 5, 12, 7, rgb(120, 96, 80));
            c.rect(2, oy + 5, 12, 1, rgb(160, 132, 112));
            c.ellipse(8.0, o + 5.0, 5.0, 2.0, rgb(96, 100, 116));
            c.set(6, oy + 4, rgb(120, 220, 255));
            c.set(9, oy + 4, rgb(248, 216, 72));
            c.ellipse(4.5, o + 12.5, 1.5, 1.5, BLACK);
            c.ellipse(11.5, o + 12.5, 1.5, 1.5, BLACK);
        }
        "drill" => {
            shadow(c, oy, 8.0, 14.5, 6.0);
            c.rect(3, oy + 9, 10, 5, rgb(232, 176, 48));
            c.rect(3, oy + 9, 10, 1, rgb(248, 208, 96));
            c.rect(6, oy + 1, 4, 8, METAL_DARK);
            c.rect(7, oy + 1, 1, 8, METAL);
            c.poly(&[(6.0, o + 9.0), (10.0, o + 9.0), (8.0, o + 15.5)], METAL);
            c.rect(4, oy + 11, 2, 1, BLACK);
        }
        "floodlight" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(7, oy + 4, 2, 11, METAL_DARK);
            c.rect(3, oy + 1, 10, 4, METAL_DARK);
            c.rect(4, oy + 2, 3, 2, rgb(255, 244, 200));
            c.rect(9, oy + 2, 3, 2, rgb(255, 244, 200));
        }
        "pipes" => {
            shadow(c, oy, 8.0, 14.5, 7.0);
            for (y, col) in [
                (5, rgb(120, 128, 144)),
                (8, rgb(200, 120, 64)),
                (11, rgb(120, 128, 144)),
            ] {
                c.rect(0, oy + y, 16, 3, col);
                c.rect(0, oy + y, 16, 1, shade(col, 40));
                c.rect(0, oy + y + 2, 16, 1, shade(col, -40));
            }
        }
        "buoy" => {
            c.ellipse(8.0, o + 11.0, 5.0, 2.5, shade(WATER, 30));
            c.rect(5, oy + 5, 6, 7, rgb(240, 96, 64));
            c.rect(5, oy + 7, 6, 2, WHITE);
            c.rect(7, oy + 1, 2, 4, METAL_DARK);
            c.set(8, oy, rgb(255, 232, 120));
        }
        "boat" => {
            c.ellipse(8.0, o + 9.0, 7.5, 4.5, shade(WATER, -20));
            c.ellipse(8.0, o + 8.0, 7.0, 4.0, WHITE);
            c.ellipse(8.0, o + 8.0, 5.0, 2.5, rgb(36, 164, 176));
            c.rect(5, oy + 6, 5, 3, rgb(176, 220, 248));
            c.rect(1, oy + 10, 14, 1, SCREEN);
        }
        "umbrella" => {
            shadow(c, oy, 8.0, 14.5, 6.0);
            c.rect(7, oy + 6, 2, 9, METAL);
            // A canopy in teal and white segments.
            for y in 1..9 {
                for x in 0..16 {
                    let (dx, dy) = ((x as f32 + 0.5 - 8.0) / 7.5, (y as f32 + 0.5 - 5.0) / 4.0);
                    if dx * dx + dy * dy <= 1.0 {
                        let seg = ((x as f32 - 8.0) / (y as f32 + 2.0) * 2.0).round() as i32;
                        let col = if seg.rem_euclid(2) == 0 {
                            rgb(36, 164, 176)
                        } else {
                            WHITE
                        };
                        c.set(x, oy + y, if y >= 7 { shade(col, -30) } else { col });
                    }
                }
            }
            c.set(8, oy, METAL);
        }
        "palm_pot" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            block(c, oy, 4, 10, 8, 2, 3, PLASTIC);
            c.rect(7, oy + 4, 2, 7, TRUNK);
            for (dx, dy) in [(-5, 1), (5, 1), (-4, -2), (4, -2), (0, -3)] {
                c.ellipse(
                    8.0 + dx as f32 * 0.6,
                    o + 4.0 + dy as f32 * 0.6,
                    3.0,
                    1.5,
                    LEAF,
                );
            }
            c.ellipse(6.0, o + 2.5, 2.0, 1.0, LEAF_LIGHT);
        }
        "lifebuoy" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(7, oy + 2, 2, 13, METAL_DARK);
            c.ellipse(8.0, o + 7.0, 4.5, 4.5, rgb(240, 96, 64));
            c.ellipse(8.0, o + 7.0, 2.0, 2.0, METAL_DARK);
            c.rect(3, oy + 6, 2, 2, WHITE);
            c.rect(11, oy + 6, 2, 2, WHITE);
        }
        "turbine_small" => {
            shadow(c, oy, 8.0, 14.5, 3.0);
            c.rect(7, oy + 5, 2, 10, PLASTIC);
            c.ellipse(8.0, o + 4.0, 1.5, 1.5, METAL);
            c.poly(&[(8.0, o + 4.0), (9.0, o + 3.0), (14.0, o + 1.0)], PLASTIC);
            c.poly(&[(8.0, o + 4.0), (7.0, o + 3.0), (3.0, o + 0.0)], PLASTIC);
            c.poly(&[(8.0, o + 4.0), (8.0, o + 5.0), (7.0, o + 11.0)], PLASTIC);
        }
        "hydro" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(5, oy + 1, 6, 14, rgb(200, 236, 220));
            c.rect(5, oy + 1, 1, 14, WHITE);
            for y in [3, 7, 11] {
                c.rect(4, oy + y, 8, 2, LEAF);
                c.set(4, oy + y, LEAF_LIGHT);
                c.set(11, oy + y + 1, rgb(248, 120, 120));
            }
            c.rect(5, oy + 14, 6, 1, METAL_DARK);
        }
        "trellis" => {
            shadow(c, oy, 8.0, 14.5, 7.0);
            for x in [2, 8, 14] {
                c.rect(x, oy + 1, 1, 14, WOOD_MID);
            }
            for y in [3, 8, 13] {
                c.rect(1, oy + y, 15, 1, WOOD_MID);
            }
            for (x, y) in [(3, 2), (6, 5), (10, 4), (12, 9), (4, 10), (9, 12), (13, 2)] {
                c.rect(x, oy + y, 2, 2, LEAF);
                c.set(x, oy + y, LEAF_LIGHT);
            }
            c.set(7, oy + 6, rgb(248, 120, 160));
            c.set(11, oy + 10, rgb(248, 216, 72));
        }
        "bigflower" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(7, oy + 7, 2, 8, LEAF);
            c.ellipse(5.0, o + 11.0, 2.5, 1.2, LEAF);
            c.ellipse(11.0, o + 10.0, 2.5, 1.2, LEAF);
            for (dx, dy) in [
                (-3.0, 0.0),
                (3.0, 0.0),
                (0.0, -3.0),
                (0.0, 3.0),
                (-2.0, -2.0),
                (2.0, 2.0),
                (2.0, -2.0),
                (-2.0, 2.0),
            ] {
                c.ellipse(8.0 + dx, o + 5.0 + dy, 2.2, 2.2, rgb(248, 128, 168));
            }
            c.ellipse(8.0, o + 5.0, 2.0, 2.0, rgb(255, 216, 96));
        }
        "glowshroom" => {
            for (x, y, r) in [(5.0, 10.0, 2.8), (11.0, 8.0, 3.2), (8.0, 13.0, 2.0)] {
                c.rect(x as i32, oy + y as i32, 1, 3, rgb(216, 208, 232));
                c.ellipse(x, o + y, r, r * 0.65, rgb(120, 220, 232));
                c.ellipse(x - 0.6, o + y - 0.6, r * 0.5, r * 0.3, rgb(200, 252, 255));
            }
        }
        "beehive" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            c.rect(7, oy + 10, 2, 5, METAL_DARK);
            for (y, w) in [(3, 6), (5, 8), (7, 8), (9, 6)] {
                c.rect(8 - w / 2, oy + y, w, 2, rgb(248, 200, 72));
                c.rect(8 - w / 2, oy + y + 1, w, 1, rgb(208, 152, 48));
            }
            c.set(8, oy + 8, BLACK);
            c.set(12, oy + 4, rgb(40, 40, 40));
        }
        "billboard" => {
            shadow(c, oy, 8.0, 14.5, 7.0);
            c.rect(3, oy + 10, 1, 5, METAL_DARK);
            c.rect(12, oy + 10, 1, 5, METAL_DARK);
            c.rect(0, oy + 1, 16, 10, rgb(24, 26, 40));
            c.rect(1, oy + 2, 14, 8, rgb(232, 72, 184));
            c.rect(1, oy + 2, 14, 4, rgb(88, 232, 255));
            c.rect(3, oy + 4, 5, 1, WHITE);
            c.rect(3, oy + 7, 9, 1, WHITE);
        }
        "neon" => {
            c.rect(2, oy + 2, 12, 10, rgb(24, 26, 40));
            c.rect(3, oy + 3, 10, 1, rgb(232, 72, 184));
            c.rect(3, oy + 10, 10, 1, rgb(232, 72, 184));
            c.rect(3, oy + 3, 1, 8, rgb(232, 72, 184));
            c.rect(12, oy + 3, 1, 8, rgb(232, 72, 184));
            c.rect(5, oy + 6, 6, 2, rgb(88, 232, 255));
            c.rect(7, oy + 12, 2, 3, METAL_DARK);
        }
        "charger" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            block(c, oy, 4, 2, 8, 2, 12, rgb(48, 54, 82));
            c.rect(6, oy + 5, 4, 3, rgb(88, 232, 255));
            c.rect(6, oy + 10, 4, 1, rgb(104, 224, 112));
            c.rect(3, oy + 9, 1, 4, BLACK);
        }
        // ---- map exits: glowing chevrons painted on the road, pointing out of the map
        "exit_n" | "exit_s" | "exit_w" | "exit_e" => {
            let glow = rgb(120, 240, 255);
            let rim = rgb(24, 96, 140);
            // Two chevrons (in "north" coordinates: u across, v along, apex at the top).
            let mut put = |u: i32, v: i32, col: C| {
                if !(0..16).contains(&v) {
                    return;
                }
                let (x, y) = match thing {
                    "exit_n" => (u, v),
                    "exit_s" => (u, 15 - v),
                    "exit_w" => (v, u),
                    _ => (15 - v, u),
                };
                c.set(x, oy + y, col);
            };
            let ink = rgb(16, 40, 72);
            for top in [1, 7] {
                // A dark outline first, then a two-pixel glowing stroke.
                for k in 0..6 {
                    for (u, v) in [(7 - k, top + k), (8 + k, top + k)] {
                        for dv in -1..=3 {
                            put(u, v + dv, ink);
                        }
                    }
                }
                for k in 0..6 {
                    for (u, v) in [(7 - k, top + k), (8 + k, top + k)] {
                        put(u, v, glow);
                        put(u, v + 1, glow);
                        put(u, v + 2, rim);
                    }
                }
                put(7, top, WHITE);
                put(8, top, WHITE);
            }
        }
        "gatepost" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(6, oy + 3, 4, 12, METAL_DARK);
            c.rect(6, oy + 3, 1, 12, METAL);
            c.rect(5, oy + 13, 6, 2, METAL_DARK);
            // A light band down the pillar and a lit cap.
            c.rect(8, oy + 5, 1, 7, rgb(120, 240, 255));
            c.rect(5, oy + 1, 6, 2, rgb(120, 240, 255));
            c.rect(6, oy, 4, 1, WHITE);
            c.rect(5, oy + 3, 6, 1, rgb(24, 96, 140));
        }
        "pylon" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            // Two legs leaning together, braced.
            for k in 0..14 {
                let y = oy + 1 + k;
                let spread = k / 3;
                c.set(7 - spread, y, METAL_DARK);
                c.set(8 + spread, y, METAL_DARK);
            }
            for y in [4, 8, 12] {
                let spread = (y - 1) / 3;
                c.rect(7 - spread, oy + y, 2 + spread * 2, 1, METAL);
            }
            c.set(8, oy, rgb(88, 232, 255));
            c.set(3, oy + 4, rgb(88, 232, 255));
            c.set(12, oy + 4, rgb(88, 232, 255));
        }
        "transformer" => {
            shadow(c, oy, 8.0, 14.5, 6.5);
            block(c, oy, 2, 4, 12, 2, 10, rgb(112, 124, 108));
            for x in [4, 7, 10] {
                c.rect(x, oy + 7, 2, 6, rgb(88, 100, 86));
            }
            c.rect(5, oy + 1, 1, 3, METAL);
            c.rect(10, oy + 1, 1, 3, METAL);
            c.rect(6, oy + 8, 4, 2, rgb(248, 216, 72));
            c.set(7, oy + 9, BLACK);
        }
        "steamvent" => {
            shadow(c, oy, 8.0, 13.5, 5.0);
            c.ellipse(8.0, o + 12.0, 4.5, 2.0, METAL_DARK);
            c.ellipse(8.0, o + 11.5, 3.0, 1.2, BLACK);
            for (x, y, r) in [(8.0, 8.0, 3.0), (6.5, 5.0, 2.5), (9.0, 2.5, 2.0)] {
                c.ellipse(x, o + y, r, r * 0.8, rgb(236, 240, 248));
                c.ellipse(x + 0.6, o + y + 0.5, r * 0.6, r * 0.4, rgb(208, 216, 232));
            }
        }
        "snowbot" => {
            shadow(c, oy, 8.0, 14.5, 6.0);
            block(c, oy, 3, 5, 10, 2, 7, rgb(240, 116, 56));
            c.rect(1, oy + 10, 14, 3, METAL_DARK);
            c.rect(5, oy + 6, 6, 3, rgb(48, 64, 96));
            c.rect(6, oy + 6, 2, 1, SCREEN);
            c.rect(7, oy + 2, 1, 3, METAL);
            c.set(7, oy + 1, rgb(255, 200, 120));
        }
        "heatlamp" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(7, oy + 5, 2, 10, METAL_DARK);
            c.ellipse(8.0, o + 4.0, 5.0, 3.0, METAL_DARK);
            c.ellipse(8.0, o + 4.5, 3.5, 1.5, rgb(255, 160, 80));
            c.rect(6, oy + 4, 4, 1, rgb(255, 232, 160));
        }
        "cryotank" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            c.rect(4, oy + 2, 8, 12, rgb(176, 216, 240));
            c.ellipse(8.0, o + 2.0, 4.0, 1.5, METAL);
            c.rect(4, oy + 13, 8, 2, METAL_DARK);
            c.rect(5, oy + 3, 1, 9, WHITE);
            c.rect(7, oy + 6, 3, 4, rgb(120, 180, 232));
        }
        "snowmobile" => {
            shadow(c, oy, 8.0, 14.0, 7.0);
            c.rect(1, oy + 12, 14, 1, METAL_DARK);
            c.rect(2, oy + 7, 11, 4, rgb(240, 116, 56));
            c.rect(2, oy + 7, 11, 1, rgb(255, 160, 112));
            c.rect(4, oy + 5, 4, 2, BLACK);
            c.rect(10, oy + 4, 3, 3, rgb(176, 220, 248));
            c.rect(1, oy + 11, 3, 1, METAL);
        }
        "crystal" | "crystal_ice" | "crystal_red" => {
            let col = match thing {
                "crystal_ice" => rgb(160, 220, 248),
                "crystal_red" => rgb(248, 104, 64),
                _ => rgb(184, 128, 248),
            };
            shadow(c, oy, 8.0, 14.5, 5.0);
            for (x0, h, w) in [
                (5.0, 10.0, 3.0),
                (9.0, 7.0, 2.5),
                (3.0, 5.0, 2.0),
                (11.5, 4.0, 2.0),
            ] {
                let top = 14.0 - h;
                c.poly(
                    &[
                        (x0 - w / 2.0, o + 14.0),
                        (x0 + w / 2.0, o + 14.0),
                        (x0 + w / 2.0, o + top + 2.0),
                        (x0, o + top),
                        (x0 - w / 2.0, o + top + 2.0),
                    ],
                    col,
                );
                c.poly(
                    &[
                        (x0 - w / 2.0, o + 14.0),
                        (x0, o + 14.0),
                        (x0, o + top),
                        (x0 - w / 2.0, o + top + 2.0),
                    ],
                    shade(col, 50),
                );
            }
        }
        "obelisk" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            c.poly(
                &[
                    (5.0, o + 15.0),
                    (11.0, o + 15.0),
                    (10.0, o + 3.0),
                    (8.0, o + 0.0),
                    (6.0, o + 3.0),
                ],
                rgb(72, 64, 96),
            );
            c.poly(
                &[
                    (5.0, o + 15.0),
                    (8.0, o + 15.0),
                    (8.0, o + 0.0),
                    (6.0, o + 3.0),
                ],
                rgb(96, 88, 124),
            );
            c.rect(7, oy + 6, 2, 1, rgb(200, 140, 255));
            c.rect(7, oy + 9, 2, 1, rgb(200, 140, 255));
            c.rect(4, oy + 14, 8, 1, rgb(48, 42, 64));
        }
        "telescope" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            c.rect(7, oy + 8, 2, 6, METAL_DARK);
            c.poly(
                &[(4.0, o + 14.0), (12.0, o + 14.0), (8.0, o + 10.0)],
                METAL_DARK,
            );
            c.poly(
                &[
                    (2.0, o + 9.0),
                    (4.0, o + 11.0),
                    (14.0, o + 3.0),
                    (12.0, o + 1.0),
                ],
                rgb(232, 228, 240),
            );
            c.poly(
                &[
                    (3.0, o + 10.0),
                    (4.0, o + 11.0),
                    (14.0, o + 3.0),
                    (13.0, o + 2.0),
                ],
                rgb(176, 168, 200),
            );
            c.set(13, oy + 1, rgb(200, 140, 255));
        }
        "darktree" => {
            shadow(c, oy, 8.0, 14.5, 6.0);
            c.rect(7, oy + 9, 2, 6, rgb(64, 52, 72));
            c.ellipse(8.0, o + 6.5, 7.0, 6.0, rgb(36, 32, 56));
            c.ellipse(8.0, o + 6.0, 6.0, 5.0, rgb(72, 60, 112));
            c.ellipse(6.0, o + 4.5, 2.6, 2.0, rgb(104, 88, 152));
            for (x, y) in [(4, 7), (10, 4), (11, 9)] {
                c.set(x, oy + y, rgb(200, 140, 255));
            }
        }
        "turbine" => {
            shadow(c, oy, 8.0, 14.5, 3.0);
            c.rect(7, oy + 6, 2, 9, PLASTIC);
            c.rect(7, oy + 6, 1, 9, WHITE);
            c.ellipse(8.0, o + 5.0, 2.0, 2.0, METAL);
            c.poly(&[(8.0, o + 5.0), (9.0, o + 4.0), (15.5, o + 0.5)], WHITE);
            c.poly(&[(8.0, o + 5.0), (7.0, o + 4.0), (0.5, o + 1.5)], WHITE);
            c.poly(&[(8.0, o + 5.0), (9.0, o + 6.0), (8.0, o + 13.0)], PLASTIC);
        }
        "windsock" => {
            shadow(c, oy, 8.0, 14.5, 3.0);
            c.rect(4, oy + 1, 1, 14, METAL_DARK);
            for (k, x) in [5, 7, 9, 11].into_iter().enumerate() {
                let col = if k % 2 == 0 { rgb(240, 96, 64) } else { WHITE };
                c.rect(x, oy + 2 + k as i32 / 2, 2, 4 - k as i32 / 2, col);
            }
        }
        "pad" => {
            // A landing pad marking (flat, walkable): a circle with an H.
            c.ellipse(8.0, o + 8.0, 7.0, 7.0, rgb(232, 200, 64));
            c.ellipse(8.0, o + 8.0, 6.0, 6.0, rgb(72, 76, 88));
            c.rect(5, oy + 4, 2, 8, WHITE);
            c.rect(9, oy + 4, 2, 8, WHITE);
            c.rect(5, oy + 7, 6, 2, WHITE);
        }
        "airship" => {
            shadow(c, oy, 8.0, 15.0, 6.0);
            c.ellipse(8.0, o + 6.0, 7.5, 4.0, rgb(196, 118, 64));
            c.ellipse(7.0, o + 5.0, 6.0, 2.5, rgb(228, 160, 104));
            c.rect(5, oy + 10, 6, 3, rgb(88, 168, 184));
            c.rect(6, oy + 9, 1, 1, METAL_DARK);
            c.rect(9, oy + 9, 1, 1, METAL_DARK);
            c.poly(
                &[(0.0, o + 3.0), (2.0, o + 6.0), (0.0, o + 9.0)],
                rgb(160, 96, 52),
            );
        }
        "plasmatorch" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(6, oy + 7, 4, 8, rgb(48, 42, 44));
            c.rect(5, oy + 6, 6, 2, rgb(80, 72, 74));
            c.ellipse(8.0, o + 4.0, 3.0, 3.5, rgb(255, 128, 40));
            c.ellipse(8.0, o + 4.5, 1.8, 2.2, rgb(255, 232, 160));
        }
        "lavapipe" => {
            shadow(c, oy, 8.0, 14.5, 7.0);
            c.rect(0, oy + 6, 16, 6, rgb(60, 52, 52));
            c.rect(0, oy + 6, 16, 1, rgb(96, 86, 86));
            for x in [3, 11] {
                c.rect(x, oy + 5, 2, 8, rgb(36, 30, 32));
            }
            c.rect(5, oy + 8, 6, 2, rgb(255, 128, 40));
            c.rect(6, oy + 8, 4, 1, rgb(255, 216, 120));
        }
        "dragon" => {
            shadow(c, oy, 8.0, 14.5, 6.5);
            block(c, oy, 3, 11, 10, 1, 3, rgb(72, 64, 66));
            c.poly(
                &[
                    (4.0, o + 11.0),
                    (12.0, o + 11.0),
                    (11.0, o + 6.0),
                    (8.0, o + 4.0),
                    (5.0, o + 6.0),
                ],
                rgb(96, 88, 92),
            );
            c.poly(
                &[(8.0, o + 4.0), (12.0, o + 1.0), (11.0, o + 5.0)],
                rgb(96, 88, 92),
            );
            c.poly(
                &[(2.0, o + 4.0), (5.0, o + 6.0), (5.0, o + 9.0)],
                rgb(120, 112, 116),
            );
            c.poly(
                &[(14.0, o + 4.0), (11.0, o + 6.0), (11.0, o + 9.0)],
                rgb(120, 112, 116),
            );
            c.set(11, oy + 2, rgb(255, 128, 40));
        }
        "forge" => {
            shadow(c, oy, 8.0, 15.0, 7.0);
            block(c, oy, 1, 3, 14, 2, 11, rgb(72, 62, 60));
            c.rect(4, oy + 7, 8, 5, rgb(36, 28, 28));
            c.rect(5, oy + 9, 6, 3, rgb(255, 128, 40));
            c.rect(6, oy + 10, 4, 1, rgb(255, 232, 160));
            c.rect(6, oy, 4, 3, rgb(56, 48, 48));
        }
        "fountain_tl" | "fountain_tr" | "fountain_bl" | "fountain_br" => {
            // A 2x2 fountain with a holographic spray, drawn whole then cut to its quarter.
            let mut f = Canvas::new(32, 32);
            f.ellipse(16.0, 18.0, 15.0, 12.0, rgb(216, 212, 204));
            f.ellipse(16.0, 18.0, 13.0, 10.0, rgb(184, 180, 172));
            f.ellipse(16.0, 18.0, 12.0, 9.0, rgb(96, 168, 232));
            f.ellipse(14.0, 16.0, 6.0, 3.5, rgb(152, 208, 248));
            f.rect(14, 8, 4, 12, rgb(216, 176, 64));
            f.ellipse(16.0, 7.0, 5.0, 4.0, rgb(160, 236, 255));
            f.ellipse(15.0, 6.0, 2.5, 2.0, WHITE);
            for (x, y) in [(9, 13), (23, 13), (12, 24), (20, 24)] {
                f.set(x, y, WHITE);
            }
            let (dx, dy) = match thing {
                "fountain_tl" => (0, 0),
                "fountain_tr" => (16, 0),
                "fountain_bl" => (0, 16),
                _ => (16, 16),
            };
            for y in 0..16 {
                for x in 0..16 {
                    let p = f.get(dx + x, dy + y);
                    if p[3] == 255 {
                        c.set(x, oy + y, p);
                    }
                }
            }
        }
        "statue" => {
            shadow(c, oy, 8.0, 14.5, 5.5);
            block(c, oy, 3, 10, 10, 2, 3, rgb(232, 228, 220));
            c.rect(6, oy + 4, 4, 6, rgb(216, 176, 64));
            c.ellipse(8.0, o + 3.0, 2.2, 2.2, rgb(236, 196, 88));
            c.rect(4, oy + 5, 2, 1, rgb(216, 176, 64));
            c.rect(10, oy + 3, 1, 3, rgb(216, 176, 64));
        }
        "lightpillar" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(5, oy + 1, 6, 14, rgb(240, 240, 236));
            c.rect(5, oy + 1, 1, 14, WHITE);
            c.rect(10, oy + 1, 1, 14, rgb(200, 200, 196));
            c.rect(6, oy + 3, 4, 8, rgb(255, 232, 150));
            c.rect(4, oy + 14, 8, 1, rgb(216, 176, 64));
        }
        "flag" => {
            shadow(c, oy, 8.0, 14.5, 3.0);
            c.rect(3, oy + 1, 1, 14, METAL);
            c.rect(4, oy + 2, 9, 6, rgb(64, 96, 200));
            c.rect(4, oy + 4, 9, 2, rgb(216, 176, 64));
            c.rect(2, oy + 14, 3, 1, METAL_DARK);
        }
        // ---- route props
        "relay" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            c.rect(7, oy + 2, 2, 13, METAL_DARK);
            c.poly(
                &[(5.0, o + 15.0), (11.0, o + 15.0), (8.0, o + 9.0)],
                METAL_DARK,
            );
            c.ellipse(8.0, o + 3.0, 3.0, 2.0, METAL);
            c.set(8, oy + 1, rgb(104, 224, 112));
            c.rect(4, oy + 6, 8, 1, METAL);
        }
        "beacon" => {
            shadow(c, oy, 8.0, 14.0, 4.0);
            block(c, oy, 5, 8, 6, 2, 5, METAL_DARK);
            c.ellipse(8.0, o + 6.0, 2.5, 2.5, rgb(255, 200, 80));
            c.ellipse(8.0, o + 6.0, 1.2, 1.2, rgb(255, 248, 200));
        }
        "wreck" => {
            shadow(c, oy, 8.0, 13.5, 7.0);
            c.poly(
                &[
                    (1.0, o + 13.0),
                    (6.0, o + 6.0),
                    (15.0, o + 9.0),
                    (12.0, o + 13.0),
                ],
                rgb(132, 136, 148),
            );
            c.poly(
                &[(6.0, o + 6.0), (9.0, o + 2.0), (12.0, o + 7.0)],
                rgb(168, 172, 184),
            );
            c.rect(7, oy + 9, 3, 2, rgb(64, 68, 80));
            c.set(4, oy + 10, rgb(232, 140, 48));
            c.set(12, oy + 10, SCREEN);
        }
        "condenser" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(5, oy + 3, 6, 11, rgb(196, 188, 176));
            c.rect(5, oy + 3, 1, 11, rgb(228, 220, 208));
            for y in [5, 8, 11] {
                c.rect(4, oy + y, 8, 1, rgb(148, 140, 128));
            }
            c.rect(6, oy + 1, 4, 2, METAL);
            c.set(8, oy + 7, SCREEN);
        }
        "pillar_ruin" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            c.rect(5, oy + 3, 6, 11, rgb(200, 196, 188));
            c.rect(5, oy + 3, 2, 11, rgb(224, 220, 212));
            c.rect(4, oy + 13, 8, 2, rgb(168, 164, 156));
            c.poly(
                &[
                    (5.0, o + 3.0),
                    (11.0, o + 3.0),
                    (11.0, o + 1.0),
                    (8.0, o + 2.0),
                ],
                rgb(200, 196, 188),
            );
            c.set(9, oy + 7, SCREEN);
        }
        "pump" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            block(c, oy, 3, 7, 10, 2, 6, rgb(112, 124, 108));
            c.rect(10, oy + 2, 2, 6, METAL_DARK);
            c.rect(6, oy + 4, 6, 1, METAL_DARK);
            c.rect(5, oy + 10, 3, 1, rgb(104, 224, 112));
        }
        // ---- furniture
        "bed_top" | "bed_bottom" => {
            let top = thing == "bed_top";
            let frame = rgb(232, 236, 242);
            if top {
                c.rect(1, oy + 2, 14, 14, frame);
                c.rect(1, oy + 2, 14, 2, shade(frame, -30));
                c.rect(3, oy + 5, 10, 5, WHITE);
                c.rect(3, oy + 9, 10, 1, rgb(208, 212, 224));
                c.rect(2, oy + 11, 12, 5, rgb(72, 120, 216));
                c.rect(1, oy + 3, 14, 1, SCREEN);
            } else {
                c.rect(1, oy, 14, 13, frame);
                c.rect(2, oy, 12, 11, rgb(72, 120, 216));
                c.rect(2, oy + 4, 12, 1, rgb(104, 152, 232));
                c.rect(1, oy + 13, 14, 1, shade(frame, -40));
                shadow(c, oy, 8.0, 14.5, 7.0);
            }
        }
        "sofa" => {
            shadow(c, oy, 8.0, 14.5, 7.5);
            c.rect(1, oy + 4, 14, 5, rgb(88, 104, 152));
            c.rect(1, oy + 4, 14, 1, rgb(120, 136, 184));
            c.rect(0, oy + 7, 16, 6, rgb(104, 120, 168));
            c.rect(0, oy + 7, 16, 1, rgb(136, 152, 200));
            c.rect(0, oy + 7, 2, 6, rgb(72, 88, 136));
            c.rect(14, oy + 7, 2, 6, rgb(72, 88, 136));
            c.rect(1, oy + 13, 14, 1, rgb(56, 64, 96));
        }
        "table" | "glass_table" => {
            shadow(c, oy, 8.0, 14.5, 7.0);
            let top = if thing == "table" {
                rgb(232, 236, 242)
            } else {
                rgb(176, 220, 240)
            };
            c.rect(1, oy + 5, 14, 6, top);
            c.rect(1, oy + 5, 14, 1, WHITE);
            c.rect(1, oy + 10, 14, 1, shade(top, -40));
            c.rect(2, oy + 11, 1, 3, METAL_DARK);
            c.rect(13, oy + 11, 1, 3, METAL_DARK);
            c.rect(6, oy + 6, 3, 2, rgb(248, 120, 160));
            c.set(10, oy + 7, rgb(248, 216, 72));
        }
        "tv" => {
            shadow(c, oy, 8.0, 14.5, 6.5);
            block(c, oy, 2, 10, 12, 1, 4, METAL_DARK);
            c.rect(1, oy + 1, 14, 9, rgb(24, 26, 36));
            c.rect(2, oy + 2, 12, 7, rgb(64, 120, 200));
            c.rect(2, oy + 6, 12, 3, rgb(88, 176, 104));
            c.ellipse(10.0, o + 4.0, 1.5, 1.5, rgb(255, 232, 140));
        }
        "desk" => {
            shadow(c, oy, 8.0, 14.5, 7.0);
            block(c, oy, 1, 7, 14, 3, 5, rgb(208, 212, 220));
            c.rect(4, oy + 1, 8, 6, rgb(24, 26, 36));
            screen_lines(c, oy, 5, 2, 6, 4, SCREEN);
            c.rect(7, oy + 7, 2, 1, METAL_DARK);
            c.rect(5, oy + 8, 6, 1, rgb(64, 68, 80));
        }
        "fridge" => {
            shadow(c, oy, 8.0, 15.0, 6.5);
            block(c, oy, 2, 0, 12, 2, 15, PLASTIC);
            c.rect(3, oy + 7, 10, 1, rgb(196, 200, 208));
            c.rect(11, oy + 3, 1, 3, METAL_DARK);
            c.rect(11, oy + 9, 1, 4, METAL_DARK);
            c.rect(4, oy + 3, 3, 2, SCREEN);
        }
        "counter" | "kitchen" => {
            block(c, oy, 0, 3, 16, 4, 9, rgb(216, 220, 228));
            if thing == "kitchen" {
                c.ellipse(5.0, o + 5.0, 2.5, 1.2, rgb(48, 52, 64));
                c.ellipse(11.0, o + 5.0, 2.5, 1.2, rgb(48, 52, 64));
                c.set(5, oy + 5, rgb(255, 120, 64));
            }
            c.rect(2, oy + 9, 5, 1, METAL_DARK);
            c.rect(9, oy + 9, 5, 1, METAL_DARK);
        }
        "sink" => {
            block(c, oy, 0, 3, 16, 4, 9, rgb(216, 220, 228));
            c.rect(4, oy + 4, 8, 2, rgb(160, 200, 224));
            c.rect(7, oy + 2, 2, 2, METAL);
            c.rect(2, oy + 9, 12, 1, METAL_DARK);
        }
        "shelf" => {
            shadow(c, oy, 8.0, 15.0, 7.0);
            block(c, oy, 1, 0, 14, 2, 15, rgb(208, 212, 224));
            for (k, y) in [3, 7, 11].into_iter().enumerate() {
                c.rect(2, oy + y + 3, 12, 1, rgb(160, 164, 176));
                for x in 0..6 {
                    let col = [
                        rgb(88, 160, 232),
                        rgb(232, 96, 128),
                        rgb(104, 200, 136),
                        rgb(248, 200, 72),
                    ][(x + k) % 4];
                    c.rect(3 + x as i32 * 2, oy + y, 1, 3, col);
                }
            }
        }
        "datashelf" => {
            shadow(c, oy, 8.0, 15.0, 7.0);
            block(c, oy, 1, 0, 14, 2, 15, rgb(56, 60, 76));
            for y in [3, 7, 11] {
                c.rect(2, oy + y + 3, 12, 1, rgb(40, 44, 56));
                for x in 0..5 {
                    c.rect(
                        3 + x * 2,
                        oy + y,
                        1,
                        3,
                        if x % 2 == 0 {
                            SCREEN
                        } else {
                            rgb(104, 224, 112)
                        },
                    );
                }
            }
        }
        "plant" => {
            shadow(c, oy, 8.0, 14.5, 4.5);
            block(c, oy, 5, 10, 6, 1, 4, PLASTIC);
            for (x, y, r) in [(8.0, 5.0, 4.0), (5.0, 7.0, 2.5), (11.0, 7.0, 2.5)] {
                c.ellipse(x, o + y, r, r * 0.9, LEAF);
                c.ellipse(x - 0.8, o + y - 0.8, r * 0.45, r * 0.35, LEAF_LIGHT);
            }
        }
        "aquarium" => {
            shadow(c, oy, 8.0, 15.0, 7.5);
            c.rect(0, oy + 2, 16, 12, METAL_DARK);
            c.rect(1, oy + 3, 14, 10, rgb(64, 152, 216));
            c.rect(1, oy + 10, 14, 3, rgb(216, 200, 152));
            c.ellipse(5.0, o + 7.0, 2.0, 1.2, rgb(248, 152, 56));
            c.ellipse(11.0, o + 5.5, 1.6, 1.0, rgb(248, 216, 72));
            c.rect(12, oy + 8, 1, 3, LEAF);
            c.set(3, oy + 4, WHITE);
            c.rect(0, oy + 14, 16, 1, rgb(64, 68, 80));
        }
        "wardrobe" => {
            shadow(c, oy, 8.0, 15.0, 7.0);
            block(c, oy, 1, 0, 14, 2, 15, rgb(200, 204, 216));
            c.rect(8, oy + 3, 1, 11, rgb(160, 164, 176));
            c.rect(6, oy + 7, 1, 2, METAL_DARK);
            c.rect(10, oy + 7, 1, 2, METAL_DARK);
        }
        "synth" => {
            shadow(c, oy, 8.0, 14.5, 7.0);
            c.rect(1, oy + 6, 14, 5, rgb(40, 44, 56));
            for x in (2..14).step_by(2) {
                c.rect(x, oy + 8, 1, 3, WHITE);
            }
            c.rect(2, oy + 6, 12, 1, rgb(232, 72, 184));
            c.rect(3, oy + 11, 1, 3, METAL_DARK);
            c.rect(12, oy + 11, 1, 3, METAL_DARK);
        }
        "arcade" => {
            shadow(c, oy, 8.0, 15.0, 6.0);
            block(c, oy, 3, 0, 10, 2, 15, rgb(120, 72, 200));
            c.rect(4, oy + 3, 8, 5, rgb(24, 26, 36));
            c.rect(5, oy + 4, 6, 3, rgb(104, 224, 112));
            c.rect(4, oy + 9, 8, 2, rgb(64, 40, 120));
            c.set(6, oy + 9, rgb(255, 72, 72));
            c.set(9, oy + 10, rgb(248, 216, 72));
        }
        "robot" => {
            shadow(c, oy, 8.0, 14.5, 4.5);
            c.ellipse(8.0, o + 10.0, 4.5, 4.0, PLASTIC);
            c.ellipse(8.0, o + 5.0, 3.5, 3.0, PLASTIC);
            c.rect(5, oy + 4, 6, 2, rgb(40, 48, 72));
            c.set(6, oy + 4, SCREEN);
            c.set(9, oy + 4, SCREEN);
            c.rect(7, oy + 1, 1, 2, METAL);
            c.set(7, oy, rgb(255, 120, 80));
        }
        "server" => {
            shadow(c, oy, 8.0, 15.0, 6.5);
            block(c, oy, 2, 0, 12, 2, 15, rgb(48, 52, 66));
            for y in (3..14).step_by(2) {
                c.rect(3, oy + y, 10, 1, rgb(36, 40, 52));
                c.set(
                    4 + (y * 3 % 8),
                    oy + y,
                    if y % 4 == 1 {
                        rgb(104, 224, 112)
                    } else {
                        SCREEN
                    },
                );
            }
        }
        "labbench" => {
            block(c, oy, 0, 4, 16, 4, 8, rgb(208, 216, 228));
            c.rect(3, oy + 1, 2, 5, rgb(176, 220, 240));
            c.rect(3, oy + 1, 2, 2, rgb(104, 224, 112));
            c.rect(8, oy + 3, 3, 3, rgb(176, 220, 240));
            c.rect(8, oy + 4, 3, 2, rgb(232, 96, 160));
            c.rect(12, oy + 2, 2, 4, METAL_DARK);
        }
        "tank" => {
            shadow(c, oy, 8.0, 15.0, 5.5);
            c.rect(3, oy + 1, 10, 13, rgb(120, 216, 200));
            c.ellipse(8.0, o + 1.5, 5.0, 1.5, METAL);
            c.rect(3, oy + 13, 10, 2, METAL_DARK);
            c.rect(4, oy + 2, 1, 11, rgb(200, 248, 240));
            c.ellipse(8.5, o + 8.0, 2.5, 3.0, rgb(88, 168, 152));
            c.set(9, oy + 7, BLACK);
            for (x, y) in [(6, 4), (10, 5), (7, 11)] {
                c.set(x, oy + y, WHITE);
            }
        }
        "console" => {
            shadow(c, oy, 8.0, 14.5, 7.0);
            c.poly(
                &[
                    (1.0, o + 13.0),
                    (15.0, o + 13.0),
                    (13.0, o + 5.0),
                    (3.0, o + 5.0),
                ],
                rgb(56, 60, 76),
            );
            c.poly(
                &[
                    (3.0, o + 11.0),
                    (13.0, o + 11.0),
                    (12.0, o + 6.0),
                    (4.0, o + 6.0),
                ],
                rgb(24, 26, 36),
            );
            for (x, col) in [(5, rgb(255, 72, 72)), (8, SCREEN), (11, rgb(104, 224, 112))] {
                c.rect(x, oy + 8, 2, 2, col);
            }
            c.rect(1, oy + 13, 14, 1, rgb(36, 40, 52));
        }
        "heal" => {
            block(c, oy, 1, 3, 14, 4, 9, rgb(244, 244, 248));
            for x in [3, 6, 9, 12] {
                c.ellipse(x as f32 + 0.5, o + 5.0, 1.3, 1.3, rgb(232, 96, 128));
                c.set(x, oy + 4, WHITE);
            }
            c.rect(3, oy + 9, 10, 2, SCREEN);
            c.rect(1, oy + 3, 14, 1, rgb(232, 96, 128));
        }
        "pillar" => {
            c.rect(4, oy, 8, 16, rgb(232, 232, 236));
            c.rect(4, oy, 2, 16, WHITE);
            c.rect(10, oy, 2, 16, rgb(196, 196, 204));
            c.rect(5, oy + 6, 6, 1, SCREEN);
            c.rect(3, oy + 14, 10, 2, rgb(176, 176, 188));
            shadow(c, oy, 8.0, 15.5, 6.0);
        }
        "trophy" => {
            shadow(c, oy, 8.0, 14.5, 5.0);
            block(c, oy, 3, 10, 10, 1, 4, rgb(72, 64, 96));
            c.rect(7, oy + 7, 2, 3, rgb(216, 176, 64));
            c.ellipse(8.0, o + 4.0, 4.0, 3.5, rgb(232, 192, 72));
            c.ellipse(7.0, o + 3.0, 1.5, 1.5, rgb(255, 240, 180));
            c.rect(3, oy + 3, 1, 3, rgb(216, 176, 64));
            c.rect(12, oy + 3, 1, 3, rgb(216, 176, 64));
        }
        "heater" => {
            shadow(c, oy, 8.0, 15.0, 7.0);
            block(c, oy, 1, 2, 14, 2, 12, rgb(120, 112, 116));
            c.rect(3, oy + 6, 10, 6, rgb(36, 28, 28));
            c.rect(4, oy + 9, 8, 3, rgb(255, 136, 56));
            c.rect(5, oy + 10, 6, 1, rgb(255, 232, 160));
        }
        "canister" => {
            shadow(c, oy, 8.0, 14.5, 4.0);
            c.rect(5, oy + 4, 6, 10, METAL);
            c.rect(5, oy + 4, 1, 10, WHITE);
            c.ellipse(8.0, o + 4.0, 3.0, 1.2, PLASTIC);
            c.rect(5, oy + 8, 6, 2, rgb(232, 140, 48));
        }
        "lamp_floor" => {
            shadow(c, oy, 8.0, 14.5, 3.5);
            c.rect(7, oy + 5, 2, 9, METAL_DARK);
            c.rect(5, oy + 14, 6, 1, METAL_DARK);
            c.ellipse(8.0, o + 3.5, 4.0, 3.0, rgb(255, 232, 168));
            c.ellipse(8.0, o + 3.0, 2.5, 1.5, WHITE);
        }
        // Flat on the floor: walkable.
        "rug" => {
            // Carpet that tiles seamlessly: a soft weave with a small diamond.
            c.rect(0, oy, 16, 16, rgb(84, 112, 184));
            for y in 0..16 {
                for x in 0..16 {
                    if (x + y) % 4 == 0 {
                        c.set(x, oy + y, rgb(96, 126, 198));
                    }
                }
            }
            for (x, y) in [
                (7, 5),
                (6, 6),
                (8, 6),
                (5, 7),
                (9, 7),
                (6, 8),
                (8, 8),
                (7, 9),
            ] {
                c.set(x, oy + y, rgb(140, 176, 236));
            }
        }
        "rug_red" => {
            c.rect(0, oy, 16, 16, rgb(200, 64, 72));
            c.rect(2, oy, 1, 16, rgb(240, 196, 88));
            c.rect(13, oy, 1, 16, rgb(240, 196, 88));
        }
        "mat" => {
            // The way out: a pad glowing at its edge.
            c.rect(2, oy + 4, 12, 10, rgb(64, 68, 84));
            c.rect(2, oy + 4, 12, 1, SCREEN);
            c.rect(2, oy + 13, 12, 1, SCREEN);
            for x in [5, 8, 11] {
                c.poly(
                    &[
                        (x as f32 - 1.5, o + 7.0),
                        (x as f32 + 1.5, o + 7.0),
                        (x as f32, o + 10.0),
                    ],
                    shade(SCREEN, -40),
                );
            }
        }
        "stairs_up" | "stairs_down" => {
            let up = thing == "stairs_up";
            for k in 0..5 {
                let y = if up { 2 + k * 3 } else { 1 + k * 3 };
                let col = if up {
                    shade(METAL, -k * 18)
                } else {
                    shade(METAL, -(4 - k) * 18)
                };
                c.rect(2, oy + y, 12, 3, col);
                c.rect(2, oy + y, 12, 1, shade(col, 30));
            }
            c.rect(1, oy, 1, 16, METAL_DARK);
            c.rect(14, oy, 1, 16, METAL_DARK);
            c.rect(2, oy + if up { 0 } else { 15 }, 12, 1, SCREEN);
        }
        _ => return false,
    }
    true
}

/// The top row of a roof, rounded at its corners (`<kit>_capl`, `_cap`, `_capr`), drawn over
/// what's behind it: false if `thing` isn't one.
fn cap(c: &mut Canvas, oy: i32, thing: &str) -> bool {
    let Some((kit_name, part)) = thing.split_once('_') else {
        return false;
    };
    let Some(k) = kit(kit_name) else {
        return false;
    };
    if !matches!(part, "capl" | "cap" | "capr") {
        return false;
    }
    let mut roof = Canvas::new(16, 16);
    roof_surface(&mut roof, 0, &k, name_seed(thing));
    let rim = shade(k.roof_c, 50);
    let edge = shade(k.roof_c, -50);
    for y in 0..16 {
        for x in 0..16 {
            // The roof starts 5 px down; at the outer corner it curves in with radius 11.
            let inside = |x: i32, y: i32| -> bool {
                if y < 5 {
                    return false;
                }
                let (cx, cy, r) = (11.0, 16.0, 11.0);
                let fx = match part {
                    "capl" => x as f32 + 0.5,
                    "capr" => 15.5 - x as f32,
                    _ => return true,
                };
                let fy = y as f32 + 0.5;
                if fx >= cx || fy >= cy {
                    return true;
                }
                let (dx, dy) = (cx - fx, cy - fy);
                dx * dx + dy * dy <= r * r
            };
            if inside(x, y) {
                let outline = !inside(x - 1, y) || !inside(x + 1, y) || !inside(x, y - 1);
                let colour = if !inside(x, y - 1) {
                    rim
                } else if outline {
                    edge
                } else {
                    roof.get(x, y)
                };
                c.set(x, oy + y, colour);
            }
        }
    }
    true
}

/// Draws one of this module's tiles; false if `name` isn't one.
pub fn draw(c: &mut Canvas, oy: i32, name: &str) -> bool {
    if let Some((thing, base)) = name.split_once('@') {
        let mut probe = Canvas::new(16, 16);
        if cap(&mut probe, 0, thing) {
            draw_metatile(c, oy, base);
            cap(c, oy, thing);
            return true;
        }
        let mut probe = Canvas::new(16, 16);
        if !object(&mut probe, 0, thing) {
            return false;
        }
        draw_metatile(c, oy, base);
        object(c, oy, thing);
        return true;
    }
    building(c, oy, name) || road(c, oy, name) || room_tile(c, oy, name)
}

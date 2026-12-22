//! The world as it is before anyone pulls at it: sheets of knitting, stitch by stitch.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Vec2, Vec3, vec2, vec3};

use crate::world::{Face, GAUGE, Kind, Pattern, Place};

// Dyes, by their place in `DYES`.
pub const CREAM: u8 = 0;
pub const OAT: u8 = 1;
pub const MUSTARD: u8 = 2;
pub const RUST: u8 = 3;
pub const RED: u8 = 4;
pub const ROSE: u8 = 5;
pub const MOSS: u8 = 6;
pub const FOREST: u8 = 7;
pub const PINE: u8 = 8;
pub const TEAL: u8 = 9;
pub const SKY: u8 = 10;
pub const BLUE: u8 = 11;
pub const NAVY: u8 = 12;
pub const PLUM: u8 = 13;
pub const CHARCOAL: u8 = 14;
pub const PEACH: u8 = 15;
pub const GREY: u8 = 16;

const DYES: [u32; 17] = [
    0xf1e8d4, 0xd8c6a4, 0xdda235, 0xc05c30, 0xb02e30, 0xdc8f8b, 0x86983e, 0x44734a, 0x28524a,
    0x33868a, 0x94c0d8, 0x4377b0, 0x2a3e6e, 0x77466f, 0x403d3b, 0xf4b98e, 0xa29d94,
];

/// The colour of a dye, in linear RGB.
pub fn dye(number: u8) -> Vec3 {
    let hex = DYES[usize::from(number)];
    let part = |shift: u32| (((hex >> shift) & 255) as f32 / 255.0).powf(2.2);
    vec3(part(16), part(8), part(0))
}

/// The height of the sea, and of the second half of the way.
pub const SEA: f32 = -2.7;
pub const HIGH: f32 = 3.2;
pub const START: Vec3 = vec3(2.6, 0.2, 0.4);
/// Where the last loose end is.
pub const END: Vec3 = vec3(94.0, HIGH, 0.0);
const WEST: f32 = -26.0;
const EAST: f32 = 122.0;

/// Where each pattern can be learnt.
pub const SWATCHES: [(Pattern, Vec3); 3] = [
    (Pattern::Rib, vec3(32.6, 0.0, -1.0)),
    (Pattern::Lace, vec3(41.0, HIGH, -0.8)),
    (Pattern::Cable, vec3(66.0, HIGH, -0.8)),
];

pub const BUTTONS: [Vec3; 3] = [
    vec3(9.0, 0.0, -8.3),
    vec3(31.0, 0.0, -8.3),
    vec3(58.0, HIGH, -8.3),
];

/// A cloth to be made: rows of places and their dyes.
pub struct Sheet {
    pub kind: Kind,
    pub loose: bool,
    pub rows: Vec<Vec<(Place, u8)>>,
}

// Fair Isle patterns. They repeat both ways.
const STARS: &[&str] = &[
    "....#....",
    "#...#...#",
    ".#..#..#.",
    "..#.#.#..",
    "...###...",
    "..#.#.#..",
    ".#..#..#.",
    "#...#...#",
];
const DIAMONDS: &[&str] = &[
    "...#....", "..###...", ".##.##..", "##...##.", ".##.##..", "..###...", "...#....",
];
const FIRS: &[&str] = &[
    "...#....", "..###...", "...#....", ".#####..", "..###...", "#######.", "...#....",
];
const HEARTS: &[&str] = &[
    ".##.##..", "#######.", "#######.", ".#####..", "..###...", "...#....",
];
const WAVES: &[&str] = &["##......", "..##..##", "....##.."];
const SHEEP: &[&str] = &[
    "............",
    "..######....",
    ".########.#.",
    ".###########",
    ".########.#.",
    "..######....",
    "..#....#....",
    "..#....#....",
];
const CHECKS: &[&str] = &["##..", "##..", "..##", "..##"];

fn on(motif: &[&str], along: i32, down: i32) -> bool {
    let line = motif[down.rem_euclid(motif.len() as i32) as usize].as_bytes();
    line[along.rem_euclid(line.len() as i32) as usize] == b'#'
}

/// A scatter that is always the same.
pub fn hash(a: i32, b: i32) -> f32 {
    let n = (a.wrapping_mul(374_761_393)).wrapping_add(b.wrapping_mul(668_265_263));
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xffff) as f32 / 65536.0
}

/// Smooth noise between 0 and 1.
fn noise(p: Vec2) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let u = f * f * (3.0 - 2.0 * f);
    let at = |x: i32, y: i32| hash(i.x as i32 + x, i.y as i32 + y);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    mix(
        mix(at(0, 0), at(1, 0), u.x),
        mix(at(0, 1), at(1, 1), u.x),
        u.y,
    )
}

/// The place on a surface, given how it goes on in both directions.
fn place(surface: impl Fn(f32, f32) -> Vec3, row: f32, column: f32, size: f32) -> Place {
    const E: f32 = 0.2;
    let right = surface(row, column + E) - surface(row, column - E);
    let up = surface(row + E, column) - surface(row - E, column);
    let (right, up) = (right.normalize_or(Vec3::Z), up.normalize_or(Vec3::X));
    Place {
        at: surface(row, column),
        right: right * size,
        up: up * size,
        out: right.cross(up).normalize_or(Vec3::Y) * size,
        face: Face::Knit,
    }
}

/// A line that comes up, rounds a corner, goes across, and down again. Gives how
/// far across and how far down.
struct Drape {
    from: f32,
    to: f32,
    /// How far down it hangs on either side.
    hang: (f32, f32),
}

const ROUND: f32 = 0.55;

impl Drape {
    fn length(&self) -> f32 {
        self.hang.0 + self.hang.1 + self.flat() + 2.0 * ROUND * FRAC_PI_2
    }

    fn flat(&self) -> f32 {
        self.to - self.from - 2.0 * ROUND
    }

    fn at(&self, s: f32) -> Vec2 {
        let bend = ROUND * FRAC_PI_2;
        let s = s - self.hang.0;
        if s < 0.0 {
            return vec2(self.from, s - ROUND);
        }
        if s < bend {
            let (sin, cos) = (s / ROUND).sin_cos();
            return vec2(self.from + ROUND * (1.0 - cos), ROUND * (sin - 1.0));
        }
        let s = s - bend;
        if s < self.flat() {
            return vec2(self.from + ROUND + s, 0.0);
        }
        let s = s - self.flat();
        if s < bend {
            let (sin, cos) = (s / ROUND).sin_cos();
            return vec2(self.to - ROUND * (1.0 - sin), ROUND * (cos - 1.0));
        }
        vec2(self.to, bend - s - ROUND)
    }
}

/// An island, as a blanket laid over a box that stands in the sea.
fn island(x: (f32, f32), z: (f32, f32), top: f32, colors: [u8; 4], motif: &[&str]) -> Sheet {
    let deep = top - SEA + 0.4 - ROUND;
    let along = Drape {
        from: x.0,
        to: x.1,
        hang: (deep, deep),
    };
    let across = Drape {
        from: z.0,
        to: z.1,
        hang: (0.0, deep),
    };
    let small = x.1 - x.0 < 4.0;
    let surface = |row: f32, column: f32| {
        let (p, q) = (along.at(row * GAUGE), across.at(column * GAUGE));
        let inside = |v: f32, (a, b): (f32, f32)| ((v - a).min(b - v) / 1.6).clamp(0.0, 1.0);
        let soft = if small {
            0.0
        } else {
            inside(p.x, x) * inside(q.x, z)
        };
        let hills = (noise(vec2(p.x, q.x) * 0.45) - 0.35) * 0.7 * soft;
        // The front edge is not quite straight.
        let front = ((q.x - z.0) / (z.1 - z.0)).powi(2);
        let wave = (p.x * 0.7).sin() * 0.28 * front * if small { 0.0 } else { 1.0 };
        vec3(p.x, top + p.y + q.y + hills, q.x + wave)
    };
    let (rows, columns) = (
        (along.length() / GAUGE) as i32,
        (across.length() / GAUGE) as i32,
    );
    let [base, light, accent, dark] = colors;
    let edge = ((z.1 - z.0) / GAUGE) as i32 - 1;
    let sheet = (0..rows).map(|r| {
        let p = along.at((r as f32 + 0.5) * GAUGE);
        // Down the ends there is no front to hang, or it would be there twice.
        let columns = if p.y < -ROUND { edge + 3 } else { columns };
        let row = (0..columns).map(|c| {
            let down = c - edge;
            let ends = p.y < -0.3;
            let color = if down >= 0 || ends {
                let (around, down) = if ends {
                    (c, (-p.y / GAUGE) as i32)
                } else {
                    (r, down)
                };
                let deep = motif.len() as i32 + 6;
                match down.rem_euclid(deep) {
                    0 | 1 => base,
                    2 => [dark, light][usize::from(around % 2 == 0)],
                    3 => dark,
                    k if k == deep - 1 => dark,
                    k if k == deep - 2 => [dark, accent][usize::from(around % 2 == 0)],
                    k => [dark, light][usize::from(on(motif, around, k - 4))],
                }
            } else if (r + 8) % 26 < 2 || down == -1 {
                accent
            } else if (r + 8) % 26 == 4 && c % 2 == 0 || (r % 6 == 0 && (c + r / 2) % 6 == 0) {
                light
            } else if noise(vec2(r as f32, c as f32) * 0.16) > 0.62 && (r + c) % 2 == 0 {
                accent
            } else {
                base
            };
            (place(surface, r as f32 + 0.5, c as f32 + 0.5, GAUGE), color)
        });
        row.collect()
    });
    Sheet {
        kind: Kind::Land,
        loose: false,
        rows: sheet.collect(),
    }
}

/// Something knitted in the round, from its brim to its top.
fn round(
    kind: Kind,
    middle: Vec3,
    outline: impl Fn(f32) -> Vec2,
    rows: i32,
    size: f32,
    color: impl Fn(i32, i32) -> u8,
) -> Sheet {
    let rows = (0..rows).map(|r| {
        let t = (r as f32 + 0.5) / rows as f32;
        let wide = outline(t).x;
        let count = ((wide * TAU / size).round() as i32).max(4);
        let surface = |row: f32, column: f32| {
            let p = outline(row / rows as f32);
            // Counted the other way, so that the outside is the front.
            let (sin, cos) = (-(column / count as f32) * TAU).sin_cos();
            middle + vec3(cos * p.x, p.y, sin * p.x)
        };
        let one = |c: i32| {
            (
                place(surface, r as f32 + 0.5, c as f32 + 0.5, size),
                // Patterns are centred on the side that is seen.
                color(r, c - count * 3 / 4),
            )
        };
        (0..count).map(one).collect()
    });
    Sheet {
        kind,
        loose: matches!(kind, Kind::Tree | Kind::Knoll),
        rows: rows.collect(),
    }
}

/// How high the hat of a tree is above the ground, and how tall it is itself.
pub const TRUNK: f32 = 0.75;
pub const HAT: f32 = 2.5;

fn tree(at: Vec3, colors: [u8; 3]) -> Sheet {
    let [base, light, brim] = colors;
    let outline = |t: f32| {
        let bulge = (t * 9.0).sin() * 0.03;
        vec2(0.98 * (1.0 - t).powf(0.8) + 0.07 + bulge, t * HAT)
    };
    let base_at = at + Vec3::Y * TRUNK;
    round(
        Kind::Tree,
        base_at,
        outline,
        12,
        GAUGE,
        move |r, c| match r {
            0 | 1 => brim,
            3 | 7 if c % 2 == 0 => light,
            5 if c % 4 < 2 => light,
            _ => base,
        },
    )
}

fn knoll(at: Vec3, colors: [u8; 3]) -> Sheet {
    let outline = |t: f32| {
        let (sin, cos) = (t * FRAC_PI_2).sin_cos();
        vec2(1.75 * cos + 0.05, sin * 1.15 - 0.05)
    };
    round(Kind::Knoll, at, outline, 9, GAUGE, move |r, c| match r {
        0 => colors[2],
        2 | 3 if on(CHECKS, c, r) => colors[1],
        5 if c % 2 == 0 => colors[1],
        7 => colors[2],
        _ => colors[0],
    })
}

/// The far hills, in thicker wool.
fn hill(at: Vec3, wide: f32, high: f32, colors: [u8; 3], motif: &'static [&str]) -> Sheet {
    let outline = move |t: f32| {
        let (sin, cos) = (t * FRAC_PI_2).sin_cos();
        vec2(wide * cos + 0.1, sin * high)
    };
    let rows = ((wide + high) * 0.78 / 0.62) as i32;
    let mut sheet = round(Kind::Hill, at, outline, rows, 0.62, move |r, c| {
        match r % (motif.len() as i32 + 5) {
            0 => colors[2],
            1 if c % 2 == 0 => colors[1],
            k if k >= 3 && on(motif, c, -(k - 3) - 1) && k - 3 < motif.len() as i32 => colors[1],
            _ => colors[0],
        }
    });
    // Nobody will ever see the far side.
    for row in &mut sheet.rows {
        row.retain(|(p, _)| p.out.z > -0.2);
    }
    sheet.rows.retain(|row| !row.is_empty());
    sheet
}

/// The stitches of the sea and sky are larger too.
pub const WIDE: f32 = 0.8;
pub const VAST: f32 = 1.05;

fn sea(from: f32, to: f32) -> Sheet {
    let [first, end] = [from, to].map(|x| (x / WIDE).round() as i32);
    let rows = end - first;
    let rows = (0..rows).map(|r| {
        let one = |c: i32| {
            let (a, b) = (first + r, c);
            let color = match b.rem_euclid(8) {
                0..=2 if on(WAVES, a, b) => CREAM,
                5 if a % 2 == 0 => SKY,
                k if k > 5 => TEAL,
                _ => BLUE,
            };
            let at = vec3((a as f32 + 0.5) * WIDE, SEA, c as f32 * WIDE - 15.5);
            let place = Place {
                at,
                right: Vec3::Z * WIDE,
                up: Vec3::X * WIDE,
                out: Vec3::Y * WIDE,
                face: Face::Knit,
            };
            (place, color)
        };
        (0..31).map(one).collect()
    });
    Sheet {
        kind: Kind::Sea,
        loose: false,
        rows: rows.collect(),
    }
}

/// Part of the sky. It is morning in the west and night in the east.
fn sky(from: f32, to: f32) -> Sheet {
    const TIMES: [[u8; 3]; 5] = [
        [PEACH, CREAM, OAT],
        [CREAM, SKY, CREAM],
        [CREAM, SKY, SKY],
        [ROSE, PLUM, NAVY],
        [PLUM, NAVY, NAVY],
    ];
    let [first, end] = [from, to].map(|x| (x / VAST).round() as i32);
    let columns = end - first;
    let rows = (0..23).map(|r| {
        let one = |c: i32| {
            let a = first + c;
            let x = (a as f32 + 0.5) * VAST;
            let speck = hash(a, r);
            let time = ((x + 4.0) / 24.0).clamp(0.0, 3.99);
            let step = usize::from(time.fract() > 0.35 + 0.65 * speck) + time as usize;
            let high = (r as f32 - 5.0) / 6.5 + (speck - 0.5) * 0.7;
            let mut color = TIMES[step][(high.max(0.0) as usize).min(2)];
            let night = time > 2.3;
            if night && r > 9 && on(STARS, a, r) && (a.div_euclid(9) + r / 8) % 2 == 0 {
                color = CREAM;
            }
            let place = Place {
                at: vec3(x, r as f32 * VAST - 5.0, -25.0),
                right: Vec3::X * VAST,
                up: Vec3::Y * VAST,
                out: Vec3::Z * VAST,
                face: Face::Knit,
            };
            (place, color)
        };
        (0..columns).map(one).collect()
    });
    Sheet {
        kind: Kind::Sky,
        loose: false,
        rows: rows.collect(),
    }
}

pub fn sheets() -> Vec<Sheet> {
    let deep = (-4.3, 3.1);
    let up = |x: f32, z: f32, y: f32| vec3(x, y, z);
    let mut all = vec![
        island((0.0, 13.0), deep, 0.0, [MOSS, CREAM, FOREST, PINE], FIRS),
        island(
            (15.9, 22.6),
            deep,
            0.0,
            [MUSTARD, CREAM, RUST, RED],
            DIAMONDS,
        ),
        island((25.6, 36.0), deep, 0.0, [OAT, CREAM, ROSE, RED], HEARTS),
        island((36.0, 46.6), deep, HIGH, [TEAL, CREAM, SKY, PINE], SHEEP),
        island(
            (53.8, 70.0),
            deep,
            HIGH,
            [FOREST, CREAM, MOSS, PLUM],
            DIAMONDS,
        ),
        island((82.0, 98.0), deep, HIGH, [CREAM, CREAM, SKY, NAVY], STARS),
    ];
    for at in BUTTONS {
        let colors = [ROSE, CREAM, RED, PLUM];
        let (x, z) = ((at.x - 1.1, at.x + 1.1), (at.z - 1.1, at.z + 1.1));
        all.push(island(x, z, at.y, colors, CHECKS));
    }
    all.push(tree(up(7.6, -1.7, 0.05), [FOREST, CREAM, RED]));
    all.push(knoll(up(29.0, -1.6, 0.0), [RED, CREAM, MUSTARD]));
    all.push(tree(up(57.0, -2.2, HIGH), [PINE, SKY, CREAM]));
    all.push(tree(up(60.2, 0.6, HIGH), [MOSS, CREAM, RUST]));
    all.push(tree(up(63.2, -2.6, HIGH), [TEAL, CREAM, MUSTARD]));
    all.push(knoll(up(67.6, 0.9, HIGH), [PLUM, ROSE, CREAM]));
    let far = [
        (-8.0, 7.0, 6.0, [MOSS, CREAM, FOREST], FIRS),
        (6.0, 8.0, 4.6, [FOREST, MOSS, PINE], DIAMONDS),
        (20.0, 7.0, 7.0, [RUST, MUSTARD, RED], DIAMONDS),
        (33.0, 8.0, 5.2, [MUSTARD, CREAM, RUST], HEARTS),
        (47.0, 7.5, 8.6, [TEAL, CREAM, PINE], FIRS),
        (61.0, 8.0, 7.0, [PLUM, ROSE, NAVY], STARS),
        (75.0, 7.0, 9.4, [PINE, SKY, NAVY], FIRS),
        (89.0, 8.0, 8.0, [GREY, CREAM, CHARCOAL], STARS),
        (103.0, 7.0, 9.5, [CREAM, SKY, BLUE], STARS),
    ];
    for (x, wide, high, colors, motif) in far {
        all.push(hill(vec3(x, SEA - 0.3, -17.5), wide, high, colors, motif));
    }
    let parts = 9;
    let part = (EAST - WEST) / parts as f32;
    for k in 0..parts {
        let from = WEST + part * k as f32;
        all.push(sea(from, from + part));
        all.push(sky(from, from + part));
    }
    all
}

/// Where flowers wait under the water for some light.
pub fn flowers() -> Vec<Vec3> {
    let mut all = Vec::new();
    for k in 0..9 {
        for side in -1..=1 {
            let off = hash(k, side) - 0.5;
            let x = 47.1 + k as f32 * 0.78;
            all.push(vec3(x, SEA, side as f32 * 1.5 + off * 0.6 + 0.2));
        }
    }
    all
}

/// The picture that everything becomes: how wide it is, and its rows of dyes, the
/// first at the bottom. It takes exactly the yarn there is: `left` of each dye.
pub fn blanket(mut left: [usize; 17]) -> (usize, Vec<Vec<u8>>) {
    let total: usize = left.iter().sum();
    let wide = (236..=290)
        .find(|w| total.is_multiple_of(*w))
        .unwrap_or(260);
    // The last row is one colour from end to end.
    let last = wide - (wide - total % wide) % wide;
    left[usize::from(CREAM)] -= last;

    let light = |d: u8| dye(d).dot(vec3(0.3, 0.6, 0.1));
    let motifs = [FIRS, HEARTS, SHEEP, DIAMONDS, STARS];
    let (mut rows, mut before): (Vec<Vec<u8>>, _) = (Vec::new(), None);
    for count in 0.. {
        // The two dyes there is most of, for what this band needs.
        let band = |back, front| band(motifs[count % motifs.len()], back, front, wide);
        let mut best: Option<(f32, u8, Vec<Vec<u8>>)> = None;
        for back in 0..17 {
            for front in 0..17 {
                if Some(back) == before
                    || light(front).max(light(back)) < light(front).min(light(back)) * 2.2
                {
                    continue;
                }
                let band = band(back, front);
                let need = |d| band.iter().flatten().filter(|o| **o == d).count() as f32;
                let part = |d: u8| left[usize::from(d)] as f32 / need(d);
                let most = part(back).min(part(front));
                if most >= 1.0 && best.as_ref().is_none_or(|b| b.0 < most) {
                    best = Some((most, back, band));
                }
            }
        }
        let Some((_, back, band)) = best else { break };
        for d in band.iter().flatten() {
            left[usize::from(*d)] -= 1;
        }
        before = Some(back);
        rows.extend(band);
    }
    // What is left over makes stripes, as it does in any blanket.
    let mut dyes: Vec<u8> = (0..17).collect();
    dyes.sort_by(|a, b| light(*a).total_cmp(&light(*b)));
    let rest: Vec<u8> = dyes
        .into_iter()
        .flat_map(|d| std::iter::repeat_n(d, left[usize::from(d)]))
        .collect();
    for part in rest.chunks(wide) {
        let mut row = part.to_vec();
        row.resize(wide, CREAM);
        // It is knitted there and back.
        if rows.len() % 2 == 1 {
            row.reverse();
        }
        rows.push(row);
    }
    rows.push(vec![CREAM; wide]);
    (wide, rows)
}

fn band(motif: &[&str], back: u8, front: u8, wide: usize) -> Vec<Vec<u8>> {
    let dots: Vec<u8> = (0..wide)
        .map(|c| if c % 2 == 0 { back } else { front })
        .collect();
    let mut rows = vec![vec![front; wide], dots.clone(), vec![back; wide]];
    for down in (0..motif.len() as i32).rev() {
        let one = |c| if on(motif, c, down) { front } else { back };
        rows.push((0..wide as i32).map(one).collect());
    }
    rows.push(vec![back; wide]);
    rows.push(dots);
    rows
}

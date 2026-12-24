//! The scenes. Each is drawn from nothing but how far each event has come, from 0 for
//! not at all to 1 for done, so any of them can be undone.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat4, Quat, Vec3, vec3};
use winter::render::Lamp;

use crate::{
    draw::{
        AIM, CALL, Clothes, DETECTIVE, Draw, FALL, HOLD, Hat, INK, JUMP, LIE, PAPER, PLAY, RUN,
        SHOCK, SIT, STAND, WALK, placed,
    },
    story::Key,
};

/// How far an event has come.
pub type Shown<'a> = &'a dyn Fn(&'static str, &'static str) -> f32;

/// The light of a scene.
#[derive(Clone, Debug)]
pub struct Light {
    pub way: Vec3,
    pub lamps: Vec<Lamp>,
    pub sky: f32,
    /// Centre and radius of what casts shadows.
    pub reach: (Vec3, f32),
}

/// Something solid, as its least and greatest X and Z, and what must have happened or
/// not for it to be there.
pub struct Block(pub [f32; 4], pub &'static [(Key, bool)]);

pub fn hash(n: u32) -> f32 {
    let n = n.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let n = ((n >> ((n >> 28) + 4)) ^ n).wrapping_mul(277_803_737);
    ((n >> 22) ^ n) as f32 / u32::MAX as f32
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The part of `t` between two moments, from 0 to 1.
fn part(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

/// A way through the air.
fn arc(a: Vec3, b: Vec3, high: f32, t: f32) -> Vec3 {
    a.lerp(b, t) + Vec3::Y * high * 4.0 * t * (1.0 - t)
}

fn lamp(position: Vec3, reach: f32) -> Lamp {
    Lamp { position, reach }
}

const GREY: Clothes = Clothes {
    coat: 1.0,
    legs: 1.0,
    hat: Hat::Hair,
    hat_shade: 0.6,
    skirt: 0.55,
    tie: false,
};
const VANCE: Clothes = Clothes {
    coat: 1.0,
    legs: 0.0,
    hat: Hat::Cloche,
    hat_shade: 0.0,
    skirt: 0.55,
    tie: false,
};
const MOVER: Clothes = Clothes {
    coat: 1.0,
    legs: 0.0,
    hat: Hat::Cap,
    hat_shade: 0.0,
    skirt: 0.0,
    tie: false,
};
const GUARD: Clothes = Clothes {
    coat: 0.0,
    legs: 0.0,
    hat: Hat::None,
    hat_shade: 0.0,
    skirt: 0.0,
    tie: true,
};
const COUNTESS: Clothes = Clothes {
    coat: 1.0,
    legs: 1.0,
    hat: Hat::Hair,
    hat_shade: 0.0,
    skirt: 0.88,
    tie: false,
};
const BOY: Clothes = Clothes {
    coat: 1.0,
    legs: 0.0,
    hat: Hat::Cap,
    hat_shade: 1.0,
    skirt: 0.0,
    tie: true,
};
const OLD: Clothes = Clothes {
    coat: 0.0,
    legs: 0.0,
    hat: Hat::Topper,
    hat_shade: 0.0,
    skirt: 0.4,
    tie: true,
};
const PIANIST: Clothes = Clothes {
    coat: 0.0,
    legs: 0.0,
    hat: Hat::Hair,
    hat_shade: 0.0,
    skirt: 0.0,
    tie: true,
};
const WAITER: Clothes = Clothes {
    coat: 1.0,
    legs: 0.0,
    hat: Hat::Hair,
    hat_shade: 0.0,
    skirt: 0.0,
    tie: true,
};
const STRANGER: Clothes = Clothes {
    coat: 0.0,
    legs: 0.0,
    hat: Hat::Hair,
    hat_shade: 0.0,
    skirt: 0.55,
    tie: true,
};

pub fn light(case: usize, a: Shown) -> Light {
    match case {
        0 => {
            let lit = 1.0 - a("Out", "lamp");
            let mut lamps = vec![
                lamp(vec3(4.9, 3.2, -3.2), 3.0),
                lamp(vec3(-4.8, 2.2, -3.2), 2.4),
            ];
            if lit > 0.05 {
                lamps.push(lamp(vec3(-0.6, 3.1, -1.4), 5.2 * lit));
            }
            let fire = a("Burned", "grey").max(a("Ash", "chair") * 0.35);
            if fire > 0.05 {
                lamps.push(lamp(vec3(-1.4, 2.8, -2.3), 6.5 * fire));
            }
            Light {
                way: vec3(0.86, -0.36, -0.10),
                lamps,
                sky: 1.0,
                reach: (vec3(-0.2, 2.2, -0.2), 7.6),
            }
        }
        1 => Light {
            way: vec3(-0.42, -0.80, -0.46),
            lamps: vec![
                lamp(vec3(-6.4, 4.0, -2.9), 6.0),
                lamp(vec3(0.6, 3.1, -5.2), 3.6),
                lamp(vec3(6.6, 4.0, 4.8), 6.0),
                lamp(vec3(-1.5, 1.0, -1.6), 3.4),
            ],
            sky: 0.0,
            reach: (vec3(0.0, 4.5, 0.0), 13.0),
        },
        2 => {
            let mut lamps = vec![
                lamp(vec3(-4.4, 2.6, 2.4), 3.4),
                lamp(vec3(-4.6, 5.4, -4.6), 3.6),
                lamp(vec3(4.2, 5.2, -4.6), 3.6),
                lamp(vec3(0.0, 6.6, -4.4), 3.2),
            ];
            let hung = 1.0 - a("Dropped", "chandelier");
            if hung > 0.05 {
                lamps.push(lamp(vec3(2.6, 5.0, 1.2), 6.4 * hung));
            }
            Light {
                way: vec3(0.74, -0.52, -0.42),
                lamps,
                sky: 1.0,
                reach: (vec3(0.0, 3.4, -0.4), 9.6),
            }
        }
        _ => Light {
            way: vec3(0.90, -0.30, -0.16),
            lamps: vec![
                lamp(vec3(-1.5, 1.7, 0.7), 2.6),
                lamp(vec3(4.6, 2.4, 0.0), 3.2),
                lamp(vec3(-2.6, 2.9, -2.6), 1.9),
                lamp(vec3(0.0, 2.9, -2.6), 1.9),
                lamp(vec3(2.6, 2.9, -2.6), 1.9),
            ],
            sky: 1.0,
            reach: (vec3(0.4, 1.6, 0.0), 6.2),
        },
    }
}

/// Where the ground can be at a place, whatever is above or below it.
pub fn floors(case: usize, at: Vec3) -> Vec<f32> {
    let (x, z) = (at.x, at.z);
    let inside = |x0: f32, z0: f32, x1: f32, z1: f32| x > x0 && x < x1 && z > z0 && z < z1;
    let mut found = Vec::new();
    match case {
        0 if inside(-5.6, -3.6, 5.1, 3.1) => {
            if x < 0.0 {
                found.push(1.5);
            } else if x < 2.4 && inside(0.0, -0.65, 2.4, 1.45) {
                found.push(1.5 * (1.0 - x / 2.4));
            } else if x > 0.3 {
                found.push(0.0);
            }
        }
        1 if inside(-8.6, -5.5, 8.8, 6.6) => {
            found.push(if z < -2.6 || z > 4.2 { 0.15 } else { 0.0 });
        }
        2 if inside(-6.7, -5.1, 6.7, 4.7) => {
            if inside(4.9, -2.05, 6.7, 3.0) {
                found.push(3.4 * (3.0 - z) / 5.05);
            } else {
                found.push(0.0);
            }
            if z < -2.0 {
                found.push(3.4);
            }
        }
        3 if inside(-3.7, -3.0, 3.7, 3.1) => found.push(0.0),
        _ => {}
    }
    found
}

pub fn blocks(case: usize) -> &'static [Block] {
    const fn solid(x0: f32, z0: f32, x1: f32, z1: f32) -> Block {
        Block([x0, z0, x1, z1], &[])
    }
    match case {
        0 => {
            static ALL: [Block; 6] = [
                solid(-2.6, -0.3, -2.0, 1.1),
                solid(-2.2, -3.6, -1.0, -2.3),
                solid(-1.6, 2.3, -1.0, 3.1),
                solid(-0.8, -1.7, -0.4, -1.3),
                solid(2.4, -0.7, 2.5, -0.5),
                solid(4.3, 2.5, 5.1, 3.1),
            ];
            &ALL
        }
        1 => {
            static ALL: [Block; 9] = [
                // The taxi, wherever it has come to a stop.
                Block([-5.6, -3.0, -2.0, -0.6], &[(("Struck", "hydrant"), true)]),
                Block([-1.2, -4.4, 2.4, -2.6], &[(("Mounted", "vance"), true)]),
                Block(
                    [1.35, -0.35, 4.85, 1.15],
                    &[(("RunDown", "vance"), true), (("Hit", "dog"), false)],
                ),
                Block([-2.75, -0.05, 0.75, 1.45], &[(("Hit", "dog"), true)]),
                // What fell from above.
                Block([1.1, -4.6, 2.7, -3.5], &[(("Dropped", "piano"), true)]),
                Block([0.5, -4.2, 3.7, -4.0], &[(("Dropped", "sign"), true)]),
                solid(-1.5, -3.1, -1.1, -2.7),
                solid(-2.8, -5.5, -1.3, -4.6),
                solid(4.1, 1.5, 5.1, 2.5),
            ];
            &ALL
        }
        2 => {
            static ALL: [Block; 6] = [
                solid(-1.0, -5.4, 1.0, -3.5),
                solid(-4.7, 1.8, -3.7, 2.7),
                solid(-2.5, 0.5, -1.9, 1.1),
                solid(1.7, -0.4, 3.5, 2.3),
                solid(4.75, -2.0, 4.95, 2.6),
                solid(-5.0, -3.2, -4.4, -2.8),
            ];
            &ALL
        }
        _ => {
            static ALL: [Block; 3] = [
                solid(-1.95, -1.1, -1.05, 1.1),
                solid(-3.1, -0.4, -2.2, 0.4),
                Block([2.9, -0.4, 3.7, 0.4], &[(("Came", "stranger"), true)]),
            ];
            &ALL
        }
    }
}

/// Draws a scene. `clock` moves only while the story does.
pub fn draw(case: usize, d: &mut Draw, a: Shown, clock: f32) {
    match case {
        0 => house(d, a, clock),
        1 => street(d, a, clock),
        2 => hotel(d, a, clock),
        _ => office(d, a, clock),
    }
}

/// The inside of a room, from one corner to the other, without its left wall.
fn room(d: &mut Draw, lo: Vec3, hi: Vec3, wall: f32) {
    let s = hi - lo;
    let (x, y, z) = (Vec3::X * s.x, Vec3::Y * s.y, Vec3::Z * s.z);
    d.next().wall(vec3(hi.x, lo.y, lo.z), z, y, wall);
    d.next().wall(lo, x, y, wall);
    d.next().wall(vec3(hi.x, lo.y, hi.z), -x, y, wall);
    d.next().wall(vec3(lo.x, hi.y, lo.z), x, z, 0.0);
}

/// The slats of a blind in a wall at some X.
fn blind(d: &mut Draw, x: f32, z: [f32; 2], y: [f32; 2], pitch: f32) {
    let (middle, wide) = ((z[0] + z[1]) * 0.5, z[1] - z[0]);
    d.next();
    let count = ((y[1] - y[0]) / pitch) as usize;
    for k in 0..=count {
        let up = y[0] + k as f32 * pitch;
        d.boxed(vec3(x, up, middle), vec3(0.03, pitch * 0.46, wide), 0.0);
    }
    for side in z {
        d.boxed(
            vec3(x, (y[0] + y[1]) * 0.5, side),
            vec3(0.16, y[1] - y[0] + 0.2, 0.12),
            0.0,
        );
    }
    for up in y {
        d.boxed(vec3(x, up, middle), vec3(0.2, 0.12, wide + 0.2), 0.0);
    }
    d.next();
}

fn flames(d: &mut Draw, at: Vec3, size: f32, clock: f32) {
    for k in 0..18u32 {
        d.next();
        let turn = k as f32 * 2.4;
        let far = 0.55 * hash(k) * size;
        let base = at + vec3(turn.cos() * far, 0.0, turn.sin() * far);
        let lick = (clock * 7.0 + k as f32 * 1.9).sin() * 0.16;
        let high = (0.35 + hash(k + 40) * 0.6) * size * (1.0 + lick);
        let tip = base + vec3(lick * 0.8, high, lick * 0.5);
        d.cone(
            Mat4::IDENTITY,
            base,
            tip,
            0.13 * size,
            if k % 4 == 0 { 0.0 } else { 1.0 },
        )
        .glow = 1.0;
    }
}

/// Lines that say which way something came.
fn wake(d: &mut Draw, at: Vec3, way: Vec3, wide: f32, long: f32, strength: f32) {
    if strength < 0.02 {
        return;
    }
    let side = way.cross(vec3(0.3, 0.2, 0.9)).normalize_or(Vec3::X);
    let other = way.cross(side);
    for k in 0..9u32 {
        let turn = k as f32 / 9.0 * TAU + hash(k) * 0.5;
        let off = (side * turn.cos() + other * turn.sin()) * wide * (0.6 + 0.5 * hash(k + 9));
        let start = at + off - way * (0.25 + hash(k + 20) * 0.4);
        let end = start - way * long * (0.5 + hash(k + 30) * 0.7) * strength;
        d.streak(start, end, 0.012, if k % 3 == 0 { INK } else { PAPER });
    }
}

// ---- Page one

fn house(d: &mut Draw, a: Shown, clock: f32) {
    let one = Mat4::IDENTITY;
    d.ambient = 0.10;
    room(d, vec3(-6.0, 0.0, -4.0), vec3(5.5, 5.0, 3.5), 1.0);
    // The study is up some stairs.
    d.next()
        .wall(vec3(0.0, 0.0, -4.0), Vec3::Z * 7.5, Vec3::X * 5.5, 1.0);
    d.next()
        .wall(vec3(-6.0, 1.5, -4.0), Vec3::Z * 7.5, Vec3::X * 6.0, 1.0);
    d.next()
        .wall(vec3(0.0, 0.0, 3.5), Vec3::NEG_Z * 7.5, Vec3::Y * 1.5, 0.0);
    d.next();
    d.wall_with(
        vec3(-6.0, 1.5, 3.5),
        Vec3::NEG_Z * 7.5,
        Vec3::Y * 3.5,
        [1.1, 0.8, 5.1, 3.0],
        0.0,
    );
    blind(d, -5.95, [-1.6, 2.4], [2.3, 4.5], 0.2);
    // Skirting, so that floor and wall part.
    d.next()
        .boxed(vec3(-3.0, 1.6, -3.97), vec3(6.0, 0.2, 0.05), 0.0);
    d.boxed(vec3(2.75, 0.1, -3.97), vec3(5.5, 0.2, 0.05), 0.0);
    d.boxed(vec3(5.47, 0.1, -0.2), vec3(0.05, 0.2, 7.4), 0.0);
    for k in 0..8 {
        let (x, y) = (0.15 + k as f32 * 0.3, 1.5 * (1.0 - (k as f32 + 1.0) / 8.0));
        d.next()
            .boxed(vec3(x, y * 0.5, 0.4), vec3(0.3, y.max(0.02), 2.0), 1.0);
        d.boxed(vec3(x - 0.13, y + 0.09, 0.4), vec3(0.03, 0.18, 2.0), 0.0);
    }
    // A rail along the edge, and down the stairs.
    for (z0, z1) in [(-4.0, -0.6), (1.4, 3.5)] {
        d.next().boxed(
            vec3(-0.04, 2.35, (z0 + z1) * 0.5),
            vec3(0.09, 0.08, z1 - z0),
            0.0,
        );
        let count = ((z1 - z0) / 0.28) as usize;
        for k in 0..=count {
            let z = z0 + k as f32 * 0.28;
            d.boxed(vec3(-0.04, 1.92, z), vec3(0.04, 0.84, 0.04), 1.0);
        }
    }
    for z in [-0.6, 1.4] {
        d.next()
            .rod(one, vec3(-0.04, 2.4, z), vec3(2.45, 0.95, z), 0.045, 0.0);
        for (x, y) in [(-0.04, 1.5), (2.45, 0.0)] {
            d.boxed(vec3(x, y + 0.5, z), vec3(0.12, 1.05, 0.12), 0.0);
            d.ball(one, vec3(x, y + 1.08, z), Vec3::splat(0.09), 1.0);
        }
        for k in 1..7 {
            let x = k as f32 * 0.35;
            let y = 1.5 * (1.0 - x / 2.4);
            d.boxed(vec3(x, y + 0.42, z), vec3(0.035, 0.84, 0.035), 1.0);
        }
    }

    // The bookcase.
    let case = vec3(-2.3, 1.5, 0.4);
    d.next()
        .boxed(case + Vec3::Y * 1.0, vec3(0.42, 2.0, 1.4), 0.0);
    d.boxed(case + Vec3::Y * 1.98, vec3(0.6, 0.06, 1.5), 1.0);
    for row in 0..4u32 {
        let y = 0.2 + row as f32 * 0.45;
        d.next()
            .boxed(case + vec3(0.2, y - 0.03, 0.0), vec3(0.12, 0.03, 1.4), 1.0);
        for k in 0..13u32 {
            let n = row * 20 + k;
            if hash(n + 5) < 0.14 {
                continue;
            }
            let high = 0.24 + hash(n) * 0.13;
            let z = -0.62 + k as f32 * 0.1;
            let shade = if hash(n + 90) > 0.5 { 1.0 } else { 0.0 };
            d.next().boxed(
                case + vec3(0.22, y + high * 0.5, z),
                vec3(0.1, high, 0.08),
                shade,
            );
        }
    }

    // The armchair, turned towards the phone.
    let chair = placed(vec3(-1.6, 1.5, -2.9), PI);
    d.next()
        .cube(chair, vec3(0.0, 0.24, 0.05), vec3(1.0, 0.44, 0.9), 0.0);
    d.cube(chair, vec3(0.0, 0.75, 0.52), vec3(1.0, 1.15, 0.22), 0.0);
    for s in [-0.53, 0.53] {
        d.next()
            .cube(chair, vec3(s, 0.4, 0.02), vec3(0.2, 0.75, 1.0), 0.0);
        d.rod(chair, vec3(s, 0.76, -0.5), vec3(s, 0.76, 0.5), 0.13, 0.0);
    }

    // The table with the phone.
    let table = vec3(-1.3, 1.5, 2.7);
    d.next().rod(one, table, table + Vec3::Y * 0.75, 0.05, 0.0);
    d.rod(
        one,
        table + Vec3::Y * 0.74,
        table + Vec3::Y * 0.8,
        0.36,
        1.0,
    );
    let rings = a("Rang", "phone");
    let answers = a("Answered", "grey");
    let shake = if rings > 0.0 && rings < 1.0 {
        (clock * 60.0).sin() * 0.03
    } else {
        0.0
    };
    d.next().bell(
        one,
        table + vec3(0.0, 0.8, 0.0),
        table + vec3(0.0, 0.96, 0.0),
        0.16,
        0.0,
    );
    d.next().rod(
        one,
        table + vec3(0.11, 0.9, 0.0),
        table + vec3(0.17, 0.93, 0.0),
        0.075,
        1.0,
    );
    let lifted = Vec3::Y * (rings * 0.09 * (1.0 - answers) + shake);
    if answers < 0.5 {
        let grip = table + vec3(0.0, 1.03, 0.0) + lifted;
        d.next().rod(
            one,
            grip - Vec3::Z * 0.16,
            grip + Vec3::Z * 0.16,
            0.032,
            0.0,
        );
        for s in [-0.16, 0.16] {
            d.rod(
                one,
                grip + vec3(0.0, -0.06, s),
                grip + vec3(0.0, 0.03, s),
                0.055,
                0.0,
            );
        }
    }

    // The lamp, and its wire along the floor.
    let foot = vec3(-0.6, 1.5, -1.5);
    let lit = 1.0 - a("Out", "lamp");
    d.next().rod(one, foot, foot + Vec3::Y * 0.05, 0.18, 0.0);
    d.rod(one, foot, foot + Vec3::Y * 1.45, 0.025, 0.0);
    d.next()
        .bell(one, foot + Vec3::Y * 1.4, foot + Vec3::Y * 1.75, 0.3, 1.0)
        .glow = 0.1 + lit * 0.9;
    let wire = [
        foot + Vec3::Y * 0.03,
        vec3(-0.9, 1.52, -0.9),
        vec3(-0.75, 1.52, 0.1),
        vec3(-1.05, 1.52, 1.0),
        vec3(-0.95, 1.52, 1.9),
        vec3(-0.5, 1.52, 3.4),
    ];
    d.next();
    for pair in wire.windows(2) {
        d.rod(one, pair[0], pair[1], 0.018, 0.0);
    }

    // The hall: a coat stand, a clock, and pictures.
    let stand = vec3(4.7, 0.0, 2.8);
    d.next().rod(one, stand, stand + Vec3::Y * 1.9, 0.035, 0.0);
    d.rod(one, stand, stand + Vec3::Y * 0.05, 0.25, 0.0);
    d.next().bell(
        one,
        stand + vec3(-0.1, 0.7, 0.0),
        stand + vec3(-0.1, 1.6, 0.0),
        0.3,
        1.0,
    );
    d.next()
        .boxed(vec3(3.6, 1.15, -3.78), vec3(0.6, 2.3, 0.4), 0.0);
    d.next()
        .rod(one, vec3(3.6, 1.9, -3.6), vec3(3.6, 1.9, -3.54), 0.21, 1.0);
    d.next()
        .boxed(vec3(3.6, 1.96, -3.53), vec3(0.025, 0.14, 0.02), 0.0);
    d.boxed(vec3(3.65, 1.9, -3.53), vec3(0.1, 0.025, 0.02), 0.0);
    for (x, y, w, h) in [
        (-4.6, 3.4, 1.0, 1.3),
        (-3.1, 3.5, 0.8, 0.8),
        (0.6, 3.3, 0.9, 1.1),
        (2.0, 2.6, 1.0, 0.8),
    ] {
        d.next().boxed(vec3(x, y, -3.96), vec3(w, h, 0.06), 0.0);
        d.next()
            .boxed(vec3(x, y, -3.93), vec3(w - 0.16, h - 0.16, 0.05), 1.0);
        d.next().ball(
            one,
            vec3(x, y - 0.1, -3.9),
            vec3(w * 0.2, h * 0.22, 0.03),
            0.0,
        );
    }
    // The front door.
    d.next()
        .boxed(vec3(5.46, 1.15, 2.0), vec3(0.08, 2.3, 1.1), 0.0);
    d.next()
        .ball(one, vec3(5.38, 1.05, 1.6), Vec3::splat(0.05), 1.0);

    // The cat sleeps on a mat, just where one steps.
    d.next()
        .boxed(vec3(-0.45, 1.51, 0.4), vec3(0.7, 0.02, 1.2), 0.0);
    let (woke, leapt) = (a("Woke", "cat"), a("Leapt", "cat"));
    let bed = vec3(-0.42, 1.52, 0.42);
    let perch = vec3(-2.25, 3.52, 0.0);
    let at = arc(bed, perch, 0.7, ease(leapt));
    let air = 4.0 * leapt * (1.0 - leapt);
    let heading = FRAC_PI_2 + (1.0 - woke) * 1.4 - part(leapt, 0.8, 1.0) * 1.9;
    let tilt = Mat4::from_rotation_x(air * 0.7);
    d.animal(
        placed(at, heading) * tilt,
        1.15,
        woke * 0.45 + air * 0.55,
        false,
    );
    wake(d, at, (perch - bed).normalize(), 0.2, 0.9, air);

    // The vase, whole and then not.
    let fell = a("Fell", "vase");
    let top = vec3(-2.12, 3.5, 0.72);
    let hits = vec3(-1.2, 1.5, 1.0);
    let down = part(fell, 0.0, 0.7);
    let broken = part(fell, 0.7, 1.0);
    if broken <= 0.0 {
        let at = top.lerp(hits, down).with_y(top.y - 2.0 * down * down);
        let vase = Mat4::from_translation(at) * Mat4::from_rotation_z(-down * 2.6);
        d.next()
            .ball(vase, vec3(0.0, 0.2, 0.0), vec3(0.15, 0.2, 0.15), 1.0);
        d.rod(vase, vec3(0.0, 0.34, 0.0), vec3(0.0, 0.46, 0.0), 0.07, 1.0);
        d.rod(vase, Vec3::ZERO, vec3(0.0, 0.05, 0.0), 0.09, 1.0);
        for k in 0..5 {
            let turn = k as f32 * 1.3;
            let tip = vec3(turn.cos() * 0.16, 0.8, turn.sin() * 0.16);
            d.next().rod(vase, vec3(0.0, 0.42, 0.0), tip, 0.01, 0.0);
            d.ball(vase, tip, Vec3::splat(0.055), 1.0);
        }
        wake(d, at, Vec3::NEG_Y, 0.16, 1.1, down * (1.0 - down) * 4.0);
    } else {
        let spread = ease(broken);
        d.next()
            .pool(hits + Vec3::Y * 0.012, 0.42 * spread, 0.38 * spread, 1.0);
        for k in 0..16u32 {
            let turn = k as f32 * 2.399;
            let far = (0.15 + hash(k) * 0.55) * spread;
            let to = hits + vec3(turn.cos() * far, 0.03, turn.sin() * far);
            let spin = Quat::from_euler(glam::EulerRot::YXZ, turn * 3.0, 1.2 + hash(k + 7), turn);
            let size = 0.1 + hash(k + 70) * 0.14;
            d.next().shard(
                Mat4::from_scale_rotation_translation(Vec3::splat(size), spin, to),
                1.0,
            );
        }
        for k in 0..4 {
            let turn = k as f32 * 1.7 + 0.4;
            let to = hits + vec3(turn.cos(), 0.0, turn.sin()) * 0.5 * spread;
            d.next()
                .rod(one, hits + Vec3::Y * 0.04, to + Vec3::Y * 0.04, 0.01, 0.0);
            d.ball(one, to + Vec3::Y * 0.05, Vec3::splat(0.055), 1.0);
        }
    }
    let soaked = ease(a("Soaked", "wire"));
    if soaked > 0.0 {
        let to = vec3(-1.0, 1.511, 1.0 + 0.6 * soaked);
        d.next().pool(to, 0.36, 0.3 + 0.6 * soaked, 1.0);
    }
    let out = a("Out", "lamp");
    let live = a("Shocked", "grey");
    if (out > 0.0 && out < 1.0) || live > 0.0 {
        let size = 0.3 + 0.12 * (clock * 40.0).sin();
        for (k, back) in [(0.0, INK), (0.02, PAPER)] {
            let to =
                Mat4::from_translation(vec3(-0.9 + k, 1.8, 1.55 + k)) * Mat4::from_rotation_y(0.9);
            d.next().burst(
                to * Mat4::from_scale(Vec3::splat(size * (1.3 - k * 15.0))),
                back,
            );
        }
    }

    // Mr. Grey.
    let woke = a("Woke", "grey");
    let falls = a("Stumbled", "grey")
        .max(a("Tripped", "grey"))
        .max(a("Trod", "grey"));
    let burned = a("Burned", "grey");
    let seat = vec3(-1.6, 1.5, -2.8);
    let landing = vec3(-0.75, 1.5, -0.35);
    let mut pose = SIT
        .to(STAND, part(woke, 0.0, 0.4))
        .to(WALK, part(woke, 0.4, 0.7));
    let mut at = seat.lerp(landing, ease(part(woke, 0.3, 1.0)));
    let mut turn = PI;
    if falls > 0.0 {
        let foot = vec3(3.1, 0.0, 0.4);
        let slide = ease(falls);
        at = landing.lerp(foot, slide);
        at.y = 1.5 * (1.0 - part(at.x, 0.0, 2.5)) + (falls * PI).sin() * 0.45;
        pose = pose
            .to(FALL, part(falls, 0.0, 0.25))
            .to(LIE, part(falls, 0.6, 1.0));
        turn = PI + FRAC_PI_2 * part(falls, 0.0, 0.2) - PI * part(falls, 0.35, 0.95);
        let quick = 4.0 * falls * (1.0 - falls);
        wake(
            d,
            at + Vec3::Y * 0.8,
            vec3(0.85, -0.5, 0.0),
            0.4,
            1.3,
            quick,
        );
    } else if live > 0.0 {
        at = landing.lerp(vec3(-0.85, 1.5, 1.35), part(live, 0.0, 0.5));
        pose = pose.to(SHOCK, part(live, 0.5, 0.7));
        at.x += (clock * 50.0).sin() * 0.03 * part(live, 0.5, 0.6) * f32::from(live < 1.0);
    } else if answers > 0.0 {
        at = landing.lerp(vec3(-0.7, 1.5, 2.45), part(answers, 0.0, 0.7));
        pose = pose.to(CALL, part(answers, 0.6, 0.9));
        turn = PI - 1.7 * part(answers, 0.5, 0.8);
    }
    d.person(placed(at, turn), pose, GREY);
    if woke < 0.3 {
        // Still smoking.
        let tip = vec3(-1.98, 2.18, -2.6);
        let lies = part(a("Ash", "chair"), 0.0, 0.6);
        let at = tip.lerp(vec3(-1.75, 1.98, -2.4), lies);
        d.next()
            .rod(one, at, at + vec3(-0.09, 0.02, 0.05), 0.012, 1.0);
        for k in 0..6 {
            let y = k as f32 * 0.16;
            let sway = |y: f32| vec3((y * 6.0 + clock).sin() * 0.05, y, (y * 4.0).cos() * 0.04);
            d.streak(at + sway(y), at + sway(y + 0.2), 0.014, PAPER);
        }
    }
    let ash = a("Ash", "chair");
    if ash > 0.5 {
        flames(
            d,
            vec3(-1.6, 1.95, -2.75),
            part(ash, 0.5, 1.0) * 0.4 + burned * 0.9,
            clock,
        );
    }
}

// ---- Page two

fn rain(d: &mut Draw, clock: f32) {
    for k in 0..520u32 {
        let (x, z) = (hash(k) * 18.0 - 9.0, hash(k + 1000) * 12.0 - 5.6);
        let y = (hash(k + 2000) * 9.0 - clock * 7.0).rem_euclid(9.0);
        let way = vec3(0.06, 0.34 + hash(k + 3000) * 0.3, 0.02);
        let at = vec3(x + y * 0.12, y, z);
        d.streak(at, at + way, 0.0055, PAPER);
    }
}

fn window_row(d: &mut Draw, x: f32, y: f32, z: f32, facing: f32, lit: bool) {
    if facing < 0.0 {
        // Flat, and not there from behind, where the whole street is seen from.
        for (w, h, off, shade) in [(1.0, 1.5, 0.0, 1.0), (0.84, 1.34, 0.02, 0.0)] {
            let shade = if lit { 1.0 } else { shade };
            let corner = vec3(x + w * 0.5, y - h * 0.5, z - off);
            d.next()
                .wall(corner, Vec3::NEG_X * w, Vec3::Y * h, shade)
                .glow = if lit { 1.0 } else { 0.1 };
        }
        for (w, h) in [(0.05, 1.4), (0.9, 0.05)] {
            let corner = vec3(x + w * 0.5, y - h * 0.5, z - 0.04);
            d.next().wall(corner, Vec3::NEG_X * w, Vec3::Y * h, 0.0);
        }
        return;
    }
    d.next().boxed(vec3(x, y, z), vec3(1.0, 1.5, 0.12), 1.0);
    d.next()
        .boxed(
            vec3(x, y, z + 0.05 * facing),
            vec3(0.84, 1.34, 0.08),
            if lit { 1.0 } else { 0.0 },
        )
        .glow = if lit { 1.0 } else { 0.1 };
    let z = z + 0.1 * facing;
    d.next().boxed(vec3(x, y, z), vec3(0.05, 1.34, 0.05), 0.0);
    if lit {
        for k in 0..6 {
            d.boxed(
                vec3(x, y + 0.6 - k as f32 * 0.12, z),
                vec3(0.84, 0.05, 0.03),
                0.0,
            );
        }
    }
    d.next()
        .boxed(vec3(x, y - 0.8, z), vec3(1.2, 0.1, 0.24), 1.0);
}

fn taxi(d: &mut Draw, at: Mat4, crushed: f32) {
    // Forwards is +X.
    d.next().cube(
        at,
        vec3(-0.1, 0.62, 0.0),
        vec3(3.3 - crushed * 0.4, 0.62, 1.45),
        1.0,
    );
    d.cube(
        at,
        vec3(1.15 - crushed * 0.25, 0.82 + crushed * 0.12, 0.0),
        vec3(1.0, 0.3, 1.0),
        1.0,
    );
    d.next()
        .cube(at, vec3(-0.55, 1.2, 0.0), vec3(1.7, 0.62, 1.3), 0.0);
    d.next()
        .cube(at, vec3(-0.55, 1.54, 0.0), vec3(1.8, 0.1, 1.4), 1.0);
    d.next()
        .cube(at, vec3(-0.5, 1.7, 0.0), vec3(0.2, 0.22, 0.62), 1.0)
        .glow = 1.0;
    for s in [-0.735, 0.735] {
        for k in 0..12 {
            let up = if k % 2 == 0 { 0.8 } else { 0.7 };
            d.next().cube(
                at,
                vec3(-1.6 + k as f32 * 0.25, up, s),
                vec3(0.125, 0.1, 0.02),
                0.0,
            );
        }
        d.next()
            .cube(at, vec3(-0.25, 1.22, s * 0.9), vec3(0.55, 0.42, 0.02), 1.0);
        d.next()
            .cube(at, vec3(-0.95, 1.22, s * 0.9), vec3(0.55, 0.42, 0.02), 1.0);
        for x in [-1.1, 1.0] {
            let hub = vec3(x, 0.36, s * 0.92);
            d.next()
                .rod(at, hub - Vec3::Z * 0.1, hub + Vec3::Z * 0.1, 0.36, 0.0);
            d.next()
                .rod(at, hub - Vec3::Z * 0.12, hub + Vec3::Z * 0.12, 0.17, 1.0);
        }
        d.next()
            .ball(
                at,
                vec3(1.58 - crushed * 0.35, 0.74, s * 0.72),
                Vec3::splat(0.14),
                1.0,
            )
            .glow = 1.0;
    }
}

/// An upright piano, standing on its middle.
fn piano(d: &mut Draw, at: Mat4, broken: f32) {
    d.next()
        .cube(at, vec3(0.0, 0.65, -0.14), vec3(1.6, 1.3, 0.42), 0.0);
    d.next()
        .cube(at, vec3(0.0, 1.32, -0.12), vec3(1.7, 0.06, 0.52), 1.0);
    d.next()
        .cube(at, vec3(0.0, 0.62, 0.2), vec3(1.6, 0.14, 0.36), 0.0);
    for k in 0..15 {
        let hop = broken * hash(k + 3) * 0.55;
        let tip = Mat4::from_rotation_x(-hop);
        let key = vec3(-0.7 + k as f32 * 0.1, 0.71 + hop, 0.23 + hop * 0.4);
        d.next().cube(at * tip, key, vec3(0.085, 0.05, 0.26), 1.0);
    }
    for s in [-0.72, 0.72] {
        d.next()
            .cube(at, vec3(s, 0.28, 0.3), vec3(0.1, 0.56, 0.1), 0.0);
    }
}

fn umbrella(d: &mut Draw, at: Mat4, open: f32) {
    // Standing on its handle.
    d.next().rod(at, Vec3::ZERO, Vec3::Y * 1.0, 0.014, 0.0);
    let wide = 0.08 + 0.72 * open;
    let low = 0.95 - 0.55 * (1.0 - open) - 0.24 * open;
    for k in 0..8u32 {
        let corner = |k: u32| {
            let (sin, cos) = (k as f32 / 8.0 * TAU).sin_cos();
            vec3(cos * wide, low, sin * wide)
        };
        let (p, q, top) = (corner(k), corner(k + 1), Vec3::Y * 0.98);
        let shade = if k % 2 == 0 { 1.0 } else { 0.0 };
        d.next().triangle(at, [p, top, q], shade);
    }
}

fn street(d: &mut Draw, a: Shown, clock: f32) {
    let one = Mat4::IDENTITY;
    d.ambient = 0.07;
    // Light comes down between roofs, in bars.
    for (x0, x1) in [(-26.0, -3.6), (-2.2, 1.9), (8.8, 10.0), (11.6, 26.0)] {
        d.next().wall(
            vec3(x0, 11.5, -12.0),
            Vec3::Z * 34.0,
            Vec3::X * (x1 - x0),
            0.0,
        );
    }
    d.next()
        .wall(vec3(-11.0, 0.0, -2.6), Vec3::Z * 6.8, Vec3::X * 22.0, 0.55);
    for (z, far) in [(-6.0, 3.4), (4.2, 3.0)] {
        d.next()
            .boxed(vec3(0.0, 0.0, z + far * 0.5), vec3(22.0, 0.3, far), 1.0);
        for k in 0..12 {
            let x = -10.0 + k as f32 * 1.8;
            d.next()
                .boxed(vec3(x, 0.152, z + far * 0.5), vec3(0.03, 0.006, far), 0.0)
                .shadow = false;
        }
    }
    for k in 0..8 {
        let x = -9.5 + k as f32 * 2.6;
        d.next()
            .boxed(vec3(x, 0.006, 0.8), vec3(1.2, 0.01, 0.12), 1.0)
            .shadow = false;
    }
    for k in 0..6 {
        d.next()
            .boxed(
                vec3(4.7, 0.007, -2.1 + k as f32 * 1.1),
                vec3(1.9, 0.01, 0.5),
                1.0,
            )
            .shadow = false;
    }

    // Fronts of houses, on both sides.
    d.next()
        .wall(vec3(-11.0, 0.0, -6.0), Vec3::X * 22.0, Vec3::Y * 9.4, 0.0);
    d.next()
        .wall(vec3(11.0, 0.0, 7.2), Vec3::NEG_X * 22.0, Vec3::Y * 9.4, 0.0);
    d.next()
        .boxed(vec3(0.0, 9.4, -5.9), vec3(22.0, 0.35, 0.6), 1.0);
    d.next()
        .boxed(vec3(0.0, 3.55, -5.95), vec3(22.0, 0.14, 0.2), 1.0);
    for k in 0..9u32 {
        let x = -9.2 + k as f32 * 2.3;
        for row in 0..2u32 {
            let n = k + row * 9;
            window_row(
                d,
                x,
                5.0 + row as f32 * 2.4,
                -5.97,
                1.0,
                hash(n + 11) > 0.62,
            );
            window_row(
                d,
                x,
                5.0 + row as f32 * 2.4,
                7.17,
                -1.0,
                hash(n + 60) > 0.55,
            );
        }
        if (2..=5).contains(&k) {
            continue;
        }
        d.next()
            .boxed(vec3(x, 1.6, -5.95), vec3(1.7, 2.2, 0.1), 1.0);
        d.next()
            .boxed(vec3(x, 1.6, -5.9), vec3(1.5, 2.0, 0.08), 0.0);
    }
    for k in 0..6 {
        let x = -8.4 + k as f32 * 3.4;
        for (w, h, off, shade) in [(1.3, 2.5, 0.05, 1.0), (1.05, 2.3, 0.08, 0.0)] {
            let corner = vec3(x + w * 0.5, 0.15, 7.2 - off);
            d.next().wall(corner, Vec3::NEG_X * w, Vec3::Y * h, shade);
        }
    }
    // The ends of the street.
    d.next().wall(
        vec3(-11.0, 0.0, 7.2),
        Vec3::NEG_Z * 13.2,
        Vec3::Y * 7.0,
        0.0,
    );
    d.next()
        .wall(vec3(11.0, 0.0, -6.0), Vec3::Z * 13.2, Vec3::Y * 7.0, 0.0);

    // The hotel's door, with an awning.
    d.next()
        .boxed(vec3(0.5, 1.35, -5.94), vec3(1.5, 2.5, 0.12), 1.0)
        .glow = 1.0;
    d.next()
        .boxed(vec3(0.5, 1.35, -5.9), vec3(0.06, 2.4, 0.12), 0.0);
    for k in 0..7 {
        let x = -0.55 + k as f32 * 0.35;
        let shade = if k % 2 == 0 { 0.0 } else { 1.0 };
        let tilt = Mat4::from_translation(vec3(x, 2.95, -5.5)) * Mat4::from_rotation_x(0.35);
        d.next()
            .cube(tilt, Vec3::ZERO, vec3(0.35, 0.05, 1.1), shade);
        d.cube(tilt, vec3(0.0, -0.12, 0.54), vec3(0.35, 0.25, 0.04), shade);
    }
    for x in [-6.4, 9.8] {
        let z = if x < 0.0 { -2.9 } else { 4.8 };
        d.next()
            .rod(one, vec3(x, 0.1, z), vec3(x, 3.9, z), 0.06, 0.0);
        d.rod(one, vec3(x, 0.1, z), vec3(x, 0.5, z), 0.13, 0.0);
        d.next()
            .ball(one, vec3(x, 4.1, z), Vec3::splat(0.24), 1.0)
            .glow = 1.0;
    }

    // The hotel's sign.
    let sign_fell = a("Dropped", "sign");
    let swung = a("Swung", "piano");
    let hung = vec3(3.7, 5.2, -5.3);
    let dropped = sign_fell * sign_fell;
    let sign = Mat4::from_translation(hung.lerp(vec3(2.1, 1.0, -4.1), dropped))
        * Mat4::from_rotation_z(swung * 0.16 + sign_fell * 1.35);
    d.next().cube(sign, Vec3::ZERO, vec3(0.8, 3.1, 0.18), 0.0);
    for (k, letter) in ["H", "O", "T", "E", "L"].iter().enumerate() {
        let up = Mat4::from_translation(vec3(0.0, 1.2 - k as f32 * 0.6, 0.11));
        d.next().sign(letter, sign * up, 0.42, PAPER, None);
    }

    // The hat, and the dog after it.
    let blew = a("Blew", "hat");
    let hat = arc(vec3(-7.0, 1.7, 5.4), vec3(2.6, 0.35, 2.6), 0.8, blew);
    if blew > 0.0 {
        let tumble = placed(hat, blew * 9.0) * Mat4::from_rotation_x(0.5 + (1.0 - blew) * 5.0);
        d.next().rod(tumble, Vec3::ZERO, Vec3::Y * 0.02, 0.24, 1.0);
        d.bell(tumble, Vec3::ZERO, Vec3::Y * 0.17, 0.15, 1.0);
        d.next()
            .rod(tumble, Vec3::Y * 0.02, Vec3::Y * 0.06, 0.151, 0.0);
        wake(
            d,
            hat,
            vec3(1.0, -0.1, -0.25).normalize(),
            0.2,
            1.4,
            0.35 + 0.65 * f32::from(blew < 1.0),
        );
    }
    let ran = a("Ran", "dog");
    let hit = a("Hit", "dog");
    let mut dog = vec3(-3.6, 0.15, 5.1).lerp(vec3(0.7, 0.0, 1.4), ran);
    dog = arc(dog, vec3(2.4, 0.0, 1.2), 1.5, hit);
    let turn = -FRAC_PI_2 + 0.7 * (1.0 - hit);
    let roll = Mat4::from_rotation_z(hit * 2.9);
    d.animal(
        placed(dog + Vec3::Y * hit * 0.22, turn - 0.9) * roll,
        1.7,
        0.5 + 0.4 * f32::from(ran > 0.0),
        true,
    );
    wake(
        d,
        dog + Vec3::Y * 0.4,
        vec3(0.75, 0.0, -0.65),
        0.25,
        1.2,
        4.0 * ran * (1.0 - ran),
    );

    // The taxi.
    let (swerved, struck) = (a("Swerved", "taxi"), a("Struck", "hydrant"));
    let run_down = a("RunDown", "vance");
    let mounts = a("Mounted", "vance");
    let straight = run_down;
    let came = vec3(-8.6, 0.0, 0.6);
    let mut cab = came.lerp(vec3(-5.1, 0.0, -0.4), ease(swerved));
    let mut yaw = 0.42 * swerved;
    cab = cab.lerp(vec3(-3.15, 0.05, -1.95), struck);
    yaw += 0.2 * struck;
    cab = cab.lerp(vec3(0.6, 0.15, -3.5), mounts);
    yaw -= 0.32 * mounts;
    cab = cab
        .lerp(vec3(3.1, 0.0, 0.4), straight)
        .lerp(vec3(-1.0, 0.0, 0.7), hit);
    let quick = |t: f32| 4.0 * t * (1.0 - t);
    let skids = quick(swerved)
        .max(quick(struck))
        .max(quick(run_down))
        .max(quick(hit))
        .max(quick(mounts));
    let ahead = Quat::from_rotation_y(yaw) * Vec3::X;
    wake(d, cab + Vec3::Y * 0.8 - ahead * 1.6, ahead, 0.8, 2.6, skids);
    taxi(d, placed(cab, yaw), struck);
    if swerved > 0.0 {
        // What the tyres left.
        for s in [-0.6, 0.6] {
            let side = Quat::from_rotation_y(yaw) * Vec3::Z * s;
            let from = vec3(-7.6, 0.012, 0.6 + s);
            let to = (cab + side).with_y(0.012);
            for k in 0..8 {
                let at = |k: usize| {
                    let t = k as f32 / 8.0;
                    from.lerp(to, t) + Vec3::Z * (t * PI).sin() * 0.5
                };
                d.next().rod(one, at(k), at(k + 1), 0.05, 0.0).shadow = false;
            }
        }
    }

    // The hydrant, and what comes out of it.
    let hydrant = placed(vec3(-1.3, 0.15, -2.85), 0.0) * Mat4::from_rotation_z(-0.5 * struck);
    d.next().rod(hydrant, Vec3::ZERO, Vec3::Y * 0.62, 0.13, 1.0);
    d.ball(hydrant, Vec3::Y * 0.64, vec3(0.16, 0.13, 0.16), 1.0);
    d.rod(
        hydrant,
        vec3(-0.22, 0.42, 0.0),
        vec3(0.22, 0.42, 0.0),
        0.07,
        1.0,
    );
    d.rod(hydrant, Vec3::ZERO, Vec3::Y * 0.06, 0.2, 1.0);
    if struck > 0.0 {
        for k in 0..70u32 {
            let t = (hash(k) + clock * 0.9).fract();
            let turn = hash(k + 100) * TAU;
            let out =
                vec3(turn.cos() * 0.5 + 0.35, 0.0, turn.sin() * 0.4 - 0.75) * (0.5 + hash(k + 50));
            let at = |t: f32| {
                vec3(-1.2, 0.7, -2.9) + out * t * 1.6 + Vec3::Y * (5.6 * t - 6.2 * t * t) * struck
            };
            if at(t).y > 0.1 {
                d.streak(at(t), at(t + 0.07), 0.028, PAPER);
            }
        }
        d.next()
            .pool(vec3(-1.0, 0.158, -3.6), 1.5 * struck, 0.75 * struck, 1.0);
    }

    // The mover, his winch and his rope.
    let loose = a("LetGo", "rope").max(a("Slipped", "rope"));
    let startled = a("LetGo", "rope");
    let winch = vec3(-1.55, 0.15, -5.0);
    d.next()
        .boxed(winch + Vec3::Y * 0.35, vec3(0.5, 0.7, 0.4), 0.0);
    d.next().rod(
        one,
        winch + vec3(-0.3, 0.6, 0.0),
        winch + vec3(0.3, 0.6, 0.0),
        0.2,
        1.0,
    );
    let pose = HOLD.to(JUMP, startled);
    d.person(
        placed(vec3(-2.3, 0.15 + 0.12 * startled, -4.95), -FRAC_PI_2),
        pose,
        MOVER,
    );
    // A beam sticks out over the street, with a pulley.
    let beam = vec3(1.9, 8.3, -4.0);
    d.next()
        .boxed(vec3(1.9, 8.45, -5.0), vec3(0.2, 0.2, 2.2), 1.0);
    d.next()
        .rod(one, beam - Vec3::X * 0.06, beam + Vec3::X * 0.06, 0.2, 1.0);
    let fell = a("Dropped", "piano");
    let landed = part(fell, 0.75, 1.0);
    let down = part(fell, 0.0, 0.75);
    let low = if a("Crushed", "vance") > 0.0 && sign_fell <= 0.0 {
        0.62
    } else {
        0.15
    };
    let hang = vec3(1.9, 5.0, -4.0) + vec3(1.2, 0.35, 0.0) * (swung * PI * 0.5).sin();
    let at = hang.with_y(hang.y + (low - hang.y) * down * down);
    let lean = -0.12 * (1.0 - fell) + down * 0.5 - landed * 0.28 + swung * 0.4;
    piano(
        d,
        Mat4::from_translation(at) * Mat4::from_rotation_z(lean) * Mat4::from_rotation_y(0.25),
        landed,
    );
    wake(
        d,
        at + Vec3::Y * 1.0,
        Vec3::NEG_Y,
        0.9,
        2.6,
        4.0 * down * (1.0 - down) + 0.8 * landed * f32::from(low > 0.5),
    );
    d.next();
    if fell < 0.05 {
        d.rod(one, at + Vec3::Y * 1.35, beam, 0.025, 1.0);
        d.rod(one, beam, winch + Vec3::Y * 0.7, 0.025, 1.0);
    } else {
        // The rope runs out after it.
        let end = beam + vec3(-0.2, -1.4 * fell, 0.0);
        d.rod(one, end, beam, 0.025, 1.0);
        for k in 0..16 {
            let p = |k: usize| {
                let t = k as f32 * 0.4;
                at + vec3(
                    (t * 2.0).sin() * 0.16,
                    1.4 + t * 0.2,
                    (t * 1.6).cos() * 0.12,
                )
            };
            d.rod(one, p(k), p(k + 1), 0.025, 1.0);
        }
    }
    if loose > 0.0 {
        let p = |k: usize| {
            let t = k as f32 * 0.9;
            winch
                + vec3(
                    0.4 + t.cos() * 0.35,
                    0.06 + k as f32 * 0.02,
                    0.5 + t.sin() * 0.35,
                )
        };
        for k in 0..12 {
            d.rod(one, p(k), p(k + 1), 0.022, 1.0);
        }
    }

    // Miss Vance.
    let opened = a("Opened", "umbrella");
    let stopped = a("Stopped", "vance");
    let walked = a("Walked", "vance");
    let crushed = a("Crushed", "vance");
    let dodged = a("Dodged", "vance");
    let sank = a("FellIn", "vance");
    let door = vec3(0.5, 0.15, -5.2);
    let mut at = door.lerp(vec3(1.9, 0.15, -4.0), 0.25 + 0.75 * stopped.max(walked));
    at = at.lerp(vec3(4.6, 0.0, -1.9), walked);
    at = at.lerp(vec3(4.7, 0.0, 0.2), part(run_down, 0.0, 0.4));
    at = at.lerp(vec3(4.6, 0.0, 1.9), part(sank, 0.0, 0.6));
    let mut pose = STAND.to(WALK, 1.0 - stopped);
    pose.hands[1] = vec3(0.24, 1.2, -0.3);
    let mut turn = -FRAC_PI_2 - 0.6 * walked + stopped * 1.9;
    let mut tilt = one;
    let knocked = run_down.max(mounts);
    if knocked > 0.0 {
        let thrown = part(knocked, 0.4, 1.0);
        at = arc(at, at + vec3(1.7, 0.0, 0.8), 1.3, thrown);
        pose = pose.to(FALL, thrown).to(LIE, part(knocked, 0.85, 1.0));
        turn += thrown * 3.0;
    }
    if sank > 0.6 {
        at.y -= 1.7 * part(sank, 0.6, 1.0);
        pose = pose.to(JUMP, part(sank, 0.6, 0.75));
    }
    if dodged > 0.0 {
        at = at.lerp(vec3(3.5, 0.15, -3.7), ease(dodged));
        turn += dodged * 0.9;
        pose = pose.to(HOLD, dodged * 0.5);
    }
    if crushed > 0.0 {
        // Only an arm, a shoe and the umbrella are left to see.
        pose = pose.to(LIE, crushed);
        at = at.lerp(vec3(2.2, 0.15, -3.55), crushed);
        turn = turn + (-1.2 - turn) * crushed;
        tilt = Mat4::from_scale(vec3(1.0, 1.0 - crushed * 0.35, 1.0));
    }
    d.person(placed(at, turn) * tilt, pose, VANCE);
    let hand = placed(at, turn).transform_point3(vec3(0.24, 1.2, -0.3));
    let gone = knocked.max(crushed).max(sank);
    let brolly = hand.lerp(at + vec3(0.9, 0.1, 1.1), gone);
    let lean = Mat4::from_rotation_z(-gone * 2.0) * Mat4::from_rotation_x(0.12 + gone * 0.3);
    umbrella(
        d,
        Mat4::from_translation(brolly - Vec3::Y * 0.1 * (1.0 - gone)) * lean,
        opened,
    );

    // The open manhole, with its lid beside it.
    let hole = vec3(4.6, 0.014, 2.0);
    d.next().pool(hole, 0.62, 0.62, 1.0);
    d.next().pool(hole + Vec3::Y * 0.004, 0.52, 0.52, 0.0);
    d.next().rod(
        one,
        hole + vec3(1.15, 0.0, 0.3),
        hole + vec3(1.15, 0.05, 0.3),
        0.52,
        0.0,
    );
    rain(d, clock);
}

// ---- Page three

fn hotel(d: &mut Draw, a: Shown, clock: f32) {
    let one = Mat4::IDENTITY;
    d.ambient = 0.10;
    room(d, vec3(-7.0, 0.0, -5.5), vec3(7.0, 7.6, 5.0), 1.0);
    d.next()
        .wall(vec3(-7.0, 0.0, -5.5), Vec3::Z * 10.5, Vec3::X * 14.0, 1.0);
    // Tiles.
    for i in 0..14 {
        for j in 0..10 {
            if (i + j) % 2 == 0 {
                let at = vec3(-6.5 + i as f32, 0.004, -4.75 + j as f32 * 1.05);
                d.next().boxed(at, vec3(1.0, 0.006, 1.05), 0.0).shadow = false;
            }
        }
    }
    // Three tall windows on the left.
    d.next();
    let (left, high) = (vec3(-7.0, 0.0, 5.0), Vec3::Y * 7.6);
    d.wall_with(left, Vec3::NEG_Z * 3.5, high, [1.0, 1.4, 3.2, 6.6], 0.0);
    d.wall_with(
        left - Vec3::Z * 3.5,
        Vec3::NEG_Z * 3.5,
        high,
        [0.6, 1.4, 2.8, 6.6],
        0.0,
    );
    d.wall_with(
        left - Vec3::Z * 7.0,
        Vec3::NEG_Z * 3.5,
        high,
        [0.4, 1.4, 2.6, 6.6],
        0.0,
    );
    for z in [2.9, -0.2, -3.5] {
        blind(d, -6.95, [z - 1.1, z + 1.1], [1.4, 6.6], 0.52);
        for k in [-0.37, 0.37] {
            d.boxed(vec3(-6.95, 4.0, z + k), vec3(0.05, 5.2, 0.1), 0.0);
        }
    }

    // The gallery, round the shaft of the lift.
    for (x0, x1, z0, z1) in [
        (-7.0, -1.0, -5.5, -2.0),
        (1.0, 7.0, -5.5, -2.0),
        (-1.0, 1.0, -3.55, -2.0),
    ] {
        let middle = vec3((x0 + x1) * 0.5, 3.28, (z0 + z1) * 0.5);
        d.next().boxed(middle, vec3(x1 - x0, 0.24, z1 - z0), 1.0);
    }
    d.next()
        .boxed(vec3(0.0, 3.28, -1.97), vec3(14.0, 0.34, 0.08), 0.0);
    d.next()
        .boxed(vec3(-1.05, 4.35, -2.0), vec3(11.9, 0.08, 0.1), 0.0);
    for k in 0..36 {
        let x = -6.9 + k as f32 * 0.33;
        d.next()
            .boxed(vec3(x, 3.85, -2.0), vec3(0.04, 0.95, 0.04), 1.0);
    }
    for x in [-5.6, -2.8, 2.8] {
        d.next()
            .rod(one, vec3(x, 0.0, -2.3), vec3(x, 3.2, -2.3), 0.17, 1.0);
        d.boxed(vec3(x, 0.12, -2.3), vec3(0.5, 0.24, 0.5), 1.0);
        d.boxed(vec3(x, 3.08, -2.3), vec3(0.5, 0.2, 0.5), 1.0);
    }
    // Stairs up to it.
    for k in 0..15 {
        let (z, y) = (2.83 - k as f32 * 0.337, 3.4 * (k as f32 + 1.0) / 15.0);
        d.next()
            .boxed(vec3(5.85, y * 0.5, z), vec3(1.8, y, 0.337), 1.0);
        d.next()
            .boxed(vec3(5.85, y + 0.004, z), vec3(1.1, 0.012, 0.337), 0.0);
        d.next()
            .boxed(vec3(4.93, y + 0.42, z), vec3(0.04, 0.84, 0.04), 1.0);
    }
    d.next().rod(
        one,
        vec3(4.93, 1.05, 2.95),
        vec3(4.93, 4.35, -2.0),
        0.05,
        0.0,
    );
    d.next()
        .boxed(vec3(4.93, 0.6, 3.0), vec3(0.16, 1.2, 0.16), 0.0);
    d.ball(one, vec3(4.93, 1.28, 3.0), Vec3::splat(0.13), 1.0);

    // The shaft: four posts, and hoops between.
    for (x, z) in [(-1.0, -5.35), (1.0, -5.35), (-1.0, -3.55), (1.0, -3.55)] {
        d.next().boxed(vec3(x, 3.8, z), vec3(0.09, 7.6, 0.09), 0.0);
    }
    for y in [2.7, 6.4] {
        d.next()
            .boxed(vec3(0.0, y, -3.55), vec3(2.0, 0.12, 0.08), 0.0);
    }
    for k in 0..9 {
        let x = -1.0 + k as f32 * 0.25;
        d.next()
            .boxed(vec3(x, 6.95, -3.55), vec3(0.025, 1.0, 0.03), 1.0);
    }
    let wheel = vec3(0.0, 7.25, -4.45);
    d.next().rod(
        one,
        wheel - Vec3::X * 0.08,
        wheel + Vec3::X * 0.08,
        0.3,
        1.0,
    );

    let (held, rode) = (a("Held", "lift"), a("Rode", "lift"));
    let (parted, plunged) = (a("Parted", "cable"), a("Plunged", "countess"));
    let crash = part(plunged, 0.7, 1.0);
    let fallen = part(plunged, 0.0, 0.7);
    let y = 3.4 - 3.32 * fallen * fallen - 3.32 * ease(rode);
    let tip = Mat4::from_translation(vec3(0.0, y, -4.45)) * Mat4::from_rotation_z(crash * 0.13);
    let squash = 1.0 - crash * 0.28;
    d.next()
        .cube(tip, vec3(0.0, 0.05, 0.0), vec3(1.75, 0.1, 1.6), 0.0);
    d.next().cube(
        tip,
        vec3(0.0, 2.35 * squash, 0.0),
        vec3(1.75, 0.14, 1.6),
        1.0,
    );
    d.next()
        .cube(
            tip,
            vec3(0.0, 1.2 * squash, -0.78),
            vec3(1.7, 2.3 * squash, 0.05),
            1.0,
        )
        .glow = 0.45;
    for (x, z) in [
        (-0.83_f32, 0.76),
        (0.83, 0.76),
        (-0.83, -0.76),
        (0.83, -0.76),
    ] {
        let bend = vec3(crash * 0.22 * x.signum(), 0.0, 0.0);
        let knee = vec3(x, 1.2 * squash, z) + bend;
        d.next().rod(tip, vec3(x, 0.0, z), knee, 0.04, 0.0);
        d.rod(tip, knee, vec3(x, 2.35 * squash, z), 0.04, 0.0);
    }
    for k in 0..8 {
        // The gate, open while it is held.
        let x = -0.75 + k as f32 * 0.2 * (1.0 - 0.75 * held * (1.0 - fallen));
        d.next().cube(
            tip,
            vec3(x, 1.15 * squash, 0.76),
            vec3(0.025, 2.2 * squash, 0.025),
            0.0,
        );
    }
    d.next();
    let roof = vec3(0.0, y + 2.4 * squash, -4.45);
    if parted < 0.05 {
        d.rod(one, roof, wheel, 0.03, 1.0);
    } else {
        let lash = |from: Vec3, way: f32| {
            (0..7).map(move |k| {
                let t = k as f32 / 6.0;
                from + vec3(
                    (t * 7.0).sin() * 0.42 * parted * t,
                    way * t * 1.1,
                    (t * 5.0).cos() * 0.2 * t,
                )
            })
        };
        for ends in [
            lash(wheel, -1.0).collect::<Vec<_>>(),
            lash(roof, 1.0).collect(),
        ] {
            for pair in ends.windows(2) {
                d.rod(one, pair[0], pair[1], 0.03, 1.0);
            }
        }
        if parted < 1.0 {
            let to =
                Mat4::from_translation(vec3(0.0, 6.4, -4.2)) * Mat4::from_scale(Vec3::splat(0.5));
            d.next().burst(to, PAPER);
        }
    }
    if crash > 0.0 {
        for k in 0..22u32 {
            let turn = hash(k) * PI;
            let far = (0.6 + hash(k + 40) * 1.5) * crash;
            let at = vec3(
                turn.cos() * far,
                0.05 + hash(k + 80) * 0.7 * crash,
                -3.6 + turn.sin() * far,
            );
            let spin = Quat::from_euler(glam::EulerRot::YXZ, turn * 5.0, turn * 3.0, 0.4);
            let size = Vec3::splat(0.16 + hash(k + 60) * 0.3);
            d.next().shard(
                Mat4::from_scale_rotation_translation(size, spin, at),
                if k % 3 == 0 { 0.0 } else { 1.0 },
            );
        }
        for k in 0..6u32 {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let far = 1.15 + hash(k) * 0.8;
            let at = vec3(
                side * far,
                0.12 + hash(k + 7) * 0.2,
                -3.3 + hash(k + 5) * 0.5,
            );
            let puff = (0.2 + hash(k + 3) * 0.2) * crash;
            d.next()
                .ball(one, at, vec3(puff, puff * 0.8, puff), 1.0)
                .glow = 1.0;
        }
        wake(d, vec3(0.0, 1.9, -4.3), Vec3::NEG_Y, 0.9, 3.2, crash);
    }

    // The Countess.
    let (stabbed, arrived) = (a("Stabbed", "countess"), a("Arrived", "countess"));
    let mut at = vec3(0.0, y + 0.1, -4.5);
    let mut pose = STAND.to(JUMP, 4.0 * fallen * (1.0 - fallen)).to(LIE, crash);
    let mut turn = PI - 0.2;
    at = at.lerp(vec3(-0.2, 3.4, -3.1), part(stabbed, 0.0, 0.4));
    pose = pose
        .to(FALL, part(stabbed, 0.5, 0.7))
        .to(LIE, part(stabbed, 0.7, 1.0));
    at = at.lerp(vec3(0.2, 0.0, -1.3), ease(arrived));
    turn += arrived * 0.4 + crash * 1.3;
    let (y0, squeeze) = (at.y, 1.0 - 0.2 * crash);
    d.person(
        placed(at.with_y(y0), turn) * Mat4::from_scale(vec3(1.0, squeeze, 1.0)),
        pose,
        COUNTESS,
    );

    // The boy at the gate, and the old man he waits for.
    let boy = vec3(1.35, 3.4, -3.05);
    d.person(placed(boy, FRAC_PI_2), STAND.to(HOLD, held), BOY);
    let old = vec3(3.6, 3.4, -3.1).lerp(vec3(2.3, 3.4, -3.0), held);
    d.person(placed(old, FRAC_PI_2), WALK, OLD);
    d.next().rod(
        one,
        old + vec3(-0.35, 0.0, 0.3),
        old + vec3(-0.15, 0.9, 0.25),
        0.018,
        0.0,
    );

    // The man behind the curtain.
    let fled = a("Fled", "killer");
    let out = stabbed.max(fled);
    for k in 0..9 {
        let x = -3.1 + k as f32 * 0.17 * (1.0 - 0.6 * out);
        let shade = if k % 2 == 0 { 0.0 } else { 1.0 };
        d.next()
            .rod(one, vec3(x, 3.42, -4.9), vec3(x, 5.9, -4.95), 0.1, shade);
    }
    d.next().rod(
        one,
        vec3(-3.4, 5.95, -4.95),
        vec3(-1.4, 5.95, -4.95),
        0.04,
        0.0,
    );
    let hides = vec3(-2.4, 3.4, -5.15);
    let mut at = hides.lerp(vec3(-4.9, 3.4, -3.0), ease(fled));
    at = at.lerp(vec3(-0.95, 3.4, -3.0), ease(stabbed));
    let pose = STAND.to(RUN, fled).to(AIM, stabbed);
    let turn = PI + (FRAC_PI_2 - PI) * fled + (-FRAC_PI_2 - PI) * stabbed;
    let killer = placed(at, turn);
    d.person(killer, pose, STRANGER);
    let grip = pose.hands[0];
    d.next()
        .cone(killer, grip, grip + vec3(0.0, 0.05, -0.36), 0.03, 1.0)
        .glow = 1.0;
    wake(
        d,
        at + Vec3::Y * 1.0,
        vec3(-1.0, 0.0, 0.3),
        0.4,
        1.3,
        4.0 * fled * (1.0 - fled) + 0.5 * f32::from(fled >= 1.0),
    );

    // The bottle on its table, and the waiter.
    let table = vec3(-4.2, 0.0, 2.2);
    let (served, popped) = (a("Served", "bottle"), a("Popped", "bottle"));
    d.next().bell(one, table, table + Vec3::Y * 0.78, 0.55, 1.0);
    d.rod(one, table + Vec3::Y * 0.76, table + Vec3::Y * 0.8, 0.5, 1.0);
    d.person(
        placed(vec3(-5.2, 0.0, 2.4), -FRAC_PI_2),
        STAND.to(HOLD, served),
        WAITER,
    );
    if served > 0.0 {
        let at = vec3(-5.0, 1.3, 2.3).lerp(table + Vec3::Y * 0.8, ease(served));
        d.next().rod(one, at, at + Vec3::Y * 0.22, 0.13, 1.0);
        let lean = Mat4::from_translation(at + Vec3::Y * 0.05) * Mat4::from_rotation_z(-0.3);
        d.next().rod(lean, Vec3::ZERO, Vec3::Y * 0.3, 0.05, 0.0);
        d.rod(lean, Vec3::Y * 0.28, Vec3::Y * 0.46, 0.022, 0.0);
        let neck = lean.transform_point3(Vec3::Y * 0.48);
        let cork = neck.lerp(vec3(-3.5, 2.75, 1.5), popped);
        d.next()
            .rod(one, cork, cork + vec3(0.02, 0.06, -0.02), 0.03, 1.0);
        if popped > 0.0 {
            wake(
                d,
                cork,
                (cork - neck).normalize_or(Vec3::Y),
                0.07,
                1.0,
                popped,
            );
            for k in 0..14u32 {
                let way =
                    vec3(hash(k) - 0.2, 1.2 + hash(k + 9), hash(k + 19) - 0.7) * 0.42 * popped;
                d.next().ball(
                    one,
                    neck + way * hash(k + 29),
                    Vec3::splat(0.035 + hash(k) * 0.03),
                    1.0,
                );
            }
        }
    }

    // The guard.
    let (drew, fired) = (a("Drew", "guard"), a("Fired", "guard"));
    let guard = placed(vec3(-2.2, 0.0, 0.8), -0.42);
    let mut pose = STAND.to(AIM, drew);
    for hand in &mut pose.hands {
        *hand += vec3(0.0, 0.28, 0.06) * drew;
    }
    d.person(guard, pose, GUARD);
    if drew > 0.0 {
        let hand = pose.hands[0];
        let way = vec3(0.0, 0.62, -0.78);
        d.next()
            .rod(guard, hand + way * 0.02, hand + way * 0.26, 0.022, 1.0)
            .glow = 0.6;
        let muzzle = guard.transform_point3(hand + way * 0.32);
        if fired > 0.0 {
            let to = Mat4::from_translation(muzzle) * Mat4::from_rotation_y(0.6);
            let size = if fired < 1.0 { 0.55 } else { 0.3 };
            d.next()
                .burst(to * Mat4::from_scale(Vec3::splat(size)), PAPER);
            let target = if a("Dropped", "chandelier") > 0.0 {
                vec3(2.6, 6.9, 1.2)
            } else {
                vec3(0.0, 6.4, -4.45)
            };
            let end = muzzle.lerp(target, fired);
            for k in 0..3 {
                let off = vec3(0.0, k as f32 * 0.05 - 0.05, 0.0);
                d.streak(
                    muzzle.lerp(end, k as f32 * 0.12) + off,
                    end + off,
                    0.014,
                    PAPER,
                );
            }
        }
    }

    // The pianist, under a chandelier.
    let dropped = a("Dropped", "chandelier");
    let crushed = a("Crushed", "pianist");
    let grand = vec3(2.6, 0.0, 0.55);
    d.next()
        .boxed(grand + Vec3::Y * 0.86, vec3(1.6, 0.26, 1.3), 0.0);
    d.ball(
        one,
        grand + vec3(-0.25, 0.86, -0.7),
        vec3(0.55, 0.13, 0.6),
        0.0,
    );
    let lid = Mat4::from_translation(grand + vec3(0.78, 1.0, -0.1)) * Mat4::from_rotation_z(-0.65);
    d.next()
        .cube(lid, vec3(-0.75, 0.0, 0.0), vec3(1.5, 0.04, 1.4), 1.0);
    d.next()
        .boxed(grand + vec3(0.0, 0.84, 0.72), vec3(1.5, 0.05, 0.24), 1.0);
    for k in 0..10 {
        d.next().boxed(
            grand + vec3(-0.66 + k as f32 * 0.145, 0.875, 0.68),
            vec3(0.06, 0.03, 0.14),
            0.0,
        );
    }
    for (x, z) in [(-0.65, 0.5), (0.65, 0.5), (0.0, -0.9)] {
        d.next().rod(
            one,
            grand + vec3(x, 0.0, z),
            grand + vec3(x, 0.75, z),
            0.06,
            0.0,
        );
    }
    d.next()
        .boxed(vec3(2.6, 0.45, 1.85), vec3(0.8, 0.1, 0.4), 0.0);
    d.person(
        placed(vec3(2.6, -0.02, 1.8), 0.0),
        PLAY.to(LIE, crushed),
        PIANIST,
    );
    let hang = vec3(2.6, 5.0 - (3.6 + 0.2 * crushed) * dropped * dropped, 1.2);
    let tilt = Mat4::from_translation(hang) * Mat4::from_rotation_z(dropped * 0.35);
    for (r, y, n) in [(0.95, 0.0, 14), (0.55, 0.4, 9)] {
        for k in 0..n {
            let turn = |k: usize| {
                let (sin, cos) = (k as f32 / n as f32 * TAU).sin_cos();
                vec3(cos * r, y, sin * r)
            };
            d.next().rod(tilt, turn(k), turn(k + 1), 0.035, 1.0).glow = 1.0;
            d.rod(tilt, turn(k), turn(k) + Vec3::Y * 0.16, 0.03, 1.0)
                .glow = 1.0;
            d.next()
                .cone(tilt, turn(k), turn(k) - Vec3::Y * 0.28, 0.05, 1.0)
                .glow = 1.0;
        }
        d.next().rod(
            tilt,
            Vec3::X * -r + Vec3::Y * y,
            Vec3::X * r + Vec3::Y * y,
            0.03,
            0.0,
        );
    }
    d.next().rod(tilt, Vec3::ZERO, Vec3::Y * 0.8, 0.05, 0.0);
    if dropped < 0.05 {
        d.rod(one, hang + Vec3::Y * 0.8, vec3(2.6, 7.6, 1.2), 0.025, 0.0);
    }
    wake(
        d,
        hang + Vec3::Y * 0.7,
        Vec3::NEG_Y,
        0.8,
        2.4,
        4.0 * dropped * (1.0 - dropped) + crushed * 0.7,
    );
    let _ = clock;
    // The way out.
    d.next()
        .boxed(vec3(-6.94, 1.2, 3.6), vec3(0.1, 2.4, 1.0), 0.0);
}

// ---- The last page

/// Where each of the other three pages hangs on the wall.
pub const PICTURES: [Vec3; 3] = [
    vec3(-2.6, 1.78, -3.44),
    vec3(0.0, 1.78, -3.44),
    vec3(2.6, 1.78, -3.44),
];
pub const PICTURE_SIZE: [f32; 2] = [2.2, 1.5];

fn office(d: &mut Draw, a: Shown, clock: f32) {
    let one = Mat4::IDENTITY;
    d.ambient = 0.10;
    room(d, vec3(-4.0, 0.0, -3.5), vec3(4.0, 3.3, 3.5), 1.0);
    d.next()
        .wall(vec3(-4.0, 0.0, -3.5), Vec3::Z * 7.0, Vec3::X * 8.0, 1.0);
    d.next();
    d.wall_with(
        vec3(-4.0, 0.0, 3.5),
        Vec3::NEG_Z * 7.0,
        Vec3::Y * 3.3,
        [1.4, 0.9, 5.4, 2.9],
        0.0,
    );
    blind(d, -3.95, [-1.9, 2.1], [0.9, 2.9], 0.17);
    for middle in PICTURES {
        let [w, h] = PICTURE_SIZE;
        d.next()
            .boxed(middle - Vec3::Z * 0.03, vec3(w + 0.16, h + 0.16, 0.04), 0.0);
        // A little lamp over each.
        let top = middle + vec3(0.0, h * 0.5 + 0.2, 0.22);
        d.next()
            .rod(one, top - Vec3::X * 0.3, top + Vec3::X * 0.3, 0.035, 0.0);
    }

    // The desk.
    d.next()
        .boxed(vec3(-1.5, 0.76, 0.0), vec3(0.95, 0.07, 2.2), 1.0);
    for z in [-0.85, 0.85] {
        d.next()
            .boxed(vec3(-1.5, 0.36, z), vec3(0.85, 0.72, 0.45), 0.0);
        for k in 0..3 {
            d.next().boxed(
                vec3(-1.06, 0.18 + k as f32 * 0.22, z),
                vec3(0.03, 0.03, 0.14),
                1.0,
            );
        }
    }
    let lamp = vec3(-1.45, 0.8, 0.8);
    d.next().rod(one, lamp, lamp + Vec3::Y * 0.4, 0.02, 0.0);
    d.next()
        .bell(one, lamp + Vec3::Y * 0.36, lamp + Vec3::Y * 0.55, 0.2, 1.0)
        .glow = 1.0;
    // A box of cards.
    let printed = a("Printed", "you");
    let cards = vec3(-1.4, 0.8, -0.75);
    if printed > 0.0 {
        d.next()
            .boxed(cards + Vec3::Y * 0.06, vec3(0.3, 0.12, 0.42), 0.0);
        for k in 0..5 {
            let z = -0.14 + k as f32 * 0.07;
            d.next().boxed(
                cards + vec3(0.0, 0.15, z),
                vec3(0.24, 0.14 * printed, 0.012),
                1.0,
            );
        }
        d.next()
            .boxed(cards + vec3(0.28, 0.005, 0.1), vec3(0.16, 0.01, 0.26), 1.0);
    }
    d.next()
        .rod(one, vec3(-1.7, 0.8, -0.2), vec3(-1.7, 0.82, -0.2), 0.1, 0.0);
    // Files, and a bottle to go with them.
    d.next()
        .boxed(vec3(-3.5, 0.75, -2.9), vec3(0.6, 1.5, 0.7), 0.0);
    for k in 0..4 {
        d.next().boxed(
            vec3(-3.19, 0.25 + k as f32 * 0.36, -2.9),
            vec3(0.03, 0.05, 0.2),
            1.0,
        );
    }
    d.next().rod(
        one,
        vec3(-3.5, 1.5, -2.9),
        vec3(-3.5, 1.72, -2.9),
        0.06,
        1.0,
    );

    // You, at the desk.
    let shot = a("Shot", "you");
    let saved = a("Unknown", "you");
    let chair = placed(vec3(-2.62, 0.0, 0.0), -FRAC_PI_2);
    d.next()
        .cube(chair, vec3(0.0, 0.46, 0.08), vec3(0.6, 0.08, 0.6), 0.0);
    d.cube(chair, vec3(0.0, 0.92, 0.42), vec3(0.6, 0.85, 0.07), 0.0);
    d.rod(
        chair,
        Vec3::ZERO + Vec3::Z * 0.08,
        vec3(0.0, 0.46, 0.08),
        0.05,
        0.0,
    );
    let mut pose = SIT;
    pose.hands = [vec3(-0.25, 0.86, -0.55), vec3(0.25, 0.86, -0.55)];
    d.person(chair, pose, DETECTIVE);

    // The door, and who is in it.
    let came = a("Came", "stranger");
    let waited = a("Waited", "stranger");
    let hinge = placed(vec3(3.95, 0.0, 0.62), -1.75 * ease(came));
    d.next()
        .boxed(vec3(3.97, 1.2, 0.0), vec3(0.06, 2.4, 1.3), 1.0)
        .glow = came;
    d.next()
        .cube(hinge, vec3(-0.03, 1.15, -0.6), vec3(0.06, 2.3, 1.2), 0.0);
    d.next()
        .cube(hinge, vec3(-0.03, 1.55, -0.6), vec3(0.08, 1.1, 0.9), 1.0)
        .glow = 0.7;
    for (k, line) in ["PRIVATE", "EYE"].iter().enumerate() {
        let up = Mat4::from_translation(vec3(-0.08, 1.75 - k as f32 * 0.3, -0.6));
        d.next().sign(
            line,
            hinge * up * Mat4::from_rotation_y(-FRAC_PI_2),
            0.15,
            INK,
            None,
        );
    }
    let from_window = waited > 0.5;
    if came > 0.05 {
        let at = placed(vec3(3.25, 0.0, -0.05), FRAC_PI_2);
        let pose = STAND.to(AIM, came);
        d.person(at, pose, STRANGER);
        let hand = pose.hands[0];
        d.next()
            .rod(at, hand, hand + vec3(0.0, 0.02, -0.3), 0.024, 1.0)
            .glow = 1.0;
        d.cube(
            at,
            hand + vec3(0.0, -0.05, 0.02),
            vec3(0.04, 0.14, 0.06),
            1.0,
        );
    }
    if shot > 0.0 {
        // The bullet, stopped just short.
        let (from, to) = if from_window {
            (vec3(-3.9, 1.7, 1.1), vec3(-2.95, 1.35, 0.25))
        } else {
            (vec3(2.4, 1.62, -0.1), vec3(-1.7, 1.28, 0.0))
        };
        let at = from.lerp(to, shot);
        let way = (to - from).normalize();
        d.next().rod(one, at - way * 0.16, at, 0.055, 1.0).glow = 1.0;
        d.cone(one, at, at + way * 0.13, 0.055, 1.0).glow = 1.0;
        wake(d, at, way, 0.1, 2.2, shot);
        for k in 1..4 {
            // Rings in the air behind it.
            let back = at - way * (0.3 + k as f32 * 0.34);
            let r = 0.07 + k as f32 * 0.05;
            let turn = Quat::from_rotation_arc(Vec3::Z, way);
            for j in 0..16 {
                let ring = |j: usize| {
                    let (sin, cos) = (j as f32 / 16.0 * TAU).sin_cos();
                    back + turn * vec3(cos * r, sin * r, 0.0)
                };
                d.thread(ring(j), ring(j + 1), 0.006, PAPER);
            }
        }
        if !from_window {
            let muzzle =
                Mat4::from_translation(vec3(2.35, 1.62, -0.1)) * Mat4::from_rotation_y(-1.1);
            d.next()
                .burst(muzzle * Mat4::from_scale(Vec3::splat(0.3)), PAPER);
        }
    }
    let _ = saved;
    // Smoke, as there has to be.
    for k in 0..9 {
        let y = k as f32 * 0.14;
        let sway = |y: f32| {
            vec3(
                (y * 5.0 + clock * 0.7).sin() * 0.06,
                y,
                (y * 3.0).cos() * 0.05,
            )
        };
        let from = vec3(-1.7, 0.86, -0.2);
        d.streak(from + sway(y), from + sway(y + 0.17), 0.012, PAPER);
    }
}

//! The design of the window: its shapes, its colours, and how the glass is cut.
//!
//! Chips are the cells of a Voronoi diagram. Along every outline the middles come
//! in pairs, one on each side at the same distance, so that the border between
//! them follows the outline.

use std::{collections::HashMap, f32::consts::TAU};

use glam::{IVec2, Vec2, ivec2, vec2};

/// Half the width of the window, where its arch begins, and its bottom.
pub const HALF: f32 = 16.0;
const SPRING: f32 = 16.0;
pub const FOOT: f32 = 2.0;
/// The arch is two arcs of circles, whose middles are this far to the side.
const ASIDE: f32 = 4.5;
/// The rose at the top: its middle, its radius, and those of its inner parts.
pub const ROSE: Vec2 = vec2(0.0, 27.4);
const ROSE_EDGE: f32 = 6.5;
const PETALS_END: f32 = 5.6;
const HEART: f32 = 1.55;

pub const CLEAR: i32 = 0;
pub const RED: i32 = 1;
pub const YELLOW: i32 = 2;
pub const ORANGE: i32 = 3;
pub const BLUE: i32 = 4;
pub const VIOLET: i32 = 5;
pub const GREEN: i32 = 6;
pub const ANY: i32 = 8;

pub struct Shape {
    pub name: &'static str,
    pub tier: i32,
    pub wants: i32,
    pub outline: Vec<Vec2>,
    pub middle: Vec2,
    pub grain: Vec2,
}

/// A chip to be: its corners in order, by number.
pub struct Cut {
    pub corners: Vec<usize>,
    pub middle: Vec2,
    pub area: f32,
    pub tier: i32,
    pub shape: Option<usize>,
    pub hue: i32,
    pub jewel: bool,
}

pub struct Picture {
    pub shapes: Vec<Shape>,
    pub corners: Vec<Vec2>,
    pub cuts: Vec<Cut>,
}

/// The number of the heart among the shapes. It is the last piece: you.
pub const HEART_SHAPE: usize = 0;

/// A number from 0 to 1 that is always the same for the same place.
pub fn hash(p: Vec2) -> f32 {
    ((p.x * 127.1 + p.y * 311.7).sin() * 4375.85).rem_euclid(1.0)
}

pub fn noise(p: Vec2) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let u = f * f * (3.0 - 2.0 * f);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let top = mix(hash(i), hash(i + Vec2::X), u.x);
    mix(top, mix(hash(i + Vec2::Y), hash(i + Vec2::ONE), u.x), u.y)
}

/// The edge of the window, counter-clockwise from the bottom left.
pub fn arch() -> Vec<Vec2> {
    let radius = HALF + ASIDE;
    let top = (ASIDE / radius).acos();
    let steps = 22;
    let right = (0..=steps).map(|k| {
        let a = top * k as f32 / steps as f32;
        vec2(a.cos() * radius - ASIDE, a.sin() * radius + SPRING)
    });
    let right: Vec<Vec2> = right.collect();
    let left = right.iter().rev().skip(1).map(|p| vec2(-p.x, p.y));
    let mut all = vec![vec2(-HALF, FOOT), vec2(HALF, FOOT)];
    all.extend(right.iter().copied());
    all.extend(left);
    all
}

fn sea(x: f32) -> f32 {
    10.4 + 0.45 * (x * 0.55).sin() + 0.25 * (x * 1.3 + 1.0).sin()
}

fn hills(x: f32) -> f32 {
    17.6 + 1.5 * (x * 0.25 + 2.2).sin()
}

fn tier(p: Vec2) -> i32 {
    if p.distance(ROSE) < ROSE_EDGE {
        4
    } else if p.y < sea(p.x) {
        1
    } else if p.y < hills(p.x) {
        2
    } else {
        3
    }
}

fn inside(outline: &[Vec2], p: Vec2) -> bool {
    let next = outline.iter().cycle().skip(1);
    let crossed = outline.iter().zip(next).filter(|(a, b)| {
        (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x
    });
    crossed.count() % 2 == 1
}

/// A smooth closed line through some points.
fn smooth(points: &[(f32, f32)]) -> Vec<Vec2> {
    let at = |k: usize| Vec2::from(points[k % points.len()]);
    let n = points.len();
    let spans = (0..n).flat_map(|k| {
        let [a, b, c, d] = [k + n - 1, k, k + 1, k + 2].map(at);
        (0..8).map(move |s| {
            let t = s as f32 / 8.0;
            0.5 * (2.0 * b
                + (c - a) * t
                + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                + (3.0 * b - a - 3.0 * c + d) * t * t * t)
        })
    });
    spans.collect()
}

fn shapes() -> Vec<Shape> {
    let whale = smooth(&[
        (-5.0, 0.2),
        (-4.4, 1.6),
        (-2.5, 2.4),
        (0.0, 2.2),
        (2.0, 1.3),
        (3.6, 1.0),
        (4.2, 2.3),
        (5.6, 2.9),
        (5.1, 1.3),
        (5.7, 0.0),
        (4.2, 0.1),
        (3.0, -0.2),
        (1.2, -1.2),
        (-1.0, -1.8),
        (-3.2, -1.7),
        (-4.6, -0.9),
    ]);
    let weed = smooth(&[
        (-0.9, -2.3),
        (-0.6, -0.6),
        (-1.5, 0.8),
        (-0.9, 2.2),
        (-0.1, 3.4),
        (0.3, 2.0),
        (-0.1, 0.9),
        (0.7, 0.1),
        (1.7, 1.6),
        (1.9, 0.0),
        (0.9, -1.2),
        (0.9, -2.3),
    ]);
    let coral = smooth(&[
        (-0.8, -2.4),
        (-0.9, -0.9),
        (-2.6, 0.0),
        (-2.8, 1.8),
        (-1.7, 1.5),
        (-1.2, 0.8),
        (-0.8, 2.6),
        (0.4, 2.8),
        (0.6, 1.0),
        (1.5, 1.9),
        (2.7, 1.8),
        (2.4, 0.2),
        (1.0, -0.8),
        (0.9, -2.4),
    ]);
    let tree = smooth(&[
        (-0.6, -2.7),
        (-0.5, -0.9),
        (-1.9, -1.1),
        (-2.9, 0.2),
        (-2.4, 1.8),
        (-0.8, 2.8),
        (0.9, 2.7),
        (2.4, 1.7),
        (2.9, 0.1),
        (1.8, -1.1),
        (0.6, -0.9),
        (0.7, -2.7),
    ]);
    let sharp = |points: &[(f32, f32)]| points.iter().map(|p| Vec2::from(*p)).collect::<Vec<_>>();
    let house = sharp(&[
        (-1.7, -2.0),
        (-1.7, 0.2),
        (-2.3, 0.2),
        (0.0, 2.6),
        (2.3, 0.2),
        (1.7, 0.2),
        (1.7, -2.0),
    ]);
    let boat = sharp(&[
        (-3.2, -0.5),
        (-2.2, -2.0),
        (2.1, -2.0),
        (3.2, -0.5),
        (0.7, -0.5),
        (2.6, 0.2),
        (0.2, 3.5),
        (-0.3, 3.5),
        (-2.3, 0.2),
        (-0.7, -0.5),
    ]);
    let comet = smooth(&[
        (2.9, -1.7),
        (2.5, -2.9),
        (1.3, -3.3),
        (0.2, -2.5),
        (-1.2, -0.6),
        (-3.1, 1.6),
        (-1.4, 1.1),
        (-1.6, 3.4),
        (0.1, 1.5),
        (1.0, 2.9),
        (1.8, 0.2),
    ]);
    let cloud = smooth(&[
        (-3.0, -0.8),
        (-3.1, 0.3),
        (-1.9, 0.6),
        (-1.0, 1.6),
        (0.4, 1.3),
        (1.5, 1.5),
        (2.1, 0.5),
        (3.1, 0.2),
        (2.9, -0.8),
        (0.0, -1.0),
    ]);
    let arc = |from: f32, to: f32, r: f32, x: f32, y: f32| {
        (0..14)
            .map(move |k| Vec2::from_angle(from + (to - from) * k as f32 / 13.0) * r + vec2(x, y))
    };
    let moon = arc(-1.5, 3.1, 2.3, 0.0, 0.0).chain(arc(2.75, -1.15, 1.75, -0.8, -0.75));
    let moon: Vec<Vec2> = moon.collect();

    let round = |r: f32| arc(0.0, TAU * 13.0 / 14.0, r, ROSE.x, ROSE.y).collect::<Vec<_>>();
    let mut all = vec![Shape {
        name: "HEART",
        tier: 5,
        wants: ANY,
        outline: round(HEART),
        middle: ROSE,
        grain: Vec2::ZERO,
    }];
    let level = vec2(1.0, 0.12);
    let up = vec2(0.15, 1.0);
    let placed = [
        ("WHALE", 1, BLUE, whale, vec2(-7.3, 6.6), up),
        ("WEED", 1, GREEN, weed, vec2(2.6, 5.2), up),
        ("CORAL", 1, RED, coral, vec2(10.6, 5.4), Vec2::ZERO),
        ("TREE", 2, GREEN, tree, vec2(-9.6, 13.9), Vec2::ZERO),
        ("HOUSE", 2, RED, house, vec2(-1.2, 13.6), level),
        ("BOAT", 2, ORANGE, boat, vec2(9.0, 12.6), up),
        (
            "COMET",
            3,
            YELLOW,
            comet,
            vec2(-9.4, 23.0),
            vec2(-0.75, 0.85),
        ),
        ("CLOUD", 3, VIOLET, cloud, vec2(9.0, 19.0), level),
        ("MOON", 3, CLEAR, moon, vec2(9.3, 24.4), Vec2::ZERO),
    ];
    for (name, tier, wants, outline, middle, grain) in placed {
        all.push(Shape {
            name,
            tier,
            wants,
            outline: outline.iter().map(|p| *p + middle).collect(),
            middle,
            grain,
        });
    }
    for k in 0..8 {
        all.push(Shape {
            name: "PETAL",
            tier: 4,
            wants: ANY,
            outline: Vec::new(),
            middle: ROSE + Vec2::from_angle((k as f32 + 0.5) * TAU / 8.0) * 3.8,
            grain: Vec2::ZERO,
        });
    }
    all
}

/// The shape a place belongs to.
fn shape_at(shapes: &[Shape], p: Vec2) -> Option<usize> {
    let from = p - ROSE;
    let far = from.length();
    if far < HEART {
        return Some(HEART_SHAPE);
    }
    if far < PETALS_END {
        let turn = from.y.atan2(from.x).rem_euclid(TAU) / TAU;
        return Some(shapes.len() - 8 + ((turn * 8.0) as usize).min(7));
    }
    shapes.iter().position(|s| inside(&s.outline, p))
}

/// The colour that glass has to begin with.
fn hue(p: Vec2, tier: i32) -> i32 {
    let n = noise(p * 0.32 + 11.0);
    let m = noise(p * 0.55 + 40.0);
    match tier {
        1 if p.distance(vec2(0.6, 8.4)) < 2.2 => BLUE,
        1 if p.y < 3.7 + n * 1.6 => YELLOW,
        1 if p.distance(vec2(10.6, 5.4)) < 4.6 => VIOLET,
        1 if n > 0.72 || m > 0.8 => VIOLET,
        1 => BLUE,
        2 if p.x > 3.6 && p.y < 14.5 => [BLUE, BLUE, VIOLET][(m * 2.99) as usize],
        2 if m > 0.72 => BLUE,
        2 => [VIOLET, YELLOW, YELLOW, YELLOW, VIOLET][(n * 4.99) as usize],
        3 => {
            let up = (p.y - hills(p.x)) / 12.0 + (n - 0.5) * 0.7;
            match up {
                _ if m > 0.76 => GREEN,
                u if u < 0.16 => ORANGE,
                u if u < 0.45 => RED,
                _ => BLUE,
            }
        }
        _ => {
            let turn = (p - ROSE).to_angle().rem_euclid(TAU) / TAU;
            [RED, YELLOW, BLUE][(turn * 12.0) as usize % 3]
        }
    }
}

/// The middles of all chips.
fn middles(shapes: &[Shape], edge: &[Vec2]) -> Vec<Vec2> {
    let mut all: Vec<Vec2> = Vec::new();
    // The rose is laid out by hand, even on both sides of each ray.
    all.push(ROSE);
    for (r, count, turn) in [
        (HEART - 0.4, 6, 0.0),
        (HEART + 0.4, 16, 0.5),
        (2.9, 16, 0.5),
        (3.9, 24, 0.5),
        (4.9, 24, 0.5),
        (PETALS_END + 0.35, 24, 0.5),
    ] {
        for k in 0..count {
            all.push(ROSE + Vec2::from_angle((k as f32 + turn) / count as f32 * TAU) * r);
        }
    }
    let within = |p: Vec2| inside(edge, p);
    let mut pair = |a: Vec2, b: Vec2, near: f32| {
        let along = (b - a).normalize_or(Vec2::X);
        let count = (a.distance(b) / 0.85).round().max(1.0);
        for k in 0..count as usize {
            let p = a.lerp(b, (k as f32 + 0.5) / count);
            let both = [1.0, -1.0].map(|side| p + along.perp() * side * near);
            let free = |p: &Vec2| all.iter().all(|q| q.distance(*p) > near * 1.7);
            if both.iter().all(|p| within(*p) && free(p)) {
                all.extend(both);
            }
        }
    };
    for shape in shapes.iter().filter(|s| s.outline.len() > 2).skip(1) {
        // Even steps along the outline, whatever its own points.
        let next = shape.outline.iter().cycle().skip(1);
        let mut from = shape.outline[0];
        for (&a, &b) in shape.outline.iter().zip(next) {
            if a.distance(b) > 1.2 {
                pair(a, b, 0.33);
                from = b;
            } else if from.distance(b) > 0.7 {
                pair(from, b, 0.33);
                from = b;
            }
        }
    }
    for line in [sea as fn(f32) -> f32, hills] {
        for k in -19..19 {
            let [a, b] = [k, k + 1].map(|k| k as f32 * 0.85);
            let (a, b) = (vec2(a, line(a)), vec2(b, line(b)));
            pair(a, b, 0.4);
        }
    }
    for k in 0..44 {
        let [a, b] = [k, k + 1].map(|k| ROSE + Vec2::from_angle(k as f32 / 44.0 * TAU) * ROSE_EDGE);
        pair(a, b, 0.35);
    }
    // Then wherever there is room.
    for k in 0..26000 {
        let p = vec2(hash(vec2(k as f32, 0.37)), hash(vec2(k as f32, 7.91)));
        let p = vec2((p.x - 0.5) * 2.0 * HALF, FOOT + p.y * 34.0);
        let far = p.distance(ROSE);
        // Waves are longer than they are high.
        let flat = if p.y < sea(p.x) { 1.45 } else { 1.0 };
        let room = |q: &Vec2| (vec2(p.x - q.x, (p.y - q.y) * flat)).length() > 1.18;
        if within(p) && far > ROSE_EDGE && all.iter().all(room) {
            all.push(p);
        }
    }
    all
}

/// The part of a convex shape on the near side of the line halfway to a place.
fn nearer(shape: &[Vec2], own: Vec2, other: Vec2) -> Vec<Vec2> {
    let (middle, way) = ((own + other) * 0.5, other - own);
    let side = |p: Vec2| (p - middle).dot(way);
    let mut kept = Vec::with_capacity(shape.len() + 1);
    for (k, &a) in shape.iter().enumerate() {
        let b = shape[(k + 1) % shape.len()];
        let (u, v) = (side(a), side(b));
        if u <= 0.0 {
            kept.push(a);
        }
        if (u < 0.0 && v > 0.0) || (u > 0.0 && v < 0.0) {
            kept.push(a.lerp(b, u / (u - v)));
        }
    }
    kept
}

/// Gives corners that nearly meet one number, so that cells share them. Returns
/// where each is, and the corners of each cell.
fn joined(cells: &[Vec<Vec2>]) -> (Vec<Vec2>, Vec<Vec<usize>>) {
    let all: Vec<Vec2> = cells.iter().flatten().copied().collect();
    let key = |p: Vec2| (p * 4.0).floor().as_ivec2();
    let mut near: HashMap<IVec2, Vec<usize>> = HashMap::new();
    for (k, p) in all.iter().enumerate() {
        near.entry(key(*p)).or_default().push(k);
    }
    // All that hang together by short steps are one.
    let mut group = vec![usize::MAX; all.len()];
    let mut corners = Vec::new();
    for k in 0..all.len() {
        if group[k] != usize::MAX {
            continue;
        }
        group[k] = corners.len();
        let mut members = vec![k];
        let mut next = 0;
        while next < members.len() {
            let p = all[members[next]];
            next += 1;
            for y in -1..=1 {
                for x in -1..=1 {
                    for &m in near.get(&(key(p) + ivec2(x, y))).into_iter().flatten() {
                        if group[m] == usize::MAX && all[m].distance(p) < 0.12 {
                            group[m] = corners.len();
                            members.push(m);
                        }
                    }
                }
            }
        }
        let sum: Vec2 = members.iter().map(|m| all[*m]).sum();
        corners.push(sum / members.len() as f32);
    }
    let mut k = 0;
    let numbered = cells.iter().map(|cell| {
        let mut around: Vec<usize> = Vec::new();
        for _ in cell {
            if !around.contains(&group[k]) {
                around.push(group[k]);
            }
            k += 1;
        }
        around
    });
    let numbered = numbered.collect();
    (corners, numbered)
}

pub fn picture() -> Picture {
    let edge = arch();
    let shapes = shapes();
    let middles = middles(&shapes, &edge);
    let mut cells = Vec::new();
    for (i, &own) in middles.iter().enumerate() {
        let mut others: Vec<Vec2> = middles.clone();
        others.swap_remove(i);
        others.retain(|p| p.distance(own) < 7.0);
        others.sort_by(|a, b| a.distance(own).total_cmp(&b.distance(own)));
        let mut cell = edge.clone();
        for other in others {
            cell = nearer(&cell, own, other);
        }
        cells.push(cell);
    }
    let (corners, cells) = joined(&cells);
    let mut cuts = Vec::new();
    for (&own, around) in middles.iter().zip(cells) {
        if around.len() < 3 {
            continue;
        }
        let area = (0..around.len()).map(|k| {
            let b = around[(k + 1) % around.len()];
            corners[around[k]].perp_dot(corners[b]) * 0.5
        });
        let area: f32 = area.sum();
        let shape = shape_at(&shapes, own);
        let tier = shape.map_or_else(|| tier(own), |s| shapes[s].tier);
        cuts.push(Cut {
            corners: around,
            middle: own,
            area,
            tier,
            shape,
            hue: hue(own, tier),
            jewel: false,
        });
    }
    for (k, shape) in shapes.iter().enumerate() {
        let own = cuts.iter_mut().filter(|c| c.shape == Some(k));
        let jewel = own.min_by(|a, b| {
            let far = |c: &Cut| c.middle.distance(shape.middle);
            far(a).total_cmp(&far(b))
        });
        if let Some(cut) = jewel {
            cut.jewel = true;
        }
    }
    Picture {
        shapes,
        corners,
        cuts,
    }
}

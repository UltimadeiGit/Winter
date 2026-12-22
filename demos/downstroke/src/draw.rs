//! How each thing on the scroll is painted.

use std::{collections::HashMap, f32::consts::FRAC_PI_2};

use glam::{Vec2, vec2};
use winter::graph::NodeId;

use crate::{
    brush::{BLACK, Dab, Ink, PAPER, RED, THIN, noise, smoothstep},
    world::{Class, LAKE, Place, Thing},
};

/// What lies behind what, from the back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Layer {
    Sky,
    Farthest,
    Far,
    Mountain,
    Ground,
    Water,
    Stone,
    Bamboo,
    Small,
    Bird,
}

pub fn layer(thing: &Thing, root: Class) -> Layer {
    match thing.class {
        Class::Peak if thing.n >= 3 => Layer::Sky,
        Class::Peak if thing.n == 2 => Layer::Farthest,
        Class::Peak => Layer::Far,
        Class::Dew | Class::Lotus => Layer::Small,
        Class::Bird => Layer::Bird,
        Class::Ground | Class::Brink | Class::Tuft | Class::Lake => Layer::Ground,
        _ => match root {
            Class::Moon | Class::Distance => Layer::Farthest,
            Class::Mountain => Layer::Mountain,
            Class::River => Layer::Water,
            Class::Stone => Layer::Stone,
            _ => Layer::Bamboo,
        },
    }
}

/// How far a thing has come out on the paper, from 0 to 1.
fn shown(time: f32, thing: &Thing, seconds: f32) -> f32 {
    smoothstep(0.0, 1.0, (time - thing.born) / seconds)
}

fn seed(thing: &Thing) -> f32 {
    noise(thing.at * 7.3 + thing.born) * 10.0
}

/// Something of the wind.
fn wind(time: f32, x: f32) -> f32 {
    (time * 0.9 + x * 0.35).sin() * 0.6 + (time * 2.3 + x * 1.1).sin() * 0.4
}

/// Everything in one layer that grew from one stroke. `blend` is how far it is
/// from the last tick to the next.
pub fn group(ink: &mut Ink, all: &[&Thing], layer: Layer, time: f32, blend: f32) {
    let by: HashMap<NodeId, &Thing> = all.iter().map(|t| (t.id, *t)).collect();
    let of = |class: Class| all.iter().copied().filter(move |t| t.class == class);
    match layer {
        Layer::Sky | Layer::Farthest | Layer::Far | Layer::Mountain => {
            for moon in of(Class::Moon) {
                self::moon(ink, moon, time);
            }
            for cloud in of(Class::Cloud) {
                let wide = cloud.more[0];
                let drift = vec2((time * 0.11 + cloud.at.y * 3.0).sin() * 0.5, 0.0);
                let amount = 0.17 * shown(time, cloud, 3.0);
                ink.cloud(
                    cloud.at + drift,
                    vec2(wide, wide * 0.36),
                    amount,
                    seed(cloud),
                    THIN,
                );
            }
            for line in chains(all, &by, Class::Peak) {
                range(ink, &line, time);
            }
            for line in chains(all, &by, Class::Ridge) {
                mountain(ink, &line, time);
            }
            of(Class::Fold).for_each(|f| fold(ink, f, time));
            river(ink, all, &by, time);
            of(Class::Bough).for_each(|b| bough(ink, b, &by, time));
            of(Class::Needles).for_each(|n| needles(ink, n, time));
            for mist in of(Class::Mist) {
                let wide = mist.more[0];
                let drift = vec2((time * 0.13 + mist.at.x).sin() * 0.7, 0.0);
                let amount = 0.9 * shown(time, mist, 4.0);
                ink.cloud(
                    mist.at + drift,
                    vec2(wide, wide * 0.2),
                    amount,
                    seed(mist),
                    PAPER,
                );
                let low = mist.at - drift * 0.7 + vec2(wide * 0.4, -0.7);
                ink.cloud(
                    low,
                    vec2(wide * 0.8, wide * 0.13),
                    amount,
                    seed(mist) + 1.0,
                    PAPER,
                );
            }
        }
        Layer::Water => {
            river(ink, all, &by, time);
            of(Class::Reed)
                .for_each(|r| grass(ink, r.at, 0.9, 5, r.more[0], shown(time, r, 1.0), time));
        }
        Layer::Stone => of(Class::Stone).for_each(|s| stone(ink, s, time)),
        Layer::Bamboo => {
            of(Class::Culm).for_each(|c| culm(ink, c, &by, time, blend));
            of(Class::Spray).for_each(|s| spray(ink, s, &by, time, blend));
            of(Class::Bough).for_each(|b| bough(ink, b, &by, time));
            of(Class::Needles).for_each(|n| needles(ink, n, time));
        }
        Layer::Small => {
            of(Class::Lotus).for_each(|l| lotus(ink, l, time));
            of(Class::Dew).for_each(|d| dew(ink, d, time));
        }
        Layer::Bird => of(Class::Bird).for_each(|b| bird(ink, b, time)),
        Layer::Ground => {}
    }
}

/// The lines that things of a class make by following one another.
fn chains<'a>(
    all: &[&'a Thing],
    by: &HashMap<NodeId, &'a Thing>,
    class: Class,
) -> Vec<Vec<&'a Thing>> {
    let mut next: HashMap<NodeId, &Thing> = HashMap::new();
    let mut starts = Vec::new();
    for thing in all.iter().copied().filter(|t| t.class == class) {
        match thing
            .after
            .filter(|a| by.get(a).is_some_and(|t| t.class == class))
        {
            Some(after) => _ = next.insert(after, thing),
            None => starts.push(thing),
        }
    }
    let follow = |start| std::iter::successors(Some(start), |t: &&Thing| next.get(&t.id).copied());
    starts.into_iter().map(|s| follow(s).collect()).collect()
}

fn range(ink: &mut Ink, line: &[&Thing], time: f32) {
    let top: Vec<Vec2> = line.iter().map(|t| t.at).collect();
    let part = shown(time, line[0], 3.0);
    let (tone, deep) = match line[0].n {
        1 => (0.40, 3.4),
        2 => (0.25, 3.0),
        _ => (0.19, 3.4),
    };
    let top = roughen(&top, 0.10);
    let ink_seed = seed(line[0]);
    let hide = [(0.0, part), (deep * 0.7, part), (deep * 1.3, 0.0)];
    let ends = [2.5, 2.5];
    ink.hang(&top, &hide, ends, 0.0, PAPER);
    let tone = tone * part;
    let rows = [
        (-0.05, 0.0),
        (0.05, tone),
        (0.5, tone * 0.72),
        (deep * 0.45, tone * 0.35),
        (deep, 0.0),
    ];
    ink.hang(&top, &rows, ends, ink_seed, THIN);
}

/// Adds smaller corners to a line than the graph has.
fn roughen(line: &[Vec2], by: f32) -> Vec<Vec2> {
    let mut all = Vec::with_capacity(line.len() * 4);
    for pair in line.windows(2) {
        for i in 0..4 {
            let p = pair[0].lerp(pair[1], i as f32 / 4.0);
            let up = (noise(p * vec2(3.7, 0.0)) - 0.5) * by * 2.0;
            all.push(p + Vec2::Y * up * f32::from(u8::from(i > 0)));
        }
    }
    all.extend(line.last());
    all
}

fn mountain(ink: &mut Ink, line: &[&Thing], time: f32) {
    let top: Vec<Vec2> = line.iter().map(|t| t.at).collect();
    let part = shown(time, line[0], 1.8);
    let top = roughen(&top, 0.09);
    let s = seed(line[0]);
    let ends = [0.5, 0.5];
    ink.hang(
        &top,
        &[(0.0, part), (3.2, part), (5.5, 0.0)],
        ends,
        0.0,
        PAPER,
    );
    let rows = [
        (0.0, 0.62),
        (0.35, 0.42),
        (1.1, 0.27),
        (2.4, 0.13),
        (4.4, 0.0),
    ];
    ink.hang(&top, &rows.map(|(y, a)| (y, a * part)), ends, s, THIN);
    // The outline, pressed and lifted as it goes.
    let dabs: Vec<Dab> = top
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let press = noise(vec2(i as f32 * 0.31 + s, 3.0));
            Dab(
                *p,
                0.03 + 0.085 * press * press,
                (0.45 + 0.55 * press) * part,
            )
        })
        .collect();
    ink.stroke(&dabs, 0.55, s, BLACK);
    // Moss, as dots along the ridge.
    for (i, p) in top.iter().enumerate() {
        let chance = noise(vec2(i as f32 * 1.9 + s * 3.0, 8.0));
        if chance > 0.66 {
            let size = 0.05 + 0.08 * noise(vec2(i as f32 * 2.3, s));
            let at = *p + vec2(0.0, 0.07 - chance * 0.1);
            ink.blot(at, vec2(size * 1.3, size), 0.85 * part, i as f32, BLACK);
        }
    }
}

fn fold(ink: &mut Ink, fold: &Thing, time: f32) {
    let [a, long, ..] = fold.more;
    let part = shown(time, fold, 0.7);
    let way = Vec2::from_angle(a);
    let side = way.perp() * (seed(fold) - 5.0) * 0.035 * long;
    let tone = 0.66 - 0.13 * fold.n as f32;
    let dabs = [
        Dab(fold.at, 0.05, tone),
        Dab(fold.at + way * long * 0.5 * part + side, 0.075, tone * 0.8),
        Dab(fold.at + way * long * part, 0.02, tone * 0.3),
    ];
    ink.stroke(&dabs, 0.75, seed(fold), BLACK);
    // The shaded side of the fold.
    let middle = fold.at + way * long * 0.55 + vec2(0.22, -0.05);
    ink.cloud(
        middle,
        vec2(0.34, long * 0.6),
        0.16 * part,
        seed(fold),
        THIN,
    );
}

fn bough(ink: &mut Ink, bough: &Thing, by: &HashMap<NodeId, &Thing>, time: f32) {
    let [a, long, ..] = bough.more;
    let size = bough.root_size(by);
    let part = shown(time, bough, 0.6);
    let tip = bough.at + Vec2::from_angle(a) * long * part;
    let thick = |n: i32| {
        size * 0.15 * (1.0 - 0.12 * n as f32).max(0.3) * if bough.flag { 0.42 } else { 1.0 }
    };
    let bend = Vec2::from_angle(a).perp() * long * (seed(bough) - 5.0) * 0.04;
    let dabs = [
        Dab(bough.at, thick(bough.n), 0.92),
        Dab(bough.at.lerp(tip, 0.5) + bend, thick(bough.n) * 0.85, 0.75),
        Dab(tip, thick(bough.n + 1), 0.85),
    ];
    ink.stroke(&dabs, 0.5, seed(bough), BLACK);
}

impl Thing {
    fn root_size(&self, by: &HashMap<NodeId, &Thing>) -> f32 {
        // Boughs shorten as they go, so the first says how large the tree is.
        let mut first = self;
        while let Some(before) = first.after.and_then(|a| by.get(&a)) {
            first = before;
        }
        first.more[1] / 0.75
    }
}

fn needles(ink: &mut Ink, tuft: &Thing, time: f32) {
    let size = tuft.more[0] * shown(time, tuft, 1.2);
    if size < 0.05 {
        return;
    }
    let s = seed(tuft);
    ink.cloud(
        tuft.at + Vec2::Y * size * 0.12,
        vec2(size * 0.85, size * 0.38),
        0.42,
        s,
        THIN,
    );
    // Fans of needles, side by side.
    for fan in 0..5 {
        let across = (fan as f32 - 2.0) / 2.5;
        let at = tuft.at + vec2(across * size * 0.62, -across.abs() * size * 0.14);
        for k in 0..8 {
            let a =
                0.25 + k as f32 * 0.38 + (noise(vec2(k as f32 * 3.1 + s, fan as f32)) - 0.5) * 0.4;
            let long = size * (0.30 + 0.16 * noise(vec2(k as f32, s + fan as f32 * 2.0)));
            let sway = wind(time, tuft.at.x) * 0.05;
            let to = at + Vec2::from_angle(a + sway) * long;
            ink.blade(at, to, 0.05, size * 0.022 + 0.006, 0.85);
        }
    }
}

fn culm(ink: &mut Ink, culm: &Thing, by: &HashMap<NodeId, &Thing>, time: f32, blend: f32) {
    let Some(before) = culm.after.and_then(|a| by.get(&a)) else {
        return;
    };
    let sway = |t: &Thing| {
        let bends = 0.0045 * (t.n * t.n) as f32 * wind(time, t.at.x * 0.3);
        t.was.lerp(t.at, blend) + vec2(bends.clamp(-0.4, 0.4), 0.0)
    };
    let (a, b) = (sway(before), sway(culm));
    if a.distance(b) < 0.03 {
        return;
    }
    let young = culm.more[1] < 0.75;
    let thick = (if young { 0.075 } else { 0.15 }) * (1.0 - 0.032 * culm.n as f32).max(0.45);
    let tone = 0.72 - 0.2 * noise(vec2(culm.n as f32 * 1.7, before.at.x));
    let way = (b - a).normalize();
    let dabs = [
        Dab(a + way * 0.045, thick * 1.12, tone * 1.2),
        Dab(a.lerp(b, 0.14), thick * 0.92, tone),
        Dab(a.lerp(b, 0.8), thick * 0.92, tone * 0.8),
        Dab(b - way * 0.02, thick * 1.1, tone * 1.15),
    ];
    ink.stroke(&dabs, 0.42, seed(culm), BLACK);
    // The joint: a short dark stroke with its ends turned up.
    let side = way.perp() * thick;
    let joint = [
        Dab(a - side * 1.25 + way * 0.07, 0.015, 0.7),
        Dab(a - side * 0.6, 0.032, 0.95),
        Dab(a + side * 0.6, 0.032, 0.95),
        Dab(a + side * 1.25 + way * 0.07, 0.012, 0.7),
    ];
    ink.stroke(&joint, 0.0, 0.0, BLACK);
}

fn spray(ink: &mut Ink, spray: &Thing, by: &HashMap<NodeId, &Thing>, time: f32, blend: f32) {
    let Some(on) = spray.after.and_then(|a| by.get(&a)) else {
        return;
    };
    let [a, size, ..] = spray.more;
    let part = shown(time, spray, 1.0);
    let bends = 0.0045 * (on.n * on.n) as f32 * wind(time, on.at.x * 0.3);
    let from = on.was.lerp(on.at, blend) + vec2(bends.clamp(-0.4, 0.4), 0.0);
    let side = if a < 0.5 { -1.0 } else { 1.0 };
    let twig = from + vec2(side * (0.35 + 0.5 * a.fract()), 0.32 - 0.3 * a) * size * part;
    ink.blade(from, twig, 0.1 * side, 0.02, 0.8);
    // Leaves hang in threes and fives, some near and dark, some far and pale.
    let count = 3 + (a * 97.0) as usize % 3;
    let pale = (a * 53.0).fract() > 0.62;
    for k in 0..count {
        let spread = (k as f32 / (count - 1) as f32 - 0.5) * 1.9;
        let sway = wind(time * 1.4 + k as f32, spray.at.x + a * 5.0) * 0.09;
        let angle = -FRAC_PI_2 + side * 0.45 + spread + sway;
        let long = size * (0.95 - 0.3 * spread.abs()) * part;
        let to = twig + Vec2::from_angle(angle) * long;
        let tone = if pale { 0.34 } else { 0.93 };
        ink.blade(twig, to, 0.09 * spread.signum(), 0.066 * size, tone);
    }
}

fn moon(ink: &mut Ink, moon: &Thing, time: f32) {
    let size = moon.more[0];
    let part = shown(time, moon, 2.5);
    // The sky is shaded and the moon left bare, which is how it comes to shine.
    let halo = [
        (0.9, 0.42),
        (1.05, 0.40),
        (1.7, 0.27),
        (3.0, 0.12),
        (5.2, 0.0),
    ];
    ink.patch(
        moon.at,
        Vec2::splat(size),
        &halo.map(|(r, a)| (r, a * part)),
        0.12,
        3.0,
        THIN,
    );
    let bare = [(0.0, 1.0), (0.93, 1.0), (1.0, 0.0)];
    ink.patch(
        moon.at,
        Vec2::splat(size),
        &bare.map(|(r, a)| (r, a * part)),
        0.0,
        1.0,
        PAPER,
    );
    ink.cloud(
        moon.at + vec2(-0.2, -0.15) * size,
        Vec2::splat(size * 0.5),
        0.05 * part,
        2.0,
        THIN,
    );
}

fn stone(ink: &mut Ink, stone: &Thing, time: f32) {
    let (size, s) = (stone.more[0], seed(stone));
    let part = shown(time, stone, 0.8);
    let at = stone.at + Vec2::Y * size * 0.12;
    let wide = vec2(size * 1.15, size * 0.52);
    ink.patch(
        at,
        wide,
        &[(0.0, part), (0.95, part), (1.0, 0.0)],
        0.12,
        s,
        PAPER,
    );
    ink.blot(at, wide, 0.30 * part, s, THIN);
    ink.cloud(
        at - vec2(0.1, 0.24) * size,
        wide * vec2(0.9, 0.5),
        0.5 * part,
        s,
        BLACK,
    );
    let line = |points: &[(f32, f32)], w: f32| -> Vec<Dab> {
        let dabs = points.iter().enumerate().map(|(i, &(x, y))| {
            // Heavy where the brush sets down and turns, light in between.
            let press = if i % 2 == 0 { 1.25 } else { 0.75 };
            Dab(at + vec2(x, y) * wide, w * size * press, 0.9 * part)
        });
        dabs.collect()
    };
    // A flat top, a step down, and a foot that is lost in the grass.
    let edge = [
        (-1.02, -0.55),
        (-0.94, 0.12),
        (-0.72, 0.52),
        (-0.58, 0.98),
        (0.02, 1.06),
        (0.34, 0.88),
        (0.44, 0.52),
        (0.80, 0.36),
        (1.02, -0.45),
    ];
    ink.stroke(&line(&edge, 0.06), 0.4, s, BLACK);
    for (folds, w) in [
        ([(-0.56, 0.94), (-0.36, 0.42), (-0.46, -0.35)], 0.05),
        ([(0.40, 0.55), (0.26, 0.12), (0.34, -0.4)], 0.045),
        ([(-0.36, 0.42), (-0.06, 0.30), (0.05, -0.05)], 0.03),
    ] {
        ink.stroke(&line(&folds, w), 0.55, s + w * 40.0, BLACK);
    }
    // Cut with the side of the brush, on the side away from the light.
    for k in 0..6 {
        let x = -0.88 + 0.08 * k as f32;
        let top = 0.05 + 0.1 * k as f32;
        let ends = [vec2(x, top), vec2(x - 0.03, top - 0.42)];
        let [from, to] = ends.map(|p| at + p * wide);
        ink.blade(from, to, 0.05 * size, 0.012 * size, 0.42 * part);
    }
    for (x, y) in [(-0.2, 1.12), (-0.05, 1.1), (0.1, 1.08), (0.62, 0.5)] {
        ink.blot(
            at + vec2(x, y) * wide,
            Vec2::splat(0.045 * size),
            0.8 * part,
            s + x,
            BLACK,
        );
    }
}

/// Water: two banks, and what glides between them. Along the ground it winds in
/// front of the way, and off a ledge it falls.
fn river(ink: &mut Ink, all: &[&Thing], by: &HashMap<NodeId, &Thing>, time: f32) {
    for line in chains(all, by, Class::Water) {
        let mut middle: Vec<(Vec2, f32)> = Vec::new();
        for water in &line {
            let part = shown(time, water, 0.5);
            if part <= 0.0 {
                break;
            }
            let (n, on) = (water.n as f32, water.more[0] > 0.0);
            let wide = if on { (0.2 + 0.035 * n).min(0.5) } else { 0.2 };
            let low = if on {
                vec2(0.0, -0.8 - 0.36 * (water.at.x * 1.15).sin())
            } else {
                Vec2::ZERO
            };
            let at = water.at + low;
            let at = middle.last().map_or(at, |last| last.0.lerp(at, part));
            middle.push((at, wide));
        }
        if middle.len() < 2 {
            continue;
        }
        let pools = line.last().is_some_and(|w| w.flag);
        if let Some(pool) = line.last().filter(|w| w.flag && w.more[0] > 0.0) {
            let part = shown(time, pool, 2.5);
            let at = middle[middle.len() - 1].0;
            ink.cloud(at, vec2(1.7, 0.5) * part, 0.4, 1.0, THIN);
            for k in 0..5 {
                let wide = (0.5 + 0.27 * k as f32) * part;
                let y = at.y + 0.22 - 0.13 * k as f32;
                let sway = (time * 0.8 + k as f32 * 2.0).sin() * 0.08;
                let ends = [vec2(at.x - wide + sway, y), vec2(at.x + wide + sway, y)];
                ink.blade(ends[0], ends[1], 0.03, 0.03, 0.6);
            }
        }
        let along = |off: f32, w: f32, tone: f32| -> Vec<Dab> {
            let last = middle.len() - 1;
            let dab = |i: usize| {
                let way = middle[(i + 1).min(last)].0 - middle[i.saturating_sub(1)].0;
                let side = way.normalize_or(Vec2::X).perp();
                // It loses itself in the pool.
                let left = if pools && i == last { 0.0 } else { 1.0 };
                // And comes out of nothing.
                let from = smoothstep(-0.5, 3.0, i as f32);
                let wide = middle[i].1 * (0.25 + 0.75 * from);
                Dab(
                    middle[i].0 + side * off * wide,
                    w * wide,
                    tone * left * from,
                )
            };
            (0..=last).map(dab).collect()
        };
        ink.stroke(&along(0.0, 1.05, 1.0), 0.0, 1.0, PAPER);
        ink.stroke(&along(0.0, 0.9, 0.15), 0.0, 1.0, THIN);
        for (off, tone) in [(-1.0, 0.62), (1.0, 0.5)] {
            ink.stroke(&along(off, 0.13, tone), 0.55, off + 3.0, BLACK);
        }
        for (off, s) in [(-0.4, 4.0), (0.35, 7.0)] {
            ink.stroke(
                &along(off, 0.08, 0.4),
                0.95,
                s + (time * 0.6).floor(),
                BLACK,
            );
        }
    }
}

fn lotus(ink: &mut Ink, lotus: &Thing, time: f32) {
    let size = lotus.more[0] * shown(time, lotus, 1.6);
    let at = lotus.at + Vec2::Y * wind(time * 0.8, lotus.at.x * 3.0) * 0.02;
    if size < 0.05 {
        return;
    }
    let s = seed(lotus);
    // Smaller leaves around the one that can be stood on.
    for k in 0..3 {
        let r = |i: f32| noise(vec2(k as f32 * 4.1 + i * 3.7, s)) - 0.5;
        let near =
            at + vec2(r(1.0) * 1.6, -0.2 - 0.42 * k as f32 + r(2.0) * 0.2) * size.max(0.4) * 1.3;
        let small = size * (0.62 - 0.12 * k as f32 + r(3.0) * 0.3);
        ink.blot(
            near,
            vec2(small, small * 0.24),
            0.42 - 0.09 * k as f32,
            s + k as f32,
            THIN,
        );
    }
    ink.blot(at, vec2(size * 1.05, size * 0.25), 0.80, s, BLACK);
    for k in 0..5 {
        let way = Vec2::from_angle(k as f32 * 1.26 + s) * vec2(size * 0.85, size * 0.2);
        ink.blade(at, at + way, 0.0, 0.012, 0.5);
    }
    if lotus.flag {
        let foot = at + vec2(size * 0.35, 0.0);
        let top = foot + vec2(0.06, (0.5 + 0.09 * s) * size.max(0.3) + 0.12);
        ink.blade(foot, top, 0.08, 0.022, 0.8);
        for k in 0..7 {
            let a = FRAC_PI_2 + (k as f32 - 3.0) * 0.42;
            let to = top + Vec2::from_angle(a) * vec2(0.42, 0.46) * size.max(0.4);
            ink.blade(
                top,
                to,
                0.12 * (k as f32 - 3.0).signum(),
                0.085 * size.max(0.5),
                1.0,
            );
            let middle = (top + to) * 0.5;
            ink.patch(
                middle,
                vec2(0.055, 0.1) * size.max(0.5) * 1.6,
                &[(0.0, 0.9), (1.0, 0.0)],
                0.0,
                1.0,
                PAPER,
            );
        }
    }
}

/// Ink the world gives back: a drop that hangs in the air.
fn dew(ink: &mut Ink, dew: &Thing, time: f32) {
    let part = shown(time, dew, 0.8);
    let at = dew.at + Vec2::Y * (time * 1.7 + dew.at.x).sin() * 0.09;
    ink.cloud(at, Vec2::splat(0.62), 0.22 * part, 2.0, THIN);
    ink.blot(at, vec2(0.17, 0.19) * part, 1.0, 0.0, BLACK);
    ink.stroke(
        &[
            Dab(at + Vec2::Y * 0.12, 0.10 * part, 1.0),
            Dab(at + Vec2::Y * 0.36 * part, 0.008, 1.0),
        ],
        0.0,
        0.0,
        BLACK,
    );
    ink.patch(
        at + vec2(-0.05, 0.05),
        Vec2::splat(0.045),
        &[(0.0, 0.8), (1.0, 0.0)],
        0.0,
        0.0,
        PAPER,
    );
}

pub fn grass(ink: &mut Ink, at: Vec2, size: f32, count: usize, a: f32, part: f32, time: f32) {
    for k in 0..count {
        let r = noise(vec2(k as f32 * 2.7 + a * 40.0, at.x));
        let lean = (k as f32 / count as f32 - 0.5) * 1.5 + wind(time * 1.2, at.x) * 0.12;
        let foot = at + vec2((k as f32 - count as f32 * 0.5) * 0.05, -0.04);
        let to = foot + vec2(lean, 1.0).normalize() * size * (0.5 + r * 0.6) * part;
        ink.blade(foot, to, -lean * 0.2, 0.022, 0.45 + 0.5 * r);
    }
}

// ---- What was on the scroll before

pub fn ground(ink: &mut Ink, places: &HashMap<NodeId, Place>, tufts: &[&Thing]) {
    let ground = |p: &Place| matches!(p.class, Class::Ground | Class::Brink);
    let next = |p: &Place| {
        let mut on = p.onward.iter().filter_map(|n| places.get(n));
        on.find(|q| ground(q)).cloned()
    };
    let starts = places.values().filter(|p| {
        let mut before = p.back.iter().filter_map(|n| places.get(n));
        ground(p) && !before.any(ground)
    });
    for start in starts {
        let line = std::iter::successors(Some(start.clone()), next);
        let line: Vec<Place> = line.collect();
        let mut top: Vec<Vec2> = line.iter().map(|p| p.at).collect();
        let s = top[0].x;
        let (first, last) = (top[0], top[top.len() - 1]);
        let drops = [
            line[0].class == Class::Brink,
            line[line.len() - 1].class == Class::Brink,
        ];
        // Ledges reach out a little further than anyone walks.
        if drops[0] {
            top.insert(0, first + vec2(-0.35, -0.12));
        }
        if drops[1] {
            top.push(last + vec2(0.35, -0.12));
        }
        let rough = roughen(&top, 0.035);
        let mut mask = rough.clone();
        let count = mask.len();
        let ends = drops.map(|drop| if drop { 0.01 } else { 2.0 });
        ink.hang(
            &mask,
            &[(0.0, 1.0), (1.6, 1.0), (3.6, 0.0)],
            ends,
            0.0,
            PAPER,
        );
        for p in &mut mask {
            p.y -= 0.05;
        }
        ink.hang(
            &mask,
            &[(0.0, 0.40), (0.25, 0.26), (0.8, 0.12), (2.0, 0.0)],
            ends,
            s,
            THIN,
        );
        // The ground itself, in several overlapping strokes.
        let mut from = 0;
        while from + 3 < count {
            let r = noise(vec2(from as f32 * 0.7, s));
            let to = (from + 12 + (r * 26.0) as usize).min(count - 1);
            let part = &rough[from..=to];
            let dabs = part.iter().enumerate().map(|(i, p)| {
                let t = i as f32 / (to - from) as f32;
                let press = 1.0 - (t * 2.0 - 0.7).abs().min(1.0) * 0.55;
                Dab(*p - Vec2::Y * 0.02, 0.085 * press, 0.95 - 0.3 * t)
            });
            ink.stroke(&dabs.collect::<Vec<_>>(), 0.62, r * 9.0, BLACK);
            from = to - 2.min(to - from - 1);
            if to == count - 1 {
                break;
            }
        }
        // Short strokes below it, as earth and roots.
        let long = last.x - first.x;
        for k in 0..(long * 1.1) as usize {
            let r = |i: f32| noise(vec2(k as f32 * 3.3 + i * 7.7, s * 1.3 + i));
            let x = first.x + r(1.0) * long;
            let y = rough
                .iter()
                .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
                .map_or(0.0, |p| p.y);
            let at = vec2(x, y - 0.25 - 1.1 * r(2.0) * r(2.0));
            let wide = 0.3 + 0.7 * r(3.0);
            let dabs = [
                Dab(at, 0.03, 0.5),
                Dab(at + vec2(wide * 0.5, 0.05), 0.045, 0.4),
                Dab(at + vec2(wide, -0.05), 0.01, 0.2),
            ];
            ink.stroke(&dabs, 0.8, r(4.0) * 9.0, BLACK);
        }
        for (side, at, drop) in [(-1.0, first, drops[0]), (1.0, last, drops[1])] {
            if drop {
                cliff(ink, at + vec2(0.35 * side, -0.12), side);
            }
        }
    }
    for tuft in tufts {
        let a = tuft.more[0];
        grass(
            ink,
            tuft.at,
            0.28 + 0.3 * a,
            4 + (a * 5.0) as usize,
            a,
            1.0,
            0.0,
        );
    }
}

/// The face of a ledge, which goes down into the mist.
fn cliff(ink: &mut Ink, at: Vec2, side: f32) {
    let s = at.x;
    let r = |k: f32, i: f32| noise(vec2(k * 2.9 + s, i * 5.1)) - 0.5;
    let face: Vec<Dab> = (0..8)
        .map(|i| {
            let t = i as f32 / 7.0;
            let x = -side * t * t * 0.9 + r(i as f32, 1.0) * 0.45 * t;
            Dab(at + vec2(x, -t * 3.6), 0.10 - 0.06 * t, 0.95 * (1.0 - t))
        })
        .collect();
    ink.stroke(&face, 0.7, s, BLACK);
    for k in 0..9 {
        let k = k as f32;
        let from = at
            + vec2(
                -side * (0.15 + k * 0.17),
                -0.15 - k * 0.12 + r(k, 2.0) * 0.6,
            );
        let long = 1.5 + r(k, 3.0) * 1.4 - k * 0.07;
        let tone = 0.75 - k * 0.055;
        let dabs = [
            Dab(from, 0.055, tone),
            Dab(
                from + vec2(-side * 0.1 + r(k, 4.0) * 0.25, -long * 0.5),
                0.07,
                tone * 0.75,
            ),
            Dab(from + vec2(-side * 0.28, -long), 0.015, tone * 0.1),
        ];
        ink.stroke(&dabs, 0.72, k + s, BLACK);
    }
    ink.cloud(
        at + vec2(-side * 0.7, -0.95),
        vec2(0.95, 1.5),
        0.34,
        s,
        THIN,
    );
}

/// The lake, which carries the moon if there is one.
pub fn lake(ink: &mut Ink, moon: Option<&Thing>, time: f32) {
    let (from, to, level) = LAKE;
    let wide = to - from;
    let middle = vec2((from + to) * 0.5, level - 0.9);
    ink.cloud(middle, vec2(wide * 0.62, 1.7), 0.24, 1.0, THIN);
    let shine = moon.map(|m| (m.at.x, m.more[0], shown(time, m, 3.0)));
    if let Some((x, size, part)) = shine
        && x > from - 1.0
        && x < to + 1.0
    {
        ink.cloud(middle, vec2(wide * 0.6, 1.8), 0.34 * part, 5.0, THIN);
        for k in 0..7 {
            let y = level - 0.42 - k as f32 * 0.21;
            let sway = (time * 1.1 + k as f32 * 1.9).sin() * 0.13;
            let half = size * (1.0 - ((k as f32 - 2.6) / 4.4).powi(2)).max(0.0).sqrt();
            let half = half * (0.75 + 0.25 * noise(vec2(k as f32, time * 0.7)));
            ink.patch(
                vec2(x + sway, y),
                vec2(half, 0.115),
                &[(0.0, part), (0.75, part), (1.0, 0.0)],
                0.1,
                k as f32,
                PAPER,
            );
        }
    }
    for k in 0..34 {
        let r = |i: f32| noise(vec2(k as f32 * 3.7 + i * 9.1, i * 3.3));
        let depth = r(1.0);
        let x = from + 0.2 + r(2.0) * (wide - 2.4) + (time * 0.25 + k as f32).sin() * 0.15;
        let y = level - 0.08 - depth * 2.3;
        let long = 0.6 + 1.7 * r(3.0) * (1.0 - depth * 0.5);
        let tone = 0.55 * (1.0 - depth * 0.7);
        let bob = |i: f32| (time * 0.9 + k as f32 + i).sin() * 0.025;
        let dabs = [
            Dab(vec2(x, y + bob(0.0)), 0.012, tone),
            Dab(vec2(x + long * 0.35, y + 0.03 + bob(1.0)), 0.034, tone),
            Dab(vec2(x + long * 0.7, y - 0.03 + bob(2.0)), 0.028, tone),
            Dab(vec2(x + long, y + bob(3.0)), 0.008, tone * 0.6),
        ];
        ink.stroke(&dabs, 0.45, k as f32, BLACK);
    }
}

/// An open pavilion, where the journey ends.
pub fn pavilion(ink: &mut Ink, at: Vec2) {
    let mut line = |points: &[(f32, f32)], w: f32, tone: f32, dry: f32| {
        let dabs = points.iter().map(|&(x, y)| Dab(at + vec2(x, y), w, tone));
        ink.stroke(&dabs.collect::<Vec<_>>(), dry, points[0].0 + 9.0, BLACK);
    };
    for x in [-1.25, -0.55, 0.55, 1.25] {
        line(&[(x, -0.05), (x, 0.9), (x, 1.85)], 0.055, 0.85, 0.5);
    }
    line(&[(-1.5, 0.02), (0.0, -0.02), (1.5, 0.02)], 0.09, 0.9, 0.5);
    line(&[(-1.3, 0.5), (0.0, 0.48), (1.3, 0.5)], 0.03, 0.7, 0.3);
    line(
        &[
            (-1.95, 1.95),
            (-1.35, 1.82),
            (0.0, 1.78),
            (1.35, 1.82),
            (1.95, 1.95),
        ],
        0.07,
        0.95,
        0.3,
    );
    line(
        &[(-1.95, 1.95), (-1.1, 2.25), (-0.35, 2.85), (0.0, 3.2)],
        0.075,
        0.95,
        0.3,
    );
    line(
        &[(1.95, 1.95), (1.1, 2.25), (0.35, 2.85), (0.0, 3.2)],
        0.075,
        0.95,
        0.3,
    );
    for k in 1..8 {
        let t = k as f32 / 4.0 - 1.0;
        line(
            &[(t * 0.12, 2.95), (t * 0.55, 2.4), (t * 1.35, 1.9)],
            0.028,
            0.6,
            0.7,
        );
    }
    ink.blot(at + vec2(0.0, 3.28), vec2(0.09, 0.15), 1.0, 0.0, BLACK);
    ink.cloud(at + vec2(0.1, 2.25), vec2(1.5, 0.6), 0.45, 4.0, THIN);
}

// ---- Those who move

/// Where a bird is, and whether it still flies.
pub fn flight(bird: &Thing, time: f32) -> (Vec2, bool) {
    let [fx, fy, since, lasts] = bird.more;
    let t = ((time - since * 0.1) / (lasts * 0.1)).clamp(0.0, 1.0);
    let s = 1.0 - (1.0 - t) * (1.0 - t);
    let arc = vec2(0.0, 1.2 * (1.0 - t) * t * 4.0);
    (vec2(fx, fy).lerp(bird.at, s) + arc, t < 0.97)
}

fn bird(ink: &mut Ink, bird: &Thing, time: f32) {
    let (at, flying) = flight(bird, time);
    let carries = bird.flag;
    let facing = if bird.at.x < bird.more[0] { -1.0 } else { 1.0 };
    let beat = (time * 7.0 + bird.born * 3.0).sin();
    let place = ink.place;
    let mut draw = |scale: f32, work: &dyn Fn(&mut Ink)| {
        ink.place = (at, scale);
        work(ink);
    };
    match (bird.n, carries) {
        // In the bridge they are all as large as they need to be.
        (_, true) => {
            let slow = (time * 2.2 + bird.at.x).sin() * 0.25;
            let beat = if flying { beat } else { slow };
            draw(if flying { 0.9 } else { 1.22 }, &|i| {
                crane_flying(i, 1.0, beat, bird.n)
            });
        }
        (1, _) if flying => draw(0.85, &|i| crane_flying(i, facing, beat, 1)),
        (1, _) => draw(1.0, &|i| crane_standing(i, facing, time + bird.born)),
        (2, _) => draw(0.5, &|i| {
            small_bird(i, facing, flying.then_some(beat), 0.75)
        }),
        (3, _) => draw(0.4, &|i| small_bird(i, facing, flying.then_some(beat), 1.3)),
        _ => {
            let drift = vec2(
                (time * 0.35 + bird.born).sin() * 0.7,
                (time * 0.8 + bird.born).sin() * 0.12,
            );
            draw(0.42, &|i| {
                i.place.0 += drift;
                crane_flying(i, 1.0, (time * 4.0 + bird.born).sin(), 4);
            });
        }
    }
    ink.place = place;
}

fn dabs<const N: usize>(points: [(f32, f32, f32, f32); N], facing: f32) -> [Dab; N] {
    points.map(|(x, y, w, tone)| Dab(vec2(x * facing, y), w, tone))
}

/// Side on, with wings spread to both sides, about 3 across.
fn crane_flying(ink: &mut Ink, facing: f32, beat: f32, kind: i32) {
    let dark = if kind == 1 { 0.0 } else { 0.45 };
    let up = beat * 0.55;
    for (side, back) in [(1.0, 0.0), (-1.0, 0.1)] {
        let wing = |w: f32, tone: f32, from: f32| {
            dabs(
                [
                    (0.05 * side, 0.02 + from, w * 0.8, tone),
                    (0.5 * side, 0.17 + up * 0.35 + back + from, w * 1.1, tone),
                    (1.05 * side, 0.15 + up * 0.75 + back + from, w * 0.85, tone),
                    (1.7 * side, 0.22 + up * 1.1 + back + from, w * 0.2, tone),
                ],
                1.0,
            )
        };
        ink.stroke(&wing(0.21, 1.0, -0.05), 0.0, 1.0, PAPER);
        ink.stroke(&wing(0.18, 0.12 + dark, -0.05), 0.3, side + 2.0, THIN);
        ink.stroke(&wing(0.035, 0.9, 0.13), 0.35, side + 4.0, BLACK);
        // The long feathers.
        for k in 0..6 {
            let t = 0.3 + k as f32 * 0.14;
            let root = vec2(
                side * (0.1 + 1.45 * t),
                0.10 + (0.06 + up) * t + back - 0.03,
            );
            let to = root + vec2(side * (0.06 + 0.42 * t * t), -0.36 + 0.24 * t);
            ink.blade(
                root,
                to,
                0.06 * side,
                0.04,
                if t > 0.55 { 0.92 } else { 0.35 + dark },
            );
        }
    }
    let body = |w: f32, tone: f32| {
        dabs(
            [
                (-0.42, -0.02, w * 0.4, tone),
                (0.0, 0.0, w, tone),
                (0.38, 0.06, w * 0.5, tone),
            ],
            facing,
        )
    };
    ink.stroke(&body(0.15, 1.0), 0.0, 0.0, PAPER);
    ink.stroke(&body(0.12, 0.25 + dark), 0.3, 1.0, THIN);
    ink.stroke(
        &dabs(
            [
                (0.34, 0.06, 0.05, 0.85),
                (0.66, 0.13, 0.032, 0.9),
                (0.86, 0.12, 0.045, 1.0),
                (1.1, 0.08, 0.008, 1.0),
            ],
            facing,
        ),
        0.0,
        2.0,
        BLACK,
    );
    if kind == 1 {
        ink.stroke(
            &dabs([(-0.4, -0.02, 0.02, 0.8), (-1.0, -0.1, 0.012, 0.7)], facing),
            0.0,
            0.0,
            BLACK,
        );
    }
}

fn crane_standing(ink: &mut Ink, facing: f32, time: f32) {
    let look = (time * 0.5).sin().max(0.0) * 0.16;
    for (x, bend) in [(-0.04, 0.05), (0.1, -0.02)] {
        ink.stroke(
            &dabs(
                [
                    (x, 0.62, 0.018, 0.85),
                    (x + bend, 0.32, 0.022, 0.85),
                    (x + 0.02, 0.0, 0.014, 0.85),
                    (x + 0.12, -0.02, 0.01, 0.8),
                ],
                facing,
            ),
            0.0,
            0.0,
            BLACK,
        );
    }
    let body = |w: f32, tone: f32| {
        dabs(
            [
                (-0.46, 0.66, w * 0.35, tone),
                (-0.1, 0.78, w, tone),
                (0.26, 0.9, w * 0.6, tone),
            ],
            facing,
        )
    };
    ink.stroke(&body(0.2, 1.0), 0.0, 0.0, PAPER);
    ink.stroke(&body(0.17, 0.16), 0.2, 1.0, THIN);
    ink.stroke(
        &dabs(
            [
                (0.28, 0.98, 0.02, 0.8),
                (-0.08, 0.96, 0.032, 0.7),
                (-0.42, 0.76, 0.02, 0.6),
            ],
            facing,
        ),
        0.4,
        2.0,
        BLACK,
    );
    for k in 0..4 {
        let from = vec2(-0.3 * facing, 0.74 - k as f32 * 0.03);
        let to = from + vec2((-0.36 + 0.05 * k as f32) * facing, -0.2 - 0.05 * k as f32);
        ink.blade(from, to, 0.12 * facing, 0.045, 0.95);
    }
    ink.stroke(
        &dabs(
            [
                (0.26, 0.92, 0.075, 0.55),
                (0.42 + look * 0.4, 1.1, 0.045, 0.9),
                (0.34 + look, 1.34 - look, 0.036, 0.95),
                (0.46 + look, 1.5 - look, 0.048, 1.0),
                (0.78 + look, 1.42 - look * 1.8, 0.008, 1.0),
            ],
            facing,
        ),
        0.0,
        3.0,
        BLACK,
    );
}

fn small_bird(ink: &mut Ink, facing: f32, beat: Option<f32>, tail: f32) {
    ink.stroke(
        &dabs(
            [
                (-0.3, 0.12, 0.08, 0.95),
                (0.05, 0.3, 0.2, 0.95),
                (0.32, 0.5, 0.13, 1.0),
                (0.4, 0.52, 0.09, 1.0),
            ],
            facing,
        ),
        0.15,
        1.0,
        BLACK,
    );
    ink.blade(
        vec2(0.45 * facing, 0.54),
        vec2(0.72 * facing, 0.48),
        0.0,
        0.04,
        1.0,
    );
    for k in [-0.08, 0.06] {
        ink.blade(
            vec2(-0.2 * facing, 0.15),
            vec2((-0.5 - 0.55 * tail) * facing, 0.0 + k * 2.0),
            0.05,
            0.06,
            0.95,
        );
    }
    ink.patch(
        vec2(0.08 * facing, 0.2),
        vec2(0.13, 0.07),
        &[(0.0, 0.9), (1.0, 0.0)],
        0.1,
        1.0,
        PAPER,
    );
    match beat {
        Some(beat) => {
            for side in [-1.0, 0.7] {
                let tip = vec2(side * 0.75, 0.45 + beat * 0.7);
                ink.blade(vec2(0.0, 0.32), tip, 0.2 * side, 0.15, 0.9);
            }
        }
        None => {
            ink.blade(vec2(0.0, 0.12), vec2(0.02, -0.06), 0.0, 0.03, 0.9);
        }
    }
}

pub struct Pose {
    pub at: Vec2,
    pub facing: f32,
    /// How far through a stride, and how much of one.
    pub stride: f32,
    pub pace: f32,
    pub sits: f32,
}

/// A straw hat, a robe, a staff.
pub fn traveller(ink: &mut Ink, pose: &Pose) {
    let place = ink.place;
    let bob = (pose.stride * 2.0).cos().abs() * 0.05 * pose.pace;
    ink.place = (pose.at + Vec2::Y * (bob - 0.3 * pose.sits), 1.22);
    let f = pose.facing;
    let swing = pose.stride.sin() * 0.24 * pose.pace;
    let legs = 1.0 - pose.sits;
    if legs > 0.3 {
        for s in [swing, -swing] {
            let lift = (-s * 0.35).max(0.0);
            ink.stroke(
                &dabs(
                    [
                        (0.0, 0.42, 0.06, 0.9),
                        (s * 0.6, 0.2, 0.045, 0.9),
                        (s, 0.02 + lift, 0.035, 0.95),
                        (s + 0.12, 0.0 + lift, 0.02, 0.95),
                    ],
                    f,
                ),
                0.1,
                0.0,
                BLACK,
            );
        }
    }
    let robe = |w: f32, tone: f32| {
        dabs(
            [
                (0.05, 1.02, w * 0.5, tone),
                (0.0, 0.78, w * 0.8, tone),
                (-0.03 - swing.abs() * 0.1, 0.5, w * 1.05, tone * 0.9),
                (-0.07 - 0.12 * pose.pace, 0.24, w * 1.3, tone * 0.8),
            ],
            f,
        )
    };
    ink.stroke(&robe(0.24, 1.0), 0.0, 0.0, PAPER);
    ink.stroke(&robe(0.21, 0.8), 0.42, 2.0, BLACK);
    // The pack, and an arm that holds the staff.
    ink.blot(vec2(-0.24 * f, 0.86), vec2(0.13, 0.17), 0.85, 3.0, BLACK);
    let hand = vec2((0.33 + swing * 0.3) * f, 0.74);
    ink.stroke(
        &[Dab(vec2(0.06 * f, 0.92), 0.06, 0.85), Dab(hand, 0.035, 0.9)],
        0.0,
        1.0,
        BLACK,
    );
    let foot = vec2((0.42 + swing * 0.7) * f, 0.0);
    ink.blade(foot, hand + (hand - foot) * 0.75, 0.0, 0.028, 0.95);
    ink.blot(vec2(0.08 * f, 1.12), vec2(0.1, 0.11), 0.35, 1.0, BLACK);
    let hat = dabs(
        [
            (-0.4, 1.12, 0.02, 0.95),
            (-0.14, 1.28, 0.04, 0.9),
            (0.07, 1.42, 0.035, 0.95),
            (0.26, 1.28, 0.04, 0.9),
            (0.52, 1.12, 0.02, 0.95),
        ],
        f,
    );
    ink.patch(
        vec2(0.07 * f, 1.2),
        vec2(0.4, 0.13),
        &[(0.0, 1.0), (0.8, 1.0), (1.0, 0.0)],
        0.0,
        0.0,
        PAPER,
    );
    ink.stroke(&hat, 0.2, 5.0, BLACK);
    ink.blade(
        vec2(-0.42 * f, 1.12),
        vec2(0.54 * f, 1.12),
        -0.05 * f,
        0.035,
        0.85,
    );
    ink.cloud(vec2(0.12 * f, 1.2), vec2(0.28, 0.1), 0.4, 1.0, THIN);
    ink.place = place;
}

/// The brush in the player's hand. Its tip is as full as the ink that is left.
pub fn brush(ink: &mut Ink, at: Vec2, full: f32, down: f32) {
    let place = ink.place;
    ink.place = (at + vec2(0.0, 0.16 * (1.0 - down)), 1.0);
    let way = vec2(-0.42, 1.0).normalize();
    let fat = 1.0 + 0.25 * down;
    let hairs = |w: f32, tone: f32, to: f32| {
        [
            Dab(way * 0.0, 0.012, tone),
            Dab(way * 0.18, w * 0.62 * fat, tone),
            Dab(way * 0.42, w * fat, tone),
            Dab(way * to, w * 0.85, tone),
        ]
    };
    ink.stroke(&hairs(0.15, 1.0, 0.72), 0.0, 0.0, PAPER);
    ink.stroke(&hairs(0.14, 0.22, 0.72), 0.5, 3.0, BLACK);
    if full > 0.02 {
        let to = 0.2 + 0.5 * full;
        let wet = [
            Dab(Vec2::ZERO, 0.012, 1.0),
            Dab(way * to * 0.35, 0.09 * fat, 1.0),
            Dab(way * to * 0.7, 0.135 * fat, 0.95),
            Dab(way * to, 0.12, 0.55),
        ];
        ink.stroke(&wet, 0.15, 1.0, BLACK);
    }
    let handle = |w: f32, tone: f32| {
        [
            Dab(way * 0.74, w, tone),
            Dab(way * 1.6, w * 0.92, tone),
            Dab(way * 3.1, w * 0.8, tone),
        ]
    };
    ink.stroke(&handle(0.115, 1.0), 0.0, 0.0, PAPER);
    ink.stroke(&handle(0.10, 0.5), 0.25, 6.0, THIN);
    let side = way.perp();
    for off in [-0.095, 0.095] {
        ink.stroke(
            &[
                Dab(way * 0.74 + side * off, 0.016, 0.9),
                Dab(way * 3.1 + side * off * 0.8, 0.012, 0.8),
            ],
            0.2,
            off,
            BLACK,
        );
    }
    for along in [0.76, 1.5, 2.3] {
        ink.stroke(
            &[
                Dab(way * along - side * 0.12, 0.018, 0.9),
                Dab(way * along + side * 0.12, 0.018, 0.9),
            ],
            0.0,
            1.0,
            BLACK,
        );
    }
    ink.place = place;
}

/// The one thing in red. It says shan shui, mountain and water, which is what a
/// landscape is called: the two characters are cut out of the ground of the seal,
/// one above the other.
pub fn seal(ink: &mut Ink, at: Vec2, size: f32, amount: f32) {
    let place = ink.place;
    ink.place = (at, size);
    let middle: Vec<Dab> = (0..=12)
        .map(|i| {
            let y = 1.5 - 3.0 * i as f32 / 12.0;
            Dab(
                vec2(0.0, y),
                1.02 + 0.04 * noise(vec2(y * 3.0, 1.0)),
                0.93 * amount,
            )
        })
        .collect();
    ink.stroke(&middle, 0.12, 8.0, RED);
    let mut cut = |points: &[(f32, f32)], w: f32| {
        let last = points.len() - 1;
        let dabs = points.iter().enumerate().map(|(i, &(x, y))| {
            let thin = if i == last { 0.75 } else { 1.0 };
            Dab(vec2(x, y), w * thin, amount)
        });
        // Straight strokes, as a knife makes them.
        let dabs: Vec<Dab> = dabs.collect();
        for pair in dabs.windows(2) {
            ink.fine(pair, 0.5, PAPER);
        }
    };
    // Mountain.
    cut(&[(0.0, 1.3), (0.0, 0.32)], 0.085);
    cut(&[(-0.62, 0.92), (-0.62, 0.32)], 0.085);
    cut(&[(0.62, 0.92), (0.62, 0.26)], 0.085);
    cut(&[(-0.68, 0.32), (0.68, 0.32)], 0.085);
    // Water.
    cut(&[(0.0, -0.15), (0.0, -1.28), (-0.2, -1.14)], 0.085);
    cut(&[(-0.68, -0.5), (-0.22, -0.5), (-0.7, -1.12)], 0.08);
    cut(&[(0.6, -0.34), (0.14, -0.66)], 0.08);
    cut(&[(0.12, -0.62), (0.72, -1.16)], 0.085);
    ink.place = place;
}

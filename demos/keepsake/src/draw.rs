//! Drawing worlds inside worlds. Nothing here is a picture of a picture: what is in
//! a globe is drawn again, smaller, from the same graph as the world around you.

use std::{
    collections::{BTreeMap, HashMap},
    f32::consts::TAU,
};

use glam::{Mat4, Quat, Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use winter::graph::{GraphId, NodeId};

use crate::{
    shapes::{
        BLUE, Brush, GREEN, Ink, ORANGE, PAPER, PINK, PLUM, Shapes, TEAL, YELLOW, between, even,
        printed, put, word,
    },
    world::{
        BED, CANAL, EXIT, GATE_WIDE, GATES, HEDGES, K, Kind, LAND, LEVER, PLATES, TABLE, TRAY,
        Thing, World, grown,
    },
};

/// How far the ground of a globe is above what the globe stands on, inside it.
const STAND: f32 = 2.6;
/// The glass, inside it.
pub const GLASS: (Vec3, f32) = (vec3(0.0, 5.0, 0.0), 14.9);

/// Takes what is in a globe that stands somewhere to where it looks to be.
pub fn into_globe(at: Vec3) -> Mat4 {
    even(at, 1.0 / K) * Mat4::from_translation(Vec3::Y * STAND)
}

/// Where a thing is shown, on its way to where it is.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub at: [Vec3; 2],
    pub level: f32,
    pub yaw: f32,
    pub fall: f32,
    /// For how long it has been held.
    pub hold: f32,
}

/// You, wherever you are drawn.
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub place: GraphId,
    pub at: Vec3,
    pub yaw: f32,
    pub size: f32,
    pub run: i32,
    pub step: f32,
    /// Where your right hand is, if it is somewhere else.
    pub hand: Option<Vec3>,
    pub carries: bool,
}

/// What moves in a world without being in its graph.
#[derive(Clone, Copy, Debug, Default)]
pub struct Moving {
    pub gates: [f32; 2],
    pub plates: [f32; 3],
}

struct Piece {
    mesh: Which,
    to: Mat4,
    ink: Ink,
    group: u32,
}

#[derive(Clone, Copy)]
enum Which {
    Block,
    Rod,
    Disc,
    Ball,
    Cone,
    Lump,
}

pub struct Printer {
    pub shapes: Shapes,
    fixed: Vec<Piece>,
}

pub struct Now<'a> {
    pub world: &'a World,
    pub poses: &'a HashMap<(GraphId, NodeId), Pose>,
    pub moving: &'a BTreeMap<GraphId, Moving>,
    pub figure: Option<Figure>,
    /// Whether you see only your own arm, as you look over your own shoulder.
    pub leaning: bool,
    /// Something a hand could close on.
    pub mark: Option<(GraphId, Vec3, f32)>,
    pub lever: f32,
    pub blend: f32,
    pub time: f32,
}

fn chance(n: f32) -> f32 {
    ((n * 12.9898).sin() * 43758.547).rem_euclid(1.0)
}

/// Whether something tall stands between you and whoever looks at you.
fn hides(eye: Vec3, you: Option<Figure>, at: Vec3, thing: &Thing) -> bool {
    let Some(you) = you.filter(|_| !thing.held) else {
        return false;
    };
    let line = you.at + Vec3::Y - eye;
    let part = (at + Vec3::Y * thing.height() * 0.5 - eye).dot(line) / line.length_squared();
    let near = eye + line * part.clamp(-0.2, 1.0);
    let gap = (near - at).with_y(0.0).length();
    part < 0.85 && gap < thing.radius() + 0.9 && near.y < at.y + thing.height() + 0.6
}

fn turned(at: Vec3, yaw: f32) -> Mat4 {
    Mat4::from_translation(at) * Mat4::from_rotation_y(yaw)
}

impl Printer {
    pub fn new(shapes: Shapes) -> Self {
        Self {
            shapes,
            fixed: fixed(),
        }
    }

    /// One world and all that is in its globes, `deep` globes down.
    pub fn world(
        &self,
        b: &mut Brush,
        now: &Now,
        id: GraphId,
        m: Mat4,
        deep: u32,
        skip: Option<i32>,
    ) {
        // The one you are in.
        let top = m == Mat4::IDENTITY;
        let place = &now.world.places[&id];
        let s = &self.shapes;
        let size = m.x_axis.length();
        if !b.is_seen(m.transform_point3(Vec3::ZERO), LAND * size, 2.0) {
            return;
        }
        let run = place.run;
        let ink = |ink| printed(ink, run);
        let mut group = u32::MAX;
        for piece in &self.fixed {
            if piece.group != group {
                b.next();
                group = piece.group;
            }
            let mesh = match piece.mesh {
                Which::Block => s.block,
                Which::Rod => s.rod,
                Which::Disc => s.disc,
                Which::Ball => s.ball,
                Which::Cone => s.cone,
                Which::Lump => s.lump,
            };
            if group == 0 {
                b.plain(mesh, m * piece.to, ink(piece.ink));
            } else {
                b.draw(mesh, m * piece.to, ink(piece.ink));
            }
        }
        let moving = now.moving.get(&id).copied().unwrap_or_default();

        // Light on the water.
        for k in 0..26 {
            let n = k as f32;
            let x = (chance(n) * 28.0 + now.time * (0.35 + chance(n + 50.0) * 0.3))
                .rem_euclid(28.0)
                - 14.0;
            let z = (chance(n + 9.0) - 0.5) * 2.5;
            let long = (0.35 + chance(n + 3.0) * 0.7) * ((x + 14.0).min(14.0 - x)).clamp(0.0, 1.0);
            if vec2(x, z).length() < LAND - 1.0 {
                b.plain(
                    s.block,
                    m * put(vec3(x, 0.045, z), vec3(long, 0.015, 0.07)),
                    PAPER,
                );
            }
        }
        for (i, (at, reach, level, _)) in PLATES.into_iter().enumerate() {
            b.next();
            let low = Vec3::Y * (0.04 - 0.14 * moving.plates[i]);
            let at = at.extend(0.0).xzy();
            b.draw(
                s.rod,
                m * put(at + low, vec3(reach, 0.16, reach)),
                ink(if moving.plates[i] > 0.5 {
                    ORANGE
                } else {
                    YELLOW
                }),
            );
            b.next();
            let feet = grown(level) * 0.9;
            for side in [-0.17, 0.17] {
                let sole = at + low + vec3(side * feet, 0.155, 0.02 * feet);
                b.draw(
                    s.rod,
                    m * put(sole, vec3(0.105, 0.02 / feet, 0.17) * feet),
                    BLUE,
                );
                let heel = sole + Vec3::Z * 0.2 * feet;
                b.draw(
                    s.rod,
                    m * put(heel, vec3(0.08, 0.02 / feet, 0.07) * feet),
                    BLUE,
                );
            }
        }
        for (at, open) in GATES.into_iter().zip(moving.gates) {
            for k in 0..6 {
                b.next();
                let z = (k as f32 / 5.0 - 0.5) * (GATE_WIDE - 0.35);
                let up = 1.75 * (1.0 - open) - 0.1;
                let colour = if k % 2 == 0 { PINK } else { YELLOW };
                if up > 0.0 {
                    b.draw(
                        s.rod,
                        m * put(vec3(at.x, 0.0, at.y + z), vec3(0.13, up, 0.13)),
                        ink(colour),
                    );
                    b.draw(
                        s.ball,
                        m * even(vec3(at.x, up, at.y + z), 0.17),
                        ink(colour),
                    );
                }
            }
        }
        // The lever, and the drum it turns.
        b.next();
        let foot = LEVER.extend(0.0).xzy();
        let tip = foot + Quat::from_rotation_x(0.6 - now.lever * 1.2) * vec3(0.0, 1.25, 0.0);
        b.draw(s.rod, m * between(foot, tip, 0.07), BLUE);
        b.draw(s.ball, m * even(tip, 0.19), ink(PINK));
        b.next();
        let drum = vec3(-9.2, 1.75, -7.2);
        let across = Quat::from_rotation_x(-now.lever * TAU) * Quat::from_rotation_z(TAU / 4.0);
        b.draw(
            s.rod,
            m * Mat4::from_scale_rotation_translation(
                vec3(0.8, 2.9, 0.8),
                across,
                drum + Vec3::X * 1.45,
            ),
            ink(PINK),
        );
        b.next();
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU - now.lever * TAU;
            let at = drum + vec3(0.0, a.cos(), a.sin()) * 0.78;
            b.draw(
                s.block,
                m * Mat4::from_scale_rotation_translation(
                    vec3(2.6, 0.08, 0.14),
                    Quat::from_rotation_x(a),
                    at,
                ),
                ink(ORANGE),
            );
        }

        // Snow, which has no ink and so hides what it passes.
        for k in 0..90 {
            let n = k as f32;
            let r = chance(n).sqrt() * 13.5;
            let a = chance(n + 70.0) * TAU + (now.time * 0.13 + n).sin() * 0.3;
            let y = 14.0
                - (chance(n + 140.0) * 14.0 + now.time * (0.55 + chance(n + 7.0) * 0.4))
                    .rem_euclid(14.0);
            let at = vec3(a.cos() * r, y, a.sin() * r);
            b.plain(s.ball, m * even(at, 0.045 + chance(n + 31.0) * 0.05), PAPER);
        }
        if let Some((_, at, r)) = now.mark.filter(|mark| mark.0 == id) {
            let beat = 1.0 + (now.time * 6.0).sin() * 0.05;
            let n = 14;
            for k in 0..n {
                let a = (k as f32 / n as f32) * TAU + now.time * 0.7;
                let at = at + vec3(a.cos(), 0.0, a.sin()) * r * beat + Vec3::Y * 0.06;
                b.plain(
                    s.ball,
                    m * put(at, vec3(1.0, 0.4, 1.0) * r * 0.10),
                    ink(PINK),
                );
            }
        }

        for thing in &place.things {
            let Some(pose) = now.poses.get(&(id, thing.body.node)) else {
                continue;
            };
            b.next();
            let at = pose.at[0].lerp(pose.at[1], now.blend);
            if thing.kind == Kind::Globe {
                let foot = m * Mat4::from_translation(at);
                self.globe(b, now, foot, thing.glass, deep, skip);
            } else if top && hides(b.eye, now.figure, at, thing) {
                // Left out, so that you can be seen.
            } else {
                let to =
                    m * turned(at, pose.yaw) * Mat4::from_scale(Vec3::splat(K.powf(pose.level)));
                self.thing(b, to, thing, now.time);
            }
        }
        if let Some(figure) = now.figure.filter(|f| f.place == id) {
            self.figure(b, m, &figure, top && now.leaning);
        }
    }

    /// A globe and the world in it.
    pub fn globe(
        &self,
        b: &mut Brush,
        now: &Now,
        m: Mat4,
        glass: i32,
        deep: u32,
        skip: Option<i32>,
    ) {
        let inner = m * into_globe(Vec3::ZERO);
        let id = now.world.inside(glass);
        let run = now.world.places[&id].run;
        let s = &self.shapes;
        b.next();
        b.draw(s.base, inner, printed(PLUM, run));
        b.next();
        b.draw(
            s.disc,
            inner * put(Vec3::Y * -0.42, vec3(14.75, 0.40, 14.75)),
            printed(YELLOW, run),
        );
        let size = inner.x_axis.length();
        let (middle, r) = (inner.transform_point3(GLASS.0), GLASS.1 * size);
        let to_eye = b.eye - middle;
        let far = to_eye.length();
        if far > r * 1.02 {
            let way = to_eye / far;
            let part = r / far;
            let wide = r * (1.0 - part * part).sqrt();
            let side = Vec3::Y.cross(way).normalize_or(Vec3::X);
            let turn = Quat::from_mat3(&glam::Mat3::from_cols(side, way.cross(side), way));
            let rim = Mat4::from_scale_rotation_translation(
                Vec3::splat(wide),
                turn,
                middle + way * r * part,
            );
            b.plain(s.rim, rim, BLUE);
            let shine = Mat4::from_scale_rotation_translation(
                Vec3::splat(r),
                Quat::from_rotation_y(way.x.atan2(way.z)),
                middle,
            );
            // Close by it would only be in the way.
            if far > r * 2.4 {
                b.plain(s.shine, shine, PAPER);
            }
        }
        if deep > 0 && skip != Some(glass) {
            self.world(b, now, id, inner, deep - 1, None);
        }
    }

    fn thing(&self, b: &mut Brush, m: Mat4, thing: &Thing, time: f32) {
        let s = &self.shapes;
        let ink = |i| printed(i, thing.body.run);
        let kind = chance(thing.body.yaw * 3.7 + 0.3);
        match thing.kind {
            Kind::Tree if kind < 0.6 => {
                b.draw(s.rod, m * put(Vec3::ZERO, vec3(0.2, 0.8, 0.2)), ink(ORANGE));
                b.next();
                for (y, r, h) in [(0.55, 1.05, 1.25), (1.25, 0.82, 1.15), (1.95, 0.58, 1.1)] {
                    b.draw(s.cone, m * put(Vec3::Y * y, vec3(r, h, r)), ink(GREEN));
                    b.next();
                }
                b.draw(
                    s.cone,
                    m * put(Vec3::Y * 2.66, vec3(0.27, 0.45, 0.27)),
                    PAPER,
                );
            }
            Kind::Tree => {
                b.draw(s.rod, m * put(Vec3::ZERO, vec3(0.16, 1.7, 0.16)), BLUE);
                b.next();
                b.draw(
                    s.ball,
                    m * put(Vec3::Y * 2.15, vec3(0.95, 1.0, 0.95)),
                    ink(if kind < 0.85 { PINK } else { ORANGE }),
                );
                b.next();
                b.draw(
                    s.ball,
                    m * put(vec3(0.05, 2.72, 0.05), vec3(0.62, 0.5, 0.62)),
                    PAPER,
                );
            }
            Kind::Rock => {
                b.draw(
                    s.lump,
                    m * put(Vec3::Y * -0.1, vec3(1.45, 1.75, 1.35)),
                    ink([1, 2, 0, 1]),
                );
                b.next();
                b.draw(
                    s.lump,
                    m * put(Vec3::Y * 0.95, vec3(0.95, 0.85, 0.9)),
                    PAPER,
                );
            }
            Kind::House => {
                b.draw(
                    s.block,
                    m * put(Vec3::ZERO, vec3(3.0, 1.75, 2.4)),
                    ink(PINK),
                );
                b.next();
                b.draw(
                    s.roof,
                    m * put(Vec3::Y * 1.65, vec3(3.0, 1.2, 2.4)),
                    ink(PINK),
                );
                b.next();
                for side in [-1.0, 1.0] {
                    let slope = Quat::from_rotation_z(-side * 0.675);
                    let at = vec3(side * 0.86, 2.42, 0.0);
                    b.draw(
                        s.block,
                        m * Mat4::from_scale_rotation_translation(
                            vec3(2.25, 0.22, 2.9),
                            slope,
                            at - Vec3::Y * 0.1,
                        ),
                        ink([0, 3, 0, 1]),
                    );
                    b.next();
                    b.draw(
                        s.block,
                        m * Mat4::from_scale_rotation_translation(
                            vec3(1.5, 0.2, 2.75),
                            slope,
                            at + vec3(-side * 0.25, 0.27, 0.0),
                        ),
                        PAPER,
                    );
                    b.next();
                    b.draw(
                        s.block,
                        m * put(vec3(side * 0.95, 0.65, 1.2), vec3(0.62, 0.62, 0.12)),
                        ink(YELLOW),
                    );
                    b.next();
                }
                b.draw(
                    s.block,
                    m * put(vec3(0.0, 0.0, 1.2), vec3(0.7, 1.2, 0.14)),
                    ink([0, 2, 0, 3]),
                );
                b.next();
                b.draw(
                    s.block,
                    m * put(vec3(0.85, 2.1, -0.4), vec3(0.45, 1.2, 0.45)),
                    ink(ORANGE),
                );
                b.next();
                for k in 0..3 {
                    let up = (time * 0.4 + k as f32 / 3.0).fract();
                    b.plain(
                        s.ball,
                        m * even(
                            vec3(0.85 + up * 0.5, 3.4 + up * 1.7, -0.4),
                            0.16 + up * 0.22,
                        ),
                        ink([1, 0, 0, 0]),
                    );
                }
            }
            Kind::Pencil => {
                // Along z, 0.7 long.
                let rod = |from: f32, to: f32, r: f32| {
                    between(vec3(0.0, 0.045, from), vec3(0.0, 0.045, to), r)
                };
                b.draw(s.rod, m * rod(-0.22, 0.24, 0.045), ink(YELLOW));
                b.next();
                b.draw(s.rod, m * rod(0.24, 0.29, 0.047), ink(TEAL));
                b.next();
                b.draw(s.rod, m * rod(0.29, 0.35, 0.044), ink(PINK));
                b.next();
                let tip = |r: f32, long: f32, from: f32| {
                    m * between(vec3(0.0, 0.045, from), vec3(0.0, 0.045, from - long), r)
                };
                b.draw(s.cone, tip(0.043, 0.13, -0.22), [0, 0, 1, 0]);
                b.next();
                b.draw(s.cone, tip(0.017, 0.052, -0.30), BLUE);
            }
            Kind::Sheep => {
                let hop = (time * 5.0 + thing.body.yaw).sin().max(0.0) * 0.05;
                for (x, z) in [(-0.17, -0.2), (0.17, -0.2), (-0.17, 0.2), (0.17, 0.2)] {
                    b.draw(
                        s.rod,
                        m * put(vec3(x, 0.0, z), vec3(0.06, 0.35, 0.06)),
                        BLUE,
                    );
                }
                b.next();
                b.draw(
                    s.ball,
                    m * put(Vec3::Y * (0.55 + hop), vec3(0.38, 0.34, 0.48)),
                    PAPER,
                );
                b.draw(s.ball, m * even(vec3(0.0, 0.78 + hop, 0.1), 0.24), PAPER);
                b.next();
                b.draw(
                    s.ball,
                    m * put(vec3(0.0, 0.72 + hop, -0.5), vec3(0.15, 0.17, 0.2)),
                    BLUE,
                );
                b.next();
                b.draw(
                    s.rod,
                    m * put(vec3(0.0, 0.5 + hop, -0.4), vec3(0.2, 0.09, 0.2)),
                    ink(PINK),
                );
            }
            Kind::Bush => {
                for (x, z, r) in [(0.0, 0.0, 0.5), (0.42, 0.1, 0.36), (-0.3, 0.3, 0.34)] {
                    b.draw(
                        s.ball,
                        m * put(vec3(x, 0.22, z), vec3(r, r * 1.05, r)),
                        ink(GREEN),
                    );
                }
                b.next();
                for k in 0..7 {
                    let a = k as f32 * 2.4;
                    let at = vec3(a.cos() * 0.42, 0.42 + chance(a) * 0.25, a.sin() * 0.42);
                    b.draw(s.ball, m * even(at, 0.09), ink(PINK));
                }
            }
            Kind::Twin => self.person(
                b,
                m,
                thing.body.run,
                0.0,
                [vec3(-0.42, 0.62, 0.02), vec3(0.42, 0.62, 0.02)],
                false,
            ),
            Kind::Globe => {}
        }
    }

    fn figure(&self, b: &mut Brush, m: Mat4, f: &Figure, only_arm: bool) {
        let to = turned(f.at, f.yaw) * Mat4::from_scale(Vec3::splat(f.size));
        let swing = f.step.sin() * 0.16;
        let mut hands = [vec3(-0.42, 0.62, swing), vec3(0.42, 0.62, -swing)];
        if f.carries {
            hands = [vec3(-0.3, 1.72, 0.0), vec3(0.3, 1.72, 0.0)];
        }
        if let Some(hand) = f.hand {
            hands[1] = to.inverse().transform_point3(hand);
        }
        self.person(b, m * to, f.run, f.step, hands, only_arm);
    }

    pub fn person(
        &self,
        b: &mut Brush,
        m: Mat4,
        run: i32,
        step: f32,
        hands: [Vec3; 2],
        only_arm: bool,
    ) {
        let s = &self.shapes;
        let ink = |i| printed(i, run);
        for (side, hand) in [-1.0, 1.0].into_iter().zip(hands) {
            if only_arm && side < 0.0 {
                continue;
            }
            b.next();
            let shoulder = vec3(side * 0.2, 0.93, 0.0);
            b.draw(s.rod, m * between(shoulder, hand, 0.085), ink(PINK));
            b.draw(s.ball, m * even(shoulder, 0.1), ink(PINK));
            b.next();
            b.draw(s.ball, m * even(hand, 0.125), ink(YELLOW));
            // A thumb, so that it is a mitten.
            b.draw(
                s.ball,
                m * even(hand + vec3(-side * 0.09, 0.03, -0.06), 0.055),
                ink(YELLOW),
            );
        }
        if only_arm {
            return;
        }
        for (side, turn) in [(-0.15, 0.0), (0.15, TAU / 2.0)] {
            b.next();
            let swing = (step + turn).sin() * 0.2;
            let up = (step + turn).cos().max(0.0) * 0.1 * swing.abs().min(1.0) * 5.0;
            b.draw(
                s.rod,
                m * between(vec3(side, up + 0.1, swing), vec3(side, 0.42, 0.0), 0.085),
                BLUE,
            );
            b.draw(
                s.block,
                m * put(vec3(side, up, swing - 0.05), vec3(0.19, 0.15, 0.34)),
                BLUE,
            );
        }
        b.next();
        b.draw(s.coat, m, ink(PINK));
        b.next();
        for y in [0.55, 0.75] {
            b.draw(
                s.ball,
                m * even(vec3(0.0, y, -0.40 + (y - 0.55) * 0.4), 0.04),
                ink(YELLOW),
            );
        }
        b.next();
        b.draw(
            s.rod,
            m * put(Vec3::Y * 0.99, vec3(0.25, 0.13, 0.25)),
            ink(YELLOW),
        );
        b.draw(
            s.block,
            m * put(vec3(0.17, 0.62, 0.22), vec3(0.13, 0.42, 0.08)),
            ink(YELLOW),
        );
        b.next();
        b.draw(s.ball, m * even(Vec3::Y * 1.32, 0.3), ink([1, 0, 1, 0]));
        b.next();
        for side in [-0.1, 0.1] {
            b.draw(
                s.ball,
                m * put(vec3(side, 1.33, -0.28), vec3(0.035, 0.055, 0.035)),
                BLUE,
            );
        }
        b.next();
        b.draw(
            s.rod,
            m * put(Vec3::Y * 1.41, vec3(0.33, 0.12, 0.33)),
            PAPER,
        );
        b.next();
        b.draw(
            s.cone,
            m * put(Vec3::Y * 1.5, vec3(0.31, 0.42, 0.31)),
            ink(TEAL),
        );
        b.next();
        b.draw(s.ball, m * even(Vec3::Y * 1.93, 0.1), ink(YELLOW));
    }

    /// The sheet that all of this is printed on.
    pub fn sheet(&self, b: &mut Brush, m: Mat4) {
        let s = &self.shapes;
        b.next();
        b.draw(
            s.block,
            m * put(Vec3::Y * -4.0, vec3(400.0, 3.5, 400.0)),
            [0, 3, 0, 0],
        );
        b.next();
        b.draw(
            s.block,
            m * put(vec3(0.0, -0.3, -1.0), vec3(27.0, 0.3, 21.0)),
            PAPER,
        );
        // Crop marks and the printer's colour bar.
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let at = vec3(x * 12.2, 0.0, z * 9.2 - 1.0);
            b.plain(s.block, m * put(at, vec3(1.6, 0.02, 0.05)), BLUE);
            b.plain(s.block, m * put(at, vec3(0.05, 0.02, 1.6)), BLUE);
        }
        let bar = [PINK, ORANGE, YELLOW, GREEN, TEAL, [3, 3, 0, 0], BLUE, PLUM];
        for (k, ink) in bar.into_iter().enumerate() {
            b.plain(
                s.block,
                m * put(vec3(-4.2 + k as f32 * 1.2, 0.0, 8.2), vec3(1.0, 0.02, 0.6)),
                ink,
            );
        }
        // The title, in two inks that do not quite meet.
        let step = 0.44;
        for (shift, ink, high) in [(vec2(0.0, 0.0), PINK, 0.03), (vec2(0.17, 0.14), TEAL, 0.05)] {
            for at in word("KEEPSAKE") {
                let at = vec2(at.x - 23.0, -at.y) * step + shift;
                let both = if ink == TEAL { [3, 3, 0, 0] } else { ink };
                b.plain(
                    s.block,
                    m * put(vec3(at.x, high - 0.02, at.y - 5.9), vec3(step, 0.02, step)),
                    both,
                );
            }
        }
    }
}

/// All that never moves, and is the same in every world.
fn fixed() -> Vec<Piece> {
    let mut all = Vec::new();
    let mut group = 1;
    let mut add = |mesh, to, ink, group| {
        all.push(Piece {
            mesh,
            to,
            ink,
            group,
        })
    };
    let flat = |p: Vec2, y: f32| vec3(p.x, y, p.y);
    add(
        Which::Disc,
        put(Vec3::Y * -0.35, vec3(14.2, 0.35, 14.2)),
        PAPER,
        group,
    );
    // Drifts of pink and teal shadow in the snow, one flat ink each.
    let drifts = [
        (-7.0, 8.6, 3.6, 2.2, 0),
        (6.4, 9.6, 4.2, 2.4, 0),
        (0.6, 11.4, 2.6, 1.4, 1),
        (-9.5, 3.0, 2.6, 0.7, 1),
        (8.6, 2.8, 3.2, 0.8, 0),
        (-5.4, -10.6, 4.2, 1.5, 0),
        (-9.6, -4.2, 2.6, 1.8, 1),
        (3.2, -4.2, 2.6, 1.3, 1),
        (10.2, -8.6, 2.6, 2.0, 0),
        (10.0, -2.8, 2.4, 0.8, 1),
        (2.8, -12.0, 2.6, 1.1, 0),
    ];
    for (x, z, w, d, ink) in drifts {
        let ink = [[1, 0, 0, 0], [0, 1, 0, 0]][ink];
        add(
            Which::Disc,
            put(vec3(x, 0.004, z), vec3(w, 0.008, d)),
            ink,
            0,
        );
    }
    // Stepping stones, all the way.
    let way = [
        (1.2, 9.4),
        (1.6, 7.9),
        (2.3, 6.5),
        (3.0, 5.2),
        (2.7, 3.2),
        (0.6, 2.9),
        (-3.0, -2.5),
        (-4.4, -3.8),
        (-4.6, -5.4),
        (-3.2, -6.4),
        (-1.7, -6.4),
        (0.7, -6.0),
        (1.9, -4.4),
        (3.6, -3.6),
        (5.5, -3.7),
        (8.2, -4.2),
    ];
    for (k, (x, z)) in way.into_iter().enumerate() {
        let r = 0.42 + chance(k as f32) * 0.12;
        group += 1;
        add(
            Which::Rod,
            put(vec3(x, 0.0, z), vec3(r * 1.15, 0.05, r)),
            [0, 0, 2, 0],
            group,
        );
    }
    // The canal and its kerbs.
    let long = (LAND * LAND - CANAL * CANAL).sqrt();
    group += 1;
    add(
        Which::Block,
        put(Vec3::Y * -0.05, vec3(long * 2.0, 0.08, CANAL * 2.0)),
        TEAL,
        group,
    );
    for side in [-1.0, 1.0] {
        for k in 0..23 {
            group += 1;
            let x = -13.2 + k as f32 * 1.2;
            let tall = 0.2 + chance(k as f32 + side) * 0.08;
            add(
                Which::Block,
                put(vec3(x, -0.05, side * CANAL), vec3(1.14, tall, 0.34)),
                [0, 0, 3, 0],
                group,
            );
        }
    }
    for (n, (lo, hi)) in HEDGES.into_iter().enumerate() {
        let (size, along_x) = (hi - lo, hi.x - lo.x > hi.y - lo.y);
        let length = size.max_element();
        let count = (length / 1.5).round().max(1.0);
        for k in 0..count as usize {
            let at = lo
                + size * 0.5
                + if along_x { Vec2::X } else { Vec2::Y }
                    * (((k as f32 + 0.5) / count - 0.5) * length);
            if at.length() > LAND - 0.5 {
                continue;
            }
            let tall = 0.62 + chance(k as f32 * 1.7 + n as f32) * 0.2;
            let part = length / count * 0.97;
            let foot = if along_x {
                vec3(part, tall, size.y)
            } else {
                vec3(size.x, tall, part)
            };
            group += 1;
            add(Which::Block, put(flat(at, 0.0), foot), GREEN, group);
            group += 1;
            add(
                Which::Block,
                put(
                    flat(at, tall - 0.05),
                    foot * vec3(0.94, 0.0, 0.94) + Vec3::Y * 0.2,
                ),
                PAPER,
                group,
            );
            if k % 2 == 0 {
                group += 1;
                for j in 0..4 {
                    let u = chance(k as f32 * 5.1 + j as f32) - 0.5;
                    let v = 0.18 + chance(k as f32 * 3.3 + j as f32 * 7.0) * 0.4;
                    for side in [-0.5, 0.5] {
                        let off = if along_x {
                            vec3(u * part, v, side * size.y)
                        } else {
                            vec3(side * size.x, v, u * part)
                        };
                        add(Which::Ball, even(flat(at, 0.0) + off, 0.085), PINK, group);
                    }
                }
            }
        }
    }
    // Posts beside the gates.
    for gate in GATES {
        for side in [-0.5, 0.5] {
            group += 1;
            let at = gate + Vec2::Y * side * (GATE_WIDE + 0.3);
            add(
                Which::Block,
                put(flat(at, 0.0), vec3(0.75, 2.0, 0.4)),
                PLUM,
                group,
            );
            group += 1;
            add(Which::Ball, even(flat(at, 2.2), 0.32), YELLOW, group);
        }
    }
    // The table, the press and its trays.
    group += 1;
    add(
        Which::Disc,
        put(flat(TABLE, 0.27), vec3(1.75, 0.18, 1.75)),
        ORANGE,
        group,
    );
    for k in 0..4 {
        group += 1;
        let a = (k as f32 + 0.5) / 4.0 * TAU;
        add(
            Which::Rod,
            put(
                flat(TABLE + Vec2::from_angle(a) * 1.25, 0.0),
                vec3(0.16, 0.3, 0.16),
            ),
            PLUM,
            group,
        );
    }
    for (at, ink) in [(BED, TEAL), (TRAY, YELLOW)] {
        group += 1;
        add(
            Which::Block,
            put(flat(at, -0.02), vec3(3.5, 0.2, 3.5)),
            ink,
            group,
        );
        group += 1;
        add(
            Which::Rod,
            put(flat(at, 0.16), vec3(1.55, 0.05, 1.55)),
            PAPER,
            group,
        );
    }
    let press = vec3(-9.2, 0.0, -7.2);
    for (at, size, ink) in [
        (vec3(0.0, 0.0, 0.0), vec3(4.0, 1.5, 2.6), TEAL),
        (vec3(0.0, -0.02, 0.0), vec3(4.15, 0.35, 2.75), PLUM),
        (vec3(-1.75, 1.4, 0.0), vec3(0.42, 1.3, 2.0), PLUM),
        (vec3(1.75, 1.4, 0.0), vec3(0.42, 1.3, 2.0), PLUM),
        (vec3(0.0, 0.45, 1.27), vec3(2.6, 0.5, 0.14), [0, 0, 0, 3]),
    ] {
        group += 1;
        add(Which::Block, put(press + at, size), ink, group);
    }
    for (k, ink) in [PINK, YELLOW, PAPER].into_iter().enumerate() {
        group += 1;
        add(
            Which::Ball,
            even(press + vec3(1.6, 0.75 + k as f32 * 0.28, 1.3), 0.11),
            ink,
            group,
        );
    }
    // The way out, which is up.
    for (r, y, ink) in [(2.3, 0.0, PINK), (1.8, 0.25, YELLOW), (1.2, 0.5, PAPER)] {
        group += 1;
        add(
            Which::Rod,
            put(flat(EXIT, y), vec3(r, if r < 1.5 { 0.02 } else { 0.25 }, r)),
            ink,
            group,
        );
    }
    let sign = flat(EXIT, 0.0) + vec3(0.4, 0.0, -2.5);
    group += 1;
    add(Which::Rod, put(sign, vec3(0.13, 2.4, 0.13)), PLUM, group);
    group += 1;
    add(
        Which::Block,
        put(sign + vec3(0.0, 2.2, 0.0), vec3(2.9, 1.1, 0.2)),
        BLUE,
        group,
    );
    group += 1;
    for at in word("EXIT") {
        add(
            Which::Block,
            put(
                sign + vec3((at.x - 11.0) * 0.105, 2.4 + at.y * 0.105, 0.12),
                Vec3::splat(0.105),
            ),
            YELLOW,
            group,
        );
    }
    group += 1;
    add(
        Which::Rod,
        put(sign + Vec3::Y * 3.3, vec3(0.17, 1.0, 0.17)),
        PINK,
        group,
    );
    add(
        Which::Cone,
        put(sign + Vec3::Y * 4.2, vec3(0.5, 0.8, 0.5)),
        PINK,
        group,
    );
    // Heaps of snow and a few flowers that do not mind.
    for k in 0..16 {
        let n = k as f32;
        let at =
            Vec2::from_angle(n / 16.0 * TAU + chance(n) * 0.3) * (12.6 + chance(n + 5.0) * 0.6);
        if at.y.abs() > CANAL + 1.3 {
            group += 1;
            let r = 0.7 + chance(n + 9.0) * 0.6;
            add(
                Which::Lump,
                put(flat(at, -0.15), vec3(r, r * 0.6, r)),
                PAPER,
                group,
            );
        }
    }
    for k in 0..46 {
        let n = k as f32 + 100.0;
        let at = Vec2::from_angle(chance(n) * TAU) * (2.5 + chance(n + 0.5).sqrt() * 10.0);
        let free = |(lo, hi): &(Vec2, Vec2)| (*lo - at).max(at - *hi).max_element() > 0.3;
        let near = [TABLE, BED, TRAY, EXIT]
            .iter()
            .any(|p| p.distance(at) < 2.6);
        if at.y.abs() < CANAL + 0.4
            || !HEDGES.iter().all(free)
            || near
            || at.x < -7.0 && at.y < -5.0
        {
            continue;
        }
        group += 1;
        let tall = 0.18 + chance(n + 2.0) * 0.16;
        add(
            Which::Rod,
            put(flat(at, 0.0), vec3(0.025, tall, 0.025)),
            GREEN,
            group,
        );
        add(
            Which::Ball,
            even(flat(at, tall), 0.09),
            [PINK, ORANGE, TEAL][k % 3],
            group,
        );
    }
    all
}

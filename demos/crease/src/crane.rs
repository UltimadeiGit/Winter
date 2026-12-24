//! The whole world folded into a crane, by the classic creases.
//!
//! All of it is worked out for one eighth of the paper and mirrored. Lengths are
//! in half diagonals. `a` runs from tail to neck, `b` from wing to wing, and z is
//! up. The first two folds are exact: no triangle is stretched on the way.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Vec2, Vec3, vec2, vec3};
use winter::render::{Mesh, Motion, Vertex};

use crate::{pages::SIZE, sheet::Sheet};

/// Half the diagonal of all four pages together.
pub const SCALE: f32 = SIZE as f32 * std::f32::consts::SQRT_2;
/// Where the circle inside an eighth of the square touches its sides: 1 - √½.
const R: f32 = 0.292_893_2;
/// tan 22.5°
const T: f32 = 0.414_213_57;

/// The centre, the neck's tip, the wing's tip, the middle of the edge, the point
/// where creases meet, and where the wing is hinged.
const PAPER: [Vec2; 6] = [
    vec2(0.0, 0.0),
    vec2(1.0, 0.0),
    vec2(0.0, 1.0),
    vec2(0.5, 0.5),
    vec2(R, R),
    vec2(0.0, R),
];
const O: usize = 0;
const A: usize = 1;
const B: usize = 2;
const M: usize = 3;
const Q: usize = 4;
const H: usize = 5;
/// The first two are the neck and the last is the body.
const REGIONS: [[usize; 3]; 5] = [[O, A, Q], [A, M, Q], [M, B, Q], [B, H, Q], [O, Q, H]];

/// Where the neck is bent up, and the head down: a point on the middle line, and
/// the angle of the crease.
const NECK: (f32, f32) = (-0.35, -0.30);
const HEAD: (f32, f32) = (-0.80, -0.86);

/// How far each fold has come, from 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stage {
    /// How far apart the four pages still are.
    pub apart: f32,
    pub collapse: f32,
    pub petal: f32,
    pub neck: f32,
    pub wings: f32,
    /// Of the wings, up and down, in radians, and how much they bend.
    pub flap: f32,
    pub bend: f32,
}

/// The stage, with all worked out that is the same for every point.
pub struct Pose {
    stage: Stage,
    at: [Vec3; 6],
}

#[derive(Clone, Copy, Debug)]
struct Point {
    region: u8,
    /// Which of the eighths it is in.
    signs: Vec2,
    page: Vec2,
    weights: [f32; 3],
    /// How the weights change along a and b, for what is printed.
    slope: Option<[[f32; 3]; 2]>,
    /// Above the paper, for what is printed.
    lift: f32,
    color: [u8; 4],
    mark: Vec2,
}

/// Paper cut along every crease of the crane.
#[derive(Clone, Debug, Default)]
pub struct Cut {
    points: Vec<Point>,
    indices: Vec<u32>,
}

fn smooth(s: f32) -> f32 {
    let s = s.clamp(0.0, 1.0);
    s * s * (3.0 - 2.0 * s)
}

fn ramp(from: f32, to: f32, x: f32) -> f32 {
    smooth((x - from) / (to - from))
}

/// How far a point of the neck is past a crease, and the way back over it.
fn past((middle, angle): (f32, f32), p: Vec2) -> (f32, Vec2) {
    let normal = vec2(angle.sin(), -angle.cos());
    ((p - vec2(0.0, middle)).dot(normal), normal)
}

/// From the four pages, whose corner is 0, 0, to a and b.
fn to_plan(p: Vec2) -> Vec2 {
    let d = (p - SIZE as f32) / (2.0 * SIZE as f32);
    vec2(d.x + d.y, d.y - d.x)
}

fn from_plan(p: Vec2) -> Vec2 {
    vec2(p.x - p.y, p.x + p.y) * SIZE as f32 + SIZE as f32
}

/// The creases, as lines on the four pages.
pub fn plan() -> Vec<[Vec2; 2]> {
    let edges = [(O, A), (O, Q), (A, Q), (B, Q), (Q, H), (Q, M)];
    let mut lines = Vec::new();
    for signs in [
        vec2(1.0, 1.0),
        vec2(-1.0, 1.0),
        vec2(1.0, -1.0),
        vec2(-1.0, -1.0),
    ] {
        for (from, to) in edges {
            lines.push([from, to].map(|k| from_plan(PAPER[k] * signs)));
        }
    }
    lines
}

/// Weights of a point of the paper on the corners of a region.
fn weights(region: usize, p: Vec2) -> [f32; 3] {
    let [a, b, c] = REGIONS[region].map(|k| PAPER[k]);
    let whole = (b - a).perp_dot(c - a);
    let v = (p - a).perp_dot(c - a) / whole;
    let w = (b - a).perp_dot(p - a) / whole;
    [1.0 - v - w, v, w]
}

fn region(p: Vec2) -> usize {
    let p = p.abs();
    match p.y < p.x {
        true if p.y < (1.0 - p.x) * T => 0,
        true => 1,
        false if p.x > (1.0 - p.y) * T => 2,
        false if p.y > R => 3,
        false => 4,
    }
}

impl Pose {
    pub fn new(stage: Stage) -> Self {
        let tilt = stage.collapse.clamp(0.0, 1.0) * FRAC_PI_2;
        let (sin, cos) = tilt.sin_cos();
        // The neck's quarter is folded in half, and follows from the wing's.
        let neck = 2.0 * sin.atan();
        let rigid = |p: Vec2| vec3(p.x, p.y * cos, -p.y * sin);
        let mut at = PAPER.map(rigid);
        at[A] = vec3(neck.cos(), 0.0, -neck.sin());
        if stage.petal > 0.0 {
            // The edge turns about the neck's crease, and the wing's tip about its
            // hinge. The paper between them says how the one follows the other.
            let axis = (at[Q] - at[A]).normalize();
            let arm = at[M] - at[A];
            let along = axis * axis.dot(arm);
            let turn = stage.petal.min(1.0) * PI;
            let across = arm - along;
            let side = axis.cross(across);
            let side = side * side.y.signum();
            at[M] = at[A] + along + across * turn.cos() + side * turn.sin();
            let long = 1.0 - R;
            let tip = |angle: f32| vec3(0.0, long * angle.sin(), -R - long * angle.cos());
            let (mut low, mut high) = (0.0, PI);
            for _ in 0..24 {
                let middle = (low + high) / 2.0;
                let gap = tip(middle).distance(at[M]) - std::f32::consts::FRAC_1_SQRT_2;
                // The further up the tip is, the further from the edge.
                if gap < 0.0 {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            at[B] = tip(if stage.petal >= 1.0 { PI } else { low });
        }
        Self { stage, at }
    }

    fn place(&self, point: &Point, weights: [f32; 3]) -> Vec3 {
        let stage = &self.stage;
        let corners = REGIONS[usize::from(point.region)];
        let sum = |of: &[Vec3; 6]| -> Vec3 { (0..3).map(|k| of[corners[k]] * weights[k]).sum() };
        let mut p = sum(&self.at);
        // Layers need a little room, and a body some more.
        let room = 0.012 * ramp(0.5, 1.0, stage.collapse);
        let body = 0.13 * smooth(stage.wings);
        let puff = [
            0.0,
            0.0,
            room * 1.6,
            room + body * 0.45,
            room + body * 0.8,
            room * 1.3 + body,
        ];
        let puff: f32 = (0..3).map(|k| puff[corners[k]] * weights[k]).sum();
        match point.region {
            0 | 1 if stage.neck > 0.0 => {
                let leg = vec2(p.x, p.z);
                let narrow = smooth(stage.neck * 1.6) * ramp(-0.36, -0.55, p.z);
                let mut leg = vec2(leg.x * (1.0 - 0.52 * narrow), leg.y);
                // The spine stays in the middle as the sides open and close.
                let open: f32 = if point.region == 0 {
                    weights[2] * 3.0
                } else {
                    1.0
                };
                let mut wide = 0.0;
                let mut bend = |crease, amount: f32| {
                    let (far, normal) = past(crease, leg);
                    if far > 0.0 {
                        leg -= normal * (2.0 * far * smooth(amount));
                        wide += (amount.clamp(0.0, 1.0) * PI).sin() * far * 0.6 * open.min(1.0);
                    }
                };
                if point.signs.x > 0.0 {
                    bend(HEAD, stage.neck * 2.5 - 1.5);
                }
                bend(NECK, stage.neck * 1.6 - 0.1);
                p = vec3(leg.x, p.y + wide, leg.y);
            }
            2 | 3 if stage.wings > 0.0 => {
                let far = p.z + R;
                let start = FRAC_PI_2 - (1.22 * smooth(stage.wings) + stage.flap);
                let bend = 0.55 * stage.wings + stage.bend;
                let end = start - bend * far;
                let arc = if bend.abs() < 1e-3 {
                    vec2(start.cos(), start.sin()) * far
                } else {
                    vec2(start.sin() - end.sin(), end.cos() - start.cos()) / bend
                };
                p = vec3(p.x, p.y + arc.x, arc.y - R);
            }
            _ => {}
        }
        let p = vec3(p.x, p.y + puff, p.z);
        let (a, b) = (p.x * point.signs.x, p.y * point.signs.y);
        let across = vec2(a - b, a + b) * std::f32::consts::FRAC_1_SQRT_2 * SCALE;
        let away = (point.page - 0.5) * 2.0 * stage.apart;
        vec3(across.x + away.x, p.z * SCALE, -across.y - away.y)
    }

    fn at(&self, point: &Point) -> Vec3 {
        let at = self.place(point, point.weights);
        let Some(slope) = point.slope else {
            return at;
        };
        let near = |k: usize| {
            let weights = std::array::from_fn(|i| point.weights[i] + slope[k][i] * 0.001);
            self.place(point, weights) - at
        };
        at + near(0).cross(near(1)).normalize_or_zero() * (0.014 + point.lift)
    }

    /// Where the middle of the paper is, which ends up on the crane's back.
    pub fn lowest(&self) -> f32 {
        let tips = [A, B, M, Q].map(|k| self.at[k].z);
        let folded = if self.stage.neck > 0.0 {
            let bend = smooth(self.stage.neck * 1.6 - 0.1);
            // The neck no longer reaches down.
            -1.0 + 0.56 * bend
        } else {
            0.0
        };
        let tips = tips.into_iter().fold(0.0, f32::min);
        SCALE * if self.stage.neck > 0.0 { folded } else { tips }
    }
}

impl Cut {
    /// Adds a sheet, whose page is one of the four.
    pub fn add(&mut self, sheet: &Sheet, page: Vec2) {
        let mut known = vec![u32::MAX; sheet.points.len()];
        let printed = sheet.points.first().is_some_and(|p| p.lift > 0.0);
        let front = sheet.points.first().is_none_or(|p| p.front);
        for triangle in sheet.indices.as_chunks::<3>().0 {
            let from = triangle.map(|i| sheet.points[i as usize]);
            let mark = from.map(|p| page * SIZE as f32 + p.at);
            let plan = mark.map(to_plan);
            for piece in cut(&plan) {
                let middle = piece.iter().sum::<Vec2>() / piece.len() as f32;
                let region = region(middle);
                let signs = vec2(1f32.copysign(middle.x), 1f32.copysign(middle.y));
                let first = self.points.len() as u32;
                let whole = piece.len() == 3 && piece.iter().zip(&plan).all(|(a, b)| a == b);
                let mut numbers = Vec::with_capacity(piece.len());
                for (k, &p) in piece.iter().enumerate() {
                    if whole && known[triangle[k] as usize] != u32::MAX {
                        let old = &self.points[known[triangle[k] as usize] as usize];
                        if old.region == region as u8 && old.signs == signs {
                            numbers.push(known[triangle[k] as usize]);
                            continue;
                        }
                    }
                    let part = {
                        let area = (plan[1] - plan[0]).perp_dot(plan[2] - plan[0]);
                        let v = (p - plan[0]).perp_dot(plan[2] - plan[0]) / area;
                        let w = (plan[1] - plan[0]).perp_dot(p - plan[0]) / area;
                        [1.0 - v - w, v, w]
                    };
                    let color = std::array::from_fn(|c| {
                        let mix: f32 = (0..3).map(|k| f32::from(from[k].color[c]) * part[k]).sum();
                        mix.round().clamp(0.0, 255.0) as u8
                    });
                    let slope = printed.then(|| {
                        let here = weights(region, p * signs);
                        // Out of the paper on the printed side.
                        let turn = signs.x * signs.y * if front { 1.0 } else { -1.0 };
                        [Vec2::X * turn, Vec2::Y].map(|d| {
                            let there = weights(region, p * signs + d);
                            std::array::from_fn(|i| there[i] - here[i])
                        })
                    });
                    if whole {
                        known[triangle[k] as usize] = self.points.len() as u32;
                    }
                    numbers.push(self.points.len() as u32);
                    self.points.push(Point {
                        region: region as u8,
                        signs,
                        page,
                        weights: weights(region, p * signs),
                        slope,
                        lift: from[0].lift,
                        color,
                        mark: mark[0] * part[0] + mark[1] * part[1] + mark[2] * part[2],
                    });
                }
                debug_assert!(first <= self.points.len() as u32);
                for k in 1..numbers.len() - 1 {
                    self.indices
                        .extend([numbers[0], numbers[k], numbers[k + 1]]);
                }
            }
        }
    }

    /// The mesh as it goes from one stage to another. Halfway is needed to know
    /// how fast it goes.
    pub fn mesh(&self, stage: impl Fn(f32) -> Stage, [from, to]: [f32; 2]) -> Mesh {
        const SHORT: f32 = 0.004;
        let times = [from, from + SHORT, to - SHORT, to];
        let poses = times.map(|t| Pose::new(stage(t)));
        let mut mesh = Mesh {
            indices: self.indices.clone(),
            ..Mesh::default()
        };
        for point in &self.points {
            let at = poses[0].at(point);
            // With no normal, each triangle is as flat as paper.
            mesh.vertices.push(Vertex {
                color: point.color,
                ..Vertex::new(at, Vec3::ZERO)
            });
            let mut motion = Motion {
                across: point.mark.x,
                along: point.mark.y,
                ..Motion::default()
            };
            if to > from {
                let end = poses[3].at(point);
                motion = Motion {
                    to: end.into(),
                    start: from,
                    duration: to - from,
                    leaves: ((poses[1].at(point) - at) / SHORT).into(),
                    arrives: ((end - poses[2].at(point)) / SHORT).into(),
                    ..motion
                };
            }
            mesh.motion.push(motion);
        }
        mesh
    }
}

/// Cuts a triangle along every crease, and where the neck and head will bend.
fn cut(triangle: &[Vec2; 3]) -> Vec<Vec<Vec2>> {
    let mut pieces = vec![triangle.to_vec()];
    let mut split = |side: &dyn Fn(Vec2) -> f32| {
        let old = std::mem::take(&mut pieces);
        for piece in old {
            let far: Vec<f32> = piece.iter().map(|&p| side(p)).collect();
            if far.iter().all(|&f| f > -1e-5) || far.iter().all(|&f| f < 1e-5) {
                pieces.push(piece);
                continue;
            }
            let (mut left, mut right) = (Vec::new(), Vec::new());
            for i in 0..piece.len() {
                let j = (i + 1) % piece.len();
                if far[i] >= 0.0 {
                    left.push(piece[i]);
                }
                if far[i] <= 0.0 {
                    right.push(piece[i]);
                }
                if far[i] * far[j] < 0.0 {
                    let p = piece[i] + (piece[j] - piece[i]) * (far[i] / (far[i] - far[j]));
                    left.push(p);
                    right.push(p);
                }
            }
            pieces.extend([left, right].into_iter().filter(|p| p.len() > 2));
        }
    };
    split(&|p| p.x);
    split(&|p| p.y);
    split(&|p| p.x.abs() - p.y.abs());
    split(&|p| (1.0 - p.x.abs()) * T - p.y.abs());
    split(&|p| (1.0 - p.y.abs()) * T - p.x.abs());
    split(&|p| p.y.abs() - R);
    // The neck's creases are straight once the paper is folded up to them.
    let folded = Pose::new(Stage {
        collapse: 1.0,
        petal: 1.0,
        ..Stage::default()
    });
    for crease in [NECK, HEAD] {
        split(&|p| {
            let p = p.abs();
            let region = region(p);
            if region > 1 {
                return -1.0;
            }
            let weights = weights(region, p);
            let corners = REGIONS[region];
            let at: Vec3 = (0..3).map(|k| folded.at[corners[k]] * weights[k]).sum();
            past(crease, vec2(at.x, at.z)).0
        });
    }
    pieces
}

/// A small finished crane, 1 from the middle to a wing's tip. Two meshes, with
/// wings down and up.
pub fn small(color: [u8; 4]) -> [Mesh; 2] {
    let corners = [
        vec2(0.0, 0.0),
        vec2(1.0, 0.0),
        vec2(1.0, 1.0),
        vec2(0.0, 1.0),
    ];
    let mut cut = Cut::default();
    for k in 0..4 {
        let page = [
            vec2(0.0, 0.0),
            vec2(1.0, 0.0),
            vec2(1.0, 1.0),
            vec2(0.0, 1.0),
        ][k];
        let mut sheet = Sheet::default();
        for corner in corners {
            sheet.points.push(crate::sheet::Point {
                scrap: 0,
                at: corner * SIZE as f32,
                front: true,
                lift: 0.0,
                color,
            });
        }
        sheet.indices = vec![0, 1, 2, 0, 2, 3];
        cut.add(&sheet, page);
    }
    [0.15, -0.75].map(|flap| {
        let stage = Stage {
            collapse: 1.0,
            petal: 1.0,
            neck: 1.0,
            wings: 1.0,
            flap,
            ..Stage::default()
        };
        let mut mesh = cut.mesh(|_| stage, [0.0, 0.0]);
        let low = Pose::new(stage).lowest();
        for vertex in &mut mesh.vertices {
            let at = (Vec3::from(vertex.position) - Vec3::Y * low) / SCALE;
            vertex.position = at.into();
        }
        mesh.motion.clear();
        mesh.two_sided = true;
        mesh
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::Ink;

    /// The sides of every triangle stay as long as they are on the paper.
    #[test]
    fn folding_does_not_stretch_the_paper() {
        for step in 0..=20 {
            let part = step as f32 / 10.0;
            let pose = Pose::new(Stage {
                collapse: part.min(1.0),
                petal: (part - 1.0).max(0.0),
                ..Stage::default()
            });
            for region in REGIONS {
                for k in 0..3 {
                    let (i, j) = (region[k], region[(k + 1) % 3]);
                    let (now, flat) =
                        (pose.at[i].distance(pose.at[j]), PAPER[i].distance(PAPER[j]));
                    assert!(
                        (now - flat).abs() < 2e-3,
                        "{i} to {j} at {part}: {now} not {flat}"
                    );
                }
            }
        }
    }

    #[test]
    fn it_begins_as_the_flat_page() {
        let mut cut = Cut::default();
        let page = &crate::pages::PAGES[1];
        cut.add(&Sheet::paper(page, true), vec2(1.0, 0.0));
        let mesh = cut.mesh(|_| Stage::default(), [0.0, 0.0]);
        for (vertex, motion) in mesh.vertices.iter().zip(&mesh.motion) {
            let at = Vec3::from(vertex.position);
            let flat = vec3(motion.across - 8.0, 0.0, 8.0 - motion.along);
            assert!(at.distance(flat) < 1e-3, "{at} and not {flat}");
        }
    }

    #[test]
    fn what_is_printed_later_lies_higher() {
        let page = &crate::pages::PAGES[1];
        let mut sheet = Sheet::default();
        for over in 0..6 {
            sheet.print(
                page,
                &Ink {
                    front: true,
                    outline: vec![vec2(2.2, 2.2), vec2(2.8, 2.2), vec2(2.5, 2.8)],
                    color: [over; 3],
                    over,
                },
            );
        }
        let mut cut = Cut::default();
        cut.add(&sheet, vec2(1.0, 0.0));
        let mesh = cut.mesh(|_| Stage::default(), [0.0, 0.0]);
        for over in 1..6 {
            let height = |over: u8| {
                let mut of = mesh.vertices.iter().filter(|v| v.color[0] == over);
                of.next().expect("it is printed").position[1]
            };
            assert!(height(over) > height(over - 1) + 1e-3, "{over}");
        }
    }
}

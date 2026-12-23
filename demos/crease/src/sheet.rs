//! The page as a mesh. Every point knows where on the paper it belongs, and paths
//! from one moment to the next are left to the GPU.

use glam::{Mat4, Vec2, Vec3, vec2, vec3};
use winter::render::{Mesh, Motion, Vertex};

use crate::{
    pages::{Page, Picture, SIZE},
    world::{Lies, Line},
};

/// The distance between layers. Real paper would be far too thin to see.
pub const LAYER: f32 = 0.04;
/// How far ink is above its paper.
const INK: f32 = 0.006;
/// How finely a quarter of a square is divided, so that it can bend.
const PARTS: usize = 4;
/// How far the free end of a flap lags behind.
const LAG: f32 = 0.75;

/// A point of the paper, before it is placed anywhere.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub scrap: usize,
    pub at: Vec2,
    pub front: bool,
    /// Above the paper, on its own side.
    pub lift: f32,
    pub color: [u8; 4],
}

#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub points: Vec<Point>,
    pub indices: Vec<u32>,
}

/// Something printed on one side: a convex outline, counter-clockwise as seen
/// through the front.
#[derive(Clone, Debug)]
pub struct Ink {
    pub front: bool,
    pub outline: Vec<Vec2>,
    pub color: [u8; 3],
    /// What is printed later lies on top: 0 for the first.
    pub over: u8,
}

/// The corners of a square, in the order that its quarters need them.
const CORNERS: [(f32, f32); 5] = [(1.0, 1.0), (0.0, 1.0), (0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
/// Which two of those the up, right, down and left quarters have.
const FIRST: [usize; 4] = [0, 3, 2, 1];

fn corners(scrap: usize) -> [Vec2; 3] {
    let cell = vec2((scrap / 4 % SIZE) as f32, (scrap / 4 / SIZE) as f32);
    let corner = |k: usize| cell + vec2(CORNERS[k].0, CORNERS[k].1);
    let first = FIRST[scrap % 4];
    [cell + 0.5, corner(first), corner(first + 1)]
}

/// The small triangles of a scrap, as steps along its two sides.
fn parts() -> impl Iterator<Item = [(usize, usize); 3]> {
    (0..PARTS).flat_map(|i| {
        (0..PARTS - i).flat_map(move |j| {
            let near = [(i, j), (i + 1, j), (i, j + 1)];
            let far = [(i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let inside = i + j + 2 <= PARTS;
            std::iter::once(near).chain(inside.then_some(far))
        })
    })
}

fn within([a, b, c]: [Vec2; 3], (i, j): (usize, usize)) -> Vec2 {
    let n = PARTS as f32;
    a + (b - a) * (i as f32 / n) + (c - a) * (j as f32 / n)
}

impl Sheet {
    /// One side of the paper. The colour says how much water there is, how near
    /// the edge or a crease it is, and nothing else: the shader does the rest.
    pub fn paper(page: &Page, front: bool) -> Self {
        let lines: Vec<Line> = page.creases.iter().map(|&c| Line::new(c)).collect();
        let hole = |x: i32, y: i32| {
            let inside = (0..SIZE as i32).contains(&x) && (0..SIZE as i32).contains(&y);
            !inside || page.ground(true, x as usize, y as usize) == b'o'
        };
        let mut sheet = Self::default();
        for scrap in 0..SIZE * SIZE * 4 {
            if page.ground(true, scrap / 4 % SIZE, scrap / 4 / SIZE) == b'o' {
                continue;
            }
            let corners = corners(scrap);
            let first = sheet.points.len();
            let mut numbers = [[0; PARTS + 1]; PARTS + 1];
            for (i, row) in numbers.iter_mut().enumerate() {
                for (j, number) in row.iter_mut().enumerate().take(PARTS + 1 - i) {
                    let at = within(corners, (i, j));
                    *number = sheet.points.len() as u32;
                    let around = [(-0.01, -0.01), (0.01, -0.01), (-0.01, 0.01), (0.01, 0.01)];
                    let rim = around.iter().any(|&(x, y)| {
                        let p = (at + vec2(x, y)).floor();
                        hole(p.x as i32, p.y as i32)
                    });
                    let folds = lines.iter().any(|l| l.beyond(at).abs() < 0.01);
                    let edge = if rim {
                        255
                    } else if folds {
                        150
                    } else {
                        0
                    };
                    let water = (wetness(page, front, at) * 255.0) as u8;
                    sheet.points.push(Point {
                        scrap,
                        at,
                        front,
                        lift: 0.0,
                        color: [water, edge, 0, 0],
                    });
                }
            }
            debug_assert!(sheet.points.len() > first);
            for triangle in parts() {
                let [a, b, c] = triangle.map(|(i, j)| numbers[i][j]);
                sheet
                    .indices
                    .extend(if front { [a, b, c] } else { [a, c, b] });
            }
        }
        sheet
    }

    /// Prints on the paper. Everything is cut along the paper's own triangles, so
    /// that it bends and folds with them.
    pub fn print(&mut self, page: &Page, ink: &Ink) {
        let (lo, hi) = (ink.outline.iter()).fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| {
            (lo.min(*p), hi.max(*p))
        });
        for y in lo.y.max(0.0) as usize..=(hi.y.max(0.0) as usize).min(SIZE - 1) {
            for x in lo.x.max(0.0) as usize..=(hi.x.max(0.0) as usize).min(SIZE - 1) {
                if page.ground(true, x, y) == b'o' {
                    continue;
                }
                for q in 0..4 {
                    let scrap = (y * SIZE + x) * 4 + q;
                    let corners = corners(scrap);
                    for triangle in parts() {
                        let triangle = triangle.map(|ij| within(corners, ij));
                        let piece = clip(&ink.outline, &triangle);
                        self.add(scrap, ink, &piece);
                    }
                }
            }
        }
    }

    fn add(&mut self, scrap: usize, ink: &Ink, outline: &[Vec2]) {
        if outline.len() < 3 {
            return;
        }
        let first = self.points.len() as u32;
        let [r, g, b] = ink.color;
        self.points.extend(outline.iter().map(|&at| Point {
            scrap,
            at,
            front: ink.front,
            lift: INK * (1.0 + f32::from(ink.over) * 0.5),
            color: [r, g, b, 0],
        }));
        for k in 1..outline.len() as u32 - 1 {
            let (b, c) = if ink.front { (k, k + 1) } else { (k + 1, k) };
            self.indices.extend([first, first + b, first + c]);
        }
    }

    /// The mesh as it moves from one moment to another, given where each point is
    /// and which way it faces at any time.
    pub fn mesh(
        &self,
        corner: Vec2,
        [from, to]: [f32; 2],
        place: impl Fn(&Point, f32) -> (Vec3, Vec3),
    ) -> Mesh {
        const SHORT: f32 = 0.004;
        let mut mesh = Mesh {
            indices: self.indices.clone(),
            ..Mesh::default()
        };
        mesh.vertices.reserve(self.points.len());
        mesh.motion.reserve(self.points.len());
        for point in &self.points {
            let (at, normal) = place(point, from);
            mesh.vertices.push(Vertex {
                color: point.color,
                ..Vertex::new(at, normal)
            });
            let mark = corner + point.at;
            let mut motion = Motion {
                across: mark.x,
                along: mark.y,
                ..Motion::default()
            };
            if to > from {
                let (end, normal) = place(point, to);
                let leaves = (place(point, from + SHORT).0 - at) / SHORT;
                let arrives = (end - place(point, to - SHORT).0) / SHORT;
                motion = Motion {
                    to: end.into(),
                    start: from,
                    duration: to - from,
                    leaves: leaves.into(),
                    arrives: arrives.into(),
                    normal: normal.into(),
                    ..motion
                };
            }
            mesh.motion.push(motion);
        }
        mesh
    }
}

/// How much of what is around a point is water. A half is the shore.
fn wetness(page: &Page, front: bool, at: Vec2) -> f32 {
    let last = SIZE as f32 - 1.0;
    let mut wet = 0.0;
    for i in 0..12 {
        for r in [0.16, 0.36] {
            let p = at + Vec2::from_angle((i as f32 + 0.5) / 12.0 * std::f32::consts::TAU) * r;
            let cell = p.floor().clamp(Vec2::ZERO, Vec2::splat(last));
            if page.ground(front, cell.x as usize, cell.y as usize) == b'~' {
                wet += 1.0 / 24.0;
            }
        }
    }
    wet
}

/// The part of a convex outline inside another, both counter-clockwise.
pub fn clip(outline: &[Vec2], by: &[Vec2]) -> Vec<Vec2> {
    let mut left = outline.to_vec();
    for (k, &a) in by.iter().enumerate() {
        let b = by[(k + 1) % by.len()];
        let inside = |p: Vec2| (b - a).perp_dot(p - a);
        let old = std::mem::take(&mut left);
        for (i, &p) in old.iter().enumerate() {
            let q = old[(i + 1) % old.len()];
            let (here, there) = (inside(p), inside(q));
            if here >= 0.0 {
                left.push(p);
            }
            if (here > 0.0 && there < 0.0) || (here < 0.0 && there > 0.0) {
                left.push(p + (q - p) * (here / (here - there)));
            }
        }
        if left.len() < 3 {
            return Vec::new();
        }
    }
    left
}

/// Part of the page on its way around a crease.
#[derive(Clone, Debug)]
pub struct Swing {
    pub crease: usize,
    pub line: Line,
    /// Which side of the line goes: 1 or -1.
    pub side: f32,
    pub moves: Vec<bool>,
    /// Of the crease itself.
    pub height: f32,
    /// 1, or -1 if the page is turned over and folds the other way.
    pub way: f32,
    /// The flap keeps still, and everything else bends around instead.
    pub ride: bool,
    /// Angles: 0 is flat as it was, and half a turn is folded over.
    pub from: f32,
    pub to: f32,
    pub start: f32,
    pub lasts: f32,
    /// How far the furthest point is from the crease.
    pub reach: f32,
}

impl Swing {
    pub fn angle(&self, time: f32) -> f32 {
        let s = ((time - self.start) / self.lasts.max(1e-3)).clamp(0.0, 1.0);
        self.from + (self.to - self.from) * s * s * s * (s * (s * 6.0 - 15.0) + 10.0)
    }

    pub fn end(&self) -> f32 {
        self.start + self.lasts
    }

    /// Where a point of the flat page goes, and where what was above it is.
    pub fn place(&self, p: Vec2, height: f32, moves: bool, time: f32) -> (Vec3, Vec3) {
        let n = self.line.normal * self.side;
        let far = self.line.beyond(p) * self.side;
        let above = (height - self.height) * self.way;
        let angle = self.angle(time);
        let bend = LAG * angle.sin() / self.reach;
        // Along the normal and up, then the direction that is up for the paper.
        let (at, up) = if moves {
            let k = if self.ride { 0.0 } else { -bend };
            let end = angle + k * far;
            let at = if k.abs() < 1e-4 {
                vec2(angle.cos(), angle.sin()) * far
            } else {
                vec2(end.sin() - angle.sin(), angle.cos() - end.cos()) / k
            };
            (at, vec2(-end.sin(), end.cos()))
        } else {
            let k = if self.ride { bend } else { 0.0 };
            let end = -k * far;
            let at = if k.abs() < 1e-4 {
                vec2(far, 0.0)
            } else {
                vec2(-end.sin(), 1.0 - end.cos()) / k
            };
            (at, vec2(end.sin(), end.cos()))
        };
        let at = at + up * above;
        let foot = p - n * far;
        let out = |v: Vec2| vec3(n.x * v.x, v.y * self.way, -n.y * v.x);
        (
            vec3(foot.x, self.height, -foot.y) + out(at),
            // Up for the page is down for what folds the other way.
            out(up) * self.way,
        )
    }

    /// The turn that takes the flap from where it lay to where it is.
    pub fn turn(&self, angle: f32) -> Mat4 {
        let n = self.line.normal * self.side;
        let foot = n * self.line.far * self.side;
        let foot = vec3(foot.x, self.height, -foot.y);
        let axis = vec3(n.x, 0.0, -n.y).cross(Vec3::Y * self.way);
        Mat4::from_translation(foot)
            * Mat4::from_axis_angle(axis, angle)
            * Mat4::from_translation(-foot)
    }
}

/// Where a point of the paper is, with the page's own right, up and towards you.
pub fn place(
    lies: &[Option<Lies>],
    swing: Option<&Swing>,
    point: &Point,
    time: f32,
) -> (Vec3, Vec3) {
    let Some(l) = lies[point.scrap] else {
        return (Vec3::ZERO, Vec3::Y);
    };
    let p = l.to.transform_point2(point.at);
    let faces = if l.up == point.front { 1.0 } else { -1.0 };
    let height = l.level as f32 * LAYER + point.lift * faces;
    match swing {
        Some(swing) => {
            let (at, up) = swing.place(p, height, swing.moves[point.scrap], time);
            (at, up * faces)
        }
        None => (vec3(p.x, height, -p.y), Vec3::Y * faces),
    }
}

fn quad(a: Vec2, b: Vec2, wide: f32) -> Vec<Vec2> {
    let side = (b - a).normalize_or(Vec2::X).perp() * wide * 0.5;
    vec![a - side, b - side, b + side, a + side]
}

fn circle(at: Vec2, r: f32, sides: usize) -> Vec<Vec2> {
    let angle = |k: usize| k as f32 / sides as f32 * std::f32::consts::TAU;
    (0..sides)
        .map(|k| at + Vec2::from_angle(angle(k)) * r)
        .collect()
}

/// All that is printed on a page to begin with. `plan` is where the final figure
/// will be folded, printed faintly on the back.
pub fn printed(page: &Page, corner: Vec2, plan: &[[Vec2; 2]]) -> Vec<Ink> {
    let mut all = Vec::new();
    for line in plan {
        let [a, b] = line.map(|p| p - corner);
        let steps = ((b - a).length() / 0.5).ceil().max(1.0) as usize;
        for k in 0..steps {
            let at = |s: f32| a + (b - a) * ((k as f32 + s) / steps as f32);
            all.push(Ink {
                front: false,
                outline: quad(at(0.0), at(1.0), 0.035),
                color: [170, 194, 206],
                over: 0,
            });
        }
    }
    for &crease in page.creases {
        let line = Line::new(crease);
        let along = line.normal.perp();
        let middle = line.normal * line.far;
        for k in -60..60 {
            let a = middle + along * (k as f32 * 0.25);
            for front in [true, false] {
                all.push(Ink {
                    front,
                    outline: quad(a, a + along * 0.13, 0.045),
                    color: [126, 98, 78],
                    over: 1,
                });
            }
        }
    }
    for (x, y) in (0..SIZE * SIZE).map(|i| (i % SIZE, i / SIZE)) {
        for front in [true, false] {
            if page.ground(front, x, y) == b'S' {
                let at = vec2(x as f32, y as f32) + 0.5;
                let (red, cream) = ([196, 36, 28], [250, 238, 216]);
                let rings = [(0.48, red), (0.42, cream), (0.38, red), (0.35, cream)];
                for (k, (r, color)) in rings.into_iter().enumerate() {
                    all.push(Ink {
                        front,
                        outline: circle(at, r, 28),
                        color,
                        over: 2 + k as u8,
                    });
                }
                // It shines through a little.
                let through = if front {
                    [[232, 170, 150], [234, 208, 178]]
                } else {
                    [[214, 104, 74], [214, 178, 130]]
                };
                for (k, r) in [0.46, 0.36].into_iter().enumerate() {
                    all.push(Ink {
                        front: !front,
                        outline: circle(at, r, 28),
                        color: through[k],
                        over: k as u8 + 1,
                    });
                }
            }
        }
    }
    for (k, half) in page.halves.iter().enumerate() {
        let out = [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X][half.rim];
        let middle = vec2(half.at[0] as f32, half.at[1] as f32) + 0.5;
        let first = page.halves[..k].iter().all(|h| h.picture != half.picture);
        // Along towards the rim, and across.
        let at = |u: f32, v: f32| middle + out * u + out.perp() * v;
        let mut add = |over: u8, color: [u8; 3], outline: Vec<Vec2>| {
            all.push(Ink {
                front: half.front,
                outline,
                color,
                over,
            });
        };
        match half.picture {
            Picture::Bridge => {
                add(2, [92, 40, 28], quad(at(-0.5, 0.0), at(0.5, 0.0), 0.8));
                add(3, [206, 62, 40], quad(at(-0.5, 0.0), at(0.5, 0.0), 0.7));
                for k in 0..5 {
                    let u = -0.4 + k as f32 * 0.2;
                    add(4, [244, 212, 164], quad(at(u, -0.26), at(u, 0.26), 0.15));
                }
            }
            Picture::Key => {
                let (dark, gold) = ([84, 50, 20], [236, 180, 52]);
                for (over, color, more) in [(2, dark, 0.05), (3, gold, 0.0)] {
                    let wide = 0.14 + more * 2.0;
                    if first {
                        add(over, color, quad(at(-0.1, 0.0), at(0.5, 0.0), wide));
                        add(over, color, circle(at(-0.16, 0.0), 0.27 + more, 24));
                    } else {
                        add(over, color, quad(at(-0.34 - more, 0.0), at(0.5, 0.0), wide));
                        for u in [-0.26, -0.02] {
                            add(over, color, quad(at(u, 0.0), at(u, 0.29 + more), wide));
                        }
                    }
                }
                if first {
                    add(4, dark, circle(at(-0.16, 0.0), 0.14, 20));
                    add(5, [246, 236, 214], circle(at(-0.16, 0.0), 0.10, 20));
                }
            }
            Picture::Moth => {
                // One pair of wings, with half of the body along the rim.
                let (edge, orange, cream) = ([74, 50, 110], [244, 140, 54], [252, 238, 204]);
                let wing = |tip: Vec2, r: f32| -> Vec<Vec2> {
                    let root = at(0.5, 0.0);
                    let far = at(tip.x, tip.y);
                    let way = (far - root).normalize();
                    let mut outline = vec![root];
                    for k in 0..=12 {
                        let angle = (k as f32 / 12.0 - 0.5) * 3.6;
                        outline.push(far + Vec2::from_angle(angle).rotate(way) * r);
                    }
                    outline
                };
                let (high, low) = (vec2(-0.1, 0.17), vec2(0.13, -0.25));
                add(2, edge, wing(high, 0.29));
                add(2, edge, wing(low, 0.2));
                add(3, orange, wing(high * 0.98 + vec2(0.02, 0.0), 0.2));
                add(3, orange, wing(low, 0.13));
                add(4, cream, circle(at(-0.14, 0.18), 0.09, 16));
                add(4, cream, circle(at(0.11, -0.26), 0.055, 14));
                add(5, edge, circle(at(-0.14, 0.18), 0.045, 12));
                add(4, edge, quad(at(0.47, -0.22), at(0.47, 0.24), 0.06));
            }
        }
    }
    all
}

/// A foot in the paper, left or right.
pub fn footprint(at: Vec2, facing: Vec2, front: bool, left: bool) -> Ink {
    let side = facing.perp() * if left { 0.07 } else { -0.07 };
    let at = at + side;
    Ink {
        front,
        outline: quad(at - facing * 0.045, at + facing * 0.045, 0.055),
        color: if front { [92, 84, 70] } else { [150, 128, 108] },
        over: 1,
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    fn swing(side: f32, way: f32, ride: bool) -> Swing {
        Swing {
            crease: 0,
            line: Line::new([1.0, 1.0, 6.0]),
            side,
            moves: Vec::new(),
            height: 0.02 * way,
            way,
            ride,
            from: 0.0,
            to: PI,
            start: 0.0,
            lasts: 1.0,
            reach: 5.0,
        }
    }

    #[test]
    fn a_fold_begins_flat_and_ends_as_a_mirror() {
        for (side, way) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let swing = swing(side, way, false);
            let p = vec2(3.0, 3.0) + vec2(1.0, 2.0) * side;
            let (at, up) = swing.place(p, 0.0, true, 0.0);
            assert!(at.distance(vec3(p.x, 0.0, -p.y)) < 1e-4 && up.distance(Vec3::Y) < 1e-4);
            let q = swing.line.mirror().transform_point2(p);
            let (at, up) = swing.place(p, 0.0, true, 1.0);
            let end = vec3(q.x, swing.height * 2.0, -q.y);
            assert!(at.distance(end) < 1e-3, "{at} and not {end}");
            assert!(up.distance(Vec3::NEG_Y) < 1e-3);
            // The stiff turn agrees at both ends.
            let turned = swing.turn(PI).transform_point3(vec3(p.x, 0.0, -p.y));
            assert!(turned.distance(end) < 1e-3, "{turned} and not {end}");
        }
    }

    #[test]
    fn a_flap_swings_up_and_not_down() {
        for ride in [false, true] {
            let swing = swing(1.0, 1.0, ride);
            let (at, _) = swing.place(vec2(6.0, 5.0), 0.0, true, 0.5);
            assert!(at.y > 1.0, "{at}");
        }
    }
}

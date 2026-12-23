//! Turns strokes of a brush into triangles. Every vertex says how much ink there
//! is, and the finish turns that into ink on paper.

use glam::{Vec2, Vec3, vec2};
use winter::render::{Mesh, Vertex};

/// A point of a stroke: where, half its width there, and how much ink.
#[derive(Clone, Copy, Debug)]
pub struct Dab(pub Vec2, pub f32, pub f32);

pub const BLACK: [u8; 3] = [3, 3, 5];
/// Ink with much water, which looks a little blue.
pub const THIN: [u8; 3] = [9, 12, 18];
/// Bare paper, for what hides the things behind it.
pub const PAPER: [u8; 3] = [255, 255, 255];
pub const RED: [u8; 3] = [150, 7, 4];

#[derive(Default)]
pub struct Ink {
    pub mesh: Mesh,
    /// Of everything drawn from now on.
    pub strength: f32,
    /// Moved and scaled by this.
    pub place: (Vec2, f32),
}

impl Ink {
    pub fn new() -> Self {
        Self {
            mesh: Mesh::default(),
            strength: 1.0,
            place: (Vec2::ZERO, 1.0),
        }
    }

    fn dot(&mut self, at: Vec2, ink: f32, color: [u8; 3]) {
        let at = at * self.place.1 + self.place.0;
        let [r, g, b] = color;
        let ink = (ink * self.strength).clamp(0.0, 1.0) * 255.0;
        self.mesh.vertices.push(Vertex {
            color: [r, g, b, ink as u8],
            ..Vertex::new(Vec3::new(at.x, at.y, 0.0), Vec3::Z)
        });
    }

    /// Joins rows of so many vertices each, the last of which was just added.
    fn sheet(&mut self, rows: usize, across: usize) {
        let start = (self.mesh.vertices.len() - rows * across) as u32;
        let across = across as u32;
        for row in 0..rows as u32 - 1 {
            for i in 0..across - 1 {
                let a = start + row * across + i;
                let b = a + across;
                self.mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
    }

    /// A stroke along a smooth line. The ink pools at its edges, and where the
    /// brush runs dry its bristles part.
    pub fn stroke(&mut self, dabs: &[Dab], dry: f32, seed: f32, color: [u8; 3]) {
        let widest = dabs.iter().map(|d| d.1).fold(0.0, f32::max);
        let line = smooth(dabs, 0.16f32.max(widest * 0.5));
        if line.len() < 2 {
            return;
        }
        let columns = ((widest * 26.0) as usize).clamp(3, 13) | 1;
        let mut along = 0.0;
        let last = line.len() - 1;
        for (i, dab) in line.iter().enumerate() {
            let before = line[i.saturating_sub(1)].0;
            let after = line[(i + 1).min(last)].0;
            along += before.distance(dab.0);
            let side = (after - before).normalize_or(Vec2::X).perp();
            let part = i as f32 / last as f32;
            for c in 0..columns + 2 {
                let u = match c {
                    0 => -1.0,
                    c if c == columns + 1 => 1.0,
                    c => ((c as f32 - 1.0) / (columns as f32 - 1.0) * 2.0 - 1.0) * 0.86,
                };
                let edge = c == 0 || c == columns + 1;
                let pool = 0.88 + 0.16 * u.abs().powi(3);
                let bristle = noise(vec2(
                    c as f32 * 1.37 + seed * 17.0,
                    along * 1.4 + seed * 5.0,
                ));
                let parted = dry * (0.35 + part * 0.75);
                let left = smoothstep(parted - 0.2, parted + 0.12, bristle);
                let ink = if edge { 0.0 } else { dab.2 * pool * left };
                let ink = 1.0 - (1.0 - ink.min(1.0)).powf(1.5);
                self.dot(dab.0 + side * u * dab.1, ink, color);
            }
        }
        self.sheet(line.len(), columns + 2);
    }

    /// A small stroke without bristles, for writing.
    pub fn fine(&mut self, dabs: &[Dab], step: f32, color: [u8; 3]) {
        let line = smooth(dabs, step);
        let last = line.len() - 1;
        for (i, dab) in line.iter().enumerate() {
            let way = line[(i + 1).min(last)].0 - line[i.saturating_sub(1)].0;
            let way = way.normalize_or(Vec2::X);
            // Rounded ends.
            let end = if i == 0 {
                -0.6
            } else if i == last {
                0.6
            } else {
                0.0
            };
            let at = dab.0 + way * end * dab.1;
            let narrow = if end == 0.0 { 1.0 } else { 0.55 };
            for (u, ink) in [(-1.25, 0.0), (-0.75, 1.0), (0.75, 1.0), (1.25, 0.0)] {
                self.dot(at + way.perp() * u * dab.1 * narrow, ink * dab.2, color);
            }
        }
        self.sheet(line.len(), 4);
    }

    /// A quick thin line that swells in the middle and ends in a point.
    pub fn blade(&mut self, from: Vec2, to: Vec2, bend: f32, width: f32, ink: f32) {
        let middle = (from + to) * 0.5 + (to - from).perp() * bend;
        for (i, w) in [(0, 0.15), (1, 0.75), (2, 1.0), (3, 0.6), (4, 0.0)] {
            let t = i as f32 / 4.0;
            let at = from.lerp(middle, t).lerp(middle.lerp(to, t), t);
            let way = (middle - from).lerp(to - middle, t).normalize_or(Vec2::X);
            let side = way.perp() * w * width;
            self.dot(at + side * 1.3, 0.0, BLACK);
            self.dot(at + side * 0.7, ink, BLACK);
            self.dot(at - side * 0.7, ink, BLACK);
            self.dot(at - side * 1.3, 0.0, BLACK);
        }
        self.sheet(5, 4);
    }

    /// Ink that hangs from a line and thins out below it. The rows say how far
    /// down, and how much ink there. It fades in and out over so much of each end.
    pub fn hang(
        &mut self,
        line: &[Vec2],
        rows: &[(f32, f32)],
        ends: [f32; 2],
        seed: f32,
        color: [u8; 3],
    ) {
        if line.len() < 2 {
            return;
        }
        let (first, last) = (line[0].x, line[line.len() - 1].x);
        for p in line {
            let end =
                smoothstep(-0.001, ends[0], p.x - first) * smoothstep(-0.001, ends[1], last - p.x);
            for &(down, ink) in rows {
                let uneven = 0.65 + 0.7 * noise(vec2(p.x * 0.55 + seed * 9.0, down * 0.7));
                let ink = if color == PAPER { ink } else { ink * uneven };
                self.dot(*p - Vec2::Y * down, ink * end, color);
            }
        }
        self.sheet(line.len(), rows.len());
    }

    /// A round patch with an uneven edge. The rings say how far out, and how much
    /// ink there.
    pub fn patch(
        &mut self,
        at: Vec2,
        size: Vec2,
        rings: &[(f32, f32)],
        rough: f32,
        seed: f32,
        color: [u8; 3],
    ) {
        const AROUND: usize = 28;
        for i in 0..=AROUND {
            let way = Vec2::from_angle(i as f32 / AROUND as f32 * std::f32::consts::TAU);
            let uneven = 1.0 + rough * (noise(way * 1.6 + seed * 13.0) - 0.5) * 2.0;
            for &(out, ink) in rings {
                self.dot(at + way * size * out * uneven, ink, color);
            }
        }
        self.sheet(AROUND + 1, rings.len());
    }

    /// A patch of even ink that pools at its edge.
    pub fn blot(&mut self, at: Vec2, size: Vec2, ink: f32, seed: f32, color: [u8; 3]) {
        let rings = [(0.0, ink * 0.75), (0.6, ink * 0.8), (0.9, ink), (1.06, 0.0)];
        self.patch(at, size, &rings, 0.12, seed, color);
    }

    /// A patch that fades away.
    pub fn cloud(&mut self, at: Vec2, size: Vec2, ink: f32, seed: f32, color: [u8; 3]) {
        let rings = [
            (0.0, ink),
            (0.35, ink * 0.85),
            (0.65, ink * 0.4),
            (1.0, 0.0),
        ];
        self.patch(at, size, &rings, 0.35, seed, color);
    }

    pub fn finish(self) -> Mesh {
        self.mesh
    }
}

/// More points along a line, so that it bends smoothly through the given ones.
fn smooth(dabs: &[Dab], step: f32) -> Vec<Dab> {
    let mut line = Vec::new();
    let Some(last) = dabs.len().checked_sub(1) else {
        return line;
    };
    for i in 0..last {
        let at = |k: isize| dabs[(i as isize + k).clamp(0, last as isize) as usize];
        let [a, b, c, d] = [at(-1), at(0), at(1), at(2)];
        let steps = (b.0.distance(c.0) / step).ceil().clamp(1.0, 24.0) as usize;
        for s in 0..steps {
            let t = s as f32 / steps as f32;
            let (t2, t3) = (t * t, t * t * t);
            let p = (b.0 * 2.0
                + (c.0 - a.0) * t
                + (a.0 * 2.0 - b.0 * 5.0 + c.0 * 4.0 - d.0) * t2
                + (b.0 * 3.0 - a.0 - c.0 * 3.0 + d.0) * t3)
                * 0.5;
            line.push(Dab(p, b.1 + (c.1 - b.1) * t, b.2 + (c.2 - b.2) * t));
        }
    }
    line.push(dabs[last]);
    line
}

pub fn smoothstep(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smooth noise between 0 and 1.
pub fn noise(p: Vec2) -> f32 {
    let hash = |p: Vec2| ((p.x * 127.1 + p.y * 311.7).sin() * 4375.85).rem_euclid(1.0);
    let (i, f) = (p.floor(), p - p.floor());
    let u = f * f * (3.0 - 2.0 * f);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let top = mix(hash(i), hash(i + Vec2::X), u.x);
    mix(top, mix(hash(i + Vec2::Y), hash(i + Vec2::ONE), u.x), u.y)
}

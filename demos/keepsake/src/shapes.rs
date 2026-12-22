//! Toy blocks, and the brush that puts them on the page.

use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec2, Vec3, vec2, vec3};
use winter::render::{Instance, Mesh, MeshId, Scene, Vertex};

/// How much there is of pink, teal, yellow and blue, from 0 to 3 each.
pub type Ink = [u8; 4];
pub const PAPER: Ink = [0, 0, 0, 0];
pub const PINK: Ink = [3, 0, 0, 0];
pub const TEAL: Ink = [0, 3, 0, 0];
pub const YELLOW: Ink = [0, 0, 3, 0];
pub const BLUE: Ink = [0, 0, 0, 3];
pub const GREEN: Ink = [0, 2, 3, 0];
pub const ORANGE: Ink = [2, 0, 3, 0];
pub const PLUM: Ink = [3, 1, 0, 2];

/// The same recipe in another print run, whose drums were loaded in another order.
pub fn printed([p, t, y, b]: Ink, run: i32) -> Ink {
    match run.rem_euclid(4) {
        0 => [p, t, y, b],
        1 => [t, p, y, b],
        2 => [y, t, p, b],
        _ => [t, y, p, b],
    }
}

pub struct Shapes {
    pub block: MeshId,
    pub rod: MeshId,
    /// As the rod, but round enough to be large.
    pub disc: MeshId,
    pub ball: MeshId,
    pub pea: MeshId,
    pub cone: MeshId,
    pub coat: MeshId,
    pub base: MeshId,
    pub rim: MeshId,
    pub shine: MeshId,
    pub lump: MeshId,
    pub roof: MeshId,
}

impl Shapes {
    pub fn new(scene: &mut Scene) -> Self {
        Self {
            block: scene.add_mesh(block()),
            rod: scene.add_mesh(Mesh::cylinder(24)),
            disc: scene.add_mesh(Mesh::cylinder(72)),
            ball: scene.add_mesh(Mesh::sphere(28)),
            pea: scene.add_mesh(Mesh::sphere(10)),
            cone: scene.add_mesh(lathe(
                &[
                    (1.0, 0.0),
                    (1.0, 0.0),
                    (1.04, 0.05),
                    (0.98, 0.12),
                    (0.14, 0.93),
                    (0.07, 0.985),
                    (0.0, 1.0),
                ],
                20,
            )),
            coat: scene.add_mesh(lathe(
                &[
                    (0.0, 0.34),
                    (0.44, 0.34),
                    (0.46, 0.40),
                    (0.38, 0.62),
                    (0.28, 0.86),
                    (0.22, 1.04),
                    (0.0, 1.10),
                ],
                18,
            )),
            base: scene.add_mesh(lathe(
                &[
                    (0.0, -2.6),
                    (13.2, -2.6),
                    (13.5, -2.4),
                    (13.1, -1.7),
                    (13.4, -0.8),
                    (14.4, -0.5),
                    (14.6, -0.3),
                    (0.0, -0.3),
                ],
                72,
            )),
            rim: scene.add_mesh(ring(0.993, 1.0, 96)),
            shine: scene.add_mesh(shine()),
            lump: scene.add_mesh(lump()),
            roof: scene.add_mesh(roof()),
        }
    }
}

/// A unit cube on the origin's level, with its edges taken off.
fn block() -> Mesh {
    let mut mesh = Mesh::default();
    let white = [255, 255, 255, 0];
    let c = 0.09;
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    let lift = Vec3::Y * 0.5;
    let at = |v: Vec3| v * 0.5 + lift;
    let mut add = |points: &[Vec3], out: Vec3| {
        let mut points: Vec<Vec3> = points.iter().map(|p| at(*p)).collect();
        if (points[1] - points[0])
            .cross(points[2] - points[0])
            .dot(out)
            < 0.0
        {
            points.reverse();
        }
        mesh.face(&points, white);
    };
    let i = 1.0 - c * 2.0;
    for k in 0..3 {
        let (n, u, v) = (axes[k], axes[(k + 1) % 3], axes[(k + 2) % 3]);
        for s in [-1.0, 1.0] {
            add(
                &[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .map(|(a, b)| n * s + u * a * i + v * b * i),
                n * s,
            );
            for t in [-1.0, 1.0] {
                let edge = [(1.0, i, -i), (i, 1.0, -i), (i, 1.0, i), (1.0, i, i)];
                add(
                    &edge.map(|(a, b, d)| n * s * a + u * t * b + v * d),
                    n * s + u * t,
                );
            }
        }
    }
    for corner in 0..8 {
        let sign = |bit: u32| if corner >> bit & 1 == 0 { -1.0 } else { 1.0 };
        let s = vec3(sign(0), sign(1), sign(2));
        add(
            &[
                vec3(1.0, i, i) * s,
                vec3(i, 1.0, i) * s,
                vec3(i, i, 1.0) * s,
            ],
            s,
        );
    }
    mesh
}

/// Turns an outline, from the bottom up, around the upright axis.
fn lathe(outline: &[(f32, f32)], around: u32) -> Mesh {
    let mut mesh = Mesh::default();
    for pair in outline.windows(2) {
        let [a, b] = [vec2(pair[0].0, pair[0].1), vec2(pair[1].0, pair[1].1)];
        if a == b {
            continue;
        }
        let along = (b - a).normalize();
        let base = mesh.vertices.len() as u32;
        for k in 0..=around {
            let (sin, cos) = (k as f32 / around as f32 * TAU).sin_cos();
            let normal = vec3(cos * along.y, -along.x, sin * along.y);
            for p in [a, b] {
                mesh.vertices
                    .push(Vertex::new(vec3(cos * p.x, p.y, sin * p.x), normal));
            }
        }
        for k in 0..around {
            let i = base + k * 2;
            mesh.indices.extend([i, i + 1, i + 3, i, i + 3, i + 2]);
        }
    }
    mesh
}

/// Flat, facing the way of z.
fn ring(inner: f32, outer: f32, around: usize) -> Mesh {
    let mut mesh = Mesh {
        two_sided: true,
        ..Mesh::default()
    };
    let at = |k: usize, r: f32| (Vec2::from_angle(k as f32 / around as f32 * TAU) * r).extend(0.0);
    for k in 0..around {
        mesh.face(
            &[
                at(k, inner),
                at(k, outer),
                at(k + 1, outer),
                at(k + 1, inner),
            ],
            [255, 255, 255, 0],
        );
    }
    mesh
}

/// Where light catches a globe of radius 1: two bent strips on its shoulder.
fn shine() -> Mesh {
    let mut mesh = Mesh {
        two_sided: true,
        ..Mesh::default()
    };
    let at = |a: f32, b: f32| Quat::from_rotation_y(a) * Quat::from_rotation_x(-b) * Vec3::Z;
    for (from, to, low, high) in [(-1.05, -0.30, 0.60, 0.68), (-0.20, -0.08, 0.61, 0.67)] {
        for k in 0..8 {
            let turn = |k: usize| from + (to - from) * k as f32 / 8.0;
            let (a, b) = (turn(k), turn(k + 1));
            mesh.face(
                &[at(a, low), at(b, low), at(b, high), at(a, high)],
                [255, 255, 255, 0],
            );
        }
    }
    mesh
}

fn lump() -> Mesh {
    let mut mesh = Mesh::default();
    let at = |i: usize, j: usize| {
        let (a, b) = ((i % 9) as f32 / 9.0 * TAU, j as f32 / 5.0 * 1.45);
        let rough = 0.86
            + 0.22
                * (((i % 9) as f32 * 12.9 + j as f32 * 4.7).sin() * 43.7)
                    .fract()
                    .abs();
        vec3(
            a.cos() * b.cos() * rough,
            b.sin() * rough,
            a.sin() * b.cos() * rough,
        )
    };
    for i in 0..9 {
        for j in 0..5 {
            let corners = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
            mesh.face(&corners[..3], [255, 255, 255, 0]);
            mesh.face(&[corners[0], corners[2], corners[3]], [255, 255, 255, 0]);
        }
    }
    mesh
}

/// A prism over the unit square, 1 high.
fn roof() -> Mesh {
    let mut mesh = Mesh::default();
    let white = [255, 255, 255, 0];
    let v = |x: f32, y: f32, z: f32| vec3(x * 0.5, y, z * 0.5);
    let (a, b, c, d) = (
        v(-1.0, 0.0, 1.0),
        v(1.0, 0.0, 1.0),
        v(1.0, 0.0, -1.0),
        v(-1.0, 0.0, -1.0),
    );
    let (e, f) = (v(0.0, 1.0, 1.0), v(0.0, 1.0, -1.0));
    mesh.face(&[a, b, e], white);
    mesh.face(&[c, d, f], white);
    mesh.face(&[b, c, f, e], white);
    mesh.face(&[d, a, e, f], white);
    mesh.face(&[a, d, c, b], white);
    mesh
}

pub fn put(at: Vec3, size: Vec3) -> Mat4 {
    Mat4::from_translation(at) * Mat4::from_scale(size)
}

pub fn even(at: Vec3, size: f32) -> Mat4 {
    put(at, Vec3::splat(size))
}

/// Takes the upright rod of height 1 to one from `a` to `b`.
pub fn between(a: Vec3, b: Vec3, r: f32) -> Mat4 {
    let way = b - a;
    let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y));
    Mat4::from_scale_rotation_translation(vec3(r, way.length(), r), turn, a)
}

/// Collects what is to be drawn, leaving out what would be smaller than a pixel.
pub struct Brush {
    pub out: Vec<Instance>,
    pub eye: Vec3,
    /// How many pixels something 1 large has at a distance of 1.
    pub sharp: f32,
    /// The ball, and one with fewer faces for where nobody could count them.
    balls: [MeshId; 2],
    object: u32,
}

/// Those up to here have no outlines.
const PLAIN: u32 = 9;

impl Brush {
    pub fn new(mut out: Vec<Instance>, eye: Vec3, sharp: f32, shapes: &Shapes) -> Self {
        out.clear();
        Self {
            out,
            eye,
            sharp,
            balls: [shapes.ball, shapes.pea],
            object: PLAIN + 1,
        }
    }

    /// What is drawn next is another thing than the last.
    pub fn next(&mut self) {
        self.object += 1;
    }

    pub fn is_seen(&self, at: Vec3, size: f32, least: f32) -> bool {
        size * self.sharp > least * (at.distance(self.eye) - size).max(1e-6)
    }

    pub fn draw(&mut self, mesh: MeshId, to: Mat4, ink: Ink) {
        self.add(mesh, to, ink, self.object, true);
    }

    /// Without an outline or a shadow.
    pub fn plain(&mut self, mesh: MeshId, to: Mat4, ink: Ink) {
        self.add(mesh, to, ink, PLAIN, false);
    }

    fn add(&mut self, mesh: MeshId, to: Mat4, ink: Ink, object: u32, shadow: bool) {
        let size = to
            .x_axis
            .length()
            .max(to.y_axis.length())
            .max(to.z_axis.length());
        if !self.is_seen(to.w_axis.truncate(), size, 0.9) {
            return;
        }
        let small = !self.is_seen(to.w_axis.truncate(), size, 16.0);
        let mesh = if small && mesh == self.balls[0] {
            self.balls[1]
        } else {
            mesh
        };
        let [p, t, y, b] = ink;
        self.out.push(Instance {
            surface: p | t << 2 | y << 4 | b << 6,
            glow: if shadow { 0.0 } else { 0.8 },
            shadow,
            ..Instance::new(mesh, to, object)
        });
    }
}

/// Letters made of blocks, each 5 wide and 7 high.
pub fn letter(c: char) -> [u8; 7] {
    match c {
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        _ => [0; 7],
    }
}

/// The places of the blocks of a word, from its lower left corner.
pub fn word(text: &str) -> Vec<Vec2> {
    let mut all = Vec::new();
    for (i, c) in text.chars().enumerate() {
        for (y, row) in letter(c).iter().enumerate() {
            for x in 0..5 {
                if row >> (4 - x) & 1 == 1 {
                    all.push(vec2((i * 6 + x) as f32, 6.0 - y as f32));
                }
            }
        }
    }
    all
}

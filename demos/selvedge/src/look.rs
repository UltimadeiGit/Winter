//! The shapes of wool, and how things made of it are put together.

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Quat, Vec3, Vec4, vec3};
use winter::render::{Instance, Mesh, MeshId, Scene, Vertex};

use crate::{
    land::{self, CHARCOAL, CREAM, GREY, MUSTARD, OAT, ROSE, dye, hash},
    world::{Face, GAUGE, Pattern, Place},
};

// What surfaces are made of, as wool.wgsl knows them.
const WOOL: u8 = 1;
pub const LABEL: u8 = 2;
const HARD: u8 = 3;
const PANE: u8 = 4;
const WOOD: u8 = 5;

/// How much shows without light. The finish relies on it being the middle tone.
const GLOW: f32 = 0.36;

pub struct Look {
    /// A stitch from the front, from close by to far away.
    knit: [MeshId; 3],
    purl: [MeshId; 2],
    open: [MeshId; 2],
    hairs: MeshId,
    /// A turn of yarn around a ball, thick and thin.
    turns: [MeshId; 2],
    rope: MeshId,
    ball: MeshId,
    pompom: MeshId,
    rod: MeshId,
    cone: MeshId,
    cube: MeshId,
    button: MeshId,
}

fn color(shade: f32) -> [u8; 4] {
    let shade = (shade.clamp(0.0, 1.0) * 255.0) as u8;
    [shade, shade, shade, 0]
}

/// Yarn along a line: three strands wound around each other.
fn yarn(
    mesh: &mut Mesh,
    line: impl Fn(f32) -> Vec3,
    thick: impl Fn(f32) -> f32,
    twists: f32,
    (along, around): (u32, u32),
    shade: impl Fn(Vec3) -> f32,
) {
    let first = mesh.vertices.len() as u32;
    for i in 0..=along {
        let t = i as f32 / along as f32;
        let way = (line(t + 0.01) - line(t - 0.01)).normalize_or(Vec3::Y);
        let side = way.any_orthonormal_vector();
        let up = way.cross(side);
        for k in 0..around {
            let a = k as f32 / around as f32 * TAU;
            let strand = |a: f32| ((1.5 * a + t * twists).sin().abs()).powf(0.6);
            let r = thick(t) * (0.80 + 0.24 * strand(a));
            let slope = thick(t) * 0.24 * (strand(a + 0.1) - strand(a - 0.1)) / 0.2;
            let (sin, cos) = a.sin_cos();
            let (out, turn) = (side * cos + up * sin, up * cos - side * sin);
            let at = line(t) + out * r;
            let normal = (out * r - turn * slope).normalize_or(out);
            mesh.vertices.push(Vertex {
                color: color((0.52 + 0.48 * strand(a)) * shade(at)),
                ..Vertex::new(at, normal)
            });
        }
    }
    for i in 0..along {
        for k in 0..around {
            let next = (k + 1) % around;
            let [a, b] = [i, i + 1].map(|i| first + i * around + k);
            let [c, d] = [i, i + 1].map(|i| first + i * around + next);
            mesh.indices.extend([a, c, b, c, d, b]);
        }
    }
}

/// The dark behind a stitch, so that nothing is seen through closed cloth.
fn back(mesh: &mut Mesh) {
    let at = |x: f32, y: f32| vec3(x * 0.56, y * 0.58, -0.13);
    let corners = [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)];
    mesh.face(&corners, color(0.13));
}

/// One stitch, as wide and high as 1: two legs that meet below.
fn knit(fine: (u32, u32), open: bool) -> Mesh {
    let mut mesh = Mesh::default();
    for side in [-1.0, 1.0] {
        let line = |t: f32| {
            let s = t.clamp(0.0, 1.0);
            let wide = 0.07 + 0.20 * (s * PI * 0.62).sin();
            vec3(side * wide, 1.3 * t - 0.68, 0.17 * (s * PI).sin() - 0.04)
        };
        let thick = |t: f32| 0.225 * (t.clamp(0.03, 0.97) * PI).sin().powf(0.42);
        // Dark where the yarn goes in behind.
        let shade = |at: Vec3| (0.36 + at.z * 2.3).clamp(0.22, 1.0);
        yarn(&mut mesh, line, thick, side * 5.5, fine, shade);
    }
    if !open {
        back(&mut mesh);
    }
    mesh
}

/// A stitch from behind: a bump.
fn purl(fine: (u32, u32)) -> Mesh {
    let mut mesh = Mesh::default();
    for up in [-0.24, 0.26] {
        let line = |t: f32| {
            let a = (t.clamp(0.0, 1.0) * PI).sin();
            vec3(1.1 * t - 0.55, up + 0.14 * a, 0.15 * a - 0.08)
        };
        let shade = |at: Vec3| (0.36 + at.z * 2.0).clamp(0.2, 0.9);
        yarn(&mut mesh, line, |_| 0.19, 4.0, fine, shade);
    }
    back(&mut mesh);
    mesh
}

/// Loose fibres that stand off a stitch.
fn hairs() -> Mesh {
    let mut mesh = Mesh {
        two_sided: true,
        ..Mesh::default()
    };
    for k in 0..9 {
        let r = |j: i32| hash(k * 7 + 3, j) - 0.5;
        let from = vec3(r(1) * 0.8, r(2) * 0.9, 0.08);
        let way = vec3(r(3) * 1.3, r(4) * 1.3, 0.35 + r(5) * 0.3);
        let bend = vec3(r(6), r(7), r(8)) * 0.8;
        let side = way.cross(vec3(r(9), 1.0, r(10))).normalize() * 0.011;
        let at = |t: f32| from + way * t * 0.6 + bend * t * t * 0.5;
        for j in 0..3 {
            let (s, t) = (j as f32 / 3.0, (j + 1) as f32 / 3.0);
            let (thin, thinner) = (side * (1.0 - s * 0.8), side * (1.0 - t * 0.8));
            mesh.face(
                &[at(s) - thin, at(s) + thin, at(t) + thinner, at(t) - thinner],
                color(1.0),
            );
        }
    }
    // Lit as the cloth is, and not each by its own thin side.
    for v in &mut mesh.vertices {
        v.normal = [0.0, 0.0, 1.0];
    }
    mesh
}

/// One turn of yarn around a ball of radius 1.
fn turn(thick: f32, fine: (u32, u32)) -> Mesh {
    let mut mesh = Mesh::default();
    let line = |t: f32| {
        let (sin, cos) = (t * TAU).sin_cos();
        // Never quite a great circle.
        vec3(cos, (t * TAU * 2.0).sin() * 0.05 + thick * 0.4, sin)
    };
    yarn(&mut mesh, line, |_| thick, TAU * 1.5 * 9.0, fine, |_| 1.0);
    mesh
}

fn pompom() -> Mesh {
    let mut mesh = Mesh::sphere(10);
    for v in &mut mesh.vertices {
        v.position = v.position.map(|x| x * 0.62);
        v.color = color(0.35);
    }
    let count = 420;
    for k in 0..count {
        let y = 1.0 - 2.0 * (k as f32 + 0.5) / count as f32;
        let (sin, cos) = (k as f32 * 2.399_963).sin_cos();
        let r = (1.0 - y * y).sqrt();
        let out = vec3(cos * r, y, sin * r);
        let stray = vec3(hash(k, 1) - 0.5, hash(k, 2) - 0.5, hash(k, 3) - 0.5) * 0.35;
        let tip = (out + stray) * (0.88 + hash(k, 4) * 0.2);
        let side = out.any_orthonormal_vector() * 0.062;
        let up = out.cross(side);
        let root = out * 0.5;
        let corners = [
            root + side,
            root - side * 0.5 + up * 0.87,
            root - side * 0.5 - up * 0.87,
        ];
        for j in 0..3 {
            let base = mesh.vertices.len() as u32;
            for (at, shade) in [(corners[j], 0.4), (corners[(j + 1) % 3], 0.4), (tip, 1.0)] {
                let normal = (out + (at - root) * 6.0 * (1.0 - shade)).normalize();
                mesh.vertices.push(Vertex {
                    color: color(shade),
                    ..Vertex::new(at, normal)
                });
            }
            mesh.indices.extend([base, base + 1, base + 2]);
        }
    }
    mesh
}

fn cone() -> Mesh {
    let mut mesh = Mesh::default();
    let at = |k: u32| {
        let (sin, cos) = (k as f32 / 12.0 * TAU).sin_cos();
        vec3(cos, 0.0, sin)
    };
    for k in 0..12 {
        mesh.face(&[at(k + 1), at(k), Vec3::Y], color(1.0));
    }
    mesh
}

/// A round button with four holes, seen from the front.
fn button() -> Mesh {
    let mut mesh = Mesh::default();
    let at = |k: u32, r: f32, z: f32| {
        let (sin, cos) = (k as f32 / 32.0 * TAU).sin_cos();
        vec3(cos * r, sin * r, z)
    };
    let rings = [
        (0.0, 0.1),
        (0.68, 0.1),
        (0.76, 0.2),
        (0.92, 0.2),
        (1.0, 0.1),
        (1.0, -0.1),
    ];
    for k in 0..32 {
        for (from, to) in rings.iter().zip(&rings[1..]) {
            for flip in [1.0, -1.0] {
                let mut face = vec![
                    at(k, from.0, from.1 * flip),
                    at(k, to.0, to.1 * flip),
                    at(k + 1, to.0, to.1 * flip),
                    at(k + 1, from.0, from.1 * flip),
                ];
                if flip < 0.0 {
                    face.reverse();
                }
                if from.0 == 0.0 {
                    face.dedup();
                    face.truncate(4);
                    if flip > 0.0 {
                        face.pop();
                    } else {
                        face.remove(0);
                    }
                }
                mesh.face(&face, color(1.0));
            }
        }
    }
    mesh
}

pub struct Part {
    pub at: Vec3,
    pub turn: Quat,
}

impl Look {
    pub fn new(scene: &mut Scene) -> Self {
        Self {
            knit: [(11, 10), (6, 6), (3, 4)].map(|fine| scene.add_mesh(knit(fine, false))),
            open: [(11, 10), (5, 5)].map(|fine| scene.add_mesh(knit(fine, true))),
            purl: [purl((9, 8)), purl((4, 5))].map(|m| scene.add_mesh(m)),
            hairs: scene.add_mesh(hairs()),
            turns: [turn(0.125, (64, 9)), turn(0.032, (72, 6))].map(|m| scene.add_mesh(m)),
            rope: scene.add_mesh({
                let mut mesh = Mesh::default();
                yarn(&mut mesh, |t| Vec3::Y * t, |_| 1.0, 4.7, (4, 9), |_| 1.0);
                mesh
            }),
            ball: scene.add_mesh(Mesh::sphere(20)),
            pompom: scene.add_mesh(pompom()),
            rod: scene.add_mesh(Mesh::cylinder(14)),
            cone: scene.add_mesh(cone()),
            cube: scene.add_mesh(Mesh::cube()),
            button: scene.add_mesh(button()),
        }
    }

    fn made(&self, mesh: MeshId, transform: Mat4, color: Vec3, surface: u8) -> Instance {
        Instance {
            color,
            surface,
            glow: GLOW,
            ..Instance::new(mesh, transform, 1)
        }
    }

    /// A stitch, in as much detail as can be seen from `far` away.
    pub fn stitch(&self, p: &Place, color: Vec3, far: f32, into: &mut Vec<Instance>) {
        let size = p.right.length();
        let looks = size / far.max(0.1);
        let fine = usize::from(looks < 0.0195) + usize::from(looks < 0.0115);
        let mesh = match p.face {
            Face::Knit => self.knit[fine],
            Face::Purl => self.purl[fine.min(1)],
            Face::Open => self.open[fine.min(1)],
        };
        let place = Mat4::from_cols(
            p.right.extend(0.0),
            p.up.extend(0.0),
            p.out.extend(0.0),
            p.at.extend(1.0),
        );
        let mut stitch = self.made(mesh, place, color, WOOL);
        stitch.shadow = far < 34.0;
        into.push(stitch);
        if fine == 0 {
            let mut hairs = self.made(self.hairs, place, color * 1.15, WOOL);
            hairs.shadow = false;
            into.push(hairs);
        }
    }

    /// A stitch too small to need any detail.
    pub fn small(
        &self,
        at: Vec3,
        right: Vec3,
        up: Vec3,
        out: Vec3,
        color: Vec3,
        _object: u32,
    ) -> Instance {
        let place = Mat4::from_cols(
            right.extend(0.0),
            up.extend(0.0),
            out.extend(0.0),
            at.extend(1.0),
        );
        self.made(self.knit[2], place, color, WOOL)
    }

    /// Yarn along a line of points, the colours running along it.
    pub fn strand(
        &self,
        points: &[Vec3],
        thick: f32,
        color: impl Fn(usize) -> Vec3,
        into: &mut Vec<Instance>,
    ) {
        for (i, pair) in points.windows(2).enumerate() {
            let way = pair[1] - pair[0];
            let long = way.length();
            if long < 1e-4 {
                continue;
            }
            let turn = Quat::from_rotation_arc(Vec3::Y, way / long);
            let place = Mat4::from_scale_rotation_translation(
                vec3(thick, long * 1.04, thick),
                turn,
                pair[0],
            );
            into.push(self.made(self.rope, place, color(i), WOOL));
        }
    }

    pub fn pompom(&self, at: Vec3, size: f32, color: Vec3, into: &mut Vec<Instance>) {
        let place = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(size));
        into.push(self.made(self.pompom, place, color, WOOL));
    }

    /// A wooden needle from its point to its knob.
    pub fn needle(&self, point: Vec3, end: Vec3, thick: f32, into: &mut Vec<Instance>) {
        let way = end - point;
        let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize());
        let wood = vec3(0.62, 0.36, 0.17);
        let tip = thick * 5.0;
        let mut add = |mesh, at: Vec3, scale: Vec3, turn: Quat, color| {
            let place = Mat4::from_scale_rotation_translation(scale, turn, at);
            into.push(self.made(mesh, place, color, HARD));
        };
        let start = point + way.normalize() * tip;
        let long = way.length() - tip;
        add(self.rod, start, vec3(thick, long, thick), turn, wood);
        let back = turn * Quat::from_rotation_x(PI);
        add(self.cone, start, vec3(thick, tip, thick), back, wood);
        add(
            self.ball,
            end,
            Vec3::splat(thick * 2.3),
            turn,
            vec3(0.55, 0.06, 0.05),
        );
    }

    pub fn button(&self, part: Part, size: f32, color: Vec3, into: &mut Vec<Instance>) {
        let place = Mat4::from_rotation_translation(part.turn, part.at)
            * Mat4::from_scale(Vec3::splat(size));
        into.push(self.made(self.button, place, color, HARD));
        for (x, y) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)] {
            let hole = Mat4::from_translation(vec3(x * 0.24, y * 0.24, 0.0))
                * Mat4::from_scale(vec3(0.11, 0.11, 0.13));
            into.push(self.made(self.ball, place * hole, Vec3::splat(0.02), HARD));
        }
    }

    /// A ball of yarn, wound from the inside out. `yarn` gives the dye at a
    /// distance from its end.
    fn wound(
        &self,
        middle: Vec3,
        turn: Quat,
        count: usize,
        yarn: impl Fn(usize) -> Vec3,
        into: &mut Vec<Instance>,
    ) {
        let r = size_of_ball(count);
        let thin = r > 1.5;
        // How much yarn one turn takes, and how many turns can be seen.
        let (each, most) = if thin {
            (count / 230 + 1, 150)
        } else {
            ((count / 60).clamp(1, 5), 64)
        };
        let core = Mat4::from_translation(middle) * Mat4::from_scale(Vec3::splat(r * 0.97));
        into.push(self.made(self.ball, core, yarn(0) * 0.35, WOOL));
        let turns = count / each;
        for k in 0..turns.min(most) {
            let number = (turns - k) as i32;
            // The same turn always lies the same way.
            let way = Quat::from_euler(
                glam::EulerRot::YXZ,
                number as f32 * 2.399_963,
                0.35 + hash(number, 5) * 2.4,
                0.0,
            );
            let size = r * (1.0 - k as f32 * 0.0011);
            let place =
                Mat4::from_scale_rotation_translation(Vec3::splat(size), turn * way, middle);
            let mesh = self.turns[usize::from(thin)];
            into.push(self.made(mesh, place, yarn(k * each), WOOL));
        }
    }

    /// You: a sheep whose fleece is the yarn it has.
    pub fn sheep(&self, s: &Sheep, yarn: impl Fn(usize) -> Vec3, into: &mut Vec<Instance>) {
        let r = size_of_ball(s.yarn);
        let scale = 0.75 + r * 0.45;
        let leg = 0.34 * scale;
        let turn = Quat::from_rotation_y(s.facing);
        let swing = (s.steps * 9.0).sin() * s.pace;
        let bob = (s.steps * 18.0).cos().abs() * 0.05 * s.pace;
        let middle = s.feet + Vec3::Y * (leg + r * 0.86 + bob);
        let dark = dye(CHARCOAL) * 1.3;
        for (x, z, way) in [
            (-1.0, -1.0, 1.0),
            (1.0, -1.0, -1.0),
            (-1.0, 1.0, -1.0),
            (1.0, 1.0, 1.0),
        ] {
            let hip = middle + turn * vec3(x * r * 0.42, -r * 0.62, z * r * 0.42);
            let foot = s.feet + turn * vec3(x * r * 0.44, 0.03, z * r * 0.44 + way * swing * 0.2);
            self.strand(&[hip, foot], 0.075 * scale, |_| dark, into);
        }
        if s.yarn < 5 {
            // Shorn, and a little cold.
            let shiver = (s.steps * 40.0 + s.time * 45.0).sin() * 0.006;
            let skin = dye(ROSE).lerp(dye(CREAM), 0.6);
            let body = vec3(0.31, 0.44, 0.31);
            let lie = turn * Quat::from_rotation_x(-PI * 0.5);
            for r in 0..9 {
                let a = (r as f32 + 0.5) / 9.0 * PI - PI * 0.5;
                let around = ((a.cos() * 15.0) as usize).max(4);
                for c in 0..around {
                    let b = -(c as f32) / around as f32 * TAU;
                    let out = vec3(a.cos() * b.cos(), a.sin(), a.cos() * b.sin());
                    let up = vec3(-a.sin() * b.cos(), a.cos(), -a.sin() * b.sin());
                    let place = Place {
                        at: middle + Vec3::X * shiver + lie * (out * body),
                        right: lie * up.cross(out) * 0.15,
                        up: lie * up * 0.16,
                        out: lie * out * 0.15,
                        face: Face::Knit,
                    };
                    self.stitch(&place, skin, 9.0, into);
                }
            }
        } else {
            self.wound(middle, turn, s.yarn, &yarn, into);
        }
        let nod = (s.time * 1.7).sin() * 0.03 - s.call * 0.45;
        let head = middle + turn * vec3(0.0, r * 0.38, -(r * 0.86 + 0.20 * scale));
        let face = turn * Quat::from_rotation_x(-0.45 - nod);
        let mut add = |mesh, at: Vec3, size: Vec3, tilt: Quat, color, surface| {
            let place = Mat4::from_scale_rotation_translation(
                size * scale * 1.15,
                face * tilt,
                head + face * (at * scale * 1.15),
            );
            into.push(self.made(mesh, place, color, surface));
        };
        let none = Quat::IDENTITY;
        add(
            self.ball,
            Vec3::ZERO,
            vec3(0.19, 0.20, 0.30),
            none,
            dark * 1.5,
            WOOL,
        );
        add(
            self.ball,
            vec3(0.0, -0.05, -0.2),
            vec3(0.14, 0.13, 0.16),
            none,
            dark * 2.4,
            WOOL,
        );
        for x in [-1.0, 1.0] {
            let droop = Quat::from_rotation_z(-x * (0.35 + s.call * 0.5));
            let ear = vec3(0.17, 0.05, 0.09);
            add(
                self.ball,
                vec3(x * 0.27, 0.08, 0.08),
                ear,
                droop,
                dark * 1.8,
                WOOL,
            );
            let eye = vec3(x * 0.145, 0.07, -0.13);
            add(
                self.ball,
                eye,
                Vec3::splat(0.066),
                none,
                Vec3::splat(0.9),
                HARD,
            );
            // They blink now and then.
            let open = if (s.time * 0.37).fract() > 0.97 {
                0.1
            } else {
                1.0
            };
            let pupil = eye + vec3(x * 0.022, 0.0, -0.046);
            let size = vec3(0.034, 0.040 * open, 0.034);
            add(self.ball, pupil, size, none, Vec3::splat(0.012), HARD);
        }
        add(
            self.pompom,
            vec3(0.0, 0.2, 0.08),
            Vec3::splat(0.19),
            none,
            dye(CREAM),
            WOOL,
        );
        let tail = middle + turn * vec3(0.0, r * 0.1, r * 1.02);
        self.pompom(tail, 0.17 * scale, dye(CREAM), into);
    }

    pub fn moth(&self, at: Vec3, time: f32, full: f32, into: &mut Vec<Instance>) {
        let body = 0.13 + full * 0.16;
        for (k, color) in [(0, dye(GREY)), (1, dye(OAT)), (2, dye(GREY))] {
            let part = at + vec3(0.0, -(k as f32) * body * 0.7, 0.0);
            self.pompom(part, body * (1.1 - k as f32 * 0.12), color, into);
        }
        let flap = (time * 22.0).sin() * 0.7 + 0.25;
        for side in [-1.0, 1.0] {
            let turn = Quat::from_rotation_y(side * flap) * Quat::from_rotation_z(side * 0.25);
            for r in 0..5 {
                let across = [2, 3, 4, 3, 2][r as usize];
                for c in 0..across {
                    let eye = r == 2 && c == 2;
                    let edge = c == across - 1;
                    let color = if eye {
                        CHARCOAL
                    } else if edge {
                        MUSTARD
                    } else {
                        CREAM
                    };
                    let g = 0.15;
                    let from = vec3(side * (0.13 + c as f32 * g), r as f32 * g - 0.38, 0.0);
                    let place = Place {
                        at: at + turn * from,
                        right: turn * Vec3::X * g,
                        up: turn * Vec3::Y * g,
                        out: turn * Vec3::Z * g,
                        face: Face::Knit,
                    };
                    self.stitch(&place, dye(color), 12.0, into);
                }
            }
            let feeler = [0.0, 0.5, 1.0].map(|t: f32| {
                at + vec3(side * (0.05 + 0.16 * t), 0.08 + 0.3 * t - 0.1 * t * t, 0.05)
            });
            self.strand(&feeler, 0.014, |_| dye(CHARCOAL), into);
        }
    }

    /// A flower on a stalk. `open` runs from a bud to full bloom.
    pub fn flower(
        &self,
        root: Vec3,
        height: f32,
        open: f32,
        kind: usize,
        into: &mut Vec<Instance>,
    ) {
        let sway = |t: f32| {
            vec3(
                (t * 3.0 + root.z).sin() * 0.16,
                0.0,
                (t * 2.0 + root.x).cos() * 0.12,
            ) * (1.0 - t)
        };
        let top = root.with_y(height);
        let points: Vec<Vec3> = (0..=8)
            .map(|k| root.lerp(top, k as f32 / 8.0) + sway(k as f32 / 8.0))
            .collect();
        self.strand(&points, 0.07, |_| dye(land::MOSS), into);
        let petal = dye([ROSE, CREAM, land::RED, MUSTARD][kind % 4]);
        for k in 0..7 {
            let turn = Quat::from_rotation_y(k as f32 / 7.0 * TAU)
                * Quat::from_rotation_x(-0.25 - open * 1.15);
            let g = 0.24 + 0.16 * open;
            let place = Place {
                at: top + turn * vec3(0.0, 0.62 * g, 0.03),
                right: turn * Vec3::X * g,
                up: turn * Vec3::Y * g * 1.1,
                out: turn * Vec3::Z * g,
                face: Face::Knit,
            };
            self.stitch(&place, petal, 9.0, into);
        }
        let heart = dye(if kind % 4 == 3 { land::RUST } else { MUSTARD });
        self.pompom(top + Vec3::Y * 0.06, 0.08 + 0.09 * open, heart, into);
    }

    /// The real window, and the sill that all of this lies on.
    pub fn window(&self, middle: f32, light: Vec3, into: &mut Vec<Instance>) {
        let mut add = |at: Vec3, size: Vec3, color, surface| {
            let place = Mat4::from_translation(at) * Mat4::from_scale(size);
            let mut part = self.made(self.cube, place, color, surface);
            part.shadow = false;
            if surface == PANE {
                part.glow = 1.0;
            }
            into.push(part);
        };
        let paint = vec3(0.80, 0.74, 0.66);
        for x in 0..8 {
            for y in 0..2 {
                let at = vec3(
                    middle + (x as f32 - 3.5) * 22.0,
                    10.0 + y as f32 * 24.0,
                    -34.0,
                );
                let low = if y == 0 { 0.82 } else { 1.0 };
                add(at, vec3(20.0, 22.0, 0.2), light * low, PANE);
            }
        }
        for x in 0..9 {
            let wide = if x == 4 { 3.2 } else { 2.2 };
            let at = vec3(middle + (x as f32 - 4.0) * 22.0, 20.0, -33.0);
            add(at, vec3(wide, 52.0, 1.6), paint, HARD);
        }
        for y in [-2.0, 22.0, 46.0] {
            add(vec3(middle, y, -33.0), vec3(180.0, 2.4, 1.8), paint, HARD);
        }
        let wood = vec3(0.45, 0.24, 0.12);
        add(vec3(middle, -5.2, -6.0), vec3(400.0, 2.0, 60.0), wood, WOOD);
    }
}

pub struct Sheep {
    pub feet: Vec3,
    pub facing: f32,
    pub yarn: usize,
    pub steps: f32,
    pub pace: f32,
    pub time: f32,
    /// How much of a baa it is in the middle of.
    pub call: f32,
}

/// The radius of a fleece made of this much yarn.
pub fn size_of_ball(yarn: usize) -> f32 {
    (0.06 + yarn as f32 * 0.00145).cbrt()
}

/// A row of a pattern: for each stitch, how far across it is and how far it stands
/// out, which way it leans, its face and its size. A cable takes more yarn, and lace less.
fn row(pattern: Pattern, n: usize) -> Vec<(f32, f32, f32, Face, f32)> {
    let plain = |face, out| (0..7).map(move |k| (k as f32 - 3.0, out, 0.0, face, 1.0));
    match pattern {
        Pattern::Plain | Pattern::Whole => plain(Face::Knit, 0.0).collect(),
        Pattern::Rib => (0..7)
            .map(|k| match k % 2 {
                0 => (k as f32 - 3.0, 0.16, 0.0, Face::Knit, 1.12),
                _ => (k as f32 - 3.0, -0.2, 0.0, Face::Purl, 1.0),
            })
            .collect(),
        Pattern::Lace => (0..4)
            .map(|k| {
                let odd = (n % 2) as f32 * 2.0 - 1.0;
                let lean = odd * if k % 2 == 0 { 0.6 } else { -0.6 };
                ((k as f32 - 1.5) * 1.85, 0.0, lean, Face::Open, 1.3)
            })
            .collect(),
        Pattern::Cable => {
            let mut all: Vec<_> = plain(Face::Purl, -0.15).collect();
            for (middle, hand) in [(-1.75, 1.0), (1.75, -1.0)] {
                for strand in [0.0, PI] {
                    let (sin, cos) = (n as f32 * PI / 4.0 + strand).sin_cos();
                    let lean = (cos * hand * 0.95 * PI / 4.0).atan();
                    let across = middle + sin * hand * 0.95;
                    all.push((across, 0.42 + cos * 0.3, lean, Face::Open, 1.5));
                }
            }
            all
        }
    }
}

/// How much yarn a row takes.
pub fn cost(pattern: Pattern) -> usize {
    row(pattern, 0).len()
}

/// Where a stitch of a row goes, in the order they are worked.
pub fn stitch_of(
    pattern: Pattern,
    n: usize,
    k: usize,
    at: Vec3,
    up: Vec3,
    right: Vec3,
    size: f32,
) -> Place {
    let all = row(pattern, n);
    let k = if n % 2 == 1 { all.len() - 1 - k } else { k };
    let (across, stands, lean, face, large) = all[k];
    let out = right.cross(up);
    let (sin, cos) = lean.sin_cos();
    Place {
        at: at + (right * across + out * stands) * size,
        right: (right * cos - up * sin) * size * large,
        up: (up * cos + right * sin) * size * large,
        out: out * size * large,
        face,
    }
}

impl Look {
    /// A sample of a pattern, hung on a needle where it can be learnt.
    pub fn swatch(&self, pattern: Pattern, at: Vec3, time: f32, into: &mut Vec<Instance>) {
        let size = 0.15;
        let sway = Quat::from_rotation_y((time * 1.1).sin() * 0.25);
        let (right, up) = (sway * Vec3::X, Vec3::Y);
        let color = dye([CREAM, land::RED, CREAM, MUSTARD][pattern as usize]);
        for n in 0..9 {
            let middle = at + up * (1.35 + n as f32 * size);
            for k in 0..cost(pattern) {
                let place = stitch_of(pattern, n, k, middle, up, right, size);
                self.stitch(&place, color, 7.0, into);
            }
        }
        let top = at + up * (1.4 + 9.0 * size);
        self.needle(top - right * 0.85, top + right * 0.75, 0.035, into);
        self.needle(
            at - Vec3::Y * 0.2,
            top + Vec3::Y * 0.25 - sway * Vec3::Z * 0.12,
            0.04,
            into,
        );
    }
}

/// Moves a stitch, as when something treads on it or it has just been made.
pub fn moved(p: &Place, by: Vec3, scale: f32) -> Place {
    Place {
        at: p.at + by,
        right: p.right * scale,
        up: p.up * scale,
        out: p.out * scale,
        face: p.face,
    }
}

pub const fn tune(a: Vec3, b: f32) -> Vec4 {
    Vec4::new(a.x, a.y, a.z, b)
}

/// The width of what is knitted.
pub const HALF: f32 = 3.5 * GAUGE;

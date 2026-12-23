//! Shapes and people to build scenes from, in ink and paper.

use std::f32::consts::TAU;

use glam::{Mat3, Mat4, Quat, Vec3, vec3};
use winter::render::{Instance, Mesh, MeshId, Scene};

use crate::letters::Letters;

/// Surfaces that keep their own colour. See `look.wgsl`.
const FLAT: u8 = 1;
pub const WINDOW: u8 = 2;
pub const PAPER: Vec3 = vec3(0.90, 0.88, 0.82);
pub const INK: Vec3 = vec3(0.010, 0.010, 0.013);
pub const RED: Vec3 = vec3(0.78, 0.012, 0.016);

#[derive(Clone, Debug)]
pub struct Shapes {
    cube: MeshId,
    ball: MeshId,
    rod: MeshId,
    cone: MeshId,
    /// Narrower at the top, for skirts and shades.
    bell: MeshId,
    /// A square facing +Z, seen from there only.
    pane: MeshId,
    /// A square and a disc seen from both sides.
    card: MeshId,
    disc: MeshId,
    shard: MeshId,
    triangle: MeshId,
    drop: MeshId,
    burst: MeshId,
    pub letters: Letters,
}

fn turned(profile: &[(f32, f32)], sides: usize) -> Mesh {
    let mut mesh = Mesh::default();
    let at = |k: usize, (r, y): (f32, f32)| {
        let (sin, cos) = (k as f32 / sides as f32 * TAU).sin_cos();
        vec3(cos * r, y, sin * r)
    };
    for pair in profile.windows(2) {
        for k in 0..sides {
            let corners = [
                at(k, pair[0]),
                at(k, pair[1]),
                at(k + 1, pair[1]),
                at(k + 1, pair[0]),
            ];
            // One side has no length at a point.
            if pair[0].0 < 1e-4 {
                mesh.face(&corners[..3], [255; 4].map(|c| c * u8::from(c > 0)));
            } else if pair[1].0 < 1e-4 {
                mesh.face(&[corners[0], corners[1], corners[3]], [255; 4]);
            } else {
                mesh.face(&corners, [255; 4]);
            }
        }
    }
    for vertex in &mut mesh.vertices {
        vertex.color[3] = 0;
    }
    mesh
}

impl Shapes {
    pub fn new(scene: &mut Scene) -> Self {
        let white = [255, 255, 255, 0];
        let square = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
        let square = square.map(|(x, y)| vec3(x, y, 0.0));
        let mut pane = Mesh::default();
        pane.face(&square, white);
        let mut card = pane.clone();
        card.two_sided = true;
        let mut disc = Mesh::default();
        let circle = (0..32).map(|k| {
            let (sin, cos) = (k as f32 / 32.0 * TAU).sin_cos();
            vec3(cos, sin, 0.0)
        });
        disc.face(&circle.collect::<Vec<_>>(), white);
        disc.two_sided = true;
        let mut shard = Mesh::default();
        shard.face(
            &[
                vec3(-0.5, 0.0, 0.0),
                vec3(0.4, -0.2, 0.0),
                vec3(0.1, 0.6, 0.1),
            ],
            white,
        );
        shard.two_sided = true;
        let mut triangle = Mesh::default();
        triangle.face(&[Vec3::ZERO, Vec3::X, Vec3::Y], white);
        triangle.two_sided = true;
        let mut burst = Mesh::default();
        let spike = |k: usize| {
            let (sin, cos) = (k as f32 / 26.0 * TAU).sin_cos();
            let r = if k.is_multiple_of(2) {
                1.0 + (k * 7 % 5) as f32 * 0.08
            } else {
                0.62
            };
            vec3(cos * r, sin * r, 0.0)
        };
        for k in 0..26 {
            burst.face(&[Vec3::ZERO, spike(k), spike(k + 1)], white);
        }
        burst.two_sided = true;
        Self {
            cube: scene.add_mesh(Mesh::cube()),
            ball: scene.add_mesh(Mesh::sphere(18)),
            rod: scene.add_mesh(Mesh::cylinder(14)),
            cone: scene.add_mesh(turned(&[(1.0, 0.0), (0.0, 1.0)], 12)),
            bell: scene.add_mesh(turned(&[(1.0, 0.0), (0.55, 1.0), (0.0, 1.0)], 16)),
            pane: scene.add_mesh(pane),
            card: scene.add_mesh(card),
            disc: scene.add_mesh(disc),
            shard: scene.add_mesh(shard),
            triangle: scene.add_mesh(triangle),
            drop: scene.add_mesh(turned(&[(0.0, 0.0), (1.0, 0.12), (0.0, 1.0)], 5)),
            burst: scene.add_mesh(burst),
            letters: Letters::new(scene),
        }
    }
}

/// How a person is held: joints as places relative to the ground they stand on.
/// Forwards is -Z.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub hip: Vec3,
    pub neck: Vec3,
    pub hands: [Vec3; 2],
    pub feet: [Vec3; 2],
}

const fn pose(
    hip: [f32; 3],
    neck: [f32; 3],
    l: [f32; 3],
    r: [f32; 3],
    f: [f32; 3],
    g: [f32; 3],
) -> Pose {
    Pose {
        hip: Vec3::from_array(hip),
        neck: Vec3::from_array(neck),
        hands: [Vec3::from_array(l), Vec3::from_array(r)],
        feet: [Vec3::from_array(f), Vec3::from_array(g)],
    }
}

pub const STAND: Pose = pose(
    [0.0, 0.92, 0.0],
    [0.0, 1.48, 0.0],
    [-0.3, 0.8, -0.08],
    [0.3, 0.8, -0.08],
    [-0.13, 0.0, 0.0],
    [0.13, 0.0, 0.0],
);
pub const WALK: Pose = pose(
    [0.0, 0.9, 0.0],
    [0.0, 1.45, -0.12],
    [-0.3, 0.86, -0.32],
    [0.3, 0.9, 0.26],
    [-0.12, 0.03, 0.36],
    [0.12, 0.0, -0.38],
);
pub const SIT: Pose = pose(
    [0.0, 0.52, 0.1],
    [0.0, 1.08, 0.24],
    [-0.42, 0.62, -0.18],
    [0.42, 0.62, -0.18],
    [-0.15, 0.0, -0.45],
    [0.15, 0.0, -0.45],
);
pub const LIE: Pose = pose(
    [0.0, 0.16, 0.0],
    [0.0, 0.16, 0.58],
    [-0.72, 0.06, 0.75],
    [0.62, 0.06, 0.2],
    [-0.42, 0.06, -0.72],
    [0.2, 0.1, -0.86],
);
pub const FALL: Pose = pose(
    [0.0, 0.95, 0.0],
    [0.0, 1.2, -0.48],
    [-0.66, 1.55, -0.7],
    [0.66, 1.4, -0.75],
    [-0.25, 0.7, 0.75],
    [0.25, 0.25, 0.7],
);
pub const SHOCK: Pose = pose(
    [0.0, 1.0, 0.0],
    [0.0, 1.56, 0.02],
    [-0.75, 1.9, 0.0],
    [0.75, 1.75, 0.0],
    [-0.45, 0.12, 0.0],
    [0.42, 0.25, 0.0],
);
pub const AIM: Pose = pose(
    [0.0, 0.9, 0.05],
    [0.0, 1.45, 0.02],
    [0.05, 1.62, -0.62],
    [0.12, 1.6, -0.6],
    [-0.22, 0.0, -0.22],
    [0.2, 0.0, 0.28],
);
pub const CALL: Pose = pose(
    [0.0, 0.92, 0.0],
    [0.0, 1.48, 0.0],
    [-0.26, 1.62, -0.06],
    [0.34, 1.0, -0.2],
    [-0.13, 0.0, 0.0],
    [0.13, 0.0, 0.0],
);
pub const RUN: Pose = pose(
    [0.0, 0.92, 0.0],
    [0.0, 1.38, -0.3],
    [-0.34, 1.05, -0.5],
    [0.34, 1.0, 0.3],
    [-0.12, 0.45, 0.62],
    [0.12, 0.05, -0.5],
);
pub const JUMP: Pose = pose(
    [0.0, 1.05, 0.05],
    [0.0, 1.58, 0.12],
    [-0.6, 1.95, -0.1],
    [0.6, 1.95, -0.1],
    [-0.3, 0.35, -0.1],
    [0.3, 0.2, -0.05],
);
pub const HOLD: Pose = pose(
    [0.0, 0.92, 0.0],
    [0.0, 1.48, 0.0],
    [-0.28, 1.25, -0.32],
    [0.28, 1.3, -0.34],
    [-0.15, 0.0, 0.05],
    [0.15, 0.0, -0.05],
);
pub const PLAY: Pose = pose(
    [0.0, 0.52, 0.1],
    [0.0, 1.06, -0.02],
    [-0.25, 0.86, -0.5],
    [0.25, 0.86, -0.5],
    [-0.15, 0.0, -0.3],
    [0.15, 0.0, -0.3],
);

impl Pose {
    pub fn to(self, other: Self, t: f32) -> Self {
        let mix = |a: Vec3, b: Vec3| a.lerp(b, t);
        Self {
            hip: mix(self.hip, other.hip),
            neck: mix(self.neck, other.neck),
            hands: [0, 1].map(|i| mix(self.hands[i], other.hands[i])),
            feet: [0, 1].map(|i| mix(self.feet[i], other.feet[i])),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hat {
    None,
    Fedora,
    Cloche,
    Cap,
    Topper,
    Hair,
}

/// How pale each part is, from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Clothes {
    pub coat: f32,
    pub legs: f32,
    pub hat: Hat,
    pub hat_shade: f32,
    /// How long the coat is, from the hip down.
    pub skirt: f32,
    pub tie: bool,
}

pub const DETECTIVE: Clothes = Clothes {
    coat: 1.0,
    legs: 0.0,
    hat: Hat::Fedora,
    hat_shade: 1.0,
    skirt: 0.5,
    tie: true,
};

/// A place, a turn about the vertical, and how far it leans.
pub fn placed(at: Vec3, yaw: f32) -> Mat4 {
    Mat4::from_translation(at) * Mat4::from_rotation_y(yaw)
}

/// Fills a scene with instances.
pub struct Draw<'a> {
    pub shapes: &'a Shapes,
    pub all: &'a mut Vec<Instance>,
    /// Lines are drawn between things that differ in this.
    object: u32,
    /// How much light there is where there is none.
    pub ambient: f32,
    pub origin: Mat4,
}

impl<'a> Draw<'a> {
    pub fn new(shapes: &'a Shapes, all: &'a mut Vec<Instance>) -> Self {
        Self {
            shapes,
            all,
            object: 1,
            ambient: 0.1,
            origin: Mat4::IDENTITY,
        }
    }

    /// Begins another thing, so that there is a line around it.
    pub fn next(&mut self) -> &mut Self {
        self.object += 1;
        self
    }

    fn put(&mut self, mesh: MeshId, transform: Mat4, pale: f32) -> &mut Instance {
        self.all.push(Instance {
            color: vec3(pale, 1.0, 0.0),
            glow: self.ambient,
            ..Instance::new(mesh, self.origin * transform, self.object)
        });
        self.all.last_mut().expect("just added")
    }

    pub fn flat(&mut self, mesh: MeshId, transform: Mat4, color: Vec3) -> &mut Instance {
        self.all.push(Instance {
            color,
            surface: FLAT,
            glow: 1.0,
            shadow: false,
            ..Instance::new(mesh, self.origin * transform, self.object)
        });
        self.all.last_mut().expect("just added")
    }

    pub fn cube(&mut self, at: Mat4, middle: Vec3, size: Vec3, pale: f32) -> &mut Instance {
        let to = at * Mat4::from_translation(middle) * Mat4::from_scale(size);
        self.put(self.shapes.cube, to, pale)
    }

    pub fn boxed(&mut self, middle: Vec3, size: Vec3, pale: f32) -> &mut Instance {
        self.cube(Mat4::IDENTITY, middle, size, pale)
    }

    pub fn ball(&mut self, at: Mat4, middle: Vec3, size: Vec3, pale: f32) -> &mut Instance {
        let to = at * Mat4::from_translation(middle) * Mat4::from_scale(size);
        self.put(self.shapes.ball, to, pale)
    }

    fn between(a: Vec3, b: Vec3, r: f32) -> Mat4 {
        let along = b - a;
        let turn = Quat::from_rotation_arc(Vec3::Y, along.normalize_or(Vec3::Y));
        let size = vec3(r, along.length().max(1e-4), r);
        Mat4::from_scale_rotation_translation(size, turn, a)
    }

    pub fn rod(&mut self, at: Mat4, a: Vec3, b: Vec3, r: f32, pale: f32) -> &mut Instance {
        self.put(self.shapes.rod, at * Self::between(a, b, r), pale)
    }

    pub fn cone(&mut self, at: Mat4, a: Vec3, b: Vec3, r: f32, pale: f32) -> &mut Instance {
        self.put(self.shapes.cone, at * Self::between(a, b, r), pale)
    }

    pub fn bell(&mut self, at: Mat4, a: Vec3, b: Vec3, r: f32, pale: f32) -> &mut Instance {
        self.put(self.shapes.bell, at * Self::between(a, b, r), pale)
    }

    pub fn shard(&mut self, to: Mat4, pale: f32) -> &mut Instance {
        self.put(self.shapes.shard, to, pale)
    }

    /// Between three corners, and seen from both sides.
    pub fn triangle(&mut self, at: Mat4, [a, b, c]: [Vec3; 3], pale: f32) {
        let (x, y) = (b - a, c - a);
        let turn = Mat3::from_cols(x, y, x.cross(y).normalize());
        let to = at * Mat4::from_translation(a) * Mat4::from_mat3(turn);
        self.put(self.shapes.triangle, to, pale);
    }

    pub fn thread(&mut self, a: Vec3, b: Vec3, r: f32, color: Vec3) {
        self.flat(self.shapes.rod, Self::between(a, b, r), color);
    }

    pub fn arrow(&mut self, at: Vec3, way: Vec3, size: f32, color: Vec3) {
        let to = Self::between(at - way * size * 1.4, at + way * size * 1.4, size);
        self.flat(self.shapes.cone, to, color);
    }

    pub fn disc(&mut self, to: Mat4, color: Vec3) {
        self.flat(self.shapes.disc, to, color);
    }

    pub fn card(&mut self, to: Mat4, color: Vec3) -> &mut Instance {
        self.flat(self.shapes.card, to, color)
    }

    pub fn burst(&mut self, to: Mat4, color: Vec3) {
        self.flat(self.shapes.burst, to, color);
    }

    /// A round pool of something, flat on the ground.
    pub fn pool(&mut self, at: Vec3, wide: f32, deep: f32, pale: f32) {
        let flat = Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        let size = Mat4::from_scale(vec3(wide, deep, 1.0));
        let to = Mat4::from_translation(at) * flat * size;
        self.put(self.shapes.disc, to, pale).shadow = false;
    }

    /// A streak that comes to a point at both ends.
    pub fn streak(&mut self, a: Vec3, b: Vec3, r: f32, color: Vec3) {
        self.flat(self.shapes.drop, Self::between(a, b, r), color);
    }

    /// A wall seen from one side, from a corner along two of its edges.
    pub fn wall(&mut self, corner: Vec3, along: Vec3, up: Vec3, pale: f32) -> &mut Instance {
        let normal = along.cross(up).normalize();
        let turn = Mat4::from_mat3(Mat3::from_cols(along, up, normal));
        let to = Mat4::from_translation(corner + (along + up) * 0.5) * turn;
        self.put(self.shapes.pane, to, pale)
    }

    /// A wall with an opening, given in metres along and up from the corner.
    pub fn wall_with(&mut self, corner: Vec3, along: Vec3, up: Vec3, hole: [f32; 4], pale: f32) {
        let (a, u) = (along.normalize(), up.normalize());
        let (long, high) = (along.length(), up.length());
        let [x0, y0, x1, y1] = hole;
        for [l, b, r, t] in [
            [0.0, 0.0, long, y0],
            [0.0, y1, long, high],
            [0.0, y0, x0, y1],
            [x1, y0, long, y1],
        ] {
            if r - l > 1e-3 && t - b > 1e-3 {
                self.wall(corner + a * l + u * b, a * (r - l), u * (t - b), pale);
            }
        }
    }

    /// Letters that stand in the scene, facing +Z of `to`, around its middle.
    pub fn sign(&mut self, text: &str, to: Mat4, high: f32, color: Vec3, back: Option<Vec3>) {
        let unit = high / 6.0;
        let wide = self.shapes.letters.width(text);
        for letter in self.shapes.letters.place(text) {
            let hop = (letter.at.x * 1.7).sin() * 0.35 * f32::from(back.is_some());
            let at = letter.at.extend(0.0) + vec3(-wide * 0.5, -3.0 + hop, 0.0);
            let to = to * Mat4::from_scale(Vec3::splat(unit)) * Mat4::from_translation(at);
            self.flat(letter.mesh, to, color);
            if let Some(back) = back {
                let behind = Mat4::from_translation(Vec3::NEG_Z * 0.25);
                self.flat(letter.outline, to * behind, back);
            }
        }
    }

    fn limb(&mut self, at: Mat4, [a, b]: [Vec3; 2], long: f32, bend: Vec3, r: f32, pale: f32) {
        // Two parts of equal length that meet at a joint.
        let half = (b - a) * 0.5;
        let spare = (long * long * 0.25 - half.length_squared()).max(0.0).sqrt();
        let off = bend - half * (bend.dot(half) / half.length_squared().max(1e-5));
        let joint = a + half + off.normalize_or_zero() * spare;
        self.rod(at, a, joint, r, pale);
        self.rod(at, joint, b, r * 0.85, pale);
        self.ball(at, joint, Vec3::splat(r), pale);
    }

    pub fn person(&mut self, at: Mat4, pose: Pose, clothes: Clothes) {
        self.next();
        // Whoever matters is seen, light or no light.
        let around = std::mem::replace(&mut self.ambient, 0.72);
        let Pose {
            hip,
            neck,
            hands,
            feet,
        } = pose;
        let spine = (neck - hip).normalize_or(Vec3::Y);
        let side = Vec3::X;
        let ahead = spine.cross(side).normalize_or(Vec3::NEG_Z);
        let legs = self.object;
        for (i, foot) in feet.into_iter().enumerate() {
            let s = i as f32 * 2.0 - 1.0;
            let ankle = foot + Vec3::Y * 0.09;
            self.limb(
                at,
                [hip + side * 0.1 * s, ankle],
                0.92,
                ahead,
                0.085,
                clothes.legs,
            );
            self.ball(
                at,
                foot + vec3(0.0, 0.055, -0.07),
                vec3(0.075, 0.055, 0.16),
                0.0,
            );
        }
        self.object = legs + 1;
        // The coat: shoulders, waist, and what hangs from it.
        let turn = Mat3::from_cols(side, spine, side.cross(spine));
        let part = |middle: Vec3| at * Mat4::from_translation(middle) * Mat4::from_mat3(turn);
        let long = (neck - hip).length();
        self.ball(
            part(hip.lerp(neck, 0.72)),
            Vec3::ZERO,
            vec3(0.235, long * 0.36, 0.145),
            clothes.coat,
        );
        self.ball(
            part(hip.lerp(neck, 0.3)),
            Vec3::ZERO,
            vec3(0.19, long * 0.42, 0.135),
            clothes.coat,
        );
        if clothes.skirt > 0.0 {
            let knees = (feet[0] + feet[1]) * 0.5;
            let down = (knees - hip).normalize_or(Vec3::NEG_Y);
            let hem = hip + down * clothes.skirt;
            let wide = 0.24 + clothes.skirt * if clothes.tie { 0.05 } else { 0.16 };
            self.bell(at, hem, hip.lerp(neck, 0.25), wide, clothes.coat);
        }
        self.object += 1;
        for (i, hand) in hands.into_iter().enumerate() {
            let s = i as f32 * 2.0 - 1.0;
            let shoulder = neck - spine * 0.09 + side * 0.2 * s;
            let bend = side * s * 0.6 - spine - ahead * 0.5;
            self.limb(at, [shoulder, hand], 0.62, bend, 0.068, clothes.coat);
            self.ball(at, hand, Vec3::splat(0.062), 1.0);
        }
        self.object += 1;
        let head = neck + spine * 0.2 + ahead * 0.02;
        self.rod(at, neck - spine * 0.05, head, 0.055, 1.0);
        self.ball(part(head), Vec3::ZERO, vec3(0.105, 0.14, 0.12), 1.0);
        for s in [-0.042, 0.042] {
            let eye = head + ahead * 0.108 + side * s + spine * 0.012;
            self.cube(part(eye), Vec3::ZERO, vec3(0.036, 0.022, 0.03), 0.0);
        }
        self.object += 1;
        let chest = hip.lerp(neck, 0.66) + ahead * 0.142;
        if clothes.tie {
            self.cube(
                part(chest),
                Vec3::ZERO,
                vec3(0.055, 0.3, 0.03),
                if clothes.coat > 0.5 { 0.0 } else { 1.0 },
            );
        }
        let crown = head + spine * 0.075;
        let shade = clothes.hat_shade;
        self.object += 1;
        match clothes.hat {
            Hat::None => {}
            Hat::Fedora => {
                let brim = crown - spine * 0.01;
                self.rod(part(brim), Vec3::ZERO, Vec3::Y * 0.018, 0.21, shade);
                self.bell(part(brim), Vec3::ZERO, Vec3::Y * 0.15, 0.135, shade);
                self.object += 1;
                self.rod(
                    part(brim),
                    Vec3::Y * 0.018,
                    Vec3::Y * 0.05,
                    0.134,
                    1.0 - shade.round(),
                );
            }
            Hat::Topper => {
                self.rod(part(crown), Vec3::ZERO, Vec3::Y * 0.02, 0.19, shade);
                self.rod(part(crown), Vec3::ZERO, Vec3::Y * 0.27, 0.12, shade);
            }
            Hat::Cap => {
                self.rod(
                    part(crown),
                    Vec3::NEG_Y * 0.02,
                    Vec3::Y * 0.07,
                    0.125,
                    shade,
                );
                self.cube(
                    part(crown + ahead * 0.13),
                    Vec3::ZERO,
                    vec3(0.16, 0.02, 0.12),
                    shade,
                );
            }
            Hat::Cloche => {
                self.ball(
                    part(crown - spine * 0.03 - ahead * 0.012),
                    Vec3::ZERO,
                    vec3(0.13, 0.13, 0.14),
                    shade,
                );
            }
            Hat::Hair => {
                self.ball(
                    part(crown - spine * 0.02 - ahead * 0.03),
                    Vec3::ZERO,
                    vec3(0.118, 0.1, 0.12),
                    shade,
                );
            }
        }
        self.ambient = around;
        self.next();
    }

    /// A cat, or a dog. `stretch` is 0 for one lying down and 1 for one in full leap.
    pub fn animal(&mut self, at: Mat4, size: f32, stretch: f32, dog: bool) {
        self.next();
        let pale = f32::from(u8::from(dog));
        let around = std::mem::replace(&mut self.ambient, if dog { 0.72 } else { 0.1 });
        let at = at * Mat4::from_scale(Vec3::splat(size));
        let up = 0.13 + 0.2 * stretch;
        let (rump, chest) = (
            vec3(0.0, up, 0.2 + 0.1 * stretch),
            vec3(0.0, up + 0.04 * stretch, -0.18 - 0.12 * stretch),
        );
        self.rod(at, rump, chest, 0.1, pale);
        self.ball(at, rump, vec3(0.115, 0.115, 0.13), pale);
        self.ball(at, chest, vec3(0.11, 0.115, 0.12), pale);
        let head = chest + vec3(0.0, 0.09 + 0.07 * stretch, -0.17);
        self.ball(at, head, vec3(0.09, 0.08, 0.095), pale);
        let nose = if dog { 0.09 } else { 0.05 };
        self.ball(
            at,
            head + vec3(0.0, -0.025, -0.05 - nose * 0.8),
            vec3(0.042, 0.035, nose),
            pale,
        );
        for s in [-1.0, 1.0] {
            let legs = self.object;
            self.object += 1;
            let eye = head + vec3(0.04 * s, 0.025, -0.082);
            self.ball(at, eye, Vec3::splat(0.016), 1.0 - pale).glow = 1.0;
            if dog {
                let ear = head + vec3(0.085 * s, 0.0, 0.02);
                self.ball(at, ear, vec3(0.022, 0.085, 0.045), 0.0);
                self.ball(
                    at,
                    head - vec3(0.0, 0.015, 0.05 + nose * 1.7),
                    Vec3::splat(0.02),
                    0.0,
                );
                let spot = rump.lerp(chest, 0.3 + 0.2 * s) + vec3(0.05 * s, 0.05, 0.0);
                self.ball(at, spot, Vec3::splat(0.078), 0.0);
            }
            self.object = legs;
            if !dog {
                let ear = head + vec3(0.055 * s, 0.05, 0.01);
                self.cone(at, ear, ear + vec3(0.02 * s, 0.1, 0.0), 0.035, pale);
            }
            let (front, back) = (0.36 * stretch, 0.36 * stretch);
            let foot = vec3(0.07 * s, 0.02, chest.z - 0.1 - front);
            self.rod(at, chest + Vec3::X * 0.06 * s, foot, 0.035, pale);
            let foot = vec3(0.07 * s, 0.02, rump.z + 0.05 + back);
            self.rod(at, rump + Vec3::X * 0.06 * s, foot, 0.04, pale);
        }
        let tail = rump + vec3(0.0, 0.05, 0.1);
        let bend = tail + vec3(0.06, 0.1 + 0.12 * stretch, 0.14);
        self.rod(at, tail, bend, 0.028, pale);
        self.rod(at, bend, bend + vec3(-0.05, 0.16, 0.06), 0.024, pale);
        self.ambient = around;
        self.next().next();
    }
}

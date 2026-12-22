//! Everything that can be drawn, cut from simple outlines.

use std::{collections::HashMap, f32::consts::TAU};

use glam::{Vec2, Vec3, vec2, vec3};
use winter::render::{Mesh, MeshId, Scene, Vertex};

use crate::law::{KINDS, Kind};

/// What things are made of, as `print.wgsl` numbers them.
pub mod made_of {
    pub const GROUND: u8 = 1;
    pub const CROWN: u8 = 2;
    pub const BARK: u8 = 3;
    pub const FLAME: u8 = 4;
    pub const WATER: u8 = 5;
    pub const STONE: u8 = 6;
    pub const FRAME: u8 = 7;
    pub const CLOTH: u8 = 8;
    pub const HAT: u8 = 9;
    pub const HILL: u8 = 10;
    pub const SKIN: u8 = 11;
    pub const CHIP: u8 = 12;
    pub const UNCUT: u8 = 13;
    pub const INK: u8 = 40;
    pub const PAPER: u8 = 41;
    pub const RED: u8 = 42;
    pub const BLUE: u8 = 43;
    pub const PLANK: u8 = 44;
}
use made_of::*;

/// Flat pieces laid over each other, each with what it is made of.
pub type Icon = Vec<(MeshId, u8)>;

pub struct Shapes {
    /// A square with sides of 1.
    pub ground: MeshId,
    pub crowns: [MeshId; 3],
    pub trunk: MeshId,
    pub flames: [MeshId; 2],
    pub pool: MeshId,
    pub stones: [MeshId; 3],
    pub post: MeshId,
    pub robe: MeshId,
    pub ball: MeshId,
    pub hat: MeshId,
    pub hill: MeshId,
    pub chip: MeshId,
    pub tuft: MeshId,
    pub cube: MeshId,
    pub square: MeshId,
    pub arrow: MeshId,
    pub icons: HashMap<Kind, Icon>,
    /// Each letter, and how far on the next one starts.
    pub letters: HashMap<char, (MeshId, f32)>,
}

impl Shapes {
    pub fn new(scene: &mut Scene) -> Self {
        let mut add = |mesh| scene.add_mesh(mesh);
        let mut ground = Mesh::default();
        let corners = [(-0.5, -0.5), (-0.5, 0.5), (0.5, 0.5), (0.5, -0.5)];
        ground.face(&corners.map(|(x, z)| vec3(x, 0.0, z)), [255, 255, 255, 0]);
        let icons = KINDS.map(|k| {
            let pieces = icon(k).into_iter();
            (k, pieces.map(|(mesh, of)| (add(mesh), of)).collect())
        });
        let letters = LETTERS.iter().map(|(letter, lines)| {
            let (mesh, wide) = carve(lines);
            (*letter, (add(mesh), wide))
        });
        let letters = letters.collect();
        Self {
            ground: add(ground),
            crowns: [
                turned(
                    &[
                        (0.0, 0.42),
                        (0.62, 0.5),
                        (0.92, 0.85),
                        (0.93, 1.25),
                        (0.70, 1.85),
                        (0.36, 2.5),
                        (0.0, 3.15),
                    ],
                    20,
                    0.07,
                ),
                turned(
                    &[
                        (0.0, 0.62),
                        (0.66, 0.72),
                        (1.02, 1.12),
                        (1.0, 1.62),
                        (0.72, 2.08),
                        (0.34, 2.3),
                        (0.0, 2.36),
                    ],
                    20,
                    0.12,
                ),
                turned(
                    &[
                        (0.0, 0.3),
                        (0.44, 0.42),
                        (0.6, 0.95),
                        (0.56, 1.9),
                        (0.36, 2.9),
                        (0.0, 3.7),
                    ],
                    16,
                    0.05,
                ),
            ]
            .map(&mut add),
            trunk: add(turned(
                &[(0.30, 0.0), (0.16, 0.25), (0.13, 1.0), (0.0, 1.05)],
                8,
                0.0,
            )),
            flames: [flame(0.0), flame(2.1)].map(&mut add),
            pool: add(pool()),
            stones: [stone(1.0), stone(4.0), stone(8.0)].map(&mut add),
            post: add(prism()),
            robe: add(turned(
                &[
                    (0.0, 0.0),
                    (0.56, 0.02),
                    (0.50, 0.25),
                    (0.36, 0.75),
                    (0.24, 1.15),
                    (0.0, 1.25),
                ],
                16,
                0.0,
            )),
            ball: add(Mesh::sphere(14)),
            hat: add(turned(
                &[
                    (0.0, 0.0),
                    (0.62, -0.05),
                    (0.60, 0.03),
                    (0.30, 0.12),
                    (0.16, 0.42),
                    (0.0, 0.72),
                ],
                16,
                0.0,
            )),
            hill: add(hill()),
            chip: add(chip()),
            tuft: add(tuft()),
            cube: add(Mesh::cube()),
            square: add(fill(&[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)])),
            arrow: add(fill(&[
                (-0.5, -0.14),
                (0.02, -0.17),
                (0.0, -0.42),
                (0.5, 0.0),
                (-0.02, 0.44),
                (0.0, 0.17),
                (-0.47, 0.13),
            ])),
            icons: icons.into(),
            letters,
        }
    }
}

/// A shape as if from a lathe: distances from the middle, and heights. `rough`
/// makes it less even.
fn turned(outline: &[(f32, f32)], around: usize, rough: f32) -> Mesh {
    // A smooth curve through the points.
    let point = |i: i32| Vec2::from(outline[i.clamp(0, outline.len() as i32 - 1) as usize]);
    let mut curve = Vec::new();
    for i in 0..outline.len() as i32 - 1 {
        let [a, b, c, d] = [i - 1, i, i + 1, i + 2].map(point);
        for k in 0..3 {
            let t = k as f32 / 3.0;
            let p = b
                + (c - a) * 0.5 * t
                + (a * 2.0 - b * 5.0 + c * 4.0 - d) * 0.5 * t * t
                + (b * 3.0 - a - c * 3.0 + d) * 0.5 * t * t * t;
            curve.push(vec2(p.x.max(0.0), p.y));
        }
    }
    curve.push(point(i32::MAX));
    let mut mesh = Mesh::default();
    for s in 0..=around {
        let turn = s as f32 / around as f32 * TAU;
        let (sin, cos) = turn.sin_cos();
        for (i, p) in curve.iter().enumerate() {
            let next = curve[(i + 1).min(curve.len() - 1)];
            let way = (next - curve[i.saturating_sub(1)]).normalize_or(Vec2::Y);
            let wave =
                1.0 + rough * ((turn * 3.0 + p.y * 2.0).sin() + (turn * 5.0 - p.y * 4.0).sin());
            let r = p.x * wave;
            let normal = vec3(cos * way.y, -way.x, sin * way.y).normalize_or(Vec3::Y);
            mesh.vertices
                .push(Vertex::new(vec3(cos * r, p.y, sin * r), normal));
        }
    }
    let row = curve.len() as u32;
    for s in 0..around as u32 {
        for i in 0..row - 1 {
            let a = s * row + i;
            mesh.indices
                .extend([a, a + 1, a + row, a + 1, a + row + 1, a + row]);
        }
    }
    mesh
}

/// Three tongues, bent by the wind.
fn flame(seed: f32) -> Mesh {
    let mut all = Mesh::default();
    for (k, (x, z, size)) in [(0.0, 0.0, 1.0), (0.48, 0.12, 0.66), (-0.44, 0.2, 0.58)]
        .into_iter()
        .enumerate()
    {
        let mut one = turned(
            &[
                (0.0, 0.0),
                (0.44, 0.08),
                (0.60, 0.5),
                (0.42, 1.1),
                (0.17, 1.75),
                (0.0, 2.35),
            ],
            14,
            0.0,
        );
        let turn = seed + k as f32 * 2.0;
        for v in &mut one.vertices {
            let y = v.position[1];
            let bend = (y * 2.2 + turn).sin() * 0.17 * y;
            v.position = [
                v.position[0] * size + x + bend * turn.cos(),
                y * size,
                v.position[2] * size + z + bend * 0.5,
            ];
        }
        all.append(one);
    }
    all
}

fn pool() -> Mesh {
    let mut mesh = Mesh::default();
    let points: Vec<Vec3> = (0..18)
        .rev()
        .map(|k| {
            let turn = k as f32 / 18.0 * TAU;
            let r = 1.32 + 0.07 * (turn * 3.0).sin();
            vec3(turn.cos() * r, 0.0, turn.sin() * r)
        })
        .collect();
    mesh.face(&points, [255, 255, 255, 0]);
    mesh
}

/// A boulder with flat faces.
fn stone(seed: f32) -> Mesh {
    let luck = |k: f32| ((seed * 12.9 + k * 78.2).sin() * 4375.8).rem_euclid(1.0);
    let ring = |level: usize, r: f32, y: f32| -> Vec<Vec3> {
        (0..7)
            .map(|k| {
                let n = (level * 7 + k) as f32;
                let turn = (k as f32 + 0.35 * luck(n)) / 7.0 * TAU;
                let r = r * (0.82 + 0.3 * luck(n + 40.0));
                vec3(
                    turn.cos() * r,
                    y * (0.85 + 0.3 * luck(n + 80.0)),
                    turn.sin() * r,
                )
            })
            .collect()
    };
    let rings = [ring(0, 1.08, 0.0), ring(1, 1.02, 0.75), ring(2, 0.55, 1.45)];
    let mut mesh = Mesh::default();
    let white = [255, 255, 255, 0];
    for pair in rings.windows(2) {
        for k in 0..7 {
            let l = (k + 1) % 7;
            mesh.face(&[pair[0][k], pair[1][k], pair[1][l], pair[0][l]], white);
        }
    }
    let top: Vec<Vec3> = rings[2].iter().rev().copied().collect();
    mesh.face(&top, white);
    mesh
}

/// A piece of the picture's edge.
fn prism() -> Mesh {
    let around = |k: usize, y: f32| {
        let (sin, cos) = ((k as f32 + 0.5) / 6.0 * TAU).sin_cos();
        vec3(cos * 1.155, y, sin * 1.155)
    };
    let mut mesh = Mesh::default();
    let white = [255, 255, 255, 0];
    let top: Vec<Vec3> = (0..6).rev().map(|k| around(k, 1.7)).collect();
    mesh.face(&top, white);
    for k in 0..6 {
        mesh.face(
            &[
                around(k, 1.7),
                around(k + 1, 1.7),
                around(k + 1, 0.0),
                around(k, 0.0),
            ],
            white,
        );
    }
    mesh
}

/// A mountain, 1 high and about as wide.
fn hill() -> Mesh {
    let mut mesh = Mesh::default();
    let foot = |k: usize| {
        let turn = k as f32 / 12.0 * TAU;
        let r = if k.is_multiple_of(2) { 1.0 } else { 0.72 };
        vec3(turn.cos() * r, 0.0, turn.sin() * r)
    };
    let waist = |k: usize| {
        let turn = k as f32 / 12.0 * TAU;
        let r = if k.is_multiple_of(2) { 0.42 } else { 0.24 };
        let y = 0.55 + 0.1 * ((k * 5 % 7) as f32 / 7.0);
        vec3(turn.cos() * r, y, turn.sin() * r)
    };
    let white = [255, 255, 255, 0];
    for k in 0..12 {
        mesh.face(&[waist(k), waist(k + 1), foot(k + 1), foot(k)], white);
        mesh.face(&[vec3(0.05, 1.0, 0.0), waist(k + 1), waist(k)], white);
    }
    mesh
}

fn chip() -> Mesh {
    let mut mesh = Mesh {
        two_sided: true,
        ..Mesh::default()
    };
    let white = [255, 255, 255, 0];
    let points = [
        vec3(-0.5, 0.0, 0.0),
        vec3(0.0, 0.1, 0.16),
        vec3(0.5, 0.25, 0.0),
        vec3(0.05, 0.08, -0.12),
    ];
    mesh.face(&points, white);
    mesh
}

/// A few blades of grass.
fn tuft() -> Mesh {
    let mut mesh = Mesh {
        two_sided: true,
        ..Mesh::default()
    };
    for (x, lean, high) in [(-0.16, -0.22, 0.34), (0.0, 0.04, 0.5), (0.15, 0.24, 0.38)] {
        let points = [
            vec3(x - 0.05, 0.0, 0.0),
            vec3(x + 0.05, 0.0, 0.0),
            vec3(x + lean, high, 0.0),
        ];
        mesh.face(&points, [255, 255, 255, 0]);
    }
    mesh
}

/// Fills an outline without holes, by cutting off one corner after another.
fn fill(outline: &[(f32, f32)]) -> Mesh {
    let mut left: Vec<Vec2> = outline.iter().map(|&p| p.into()).collect();
    let area: f32 = (0..left.len())
        .map(|i| left[i].perp_dot(left[(i + 1) % left.len()]))
        .sum();
    if area < 0.0 {
        left.reverse();
    }
    let mut mesh = Mesh::default();
    while left.len() >= 3 {
        let n = left.len();
        let corner = |i: usize| [left[(i + n - 1) % n], left[i], left[(i + 1) % n]];
        let is_ear = |&i: &usize| {
            let [a, b, c] = corner(i);
            let inside = |p: &Vec2| {
                [(a, b), (b, c), (c, a)]
                    .iter()
                    .all(|(s, t)| (*t - *s).perp_dot(*p - *s) > -1e-6)
            };
            let others = left.iter().filter(|p| ![a, b, c].contains(p));
            (b - a).perp_dot(c - b) > 0.0 && !others.into_iter().any(inside)
        };
        let ear = (0..n).find(is_ear).unwrap_or(0);
        let points = corner(ear).map(|p| p.extend(0.0));
        mesh.face(&points, [255, 255, 255, 0]);
        left.remove(ear);
    }
    mesh
}

/// The picture of something, within a square of side 1 around the origin.
fn icon(kind: Kind) -> Vec<(Mesh, u8)> {
    let sliver = |x: f32, y: f32, dx: f32, dy: f32, w: f32| {
        let (from, way) = (vec2(x, y), vec2(dx, dy));
        let side = way.perp().normalize() * w;
        let bend = way.perp() * 0.12;
        let p = [
            from,
            from + way * 0.4 + bend - side,
            from + way,
            from + way * 0.4 + bend + side,
        ];
        fill(&p.map(|p| (p.x, p.y)))
    };
    match kind {
        Kind::Nothing => vec![],
        Kind::Tree => {
            let crown = [
                (0.0, 0.47),
                (0.10, 0.34),
                (0.09, 0.28),
                (0.21, 0.16),
                (0.19, 0.10),
                (0.31, -0.04),
                (0.28, -0.09),
                (0.35, -0.20),
                (0.22, -0.27),
                (0.0, -0.24),
                (-0.22, -0.28),
                (-0.36, -0.19),
                (-0.28, -0.08),
                (-0.32, -0.03),
                (-0.20, 0.10),
                (-0.22, 0.17),
                (-0.09, 0.29),
                (-0.11, 0.34),
            ];
            let trunk = [
                (-0.07, -0.24),
                (-0.05, -0.38),
                (-0.15, -0.47),
                (0.16, -0.47),
                (0.05, -0.38),
                (0.07, -0.24),
            ];
            let mut all = vec![(fill(&crown), INK), (fill(&trunk), INK)];
            for (x, y, dx, dy) in [
                (-0.02, 0.36, -0.03, -0.18),
                (-0.07, 0.17, -0.07, -0.16),
                (0.03, 0.17, 0.03, -0.20),
                (-0.18, 0.0, -0.08, -0.16),
                (-0.05, -0.03, -0.03, -0.18),
                (0.10, -0.02, 0.06, -0.17),
            ] {
                all.push((sliver(x, y, dx, dy, 0.021), PAPER));
            }
            all
        }
        Kind::Fire => {
            let outer = [
                (-0.02, 0.48),
                (0.10, 0.30),
                (0.12, 0.12),
                (0.20, 0.24),
                (0.31, 0.02),
                (0.34, -0.18),
                (0.24, -0.38),
                (0.06, -0.46),
                (-0.14, -0.45),
                (-0.30, -0.32),
                (-0.35, -0.10),
                (-0.27, 0.16),
                (-0.20, 0.02),
                (-0.12, 0.20),
            ];
            let shrink = |by: f32, down: f32| {
                let p = outer.map(|(x, y)| (x * by, (y + 0.1) * by - 0.1 - down));
                fill(&p)
            };
            vec![
                (shrink(1.0, 0.0), INK),
                (shrink(0.80, 0.02), RED),
                (shrink(0.36, 0.12), PAPER),
            ]
        }
        Kind::Water => {
            let mut all = Vec::new();
            for row in 0..3 {
                let y = 0.26 - row as f32 * 0.27;
                let wave = |i: usize| {
                    let x = -0.45 + i as f32 * 0.075;
                    (x, y + (x * 14.0 + row as f32).sin() * 0.05)
                };
                let band = |high: f32, low: f32| {
                    let top = (0..13).map(wave).map(|(x, y)| (x, y + high));
                    let bottom = (0..13).rev().map(wave).map(|(x, y)| (x, y - low));
                    fill(&top.chain(bottom).collect::<Vec<_>>())
                };
                all.push((band(0.085, 0.10), INK));
                all.push((band(0.045, 0.095), BLUE));
            }
            all
        }
        Kind::Stone => {
            let whole = [
                (-0.44, -0.34),
                (-0.38, 0.02),
                (-0.16, 0.34),
                (0.14, 0.38),
                (0.36, 0.12),
                (0.45, -0.30),
                (0.20, -0.42),
                (-0.24, -0.41),
            ];
            let lit = [(-0.32, 0.02), (-0.14, 0.28), (0.09, 0.32), (0.0, 0.06)];
            let side = [(-0.37, -0.30), (-0.33, -0.05), (-0.03, 0.0), (-0.09, -0.35)];
            let mut all = vec![
                (fill(&whole), INK),
                (fill(&lit), PAPER),
                (fill(&side), PAPER),
            ];
            for k in 0..4 {
                let y = -0.02 - k as f32 * 0.08;
                all.push((sliver(0.06, y, 0.22, -0.05, 0.014), PAPER));
            }
            for k in 0..3 {
                let y = -0.10 - k as f32 * 0.075;
                all.push((sliver(-0.35, y, 0.18, -0.01, 0.010), INK));
            }
            all
        }
        Kind::You => {
            let robe = [
                (-0.09, 0.14),
                (0.09, 0.14),
                (0.20, -0.18),
                (0.30, -0.46),
                (-0.30, -0.46),
                (-0.20, -0.18),
            ];
            let head = [(-0.10, 0.10), (0.10, 0.10), (0.13, 0.24), (-0.13, 0.24)];
            let hat = [
                (-0.30, 0.18),
                (0.30, 0.18),
                (0.11, 0.27),
                (0.01, 0.48),
                (-0.11, 0.27),
            ];
            let mut all = vec![(fill(&robe), INK), (fill(&head), INK), (fill(&hat), RED)];
            for x in [-0.13, -0.04, 0.05, 0.13] {
                all.push((sliver(x * 0.6, 0.0, x * 0.7, -0.38, 0.018), PAPER));
            }
            all
        }
        Kind::Frame => {
            let outer = [(-0.42, -0.42), (0.42, -0.42), (0.42, 0.42), (-0.42, 0.42)];
            let inner = outer.map(|(x, y)| (x * 0.55, y * 0.55));
            let mut all = vec![(fill(&outer), INK), (fill(&inner), PAPER)];
            for side in 0..4 {
                for k in 0..4 {
                    let x = -0.27 + k as f32 * 0.18;
                    let turn = Vec2::from_angle(side as f32 * TAU / 4.0);
                    let tooth = [(x - 0.07, 0.26), (x + 0.07, 0.26), (x, 0.375)];
                    let p = tooth.map(|(x, y)| turn.rotate(vec2(x, y)).into());
                    all.push((fill(&p), PAPER));
                }
            }
            all
        }
    }
}

/// Letters as the lines a chisel makes: pairs of digits are places on a grid 4
/// wide and 6 high, and a space lifts the chisel.
const LETTERS: [(char, &str); 49] = [
    ('A', "002640 1232"),
    ('B', "00063645443303 3342413000"),
    ('C', "4536160501103041"),
    ('D', "00062644422000"),
    ('E', "46060040 0333"),
    ('F', "460600 0333"),
    ('G', "45361605011030414323"),
    ('H', "0006 4046 0343"),
    ('I', "0006"),
    ('J', "3631201001"),
    ('K', "0006 460340"),
    ('L', "060040"),
    ('M', "0006234640"),
    ('N', "00064046"),
    ('O', "103041453616050110"),
    ('P', "00063645443303"),
    ('Q', "103041453616050110 2240"),
    ('R', "00063645443303 2340"),
    ('S', "453616050413334241301001"),
    ('T', "0646 2620"),
    ('U', "060110304146"),
    ('V', "062046"),
    ('W', "0610233046"),
    ('X', "0046 0640"),
    ('Y', "062346 2320"),
    ('Z', "06460040"),
    ('0', "103041453616050110"),
    ('1', "052620 1030"),
    ('2', "051636454403000040"),
    ('3', "0516364544334241301001 1333"),
    ('4', "30360242"),
    ('5', "460603334241301001"),
    ('6', "3616050110304142330301"),
    ('7', "064610"),
    ('8', "13040516364544334241301001021333"),
    ('9', "10304145361605040343"),
    ('.', "0000"),
    (',', "1100"),
    (':', "0101 0404"),
    (';', "1100 1414"),
    ('-', "0333"),
    ('<', "350331"),
    ('>', "053301"),
    ('{', "26151403121120"),
    ('}', "06151423121100"),
    ('/', "0036"),
    ('\'', "0506"),
    ('!', "0602 0000"),
    ('=', "0232 0434"),
];

/// A letter 1 high, standing on the line.
fn carve(lines: &str) -> (Mesh, f32) {
    const THICK: f32 = 1.25;
    let mut mesh = Mesh::default();
    let mut right: f32 = 0.0;
    for line in lines.split(' ') {
        let digit = |b: u8| f32::from(b - b'0');
        let points: Vec<Vec2> = line
            .as_bytes()
            .chunks(2)
            .map(|p| vec2(digit(p[0]), digit(p[1])))
            .collect();
        for (i, pair) in points.windows(2).enumerate() {
            let way = (pair[1] - pair[0]).normalize_or(Vec2::Y);
            // Upright strokes are the thick ones, and all of them taper a little.
            let thick = THICK * (0.40 + 0.14 * way.y.abs());
            let side = way.perp() * thick;
            let (a, b) = (pair[0] - way * thick * 0.9, pair[1] + way * thick * 0.9);
            let slim = if i.is_multiple_of(2) { 0.86 } else { 1.1 };
            let corners = [a - side, b - side * slim, b + side * slim, a + side];
            let place = |p: Vec2| (p / 6.0).extend(0.0);
            mesh.face(&corners.map(place), [255, 255, 255, 0]);
            right = right.max(pair[0].x).max(pair[1].x);
        }
    }
    (mesh, (right + 2.15) / 6.0)
}

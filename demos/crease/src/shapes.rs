//! Small things folded or cut from paper, and letters.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3, vec2, vec3};
use winter::render::Mesh;

fn paper() -> Mesh {
    Mesh {
        two_sided: true,
        ..Mesh::default()
    }
}

fn tint([r, g, b]: [u8; 3], light: f32) -> [u8; 4] {
    [r, g, b, 0].map(|c| (f32::from(c) * light).min(255.0) as u8)
}

/// Someone in a folded robe and a hat, as tall as 1, looking away from you.
pub fn person() -> Mesh {
    let mut mesh = paper();
    let (robe, red, blue) = ([244, 236, 222], [206, 44, 34], [46, 78, 136]);
    // The robe: wide and pleated below, narrow at the neck.
    let ring = |r: f32, y: f32, k: usize| {
        let angle = (k as f32 + 0.5) / 6.0 * TAU;
        let out = if k.is_multiple_of(2) { 1.0 } else { 0.86 };
        vec3(angle.sin() * r * out, y, angle.cos() * r * out)
    };
    for k in 0..6 {
        let light = if k % 2 == 0 { 1.0 } else { 0.9 };
        let (a, b) = (ring(0.27, 0.0, k), ring(0.27, 0.0, k + 1));
        let (c, d) = (ring(0.17, 0.32, k), ring(0.17, 0.32, k + 1));
        mesh.face(&[a, b, d, c], tint(robe, light));
        let (e, f) = (ring(0.185, 0.32, k), ring(0.185, 0.32, k + 1));
        let (g, h) = (ring(0.17, 0.41, k), ring(0.17, 0.41, k + 1));
        mesh.face(&[e, f, h, g], tint(blue, light));
        let (i, j) = (ring(0.09, 0.62, k), ring(0.09, 0.62, k + 1));
        mesh.face(&[g, h, j, i], tint(robe, light));
    }
    for side in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| vec3(x * side, y, z);
        mesh.face(
            &[
                at(0.09, 0.6, 0.0),
                at(0.34, 0.34, 0.05),
                at(0.24, 0.24, -0.02),
            ],
            tint(robe, 0.95),
        );
        mesh.face(
            &[
                at(0.09, 0.6, 0.0),
                at(0.24, 0.24, -0.02),
                at(0.13, 0.42, -0.08),
            ],
            tint(robe, 1.0),
        );
    }
    let skin = [236, 190, 150];
    for k in 0..4 {
        let at = |k: usize| {
            let angle = (k as f32 + 0.5) / 4.0 * TAU;
            vec3(angle.sin() * 0.14, 0.72, angle.cos() * 0.14)
        };
        let light = [1.0, 0.92][k % 2];
        mesh.face(&[at(k), at(k + 1), Vec3::Y * 0.86], tint(skin, light));
        mesh.face(&[at(k + 1), at(k), Vec3::Y * 0.6], tint(skin, light));
    }
    // A hat like those folded from newspaper.
    let (left, right) = (vec3(-0.3, 0.76, 0.0), vec3(0.3, 0.76, 0.0));
    for side in [-1.0, 1.0] {
        let brim = vec3(0.0, 0.74, 0.17 * side);
        let top = vec3(0.0, 1.06, 0.0);
        mesh.face(&[left, brim, top], tint(red, 1.0));
        mesh.face(&[brim, right, top], tint(red, 0.9));
        let low = |v: Vec3| v + vec3(0.0, 0.055, 0.012 * side);
        mesh.face(
            &[left, brim, low(brim), low(left)],
            tint([250, 214, 190], 1.0),
        );
        mesh.face(
            &[brim, right, low(right), low(brim)],
            tint([250, 214, 190], 0.92),
        );
    }
    mesh
}

/// A fir of three folded skirts, 1 high.
pub fn tree(color: [u8; 3]) -> Mesh {
    let mut mesh = paper();
    for (tier, (low, high, wide)) in [(0.12, 0.55, 0.3), (0.36, 0.8, 0.24), (0.6, 1.05, 0.17)]
        .into_iter()
        .enumerate()
    {
        for k in 0..8 {
            let at = |k: usize| {
                let r = if k.is_multiple_of(2) {
                    wide
                } else {
                    wide * 0.55
                };
                let angle = (k as f32 / 8.0 + tier as f32 * 0.06) * TAU;
                vec3(angle.sin() * r, low, angle.cos() * r)
            };
            let light = 0.85 + tier as f32 * 0.1 - (k % 2) as f32 * 0.14;
            mesh.face(&[at(k), at(k + 1), Vec3::Y * high], tint(color, light));
        }
    }
    for k in 0..4 {
        let at = |k: usize, y: f32| {
            let angle = k as f32 / 4.0 * TAU;
            vec3(angle.sin() * 0.045, y, angle.cos() * 0.045)
        };
        let brown = tint([124, 86, 58], 1.0 - (k % 2) as f32 * 0.15);
        mesh.face(
            &[at(k, 0.0), at(k + 1, 0.0), at(k + 1, 0.2), at(k, 0.2)],
            brown,
        );
    }
    mesh
}

/// A house of one folded strip, 1 high.
pub fn house() -> Mesh {
    let mut mesh = paper();
    let wall = [250, 240, 220];
    let at = |x: f32, y: f32, z: f32| vec3(x, y, z);
    let (w, d, h, top) = (0.36, 0.28, 0.5, 0.95);
    for s in [-1.0, 1.0] {
        let end = [
            at(w * s, 0.0, -d),
            at(w * s, 0.0, d),
            at(w * s, h, d),
            at(w * s, top, 0.0),
            at(w * s, h, -d),
        ];
        mesh.face(&end, tint(wall, 0.92));
        mesh.face(
            &[
                at(-w, 0.0, d * s),
                at(w, 0.0, d * s),
                at(w, h, d * s),
                at(-w, h, d * s),
            ],
            tint(wall, 1.0),
        );
        let (o, e) = (w + 0.07, d + 0.08);
        let drop = h - (top - h) * 0.08 / d;
        let roof = [
            at(-o, drop, e * s),
            at(o, drop, e * s),
            at(o, top + 0.02, 0.0),
            at(-o, top + 0.02, 0.0),
        ];
        mesh.face(&roof, tint([200, 58, 44], if s > 0.0 { 1.0 } else { 0.86 }));
    }
    mesh.face(
        &[
            at(-0.08, 0.0, d + 0.004),
            at(0.08, 0.0, d + 0.004),
            at(0.08, 0.28, d + 0.004),
            at(-0.08, 0.28, d + 0.004),
        ],
        tint([70, 88, 120], 1.0),
    );
    mesh
}

/// A bridge over two squares, along x.
pub fn bridge() -> Mesh {
    let mut mesh = paper();
    let rise = |x: f32| (1.0 - x * x) * 0.13;
    let steps = 8;
    for k in 0..steps {
        let (a, b) = (
            k as f32 / steps as f32 * 2.0 - 1.0,
            (k + 1) as f32 / steps as f32 * 2.0 - 1.0,
        );
        let plank = [
            vec3(a, rise(a), 0.34),
            vec3(b - 0.03, rise(b), 0.34),
            vec3(b - 0.03, rise(b), -0.34),
            vec3(a, rise(a), -0.34),
        ];
        mesh.face(
            &plank,
            tint([244, 208, 160], if k % 2 == 0 { 1.0 } else { 0.9 }),
        );
        for z in [-0.36, 0.36] {
            let red = tint([212, 58, 38], 1.0);
            let rail = |x: f32, y: f32| vec3(x, rise(x) + y, z);
            mesh.face(
                &[rail(a, 0.3), rail(b, 0.3), rail(b, 0.36), rail(a, 0.36)],
                red,
            );
            mesh.face(
                &[rail(a, -0.04), rail(b, -0.04), rail(b, 0.05), rail(a, 0.05)],
                red,
            );
            mesh.face(
                &[
                    rail(a, 0.0),
                    rail(a + 0.05, 0.0),
                    rail(a + 0.05, 0.32),
                    rail(a, 0.32),
                ],
                red,
            );
        }
    }
    mesh
}

/// A key as long as 1, standing on its bit.
pub fn key() -> Mesh {
    let mut mesh = paper();
    for z in [-0.03, 0.03] {
        let gold = tint([240, 184, 58], if z > 0.0 { 1.0 } else { 0.8 });
        let at = |x: f32, y: f32| vec3(x, y, z);
        for k in 0..16 {
            let p = |k: usize, r: f32| {
                let angle = k as f32 / 16.0 * TAU;
                at(angle.sin() * r, 0.8 + angle.cos() * r)
            };
            mesh.face(
                &[p(k, 0.11), p(k + 1, 0.11), p(k + 1, 0.22), p(k, 0.22)],
                gold,
            );
        }
        let mut bar = |x: f32, y: f32, w: f32, h: f32| {
            mesh.face(
                &[at(x, y), at(x + w, y), at(x + w, y + h), at(x, y + h)],
                gold,
            );
        };
        bar(-0.05, 0.0, 0.1, 0.6);
        bar(0.05, 0.02, 0.17, 0.09);
        bar(0.05, 0.19, 0.13, 0.09);
    }
    mesh
}

/// One wing of a moth, to the right of its body.
pub fn wing() -> Mesh {
    let mut mesh = paper();
    let at = |x: f32, z: f32, y: f32| vec3(x, y, z);
    let mut add = |points: &[Vec3], color| mesh.face(points, tint(color, 1.0));
    let (edge, orange) = ([84, 60, 122], [246, 146, 62]);
    add(
        &[
            at(0.0, -0.02, 0.0),
            at(0.5, -0.5, 0.0),
            at(0.62, -0.2, 0.0),
            at(0.4, 0.02, 0.0),
        ],
        edge,
    );
    add(
        &[
            at(0.0, 0.0, 0.0),
            at(0.4, 0.02, 0.0),
            at(0.38, 0.36, 0.0),
            at(0.14, 0.4, 0.0),
        ],
        edge,
    );
    for y in [0.006, -0.006] {
        add(
            &[
                at(0.06, -0.04, y),
                at(0.47, -0.41, y),
                at(0.54, -0.2, y),
                at(0.36, -0.02, y),
            ],
            orange,
        );
        add(
            &[
                at(0.06, 0.03, y),
                at(0.34, 0.06, y),
                at(0.32, 0.29, y),
                at(0.15, 0.32, y),
            ],
            orange,
        );
    }
    mesh
}

/// A cage of paper strips, 1 wide and high.
pub fn cage() -> Mesh {
    let mut mesh = paper();
    let color = [70, 84, 110];
    let strip = |mesh: &mut Mesh, a: Vec3, b: Vec3, wide: Vec3| {
        let light = if wide.y > 0.0 { 1.1 } else { 0.95 };
        mesh.face(
            &[a - wide, b - wide, b + wide, a + wide],
            tint(color, light),
        );
    };
    for k in 0..4 {
        let turn = glam::Quat::from_rotation_y(k as f32 * TAU / 4.0);
        for x in [-0.45, -0.22, 0.0, 0.22] {
            strip(
                &mut mesh,
                turn * vec3(x, 0.0, 0.45),
                turn * vec3(x, 0.86, 0.45),
                turn * Vec3::X * 0.035,
            );
        }
        for y in [0.08, 0.84] {
            strip(
                &mut mesh,
                turn * vec3(-0.47, y, 0.46),
                turn * vec3(0.47, y, 0.46),
                Vec3::Y * 0.045,
            );
        }
        let (a, b) = (
            turn * vec3(-0.47, 0.88, 0.47),
            turn * vec3(0.47, 0.88, 0.47),
        );
        mesh.face(
            &[a, b, Vec3::Y * 1.15],
            tint(color, 1.0 - (k % 2) as f32 * 0.2),
        );
    }
    mesh
}

/// An arrow as in folding instructions: from one place in an arc to another.
pub fn arrow(from: Vec3, to: Vec3, up: Vec3) -> Mesh {
    let mut mesh = paper();
    let red = [222, 48, 36, 0];
    let long = from.distance(to);
    let way = (to - from).normalize_or(Vec3::X);
    let side = way.cross(up);
    let at = |s: f32| from + (to - from) * s + up * (s * (1.0 - s) * long * 0.75 + 0.1);
    let steps = 24;
    let end = 1.0 - (0.4 / long.max(0.8)).min(0.4);
    for k in 0..steps {
        let (a, b) = (
            k as f32 / steps as f32 * end,
            (k + 1) as f32 / steps as f32 * end,
        );
        let wide = |s: f32| side * (0.05 + 0.05 * s);
        mesh.face(
            &[
                at(a) - wide(a),
                at(b) - wide(b),
                at(b) + wide(b),
                at(a) + wide(a),
            ],
            red,
        );
    }
    mesh.face(
        &[at(end) - side * 0.26, at(1.0), at(end) + side * 0.26],
        red,
    );
    mesh
}

/// A ring on the ground, 1 across from middle to edge.
pub fn ring() -> Mesh {
    let mut mesh = paper();
    for k in (0..24).step_by(2) {
        let p = |k: usize, r: f32| {
            let angle = k as f32 / 24.0 * TAU;
            vec3(angle.sin() * r, 0.0, angle.cos() * r)
        };
        mesh.face(
            &[p(k, 0.78), p(k + 1, 0.78), p(k + 1, 1.0), p(k, 1.0)],
            [222, 48, 36, 0],
        );
    }
    mesh
}

/// A pencil lying along x, 1 long.
pub fn pencil() -> Mesh {
    let mut mesh = paper();
    let r = 0.024;
    let ring = |x: f32, r: f32, k: usize| {
        let angle = k as f32 / 6.0 * TAU;
        vec3(x, r + angle.cos() * r + 0.024 - r, angle.sin() * r)
    };
    let mut part = |x0: f32, r0: f32, x1: f32, r1: f32, color: [u8; 3]| {
        for k in 0..6 {
            let light = 0.8 + 0.2 * (k % 2) as f32;
            let corners = [
                ring(x0, r0, k),
                ring(x1, r1, k),
                ring(x1, r1, k + 1),
                ring(x0, r0, k + 1),
            ];
            mesh.face(&corners, tint(color, light));
        }
    };
    part(0.0, r, 0.05, r, [214, 122, 120]);
    part(0.05, r, 0.09, r, [170, 170, 164]);
    part(0.09, r, 0.86, r, [226, 162, 40]);
    part(0.86, r, 0.97, 0.006, [232, 200, 156]);
    part(0.97, 0.006, 1.0, 0.0005, [40, 40, 46]);
    mesh
}

/// A flat sheet 1 by 1 around the origin.
pub fn sheet() -> Mesh {
    let mut mesh = paper();
    let at = |x: f32, z: f32| vec3(x, 0.0, z);
    let white = [255, 255, 255, 0];
    mesh.face(
        &[at(-0.5, 0.5), at(0.5, 0.5), at(0.5, -0.5), at(-0.5, -0.5)],
        white,
    );
    mesh
}

/// How each letter is drawn: strokes through points on a grid, 4 wide and 6 high.
fn strokes(letter: char) -> &'static str {
    match letter {
        'A' => "00 26 40|12 32",
        'B' => "00 06 26 35 34 23 03|23 32 31 20 00",
        'C' => "45 36 16 05 01 10 30 41",
        'D' => "00 06 26 44 42 20 00",
        'E' => "40 00 06 46|03 33",
        'F' => "00 06 46|03 33",
        'G' => "45 36 16 05 01 10 30 41 43 23",
        'H' => "00 06|40 46|03 43",
        'I' => "00 06",
        'J' => "36 31 20 10 01",
        'K' => "00 06|46 02|14 40",
        'L' => "06 00 40",
        'M' => "00 06 23 46 40",
        'N' => "00 06 40 46",
        'O' | '0' => "16 05 01 10 30 41 45 36 16",
        'P' => "00 06 36 45 44 33 03",
        'Q' => "16 05 01 10 30 41 45 36 16|22 40",
        'R' => "00 06 36 45 44 33 03|23 40",
        'S' => "45 36 16 05 04 13 33 42 41 30 10 01",
        'T' => "06 46|26 20",
        'U' => "06 01 10 30 41 46",
        'V' => "06 20 46",
        'W' => "06 10 23 30 46",
        'X' => "00 46|06 40",
        'Y' => "06 23 46|23 20",
        'Z' => "06 46 00 40",
        '1' => "15 26 20",
        '2' => "05 16 36 45 44 00 40",
        '3' => "05 16 36 45 44 33 42 41 30 10 01|33 13",
        '4' => "30 36 02 42",
        '.' => "00 00",
        ',' => "11 00",
        '\'' => "06 05",
        '-' => "03 33",
        ':' => "04 04|00 00",
        '/' => "00 46",
        _ => "",
    }
}

/// Words as strokes, with letters 6 high, and how wide they are.
pub fn words(text: &str) -> (Mesh, f32) {
    let mut mesh = paper();
    let white = [255, 255, 255, 0];
    let mut x = 0.0;
    let wide = 0.5;
    for letter in text.chars() {
        let mut far: f32 = if letter == ' ' { 1.6 } else { 0.0 };
        for stroke in strokes(letter).split('|').filter(|s| !s.is_empty()) {
            let points: Vec<Vec2> = stroke
                .split(' ')
                .map(|p| {
                    let p = p.as_bytes();
                    vec2(f32::from(p[0] - b'0'), f32::from(p[1] - b'0'))
                })
                .collect();
            for p in &points {
                far = far.max(p.x);
                let around = |k: usize| {
                    let p = *p + Vec2::from_angle(k as f32 / 8.0 * TAU) * wide + Vec2::X * x;
                    p.extend(0.0)
                };
                let dot: Vec<Vec3> = (0..8).map(around).collect();
                mesh.face(&dot, white);
            }
            for pair in points.windows(2) {
                let side = (pair[1] - pair[0]).normalize_or(Vec2::X).perp() * wide;
                let at = |p: Vec2| (p + Vec2::X * x).extend(0.0);
                let line = [
                    at(pair[0] - side),
                    at(pair[1] - side),
                    at(pair[1] + side),
                    at(pair[0] + side),
                ];
                if pair[0] != pair[1] {
                    mesh.face(&line, white);
                }
            }
        }
        x += far + 2.0;
    }
    (mesh, (x - 2.0).max(0.0))
}

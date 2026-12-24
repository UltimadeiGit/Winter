//! CPU-side meshes and the basic shapes used for grey-boxing.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// Linear RGB, multiplied with the colour of the instance, and how much of
    /// it shows without any light.
    pub color: [u8; 4],
}

impl Vertex {
    pub fn new(position: Vec3, normal: Vec3) -> Self {
        Self {
            position: position.into(),
            normal: normal.into(),
            color: [255, 255, 255, 0],
        }
    }
}

/// Where a vertex goes from its place in the mesh, for meshes whose points move
/// by themselves. The GPU works out the points in between, along the cubic with
/// these ends and velocities, so nothing need be sent while a point is under way.
/// A duration of 0 means it stays put.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Motion {
    pub to: [f32; 3],
    /// In the time of the scene, in seconds.
    pub start: f32,
    /// Velocity at the start.
    pub leaves: [f32; 3],
    pub duration: f32,
    /// Velocity at the end.
    pub arrives: [f32; 3],
    /// Where on its surface the vertex is, across and along, for a game's own
    /// `Settings::surface`. It stays the same as the vertex moves.
    pub across: f32,
    /// The normal at the end.
    pub normal: [f32; 3],
    pub along: f32,
}

impl Motion {
    /// Where a point that starts at `from` is at a time. A little before the
    /// start and after the end it keeps to the same cubic, and after that it
    /// goes straight on.
    pub fn at(&self, from: Vec3, time: f32) -> Vec3 {
        if self.duration <= 0.0 {
            return from;
        }
        let part = (time - self.start) / self.duration;
        let s = part.clamp(-0.5, 1.5);
        let (s2, s3) = (s * s, s * s * s);
        let (to, leaves) = (Vec3::from(self.to), Vec3::from(self.leaves));
        let arrives = Vec3::from(self.arrives);
        let on_path = from * (2.0 * s3 - 3.0 * s2 + 1.0)
            + to * (3.0 * s2 - 2.0 * s3)
            + (leaves * (s3 - 2.0 * s2 + s) + arrives * (s3 - s2)) * self.duration;
        on_path + arrives * (part - s).max(0.0) * self.duration
    }
}

/// Triangles wind counter-clockwise seen from outside. A vertex whose normal is
/// zero is drawn with the normal of each flat triangle it belongs to.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    /// Empty, or one for each vertex.
    pub motion: Vec<Motion>,
    /// Whether its faces can be seen from behind, for sheets and shreds.
    pub two_sided: bool,
}

/// Changes to parts of a mesh: runs of new values, each with the place it starts.
#[derive(Clone, Debug, Default)]
pub struct Patch {
    pub vertices: Vec<(u32, Vec<Vertex>)>,
    pub motion: Vec<(u32, Vec<Motion>)>,
    pub indices: Vec<(u32, Vec<u32>)>,
}

impl Patch {
    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty() && self.motion.is_empty() && self.indices.is_empty()
    }
}

impl Mesh {
    /// Changes parts of the mesh, which grows if a run goes past its end. Returns
    /// the patch that would undo it, except that the mesh keeps its size.
    pub fn apply(&mut self, patch: &Patch) -> Patch {
        fn swap<T: Copy + Zeroable>(
            all: &mut Vec<T>,
            runs: &[(u32, Vec<T>)],
        ) -> Vec<(u32, Vec<T>)> {
            let undo = runs.iter().map(|(start, new)| {
                let start = *start as usize;
                let end = start + new.len();
                if all.len() < end {
                    all.resize(end, T::zeroed());
                }
                let old = all[start..end].to_vec();
                all[start..end].copy_from_slice(new);
                (start as u32, old)
            });
            undo.collect()
        }
        Patch {
            vertices: swap(&mut self.vertices, &patch.vertices),
            motion: swap(&mut self.motion, &patch.motion),
            indices: swap(&mut self.indices, &patch.indices),
        }
    }
}

/// One ring of a lathed shape: radius, height and the normal in that plane.
struct Ring {
    radius: f32,
    y: f32,
    normal: Vec2,
}

impl Mesh {
    /// A unit cube centred on the origin.
    pub fn cube() -> Self {
        let mut mesh = Self::default();
        for (n, u) in [
            (Vec3::X, Vec3::Y),
            (Vec3::NEG_X, Vec3::Y),
            (Vec3::Y, Vec3::Z),
            (Vec3::NEG_Y, Vec3::Z),
            (Vec3::Z, Vec3::X),
            (Vec3::NEG_Z, Vec3::X),
        ] {
            let v = n.cross(u);
            let base = mesh.vertices.len() as u32;
            for (s, t) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                mesh.push(n * 0.5 + u * s + v * t, n);
            }
            mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
        }
        mesh
    }

    /// Radius 1, centred on the origin.
    pub fn sphere(segments: u32) -> Self {
        Self::lathe(&arc(-FRAC_PI_2, FRAC_PI_2, 0.0, segments / 2), segments)
    }

    /// Radius 1, height 1, standing on the origin.
    pub fn cylinder(segments: u32) -> Self {
        let ring = |radius, y, normal| Ring { radius, y, normal };
        let mut mesh = Self::lathe(
            &[ring(0.0, 0.0, Vec2::NEG_Y), ring(1.0, 0.0, Vec2::NEG_Y)],
            segments,
        );
        mesh.append(Self::lathe(
            &[ring(1.0, 0.0, Vec2::X), ring(1.0, 1.0, Vec2::X)],
            segments,
        ));
        mesh.append(Self::lathe(
            &[ring(1.0, 1.0, Vec2::Y), ring(0.0, 1.0, Vec2::Y)],
            segments,
        ));
        mesh
    }

    /// A capsule standing on the origin. `height` includes both caps.
    pub fn capsule(radius: f32, height: f32, segments: u32) -> Self {
        let mut rings = arc(-FRAC_PI_2, 0.0, 0.0, segments / 4);
        rings.extend(arc(0.0, FRAC_PI_2, height / radius - 2.0, segments / 4));
        for ring in &mut rings {
            ring.radius *= radius;
            ring.y = (ring.y + 1.0) * radius;
        }
        Self::lathe(&rings, segments)
    }

    /// A grid over x and z in `-0.5..0.5`, raised by `height`.
    pub fn heightfield(cells: u32, height: impl Fn(f32, f32) -> f32) -> Self {
        let mut mesh = Self::default();
        let step = 1.0 / cells as f32;
        for j in 0..=cells {
            for i in 0..=cells {
                let (x, z) = (i as f32 * step - 0.5, j as f32 * step - 0.5);
                let dx = height(x + step, z) - height(x - step, z);
                let dz = height(x, z + step) - height(x, z - step);
                mesh.push(
                    Vec3::new(x, height(x, z), z),
                    Vec3::new(-dx, 2.0 * step, -dz).normalize(),
                );
            }
        }
        mesh.stitch(cells, cells);
        mesh
    }

    /// Opposite corners of the box around the mesh.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.vertices
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| {
                let p = Vec3::from(v.position);
                (lo.min(p), hi.max(p))
            })
    }

    fn lathe(rings: &[Ring], segments: u32) -> Self {
        let mut mesh = Self::default();
        for s in 0..=segments {
            let (sin, cos) = (s as f32 / segments as f32 * TAU).sin_cos();
            for r in rings {
                mesh.push(
                    Vec3::new(cos * r.radius, r.y, sin * r.radius),
                    Vec3::new(cos * r.normal.x, r.normal.y, sin * r.normal.x),
                );
            }
        }
        mesh.stitch(rings.len() as u32 - 1, segments);
        mesh
    }

    /// Joins a grid of `(across + 1) * (along + 1)` vertices, dropping
    /// triangles that collapse to a line (such as those at a pole).
    fn stitch(&mut self, across: u32, along: u32) {
        let row = across + 1;
        for j in 0..along {
            for i in 0..across {
                let a = j * row + i;
                // The vertex normals decide which way each triangle winds.
                for tri in [[a, a + row, a + 1], [a + 1, a + row, a + row + 1]] {
                    let [p, q, r] = tri.map(|v| self.vertices[v as usize]);
                    let face = face_normal(&p, &q, &r);
                    if face.length_squared() < 1e-14 {
                        continue;
                    }
                    let outward =
                        Vec3::from(p.normal) + Vec3::from(q.normal) + Vec3::from(r.normal);
                    if face.dot(outward) >= 0.0 {
                        self.indices.extend(tri);
                    } else {
                        self.indices.extend([tri[0], tri[2], tri[1]]);
                    }
                }
            }
        }
    }

    /// Adds a flat face, whose corners go counter-clockwise seen from outside.
    pub fn face(&mut self, corners: &[Vec3], color: [u8; 4]) {
        let normal = corners[1..]
            .windows(2)
            .map(|w| (w[0] - corners[0]).cross(w[1] - corners[0]))
            .sum::<Vec3>()
            .normalize_or(Vec3::Y);
        let base = self.vertices.len() as u32;
        self.vertices.extend(corners.iter().map(|&p| Vertex {
            color,
            ..Vertex::new(p, normal)
        }));
        for i in 1..corners.len() as u32 - 1 {
            self.indices.extend([base, base + i, base + i + 1]);
        }
    }

    /// Adds another mesh to this one. If either moves, the other gets motion that stays
    /// put, and if either can be seen from behind, all of it can.
    pub fn append(&mut self, other: Self) {
        let base = self.vertices.len() as u32;
        if !self.motion.is_empty() || !other.motion.is_empty() {
            let all = self.vertices.len() + other.vertices.len();
            self.motion.resize(self.vertices.len(), Motion::default());
            self.motion.extend(other.motion);
            self.motion.resize(all, Motion::default());
        }
        self.vertices.extend(other.vertices);
        self.two_sided |= other.two_sided;
        self.indices
            .extend(other.indices.into_iter().map(|i| base + i));
    }

    fn push(&mut self, position: Vec3, normal: Vec3) {
        self.vertices.push(Vertex::new(position, normal));
    }
}

fn face_normal(a: &Vertex, b: &Vertex, c: &Vertex) -> Vec3 {
    let [a, b, c] = [a, b, c].map(|v| Vec3::from(v.position));
    (b - a).cross(c - a)
}

fn arc(from: f32, to: f32, y: f32, steps: u32) -> Vec<Ring> {
    debug_assert!(to - from <= PI + 1e-5);
    let steps = steps.max(1);
    (0..=steps)
        .map(|i| {
            let normal = Vec2::from_angle(from + (to - from) * i as f32 / steps as f32);
            Ring {
                radius: normal.x.max(0.0),
                y: y + normal.y,
                normal,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_agree_with_their_normals() {
        let shapes = [
            ("cube", Mesh::cube()),
            ("sphere", Mesh::sphere(24)),
            ("cylinder", Mesh::cylinder(24)),
            ("capsule", Mesh::capsule(0.4, 1.8, 24)),
            ("heightfield", Mesh::heightfield(16, |x, z| x * x - z * 0.3)),
        ];
        for (name, mesh) in shapes {
            assert!(!mesh.indices.is_empty(), "{name} is empty");
            for t in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = t.map(|i| mesh.vertices[i as usize]);
                let face = face_normal(&a, &b, &c).normalize();
                for v in [a, b, c] {
                    let n = Vec3::from(v.normal);
                    assert!(
                        (n.length() - 1.0).abs() < 1e-4,
                        "{name}: normal not unit length"
                    );
                    assert!(
                        face.dot(n) > 0.0,
                        "{name}: a face points away from its normal"
                    );
                }
            }
        }
    }

    #[test]
    fn joined_meshes_keep_how_they_move() {
        let goes = Motion {
            duration: 1.0,
            ..Motion::default()
        };
        let still = Mesh::cube();
        let mut moves = Mesh::cube();
        moves.motion = vec![goes; 24];
        moves.two_sided = true;
        let durations = |mesh: &Mesh| -> Vec<f32> {
            assert!(mesh.two_sided && mesh.motion.len() == mesh.vertices.len());
            mesh.motion.iter().map(|m| m.duration).step_by(24).collect()
        };
        let mut first = still.clone();
        first.append(moves.clone());
        assert_eq!(durations(&first), [0.0, 1.0]);
        let mut last = moves.clone();
        last.append(still.clone());
        assert_eq!(durations(&last), [1.0, 0.0]);
        let mut neither = still.clone();
        neither.append(still);
        assert!(neither.motion.is_empty() && !neither.two_sided);
    }

    #[test]
    fn capsule_spans_its_height() {
        let mesh = Mesh::capsule(0.4, 1.8, 24);
        let ys = mesh.vertices.iter().map(|v| v.position[1]);
        assert!(ys.clone().fold(f32::MAX, f32::min).abs() < 1e-5);
        assert!((ys.fold(f32::MIN, f32::max) - 1.8).abs() < 1e-5);
    }
}

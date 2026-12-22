//! Walking on a mesh, whatever shape it takes.
//!
//! You are kept as a face and how far you are towards each of its corners, so the
//! ground carries you along as it moves. A step goes straight across a face and,
//! at an edge, carries on at the same angle over the next: the straightest line
//! there is on a surface made of triangles.

use std::collections::HashMap;

use glam::{Mat3, Vec3};
use winter::render::Mesh;

/// The land as it was at first, to compare with how it is.
pub struct Ground {
    pub rest: Mesh,
    /// The face beyond each edge; edge n leaves from corner n.
    beyond: Vec<[Option<u32>; 3]>,
}

#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub face: usize,
    /// Adds up to 1.
    pub near: Vec3,
}

/// How a face has turned and grown since the beginning.
#[derive(Clone, Copy, Debug)]
pub struct Bent {
    pub turn: Mat3,
    pub grown: f32,
}

impl Ground {
    pub fn new(rest: Mesh) -> Self {
        let faces = rest.indices.as_chunks::<3>().0;
        let mut edges = HashMap::new();
        for (f, t) in faces.iter().enumerate() {
            for k in 0..3 {
                edges.insert((t[k], t[(k + 1) % 3]), f as u32);
            }
        }
        // The face next door goes along the same edge the other way.
        let beyond = faces
            .iter()
            .map(|t| [0, 1, 2].map(|k| edges.get(&(t[(k + 1) % 3], t[k])).copied()))
            .collect();
        Self { rest, beyond }
    }

    pub fn corners(&self, now: &Mesh, face: usize, time: f32) -> [Vec3; 3] {
        [0, 1, 2].map(|k| {
            let i = now.indices[face * 3 + k] as usize;
            now.motion[i].at(now.vertices[i].position.into(), time)
        })
    }

    pub fn is_whole(&self, now: &Mesh, face: usize) -> bool {
        let range = face * 3..face * 3 + 3;
        now.indices[range.clone()] == self.rest.indices[range]
    }

    pub fn is_gone(&self, now: &Mesh, face: usize) -> bool {
        now.indices[face * 3] == now.indices[face * 3 + 1]
    }

    pub fn at(&self, now: &Mesh, place: Place, time: f32) -> Vec3 {
        mix(self.corners(now, place.face, time), place.near)
    }

    /// Where a place was before anything moved.
    pub fn flat(&self, place: Place) -> Vec3 {
        mix(self.corners(&self.rest, place.face, 0.0), place.near)
    }

    pub fn bent(&self, now: &Mesh, face: usize, time: f32) -> Bent {
        let frame = |[a, b, c]: [Vec3; 3]| {
            let area = (b - a).cross(c - a);
            let up = area.normalize_or(Vec3::Y);
            let side = (b - a).normalize_or(Vec3::X);
            (Mat3::from_cols(side, up, side.cross(up)), area.length())
        };
        let (old, old_area) = frame(self.corners(&self.rest, face, 0.0));
        let (new, area) = frame(self.corners(now, face, time));
        Bent {
            turn: new * old.transpose(),
            grown: (area / old_area).sqrt().clamp(0.02, 2.0),
        }
    }

    pub fn walk(&self, now: &Mesh, mut place: Place, mut step: Vec3, time: f32) -> Place {
        for _ in 0..64 {
            let corners = self.corners(now, place.face, time);
            let towards = share(corners, step);
            // The first corner to be left behind entirely, and how soon.
            let leaving = (0..3)
                .filter(|&k| towards[k] < -1e-7)
                .map(|k| (k, (place.near[k] / -towards[k]).max(0.0)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((left, part)) = leaving.filter(|l| l.1 < 1.0) else {
                place.near = tidy(place.near + towards);
                return place;
            };
            place.near = tidy(place.near + towards * part);
            let edge = (left + 1) % 3;
            let next = self.beyond[place.face][edge].map(|f| f as usize);
            let Some(next) =
                next.filter(|&f| self.is_whole(now, f) && self.is_whole(now, place.face))
            else {
                return place;
            };
            // Unfolds the next face along the edge they share.
            let ends = [edge, (edge + 1) % 3];
            let ids = ends.map(|k| self.rest.indices[place.face * 3 + k]);
            let shares = ends.map(|k| place.near[k]);
            let along = (corners[ends[1]] - corners[ends[0]]).normalize_or_zero();
            let forward = (step - along * step.dot(along)).length();
            let find = |id| (0..3).find(|k| self.rest.indices[next * 3 + k] == id);
            let (Some(a), Some(b)) = (find(ids[0]), find(ids[1])) else {
                return place;
            };
            let new = self.corners(now, next, time);
            let inward = new[3 - a - b] - new[a];
            let inward = (inward - along * inward.dot(along)).normalize_or_zero();
            step = (along * step.dot(along) + inward * forward) * (1.0 - part);
            place.face = next;
            place.near = Vec3::ZERO;
            place.near[a] = shares[0];
            place.near[b] = shares[1];
        }
        place
    }

    /// The place on the ground that a ray meets first.
    pub fn hit(&self, now: &Mesh, from: Vec3, way: Vec3, time: f32) -> Option<(Place, f32)> {
        let faces = 0..self.beyond.len();
        let hits = faces.filter_map(|face| {
            let [a, b, c] = self.corners(now, face, time);
            let (u, v) = (b - a, c - a);
            let p = way.cross(v);
            let det = u.dot(p);
            if det.abs() < 1e-9 {
                return None;
            }
            let s = from - a;
            let x = s.dot(p) / det;
            let q = s.cross(u);
            let y = way.dot(q) / det;
            let far = v.dot(q) / det;
            let near = Vec3::new(1.0 - x - y, x, y);
            (near.min_element() >= 0.0 && far > 0.0).then_some((Place { face, near }, far))
        });
        hits.min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

fn mix(corners: [Vec3; 3], near: Vec3) -> Vec3 {
    corners[0] * near.x + corners[1] * near.y + corners[2] * near.z
}

fn tidy(near: Vec3) -> Vec3 {
    let near = near.max(Vec3::ZERO);
    near / near.element_sum()
}

/// How a step in space changes the nearness to each corner.
fn share([a, b, c]: [Vec3; 3], step: Vec3) -> Vec3 {
    let (u, v) = (b - a, c - a);
    let (uu, uv, vv) = (u.dot(u), u.dot(v), v.dot(v));
    let det = (uu * vv - uv * uv).max(1e-9);
    let (su, sv) = (step.dot(u), step.dot(v));
    let x = (su * vv - sv * uv) / det;
    let y = (sv * uu - su * uv) / det;
    Vec3::new(-x - y, x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walking_over_flat_ground_goes_straight() {
        let mut mesh = Mesh::heightfield(20, |_, _| 0.0);
        mesh.motion = vec![Default::default(); mesh.vertices.len()];
        let ground = Ground::new(mesh.clone());
        let (start, _) = ground
            .hit(&mesh, Vec3::new(-0.31, 1.0, -0.22), Vec3::NEG_Y, 0.0)
            .unwrap();
        let from = ground.flat(start);
        let step = Vec3::new(0.37, 0.0, 0.23);
        let end = ground.walk(&mesh, start, step, 0.0);
        assert!(ground.flat(end).distance(from + step) < 1e-4);
        // The edge of the world is as far as it goes.
        let end = ground.walk(&mesh, start, Vec3::X * 3.0, 0.0);
        assert!((ground.flat(end).x - 0.5).abs() < 0.1);
    }
}

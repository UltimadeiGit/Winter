//! The set of colliders, and simple questions about them.

use std::cell::Cell;

use glam::{Quat, Vec3};
use parry3d::{
    bounding_volume::{Aabb, BoundingVolume},
    math::Pose,
    partitioning::Bvh,
    query::Ray,
    shape::{SharedShape, TriMeshFlags},
};

/// A collider's shape, centred on its own origin.
#[derive(Clone, Debug)]
pub enum Shape {
    /// Full side lengths.
    Cuboid(Vec3),
    /// A radius.
    Ball(f32),
    /// Triangles wind counter-clockwise seen from outside.
    Mesh {
        points: Vec<Vec3>,
        triangles: Vec<[u32; 3]>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ColliderId(pub(crate) u32);

pub(crate) struct Collider {
    pub shape: SharedShape,
    pub pose: Pose,
    pub object: u32,
    pub surface: u8,
}

impl Collider {
    /// The distance to the first outward face met, and its normal.
    fn ray(&self, ray: &Ray, reach: f32) -> Option<(f32, Vec3)> {
        let Some(mesh) = self.shape.as_trimesh() else {
            // The other shapes are convex, so the only way on from inside is out.
            if self.shape.contains_point(&self.pose, ray.origin) {
                return None;
            }
            let hit = self
                .shape
                .cast_ray_and_get_normal(&self.pose, ray, reach, false)?;
            return Some((hit.time_of_impact, hit.normal));
        };
        let mut start = 0.0;
        while start <= reach {
            let from = Ray::new(ray.point_at(start), ray.dir);
            let hit =
                self.shape
                    .cast_ray_and_get_normal(&self.pose, &from, reach - start, false)?;
            let distance = start + hit.time_of_impact;
            // The normal reported for a mesh always faces the ray, so work out
            // which way the triangle really faces.
            let normal = self.pose.rotation * mesh.triangle(hit.subshape).normal()?;
            if normal.dot(ray.dir) < 0.0 {
                return Some((distance, normal));
            }
            start = distance + 1e-4;
        }
        None
    }
}

/// A place on a collider's surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfacePoint {
    pub position: Vec3,
    /// Points out of the surface.
    pub normal: Vec3,
    pub collider: ColliderId,
    /// The object this belongs to; colliders can share one.
    pub object: u32,
    /// What the surface is made of. The game decides what each value means.
    pub surface: u8,
}

#[derive(Default)]
pub struct World {
    colliders: Vec<Collider>,
    tree: Bvh,
}

impl World {
    /// Panics if a mesh has no triangles or refers to points it does not have.
    pub fn add(
        &mut self,
        shape: &Shape,
        position: Vec3,
        rotation: Quat,
        object: u32,
        surface: u8,
    ) -> ColliderId {
        let shape = match shape {
            Shape::Cuboid(size) => SharedShape::cuboid(size.x * 0.5, size.y * 0.5, size.z * 0.5),
            Shape::Ball(radius) => SharedShape::ball(*radius),
            Shape::Mesh { points, triangles } => SharedShape::trimesh_with_flags(
                points.clone(),
                triangles.clone(),
                // Stops things snagging on edges between coplanar triangles.
                TriMeshFlags::FIX_INTERNAL_EDGES,
            )
            .expect("a collision mesh needs valid triangles"),
        };
        let id = self.colliders.len() as u32;
        let pose = Pose::from_parts(position, rotation);
        self.tree.insert(shape.compute_aabb(&pose), id);
        self.colliders.push(Collider {
            shape,
            pose,
            object,
            surface,
        });
        ColliderId(id)
    }

    pub fn set_pose(&mut self, id: ColliderId, position: Vec3, rotation: Quat) {
        let collider = &mut self.colliders[id.0 as usize];
        collider.pose = Pose::from_parts(position, rotation);
        self.tree
            .insert(collider.shape.compute_aabb(&collider.pose), id.0);
    }

    /// The first surface met when travelling from `origin` along `direction`
    /// (which must have length 1). Only the outsides of things count, so a ray
    /// that starts inside something passes out of it unhindered.
    pub fn ray(&self, origin: Vec3, direction: Vec3, reach: f32) -> Option<SurfacePoint> {
        let ray = Ray::new(origin, direction);
        let nearest: Cell<Option<(f32, u32, Vec3)>> = Cell::new(None);
        self.tree.cast_ray(&ray, reach, |id, best| {
            let (distance, normal) = self.colliders[id as usize].ray(&ray, best)?;
            if nearest.get().is_none_or(|(so_far, ..)| distance < so_far) {
                nearest.set(Some((distance, id, normal)));
            }
            Some(distance)
        });
        let (distance, id, normal) = nearest.get()?;
        Some(self.surface_point(id, ray.point_at(distance), normal))
    }

    /// The nearest surface to a point outside every collider.
    pub fn closest(&self, point: Vec3, reach: f32) -> Option<SurfacePoint> {
        let (id, (distance, found)) = self.tree.project_point(point, reach, |id, best| {
            let c = &self.colliders[id as usize];
            c.shape
                .project_point_with_max_dist(&c.pose, point, true, best)
        })?;
        let towards = (found.point - point).try_normalize()?;
        // Looking at the point gives the face's own normal. That can narrowly
        // miss on an edge, where facing the asker is as good an answer as any.
        let normal = self
            .ray(point, towards, distance + 1e-3)
            .filter(|hit| hit.collider.0 == id)
            .map_or(-towards, |hit| hit.normal);
        Some(self.surface_point(id, found.point, normal))
    }

    /// Opposite corners of the box around a whole object, or nothing if no
    /// collider belongs to it.
    pub fn object_bounds(&self, object: u32) -> Option<(Vec3, Vec3)> {
        self.colliders
            .iter()
            .filter(|c| c.object == object)
            .map(|c| c.shape.compute_aabb(&c.pose))
            .reduce(|a, b| a.merged(&b))
            .map(|b| (b.mins, b.maxs))
    }

    pub(crate) fn near<'a>(&'a self, area: &'a Aabb) -> impl Iterator<Item = (u32, &'a Collider)> {
        self.tree
            .intersect_aabb(area)
            .map(|id| (id, &self.colliders[id as usize]))
    }

    pub(crate) fn surface_point(&self, id: u32, position: Vec3, normal: Vec3) -> SurfacePoint {
        let Collider {
            object, surface, ..
        } = self.colliders[id as usize];
        SurfacePoint {
            position,
            normal,
            collider: ColliderId(id),
            object,
            surface,
        }
    }
}

/// A box made of triangles.
#[cfg(test)]
pub(crate) fn box_mesh(size: Vec3) -> Shape {
    let corner = |i: u32| {
        let side = |bit: u32| if i >> bit & 1 == 0 { -0.5 } else { 0.5 };
        Vec3::new(side(0), side(1), side(2)) * size
    };
    let faces = [
        [0, 4, 6, 2],
        [1, 3, 7, 5],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 2, 3, 1],
        [4, 5, 7, 6],
    ];
    Shape::Mesh {
        points: (0..8).map(corner).collect(),
        triangles: faces
            .iter()
            .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_boxes() -> World {
        let mut world = World::default();
        world.add(
            &Shape::Cuboid(Vec3::splat(2.0)),
            Vec3::ZERO,
            Quat::IDENTITY,
            1,
            7,
        );
        world.add(
            &Shape::Cuboid(Vec3::ONE),
            Vec3::new(5.0, 0.0, 0.0),
            Quat::IDENTITY,
            2,
            0,
        );
        world
    }

    #[test]
    fn ray_finds_the_nearest_surface() {
        let hit = two_boxes()
            .ray(Vec3::new(-4.0, 0.0, 0.0), Vec3::X, 20.0)
            .unwrap();
        assert_eq!((hit.object, hit.surface), (1, 7));
        assert!(hit.position.distance(Vec3::NEG_X) < 1e-4);
        assert!(hit.normal.distance(Vec3::NEG_X) < 1e-4);
    }

    #[test]
    fn rays_pass_out_of_what_they_start_in() {
        let mut world = World::default();
        world.add(&Shape::Cuboid(Vec3::ONE), Vec3::ZERO, Quat::IDENTITY, 1, 0);
        world.add(&box_mesh(Vec3::ONE), Vec3::ZERO, Quat::IDENTITY, 2, 0);
        world.add(&box_mesh(Vec3::ONE), Vec3::X * 3.0, Quat::IDENTITY, 3, 0);
        let hit = world.ray(Vec3::ZERO, Vec3::X, 10.0).unwrap();
        assert_eq!(hit.object, 3);
        assert!(hit.normal.distance(Vec3::NEG_X) < 1e-4);
        assert!(world.ray(Vec3::ZERO, Vec3::NEG_X, 10.0).is_none());
    }

    #[test]
    fn closest_point_reports_the_face() {
        let hit = two_boxes().closest(Vec3::new(0.3, 1.5, 0.2), 1.0).unwrap();
        assert!(hit.position.distance(Vec3::new(0.3, 1.0, 0.2)) < 1e-4);
        assert!(hit.normal.distance(Vec3::Y) < 1e-4);
        assert!(two_boxes().closest(Vec3::new(0.0, 9.0, 0.0), 1.0).is_none());
    }

    #[test]
    fn moved_colliders_are_found_where_they_went() {
        let mut world = two_boxes();
        let start = Vec3::new(5.0, 5.0, 0.0);
        assert_eq!(world.ray(start, Vec3::NEG_Y, 10.0).unwrap().object, 2);
        world.set_pose(ColliderId(1), Vec3::new(20.0, 0.0, 0.0), Quat::IDENTITY);
        assert!(world.ray(start, Vec3::NEG_Y, 10.0).is_none());
        let above = Vec3::new(20.0, 5.0, 0.0);
        assert_eq!(world.ray(above, Vec3::NEG_Y, 10.0).unwrap().object, 2);
        assert_eq!(
            world.object_bounds(2).unwrap().0,
            Vec3::new(19.5, -0.5, -0.5)
        );
        assert!(world.object_bounds(3).is_none());
    }
}

//! Moving an upright capsule through the world without passing through things.

use glam::Vec3;
use parry3d::{
    bounding_volume::BoundingVolume,
    math::Pose,
    query::{self, ShapeCastOptions},
    shape::{self, Shape as _},
};

use crate::{SurfacePoint, World};

/// The gap kept between a capsule and whatever it touches.
const SKIN: f32 = 0.005;

/// An upright capsule, positioned by the point at its feet.
#[derive(Clone, Copy, Debug)]
pub struct Capsule {
    pub radius: f32,
    /// Includes both rounded ends.
    pub height: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Contact {
    /// How much of the motion was completed first, from 0 to 1.
    pub fraction: f32,
    pub point: SurfacePoint,
}

#[derive(Clone, Debug)]
pub struct Slide {
    pub position: Vec3,
    /// Everything touched along the way, in order.
    pub contacts: Vec<SurfacePoint>,
}

impl Capsule {
    fn shape(self) -> shape::Capsule {
        let top = (self.height - self.radius).max(self.radius);
        shape::Capsule::new(Vec3::Y * self.radius, Vec3::Y * top, self.radius)
    }
}

impl World {
    /// The first thing a capsule touches while moving in a straight line.
    pub fn sweep(&self, capsule: Capsule, feet: Vec3, motion: Vec3) -> Option<Contact> {
        let shape = capsule.shape();
        let (from, to) = (
            Pose::from_translation(feet),
            Pose::from_translation(feet + motion),
        );
        let area = shape.compute_swept_aabb(&from, &to).loosened(SKIN);
        let options = ShapeCastOptions {
            max_time_of_impact: 1.0,
            target_distance: SKIN,
            // Lets a capsule that starts out touching something move away.
            stop_at_penetration: false,
            ..Default::default()
        };
        self.near(&area)
            .filter_map(|(id, c)| {
                let hit = query::cast_shapes(
                    &from,
                    motion,
                    &shape,
                    &c.pose,
                    Vec3::ZERO,
                    &*c.shape,
                    options,
                )
                .expect("every collider shape supports sweeps")?;
                let normal = (c.pose.rotation * hit.normal2).try_normalize()?;
                // Leaving or grazing a surface is not running into it.
                (normal.dot(motion) < -1e-6).then(|| Contact {
                    fraction: hit.time_of_impact,
                    point: self.surface_point(id, c.pose * hit.witness2, normal),
                })
            })
            .min_by(|a, b| a.fraction.total_cmp(&b.fraction))
    }

    /// Moves a capsule, sliding along whatever it meets. If something has moved
    /// into the capsule, it is pushed out first.
    pub fn slide(&self, capsule: Capsule, feet: Vec3, motion: Vec3) -> Slide {
        let mut position = self.push_out(capsule, feet);
        let mut contacts: Vec<SurfacePoint> = Vec::new();
        let mut left = motion;
        for _ in 0..6 {
            if left.length_squared() < 1e-12 {
                break;
            }
            let Some(hit) = self.sweep(capsule, position, left) else {
                position += left;
                break;
            };
            position += left * hit.fraction;
            left *= 1.0 - hit.fraction;
            contacts.push(hit.point);
            left = keep_clear(left, &contacts);
        }
        Slide { position, contacts }
    }

    fn push_out(&self, capsule: Capsule, mut feet: Vec3) -> Vec3 {
        let shape = capsule.shape();
        for _ in 0..4 {
            let pose = Pose::from_translation(feet);
            let area = shape.compute_aabb(&pose);
            let deepest = self
                .near(&area)
                .filter_map(|(_, c)| {
                    query::contact(&pose, &shape, &c.pose, &*c.shape, 0.0)
                        .expect("every collider shape supports contacts")
                })
                .filter(|contact| contact.dist < -1e-5)
                .min_by(|a, b| a.dist.total_cmp(&b.dist));
            let Some(contact) = deepest else { break };
            feet += contact.normal2 * (SKIN - contact.dist);
        }
        feet
    }
}

/// Removes the part of a motion that goes into any of the surfaces touched.
fn keep_clear(motion: Vec3, contacts: &[SurfacePoint]) -> Vec3 {
    let into = |v: Vec3, n: Vec3| v.dot(n) < -1e-6;
    let blocked = |v: Vec3| contacts.iter().any(|c| into(v, c.normal));
    if !blocked(motion) {
        return motion;
    }
    for c in contacts {
        let along = motion.reject_from_normalized(c.normal);
        if into(motion, c.normal) && !blocked(along) {
            return along;
        }
    }
    // Two surfaces at once: only the crease between them is left.
    for (i, a) in contacts.iter().enumerate() {
        for b in &contacts[..i] {
            if let Some(crease) = a.normal.cross(b.normal).try_normalize() {
                let along = motion.project_onto_normalized(crease);
                if !blocked(along) {
                    return along;
                }
            }
        }
    }
    Vec3::ZERO
}

#[cfg(test)]
mod tests {
    use glam::Quat;

    use super::*;
    use crate::Shape;

    const BODY: Capsule = Capsule {
        radius: 0.4,
        height: 1.8,
    };

    fn corner() -> World {
        let mut world = World::default();
        let mut add =
            |size, at, object| world.add(&Shape::Cuboid(size), at, Quat::IDENTITY, object, 0);
        add(Vec3::new(20.0, 1.0, 20.0), Vec3::new(0.0, -0.5, 0.0), 1);
        add(Vec3::new(1.0, 4.0, 20.0), Vec3::new(5.5, 2.0, 0.0), 2);
        add(Vec3::new(20.0, 4.0, 1.0), Vec3::new(0.0, 2.0, 5.5), 3);
        world
    }

    #[test]
    fn falls_onto_the_floor_and_stays() {
        let world = corner();
        let mut feet = Vec3::new(0.0, 2.0, 0.0);
        for _ in 0..100 {
            feet = world.slide(BODY, feet, Vec3::Y * -0.1).position;
        }
        assert!((feet.y - SKIN).abs() < 1e-3, "resting at {}", feet.y);
    }

    #[test]
    fn slides_along_a_wall_and_stops_in_a_corner() {
        let world = corner();
        let start = Vec3::new(0.0, 0.01, 0.0);
        let slide = world.slide(BODY, start, Vec3::new(8.0, 0.0, 2.0));
        assert!(
            (slide.position.x - (4.6 - SKIN)).abs() < 2e-3,
            "{:?}",
            slide.position
        );
        assert!(
            (slide.position.z - 2.0).abs() < 1e-2,
            "{:?}",
            slide.position
        );
        assert_eq!(slide.contacts[0].object, 2);

        let end = world
            .slide(BODY, start, Vec3::new(30.0, 0.0, 29.0))
            .position;
        assert!(end.x < 4.6 && end.z < 4.6, "{end:?}");
        assert!(end.x > 4.5 && end.z > 4.5, "{end:?}");
    }

    #[test]
    fn fast_motion_does_not_pass_through_walls() {
        let end = corner()
            .slide(BODY, Vec3::new(0.0, 0.01, 0.0), Vec3::X * 500.0)
            .position;
        assert!(end.x < 4.6);
    }

    #[test]
    fn is_pushed_out_of_things() {
        let end = corner()
            .slide(BODY, Vec3::new(4.8, 0.01, 0.0), Vec3::ZERO)
            .position;
        assert!(end.x <= 4.6, "{end:?}");
    }
}

//! Travelling across surfaces: along floors, up walls, around corners and from
//! one object to the next.
//!
//! This feels its way with short rays instead of following a mesh, so surfaces
//! need not be joined up; it is enough for them to touch.

use glam::{Quat, Vec3};

use crate::{SurfacePoint, World};

/// How far off the surface to look from.
const LIFT: f32 = 0.02;
const LONGEST_STEP: f32 = 0.1;
const SHORTEST_STEP: f32 = 0.001;
/// Rounding allowance when deciding where two faces meet.
const SLACK: f32 = 1e-3;
/// How far off the surface to look for ledges that are lower than `LIFT`.
const LOW: f32 = SLACK * 0.5;

#[derive(Clone, Copy, Debug)]
pub enum Stop {
    /// Reached a surface that `can_enter` turned down.
    Blocked(SurfacePoint),
    /// The surface ended with nothing to continue onto.
    Edge,
}

#[derive(Clone, Copy, Debug)]
pub struct Walk {
    pub point: SurfacePoint,
    /// Straight ahead at the end, having turned with the surface.
    pub direction: Vec3,
    pub travelled: f32,
    /// Why the walk ended early, if it did.
    pub stop: Option<Stop>,
}

/// Where the surface goes next.
enum Next {
    /// More of the same flat face.
    Flat(SurfacePoint),
    /// Another face, met after the given distance.
    Fold(f32, SurfacePoint),
}

impl World {
    /// Goes straight ahead over the surface for `distance`, asking
    /// `can_enter` before moving onto each new face.
    pub fn walk(
        &self,
        from: &SurfacePoint,
        direction: Vec3,
        distance: f32,
        can_enter: impl Fn(&SurfacePoint) -> bool,
    ) -> Walk {
        let direction = direction
            .reject_from_normalized(from.normal)
            .normalize_or_zero();
        let mut walk = Walk {
            point: *from,
            direction,
            travelled: 0.0,
            stop: None,
        };
        if direction == Vec3::ZERO {
            return walk;
        }
        let mut longest = LONGEST_STEP;
        // Every pass moves on, turns a corner or halves the step, so this limit
        // only matters for degenerate geometry.
        let mut passes = 64 + (distance / SHORTEST_STEP) as u32;
        while distance - walk.travelled > 1e-5 && walk.stop.is_none() && passes > 0 {
            passes -= 1;
            let step = longest.min(distance - walk.travelled);
            let can_shorten = step > SHORTEST_STEP;
            match self.look_ahead(&walk, step) {
                Some(Next::Flat(to)) if can_enter(&to) => {
                    walk.point = to;
                    walk.travelled += step;
                    longest = (longest * 2.0).min(LONGEST_STEP);
                }
                Some(Next::Fold(after, to)) if can_enter(&to) => {
                    let position = walk.point.position + walk.direction * after;
                    walk.direction = turn(walk.direction, walk.point.normal, to.normal);
                    walk.point = SurfacePoint { position, ..to };
                    walk.travelled += after;
                    longest = (longest * 2.0).min(LONGEST_STEP);
                }
                Some(Next::Fold(after, to)) => {
                    // Stay just short of the join, clearly on this side of it.
                    let after = (after - SHORTEST_STEP).max(0.0);
                    walk.point.position += walk.direction * after;
                    walk.travelled += after;
                    walk.stop = Some(Stop::Blocked(to));
                }
                _ if can_shorten => longest = step * 0.5,
                Some(Next::Flat(to)) => walk.stop = Some(Stop::Blocked(to)),
                None => walk.stop = Some(Stop::Edge),
            }
        }
        // On curved shapes, joins lie slightly outside the surface itself.
        let above = walk.point.position + walk.point.normal * LIFT;
        if let Some(settled) = self.ray(above, -walk.point.normal, LIFT * 2.0)
            && settled.collider == walk.point.collider
        {
            walk.point.position = settled.position;
        }
        walk
    }

    fn look_ahead(&self, walk: &Walk, step: f32) -> Option<Next> {
        let (here, normal, ahead) = (walk.point.position, walk.point.normal, walk.direction);
        // How far ahead the plane of another face crosses this one.
        let join = |other: &SurfacePoint| {
            let slope = ahead.dot(other.normal);
            let after = (other.position - here).dot(other.normal) / slope;
            (slope.abs() > 1e-5 && after > -SLACK && after < step + SLACK)
                .then(|| after.clamp(0.0, step))
        };

        // Something rising in front, such as a wall.
        let wall = self
            .ray(here + normal * LIFT, ahead, step + LIFT)
            .filter(|hit| hit.normal.dot(ahead) < -1e-3);
        if let Some(wall) = wall
            && let Some(after) = join(&wall)
        {
            return Some(Next::Fold(after, wall));
        }

        // The ground at the end of the step.
        let ground = self.ray(here + ahead * step + normal * LIFT, -normal, LIFT + step);
        if let Some(ground) = ground {
            let drop = (ground.position - here).dot(normal);
            if ground.normal.dot(normal) > 0.99999 {
                if drop.abs() < SLACK {
                    return Some(Next::Flat(ground));
                }
            } else if ground.normal.dot(normal) > 0.0
                && let Some(after) = join(&ground)
            {
                return Some(Next::Fold(after, ground));
            }
        }

        // Something so low that the first look went over it.
        let ledge = self
            .ray(
                here - ahead * SLACK + normal * LOW,
                ahead,
                step + SLACK * 2.0,
            )
            .filter(|hit| hit.normal.dot(ahead) < -1e-3);
        if let Some(ledge) = ledge
            && let Some(after) = join(&ledge)
        {
            return Some(Next::Fold(after, ledge));
        }

        // An outside corner: look back at the side we have just passed. What is right
        // under the surface comes first, as something thin may lie on something else.
        [LOW, LIFT].into_iter().find_map(|depth| {
            let side = self
                .ray(
                    here + ahead * step - normal * depth,
                    -ahead,
                    step + LIFT * 4.0,
                )
                .filter(|hit| hit.normal.dot(ahead) > 1e-3)?;
            join(&side).map(|after| Next::Fold(after, side))
        })
    }
}

/// Turns a direction by the angle between two faces.
fn turn(direction: Vec3, from: Vec3, to: Vec3) -> Vec3 {
    let turned = Quat::from_rotation_arc(from, to) * direction;
    turned.reject_from_normalized(to).normalize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Shape, world::box_mesh};

    fn cuboid(world: &mut World, size: Vec3, at: Vec3, object: u32, surface: u8) {
        world.add(&Shape::Cuboid(size), at, Quat::IDENTITY, object, surface);
    }

    fn below(world: &World, x: f32, z: f32) -> SurfacePoint {
        world.ray(Vec3::new(x, 10.0, z), Vec3::NEG_Y, 20.0).unwrap()
    }

    fn assert_near(a: Vec3, b: Vec3) {
        assert!(a.distance(b) < 5e-3, "{a} is not near {b}");
    }

    #[test]
    fn goes_all_the_way_around_a_cube() {
        let mut world = World::default();
        cuboid(&mut world, Vec3::splat(2.0), Vec3::ZERO, 1, 0);
        let start = below(&world, 0.2, 0.3);
        let walk = world.walk(&start, Vec3::X, 8.0, |_| true);
        assert!(walk.stop.is_none(), "{walk:?}");
        assert_near(walk.point.position, start.position);
        assert_near(walk.direction, Vec3::X);
    }

    #[test]
    fn crosses_edges_at_an_angle_in_a_straight_line() {
        let mut world = World::default();
        cuboid(&mut world, Vec3::splat(2.0), Vec3::ZERO, 1, 0);
        // Unfolded flat, this is a straight diagonal: 2 across and 1 along.
        let walk = world.walk(
            &below(&world, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 1.0),
            5f32.sqrt() * 0.9,
            |_| true,
        );
        assert_near(walk.point.position, Vec3::new(1.0, 0.2, 0.9));
        assert_near(walk.direction, Vec3::new(0.0, -2.0, 1.0).normalize());
    }

    #[test]
    fn climbs_from_a_floor_onto_a_separate_wall() {
        let mut world = World::default();
        cuboid(
            &mut world,
            Vec3::new(10.0, 1.0, 10.0),
            Vec3::new(0.0, -0.5, 0.0),
            1,
            0,
        );
        cuboid(
            &mut world,
            Vec3::new(1.0, 4.0, 10.0),
            Vec3::new(3.5, 2.0, 0.0),
            2,
            0,
        );
        let walk = world.walk(&below(&world, 0.0, 0.0), Vec3::X, 4.5, |_| true);
        assert_near(walk.point.position, Vec3::new(3.0, 1.5, 0.0));
        assert_near(walk.direction, Vec3::Y);
        assert_eq!(walk.point.object, 2);
        // And back down again.
        let back = world.walk(&walk.point, Vec3::NEG_Y, 4.5, |_| true);
        assert_near(back.point.position, Vec3::ZERO);
        assert_eq!(back.point.object, 1);
    }

    #[test]
    fn climbs_onto_low_ledges_and_down_again() {
        type Make = fn(Vec3) -> Shape;
        for make in [Shape::Cuboid as Make, box_mesh as Make] {
            for high in [0.0015, 0.005, 0.01, 0.015, 0.02, 0.025, 0.05] {
                // Lying on the floor, or reaching down into it.
                for deep in [0.0, 0.2] {
                    let mut world = World::default();
                    // Two of the joins between tiles are hidden under the ledge.
                    for tile in -4..4 {
                        let at = Vec3::new(tile as f32 * 0.45 + 0.225, -0.5, 0.0);
                        let size = Vec3::new(0.45, 1.0, 4.0);
                        world.add(&make(size), at, Quat::IDENTITY, 1, 0);
                    }
                    let at = Vec3::new(0.5, (high - deep) * 0.5, 0.0);
                    let size = Vec3::new(1.0, high + deep, 4.0);
                    world.add(&make(size), at, Quat::IDENTITY, 2, 0);
                    for ticks in [1, 7, 60, 400] {
                        let mut walk =
                            world.walk(&below(&world, -0.7, 0.1), Vec3::X, 0.0, |_| true);
                        let mut go = |distance: f32| {
                            for _ in 0..ticks {
                                let step = distance / ticks as f32;
                                walk = world.walk(&walk.point, walk.direction, step, |_| true);
                                assert!(walk.stop.is_none(), "{high} {deep} {ticks}: {walk:?}");
                            }
                            walk
                        };
                        let on = go(1.2 + high);
                        assert_near(on.point.position, Vec3::new(0.5, high, 0.1));
                        assert_eq!(on.point.object, 2);
                        let off = go(0.8 + high);
                        assert_near(off.point.position, Vec3::new(1.3, 0.0, 0.1));
                        assert_near(off.direction, Vec3::X);
                        assert_eq!(off.point.object, 1);
                    }
                }
            }
        }
    }

    #[test]
    fn climbs_a_wall_that_begins_exactly_where_the_floor_ends() {
        type Make = fn(Vec3) -> Shape;
        for make in [Shape::Cuboid as Make, box_mesh as Make] {
            let mut world = World::default();
            world.add(
                &make(Vec3::new(14.0, 0.2, 14.0)),
                Vec3::Y * -0.1,
                Quat::IDENTITY,
                1,
                0,
            );
            world.add(
                &make(Vec3::new(0.2, 4.4, 14.0)),
                Vec3::new(-7.1, 2.0, 0.0),
                Quat::IDENTITY,
                2,
                0,
            );
            let start = below(&world, -6.0, 1.0);
            // Try many step sizes, so ticks end in every position near the join.
            for ticks in 40..140 {
                let mut walk = world.walk(&start, Vec3::new(-0.86, 0.0, -0.51), 0.0, |_| true);
                for _ in 0..ticks {
                    walk = world.walk(&walk.point, walk.direction, 3.0 / ticks as f32, |_| true);
                }
                assert_eq!(walk.point.object, 2, "{ticks} ticks: {walk:?}");
                assert!(walk.point.position.y > 1.0, "{ticks} ticks: {walk:?}");
                assert_near(walk.point.normal, Vec3::X);
            }
        }
    }

    #[test]
    fn crosses_between_tiles_but_stops_at_a_forbidden_surface() {
        let mut world = World::default();
        for (x, surface) in [(0.0, 1), (2.0, 1), (4.0, 0)] {
            cuboid(
                &mut world,
                Vec3::new(2.0, 1.0, 2.0),
                Vec3::new(x, -0.5, 0.0),
                x as u32 + 1,
                surface,
            );
        }
        let start = below(&world, 0.0, 0.0);
        let walk = world.walk(&start, Vec3::X, 10.0, |p| p.surface == 1);
        assert_near(walk.point.position, Vec3::new(3.0, 0.0, 0.0));
        assert_eq!(walk.point.object, 3);
        assert!(matches!(walk.stop, Some(Stop::Blocked(p)) if p.object == 5));
    }

    #[test]
    fn stops_at_the_end_of_an_open_surface() {
        let mut world = World::default();
        let points = [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)];
        let sheet = Shape::Mesh {
            points: points.map(|(x, z)| Vec3::new(x, 0.0, z)).to_vec(),
            triangles: vec![[0, 1, 2], [0, 2, 3]],
        };
        world.add(&sheet, Vec3::ZERO, Quat::IDENTITY, 1, 0);
        let walk = world.walk(&below(&world, 0.0, 0.1), Vec3::X, 5.0, |_| true);
        assert!(matches!(walk.stop, Some(Stop::Edge)), "{walk:?}");
        assert_near(walk.point.position, Vec3::new(1.0, 0.0, 0.1));
    }

    #[test]
    fn follows_a_ball_and_stays_on_it() {
        let mut world = World::default();
        world.add(&Shape::Ball(1.0), Vec3::ZERO, Quat::IDENTITY, 1, 0);
        let around = std::f32::consts::TAU;
        let walk = world.walk(&below(&world, 0.0, 0.0), Vec3::X, around, |_| true);
        assert!(walk.stop.is_none(), "{walk:?}");
        assert!((walk.point.position.length() - 1.0).abs() < 1e-3);
        // Cutting corners between steps costs a little distance.
        assert!(walk.point.position.distance(Vec3::Y) < 0.05, "{walk:?}");
    }

    #[test]
    fn many_short_walks_match_one_long_one() {
        let mut world = World::default();
        cuboid(&mut world, Vec3::splat(2.0), Vec3::ZERO, 1, 0);
        let start = below(&world, 0.2, 0.3);
        let heading = Vec3::new(1.0, 0.0, 0.4);
        let long = world.walk(&start, heading, 6.0, |_| true);
        let mut short = world.walk(&start, heading, 0.0, |_| true);
        for _ in 0..200 {
            short = world.walk(&short.point, short.direction, 0.03, |_| true);
            assert!(short.stop.is_none(), "{short:?}");
        }
        assert!(
            short.point.position.distance(long.point.position) < 0.02,
            "{short:?} {long:?}"
        );
    }
}

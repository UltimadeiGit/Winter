// Checks [[activity:modify-bend]]: does the land bend in SECONDS, by paths that
// know their speed, and does it still come apart and vanish afterwards?
// Run from the root of a sandbox copy of horizon:
//   node red/activities/checks/bend.js [SECONDS]
'use strict';
const seconds = Number(process.argv[2] || 15);
if (!(seconds > 0)) throw new Error('SECONDS must be a number above 0');

require('./sandbox.js').test(`
use glam::{Vec3, vec2};

use crate::world::World;

const SECONDS: f32 = ${seconds.toFixed(3)};

#[test]
fn it_bends_in_time_and_then_ends() {
    let (mut world, start) = World::new().unwrap();
    world.wake();
    let bent_by = ((SECONDS + 170.0 / 60.0) * 30.0).ceil() as i32;
    let mut updates = 0;
    for tick in 1..=bent_by {
        updates += world.advance().work.points;
        if tick % 10 != 0 {
            continue;
        }
        let mesh = world.land_skin().mesh();
        let time = (tick as f32 + 0.5) / 30.0;
        for (i, from) in start.land.vertices.iter().enumerate().step_by(37) {
            let x = Vec3::from(from.position);
            let far = vec2(x.x, x.z).length();
            let u = ((time - far / 60.0) / SECONDS).clamp(0.0, 1.0);
            let b = 0.0125 * u * u * (3.0 - 2.0 * u);
            let d = 1.0 + 2.0 * b * x.y + b * b * x.length_squared();
            let truth = (x + Vec3::Y * b * x.length_squared()) / d;
            let at = mesh.motion[i].at(mesh.vertices[i].position.into(), time);
            assert!(
                at.distance(truth) < 0.05,
                "{:.1} s after waking, a point {far:.0} m out is {:.3} m from where a bend of {SECONDS} s has it",
                time,
                at.distance(truth)
            );
        }
    }
    let each = updates as f32 / start.points.len() as f32;
    println!("the bend is right, with {each:.1} updates for each point");
    for _ in bent_by..75 * 30 {
        world.advance();
    }
    let left = world.land_graph().node_count();
    assert_eq!(left, 33, "75 s after waking the land should be gone, down to its clock's 33 nodes");
    println!("and the land is gone by the end");
}
`);

// Checks [[activity:make-level]]: does the rule Level bring the neighbours of a
// point to its height, once, and touch nothing else?
// Run from the root of a sandbox copy of horizon:
//   node red/activities/checks/level.js
'use strict';
require('./sandbox.js').test(`
use std::collections::HashSet;

use crate::world::World;

#[test]
fn level_makes_a_flat_place() {
    let (mut world, start) = World::new().unwrap();
    let height = |world: &World, i: usize| world.land_skin().mesh().vertices[i].position[1];
    for k in [40, 700, 3000, 6000] {
        let before: Vec<f32> = (0..start.points.len()).map(|i| height(&world, i)).collect();
        let faces = start.land.indices.as_chunks::<3>().0.iter();
        let near: HashSet<usize> = faces
            .filter(|corners| corners.contains(&(k as u32)))
            .flatten()
            .map(|&i| i as usize)
            .collect();
        world.apply_to_land("Level", &[start.points[k].into()]);
        for _ in 0..20 {
            world.advance();
        }
        for (i, was) in before.iter().enumerate() {
            let now = height(&world, i);
            let wanted = if near.contains(&i) { before[k] } else { *was };
            assert!(
                (now - wanted).abs() < 0.001,
                "levelling point {k}: point {i} went from {was:.2} to {now:.2}, not {wanted:.2}"
            );
        }
        println!("point {k}: {} neighbours are at its height, {:.2}", near.len() - 1, before[k]);
    }
}
`);

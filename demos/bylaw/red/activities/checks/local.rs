// For activity modify-local: how far from its block does a law that was just changed reach?
#![allow(dead_code)]
#[path = "../src/law.rs"]
mod law;
#[path = "../src/world.rs"]
mod world;

use world::World;

#[test]
fn check_local() {
    let mut world = World::new().expect("the rules compile");
    world.turn(0);
    let block = world.cells[world.site(0).expect("it stands somewhere")].at;
    let before: Vec<_> = world.cells.iter().map(|c| c.kind).collect();
    for _ in 0..100 {
        world.step();
    }
    let changed = world.cells.iter().zip(&before).filter(|(c, was)| c.kind != **was);
    let far: Vec<f32> = changed.map(|(c, _)| c.at.distance(block)).collect();
    let furthest = far.iter().copied().fold(0.0, f32::max);
    println!("the turned law changed {} plots, the furthest {furthest:.2} from its block", far.len());
    assert!(furthest > 10.0, "that is less than a law with a reach of 12 should change");
    // The reach is measured to the first of the two plots, and the other is 2 from it.
    assert!(furthest < 14.01, "with a reach of 12, nothing further off than 14 can change");
    println!("passed");
}

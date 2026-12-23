//! Measures a scroll for the checks of RED's activities, with the game's own
//! world and rules. `check.js` puts this file in `examples/` of a sandbox and runs it.
//!
//! To look at, for a prediction:
//!   culms    how many culms a stand of ten has, tick by tick
//!   river    each step of two rivers from the same place, one each way
//!   birds    who comes to one of everything
//!
//! To judge a change:
//!   geese    how many geese are with the moon after a minute
//!   tufts    how many of the pieces of ground have grass, on six scrolls
//!   heron    how many birds of each kind come to a pool and to bamboo by a river

#[path = "../src/gesture.rs"]
#[allow(dead_code)]
mod gesture;
#[path = "../src/world.rs"]
#[allow(dead_code)]
mod world;

use gesture::Shape;
use glam::vec2;
use world::{Class, World};

/// How many birds there are of each kind, from 1.
fn birds(world: &World) -> [usize; 6] {
    let mut kinds = [0; 6];
    let birds = world.now.things.iter().filter(|t| t.class == Class::Bird);
    birds.for_each(|b| kinds[b.n.clamp(0, 5) as usize] += 1);
    kinds
}

fn river(world: &mut World, x: f32, way: f32) {
    let (_, y) = world.floor(vec2(x, 0.0)).expect("there is ground");
    let line = vec![vec2(x, y)];
    world.plant(&Shape::River { line, way }, 9.0);
}

/// Bamboo that is painted straight up.
fn bamboo(world: &mut World, x: f32, want: i32) {
    let (place, y) = world.floor(vec2(x, 0.0)).expect("there is ground");
    let (at, toward) = (vec2(x, y), 0.0);
    world.plant(&Shape::Bamboo { place, at, want, toward }, 20.0);
}

fn main() {
    let what = std::env::args().nth(1).unwrap_or_default();
    match what.as_str() {
        "culms" => {
            let mut world = World::new(1).expect("the rules load");
            bamboo(&mut world, 13.4, 10);
            println!("just planted: {}", world.count(Class::Culm));
            for tick in 1..=20 {
                world.tick();
                println!("after tick {tick}: {}", world.count(Class::Culm));
            }
        }
        "river" => {
            for way in [1.0, -1.0] {
                println!("way {way}:");
                let mut world = World::new(1).expect("the rules load");
                river(&mut world, 39.0, way);
                let mut ends = false;
                let mut pieces = 0;
                for tick in 1..=40 {
                    world.tick();
                    let water = world.now.things.iter().filter(|t| t.class == Class::Water);
                    let last = water.max_by_key(|t| (t.n, t.born as i32)).expect("there is water");
                    if (last.n != pieces || last.flag) && !ends {
                        (pieces, ends) = (last.n, last.flag);
                        let end = if ends { ", and stands still" } else { "" };
                        println!("  tick {tick}: at {:.2} {:.2}{end}", last.at.x, last.at.y);
                    }
                }
            }
        }
        "birds" => {
            for seed in 1..=5 {
                let mut world = World::new(seed).expect("the rules load");
                river(&mut world, 36.0, 1.0);
                bamboo(&mut world, 41.8, 10);
                // Broad enough for several pines: on a small one there may be only one.
                let line = [(20.5, -1.5), (23.0, 2.5), (25.0, 1.5), (28.0, 4.5), (30.0, 3.0), (31.7, 2.6)];
                let line = line.map(|(x, y)| vec2(x, y)).to_vec();
                world.plant(&Shape::Mountain(line), 20.0);
                let (at, size) = (vec2(70.0, 5.0), 1.2);
                world.plant(&Shape::Moon { at, size }, 22.0);
                (0..1500).for_each(|_| world.tick());
                let [_, cranes, magpies, swallows, geese, _] = birds(&world);
                println!(
                    "scroll {seed}: {cranes} cranes, {magpies} magpies, {swallows} swallows, {geese} geese: {} birds",
                    world.birds()
                );
            }
        }
        "geese" => {
            for seed in 1..=3 {
                let mut world = World::new(seed).expect("the rules load");
                let (at, size) = (vec2(70.0, 5.0), 1.2);
                world.plant(&Shape::Moon { at, size }, 22.0);
                (0..600).for_each(|_| world.tick());
                println!("{}", birds(&world)[4]);
            }
        }
        "tufts" => {
            for seed in 1..=6 {
                let world = World::new(seed).expect("the rules load");
                let ground = world.count(Class::Ground) + world.count(Class::Brink);
                println!("{} {ground}", world.count(Class::Tuft));
            }
        }
        "heron" => {
            for seed in 1..=3 {
                // A river that ends in a pool, and no bamboo.
                let mut world = World::new(seed).expect("the rules load");
                river(&mut world, 6.0, 1.0);
                (0..600).for_each(|_| world.tick());
                let pool = birds(&world)[5];
                // A river with bamboo by it, which must still get both of its cranes.
                let mut world = World::new(seed).expect("the rules load");
                river(&mut world, 6.0, 1.0);
                bamboo(&mut world, 8.0, 8);
                (0..1200).for_each(|_| world.tick());
                let [_, cranes, _, _, _, herons] = birds(&world);
                println!("{pool} {cranes} {herons}");
            }
        }
        _ => panic!("culms, river, birds, geese, tufts or heron"),
    }
}

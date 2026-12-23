//! Plays the island's own world, with the rules as they are in this copy, and
//! checks what an activity asked for. rules.js puts this file in examples/ and
//! runs it from the root of a sandbox copy of seasons.
#![allow(dead_code)]

#[path = "../src/world.rs"]
mod world;

use std::{
    collections::{BTreeMap, HashMap},
    process::exit,
};

use winter::graph::NodeId;
use world::World;

fn main() {
    let wanted = std::env::args().nth(1).unwrap_or_default();
    let passed = match wanted.as_str() {
        "fork" => fork(),
        "seed" => seed(),
        "stitch" => stitch(),
        _ => {
            println!("checks: fork, seed, stitch");
            false
        }
    };
    println!("{}", if passed { "passed" } else { "not yet" });
    exit(i32::from(!passed));
}

fn until(world: &mut World, year: f64) {
    while world.year() < year {
        world.tick().expect("the rules work");
    }
}

fn set(world: &mut World, node: NodeId, name: &str, value: f64) {
    let class = world.graph.node_class(node);
    let slot = world.names.slot(class, name);
    *world.graph.node_value_mut(node, slot) = value.into();
}

/// Plants that are fed a little every tick grow large, and none of them dies.
fn fork() -> bool {
    let mut world = World::new(240.0).expect("the rules load");
    world.leave();
    // After spring, when tips no longer turn into bulbs at a depth of 3.
    until(&mut world, 0.5);
    let mut died: BTreeMap<u32, u32> = BTreeMap::new();
    let mut large = 0.0f64;
    let mut before: HashMap<NodeId, f64> = HashMap::new();
    while world.year() < 0.75 {
        let plants: Vec<NodeId> = world.graph.nodes_of(world.names.plant).collect();
        for &plant in &plants {
            let sap = world.names.of(&world.graph, plant, "sap");
            set(&mut world, plant, "sap", sap.max(0.6) + 0.005);
            before.insert(plant, world.names.of(&world.graph, plant, "parts"));
        }
        world.tick().expect("the rules work");
        for plant in plants {
            if !world.graph.has_node(plant) {
                *died.entry(before[&plant] as u32).or_default() += 1;
            } else {
                large = large.max(world.names.of(&world.graph, plant, "parts"));
            }
        }
    }
    for (parts, count) in &died {
        println!("{count} plants of {parts} parts went from 0.6 sap or more to none in one tick");
    }
    println!("the largest plant that lived had {large} parts");
    died.is_empty() && large > 8.0
}

/// A seed carried for more than a year can still be planted, and one that has
/// lain on the ground for that long still rots.
fn seed() -> bool {
    let mut world = World::new(60.0).expect("the rules load");
    world.leave();
    let seed = world.graph.nodes_of(world.names.seed).next().expect("the island has seeds");
    let on = world.graph.outgoing(seed).next().expect("it lies somewhere");
    let plot = world.graph.target(on);
    let taken = world.act("TakeSeed", &[seed.into()]).expect("TakeSeed works");
    until(&mut world, 1.25);
    let planted = world.act("PlantSeed", &[plot.into()]).expect("PlantSeed works");
    let plants = world.graph.nodes_of(world.names.plant).count();
    world.tick().expect("the rules work");
    let grew = world.graph.nodes_of(world.names.plant).count() > plants;
    let kept = world.graph.has_node(seed) || grew;
    println!("carried for more than a year, then planted: taken {taken}, planted {planted}, there after one tick {kept}");

    let old = world.graph.add_node(world.names.seed);
    world.graph.add_edge(world.names.on, old, plot);
    set(&mut world, old, "age", 70.0);
    set(&mut world, old, "wait", 5.0);
    world.tick().expect("the rules work");
    let rots = !world.graph.has_node(old);
    println!("left on the ground for more than 1.1 years: rots {rots}");
    taken && planted && kept && rots
}

/// Stitch(w, p) spends a carried seed to mend one rift at a plot, in autumn too.
fn stitch() -> bool {
    let mut world = World::new(240.0).expect("the rules load");
    world.leave();
    until(&mut world, 0.75);
    let rift = world.graph.edges_of(world.names.rift).next().expect("autumn breaks ground");
    let plot = world.graph.source(rift);
    let broken = |world: &World| {
        let edges = world.graph.incident(plot);
        edges.filter(|&e| world.graph.edge_class(e) == world.names.rift).count()
    };
    let before = broken(&world);
    let act = |world: &mut World| match world.act("Stitch", &[plot.into()]) {
        Ok(done) => Some(done),
        Err(e) => {
            println!("{e}");
            None
        }
    };
    let Some(empty) = act(&mut world) else { return false };
    println!("with no seed in hand: did something {empty} (wanted false)");
    let on = world.graph.edges_of(world.names.on);
    let lying: Vec<NodeId> = on.map(|e| world.graph.source(e)).collect();
    let is_seed = |&n: &NodeId| world.graph.node_class(n) == world.names.seed;
    let seed = lying.into_iter().find(is_seed).expect("a seed lies somewhere");
    world.act("TakeSeed", &[seed.into()]).expect("TakeSeed works");
    let Some(done) = act(&mut world) else { return false };
    let spent = !world.graph.has_node(seed);
    world.tick().expect("the rules work");
    let after = broken(&world);
    println!("with a seed: did something {done}, seed spent {spent}, rifts at the plot {before} before and {after} one tick later");
    !empty && done && spent && after + 1 == before
}

// For activity make-thing: is there an eighth kind of thing, and does every law about it hold together?
#![allow(dead_code)]
#[path = "../src/law.rs"]
mod law;
#[path = "../src/world.rs"]
mod world;

use law::{KINDS, Law};
use winter::graph::{Program, syntax};
use world::{BLOCKS, World};

const MODEL: &str = include_str!("../rules/bylaw.gm");
const RULES: &str = include_str!("../rules/bylaw.grg");

#[test]
fn check_thing() {
    let all = KINDS.len();
    assert!(all >= 8, "KINDS still has {all} things in it");
    for (i, kind) in KINDS.iter().enumerate() {
        assert_eq!(*kind as usize, i, "{kind:?} is not in the same place in Kind and in KINDS");
        let same = KINDS.iter().filter(|k| k.class() == kind.class() || k.word() == kind.word());
        assert_eq!(same.count(), 1, "{kind:?} shares its class or its word");
    }
    let new = KINDS[all - 1];
    let mut laws = 0;
    for number in 0..all.pow(4) {
        let law: Law = std::array::from_fn(|i| KINDS[number / all.pow(i as u32) % all]);
        if !law.contains(&new) {
            continue;
        }
        let text = RULES.to_string() + &law::write(0, law);
        let files = [("bylaw.grg", &*text), ("bylaw.gm", MODEL)];
        let parsed = syntax::parse(&files).expect("the rules can be read");
        if let Err(e) = Program::new(&parsed) {
            panic!("{law:?} does not compile: {e}");
        }
        laws += 1;
    }
    println!("all {laws} laws about {} compile", new.word());
    let world = World::new().expect("the world can be made");
    let lies = world.cells.iter().filter(|c| c.kind == new).count();
    let shown = (0..BLOCKS).filter(|b| world.law(*b).contains(&new)).count();
    println!("it is on {lies} plots and {shown} blocks");
    assert!(lies + shown > 0, "it is nowhere in the world, so nobody will ever see it");
    println!("passed");
}

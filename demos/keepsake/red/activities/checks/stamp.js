// Checks [[activity:make-stamp]]: does the lever, pulled with a thing in hand, put a
// copy of it in the tray, in the next inks, and leave the original where it was?
// And does it do what it did before with a globe in hand, or nothing?
// Run from the root of a sandbox copy of keepsake: node red/activities/checks/stamp.js
'use strict';
require('./sandbox.js').test(`
use std::path::Path;

use winter::app::{Config, Script, run_script};

use super::*;

/// The game after pulling the lever with something in hand, and what is new in it.
fn pull(kind: Option<Kind>) -> (Keepsake, Vec<Thing>) {
    let mut game = Keepsake::new().unwrap();
    let here = game.world.here();
    if let Some(kind) = kind {
        let all = &game.world.place().things;
        let thing = all.iter().find(|t| t.kind == kind).unwrap().body.node;
        assert!(game.world.apply_in(here, "Lift", &[thing.into()]));
    }
    let at = vec3(LEVER.x + 0.6, 0.0, LEVER.y + 0.6);
    game.you = [at; 2];
    game.world.set_you(at, 0.0);
    let before: Vec<NodeId> = game.world.place().things.iter().map(|t| t.body.node).collect();
    let script = Script::parse("5 tap act\\n20 end", &bindings()).unwrap();
    run_script(&mut game, &script, Path::new("."), &Config::default()).unwrap();
    let all = game.world.place().things.iter().copied();
    let new = all.filter(|t| !before.contains(&t.body.node)).collect();
    (game, new)
}

#[test]
fn the_press_stamps_what_you_hold() {
    for kind in [Kind::Sheep, Kind::Pencil] {
        let (game, new) = pull(Some(kind));
        assert_eq!(new.len(), 1, "with a {} in hand there should be one new thing", kind.name());
        let copy = new[0];
        assert!(copy.kind == kind && copy.body.level == 0, "the copy is another thing: {copy:?}");
        assert!(!copy.held, "the copy should lie in the tray, not be held");
        assert!(copy.flat().distance(TRAY) < 1.0, "the copy is not in the tray: {copy:?}");
        assert_eq!(copy.body.run, 1, "the copy should be in the inks of the next run");
        let held = game.world.place().held();
        let held = held.unwrap_or_else(|| panic!("you should still hold the {}", kind.name()));
        assert!(held.kind == kind && held.body.run == 0, "you hold another thing: {held:?}");
        println!("a {} is stamped", kind.name());
    }
}

#[test]
fn globes_and_empty_hands_are_not_stamped() {
    for kind in [None, Some(Kind::Globe)] {
        let (game, new) = pull(kind);
        assert!(new.is_empty(), "holding {kind:?}, nothing should be stamped, but: {new:?}");
        assert_eq!(game.world.glasses.len(), 1);
    }
}
`);

Notes on the small program behind the checks.

## file
at: file
kind: overview usage
concepts: scripted-play random
hash: 8e70d383cf65
up: 8f702cad

Plants strokes on a fresh scroll, ticks it, and prints what came of them. It includes the game's own `world.rs` and `gesture.rs` by path, so in a sandbox it measures *your* rules. `red/activities/checks/check.js` copies it into `examples/` and runs it, for [[activity:predict-culms]], [[activity:trace-river]], [[activity:count-birds]] and the activities where you change something.

It leaves out all input and drawing, and so is also a pattern for trying a rule quickly: `World::new` ([[src/world.rs#new]]), `plant` ([[src/world.rs#plant]]), `tick`, `count`.

The check gives its copy a new date each time. Without that, Cargo may run a program built from *another* sandbox, which reads that one's rules: all sandboxes share a build folder, and the path to the rules is fixed when the program is built ([[src/world.rs#constants]]).

The paths `../src/...` are right only from `examples/`, not from here.

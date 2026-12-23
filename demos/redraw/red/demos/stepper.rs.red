Notes on the stepper: the small program behind [[demo:stepper]].

## file
at: file
kind: overview usage
concepts: host-graph snapshot
hash: 26aeda4b386e
up: c796149d

This is RED's doorway into redraw, and a compact example of driving Winter's graph engine from outside a game. It reads one command per line and answers with one line of JSON, so any tool can drive the world.

It uses, in under 200 lines, most of the public graph API a game needs:
- `World::new` from the game itself, included with `#[path]`, so the world is built exactly as the game builds it;
- `Engine::find` to list matches without applying them ([[winter:crates/winter-graph/src/engine.rs#find]]);
- `Engine::apply` and `apply_all` ([[winter:crates/winter-graph/src/engine.rs#apply]]);
- `graph.snapshot()` for undo ([[winter:crates/winter-graph/src/graph.rs#snapshot]]), and `changes_since` to report what changed;
- `engine.record(true)` and `take_history()` to say which rules fired ([[winter:crates/winter-graph/src/engine.rs#history]]).

## own-program
at: 25-31
sym: let mut world
kind: rationale pitfall
hash: e121732e9729
up: 9a562fc0

`World` keeps its `Program` and `Engine` private ([[src/world.rs#world-struct]]), so the stepper loads the same rules file again and runs its own engine on `world.graph`. This works because classes get the same IDs whenever the same file is loaded.

**Pitfall:** don't expect matches in the same order each time you start it. The order comes from the graph, and `World::new` adds the edges in a different order in every run ([[src/world.rs#beside-edges]]). Two engines can also differ through their search plans ([[winter:concept:search-plan]]). Where a search stopped is no reason: that is kept in the graph, not in the engine.

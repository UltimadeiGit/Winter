Notes on winter-graph's public face.

## file
at: file
kind: overview usage
concepts: host-graph rule graph-model
ask: activity:parsons-embed
hash: ee7d7a6c382c
up: 9183b71a

This is everything a game can use from the graph engine, in one list of `pub use`s. Three types do almost all the work:
- **`Program`**: a checked rule file (model and rules), made once at start. Load with `syntax::load(path)`, then check with `Program::new` ([[crates/winter-graph/src/check.rs#program-new]]).
- **`Graph`**: the world's state: typed nodes and edges with attributes ([[crates/winter-graph/src/graph.rs#snapshot]], [[crates/winter-graph/src/graph.rs#values]]). Make one with `program.new_graph()`.
- **`Engine`**: runs the program's rules on a graph ([[crates/winter-graph/src/engine.rs#engine-struct]]).

To change the engine rather than use it, follow [[path:how-rules-run]]. The files, in the order that rules pass through them: `syntax/` reads ([[crates/winter-graph/src/syntax/mod.rs#file]]), `model` and `check` make sense of it ([[crates/winter-graph/src/check.rs#file]]), `code` is the result ([[crates/winter-graph/src/code.rs#file]]), with the conditions that `flat` can make faster ([[crates/winter-graph/src/flat.rs#file]]) and the Rust that `write` writes and `compiled` takes in ([[crates/winter-graph/src/compiled.rs#file]]), `plan` decides how to search ([[crates/winter-graph/src/plan.rs#file]]), `engine` searches ([[crates/winter-graph/src/engine.rs#file]]) and `rewrite` changes the graph ([[crates/winter-graph/src/rewrite.rs#file]]). The graph itself is `graph`, `paged` and `job`, and `graph/bytes.rs` writes it down ([[crates/winter-graph/src/graph/bytes.rs#file]]).

The rest supports them: IDs (`NodeId`, `EdgeId`, `TypeId`), `Value` (what an attribute or argument holds), `Match` (a match seen from outside), `Firing`, `Event` and `OnStep` (what rules did, for [[crates/winter-graph/src/engine.rs#trace]]), `Image` with `Losses` (a graph as plain data, to keep and read back: [[crates/winter-graph/src/graph/image.rs]]), and `Job` (rules run on another thread, merged back later: see [[docs/graph-engine.md]]).

For the ideas behind all this, start at [[concept:host-graph]].

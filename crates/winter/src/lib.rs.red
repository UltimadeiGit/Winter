Notes on the crate that games depend on.

## file
at: file
kind: overview rationale
concepts: game-loop host-graph
hash: 613d374629fb

Six `pub use`s and no code. A game names one dependency, `winter`, and gets the engine's crates as modules:
- `winter::app`: the loop, input and scripts ([[crates/winter-app/src/lib.rs]]);
- `winter::audio`: playback and graph-grammar dynamic audio ([[crates/winter-audio/src/lib.rs]]);
- `winter::graph`: the world and its rules ([[crates/winter-graph/src/lib.rs]]);
- `winter::mesh`: meshes as graphs ([[crates/winter-mesh/src/lib.rs]]);
- `winter::physics`: solid shapes ([[crates/winter-physics/src/lib.rs]]);
- `winter::render`: pictures ([[crates/winter-render/src/lib.rs]]).

A game also needs `glam` for vectors, which isn't passed on. Take it with `glam.workspace = true` so that its version is the engine's. With another version `Vec3` would be a different type, and the compiler's message ("expected `Vec3`, found `Vec3`") doesn't help.

The crates don't all know each other. `winter-graph` and `winter-physics` depend on no other Winter crate, `winter-app` on render, `winter-audio` on graph, and `winter-mesh` on graph and render. So the rules know nothing of drawing, which is why they can run on another thread or on a copy. "It must stay free of concepts that belong to any particular game" is the comment's rule for what may be added here.

To make a game with it: [[path:how-a-game-is-made]].

Notes on the tests of the 3D renderer.

## file
at: file
kind: overview usage
concepts: finish-shader wash path-in-time
hash: cd2e792aa4a0
up: b3a95502

Six promises, each checked by drawing a picture and reading pixels ([[crates/winter-render/src/gpu.rs#save-png]]):
- a mesh changed by patches looks exactly like one sent whole;
- a game can bring its own finish, and reach `Scene::tune` from it;
- a game can bring its own surfaces, and use `mark`;
- washes darken what's behind them in the order they're listed ([[activity:predict-wash]]);
- shadows are fine again once something far away has gone;
- a plain sky is the background's colour.

The shaders in them are one line each. Copy one to start a look of your own. The wash test uses the engine's own ink and looks at the middle of a large sheet, where there are no lines.

They need a GPU. Run them with `cargo test -p winter-render`.

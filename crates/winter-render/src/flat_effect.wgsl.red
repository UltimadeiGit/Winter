## file
at: file
kind: overview invariant usage
concepts: flat-picture
hash: b36ea82d96fd
up: fd1604e2

What is put around a game's shader ([[crates/winter-render/src/flat.rs#effect-pipelines]]): its bindings and helpers before, and the vertex and fragment stages after. The game's code replaces the line `// GAME`, so it can use the helpers and the stages can call its `effect`.

- **The rectangle is drawn as a strip of four corners** made from `low` and `high`, so no vertex buffer is needed.
- **Each pixel asks `effect` about its own middle** in the world (`world_of(in.clip.xy)`), not an interpolated place, so an effect lines up with the pixels of sprites.
- `grid_at` samples smoothly, with the first row at the bottom (low y), as the world is; `grid_cell` reads one cell exactly. Both go through the sampler of the flat renderer, which is linear ([[crates/winter-render/src/flat.rs#new]]).
- The lit stage writes a level normal and no caster, with the effect's own alpha, so it blends as a sprite does. `discard` below any alpha keeps it from darkening normals where it draws nothing.

`EffectNumbers` must match `RawEffect` in [[crates/winter-render/src/flat.rs#effects]], number for number.

Notes on winter-physics's public face.

## file
at: file
kind: overview
concepts: walker
hash: 7d41fb281c65

"Physics" here means **collision and nothing more**. No gravity, no mass, no bodies that push each other. `World` holds solid shapes and answers questions about them; the game decides what moves, and how ([[concept:walker]]). In reading order:
1. [[crates/winter-physics/src/world.rs]]: adding shapes, rays, the closest surface.
2. [[crates/winter-physics/src/slide.rs]]: moving an upright capsule without passing through things.
3. [[crates/winter-physics/src/walk.rs]]: travelling over surfaces, up walls and round corners.

The geometry is parry3d's, and none of its types show through. The workspace pins glam to the version parry3d uses (see the comment in the root `Cargo.toml`), so the two share vectors without conversion. Raising one alone will not compile.

Among the demos only [[seasons:src/game.rs]] uses it. The others walk on heights or grids of their own.

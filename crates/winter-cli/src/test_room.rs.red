Notes on the room the engine is tried out in.

## file
at: file
kind: overview usage
hash: fd958ab338d7

"One of everything the engine has to cope with": walls that meet in a corner, steps, pillars, a curved drift on a flat floor, a ball, a turned box, one thing in colour. If you change the renderer or the collision, `winter shot` before and after is the quickest check. Each piece is there for a reason, and some of the comments say which.

Both the `Scene` and the `World` come out of [[#build]], through [[#put]]. The character is in [[crates/winter-cli/src/sandbox.rs]].

## builder
at: 16-34
sym: #[derive(Default)]
kind: usage
hash: 7a39c4d1bb6a
up: 4da6a9ee

`object` hands out object numbers from 1, since 0 is the sky's ([[crates/winter-render/src/scene.rs#instance]]). `next_object` goes to the character. Meshes are kept twice, in the scene and here, because a collider needs the points again.

## put
at: 36-65
sym: /// Adds something both to look at
kind: rationale pitfall
hash: b4842633e1e6
up: 35674c34

One call for what is seen and what is solid, so the two can't drift apart. Colliders can't be scaled, so the scale goes into the points, and position and rotation stay as they are.

It works because the triangles of a `Mesh` go round the same way as those of a collider ([[crates/winter-physics/src/world.rs#shape]]). A *mirroring* transform would turn them inside out. Rays then pass through the near side and hit the far one from within (tried with a cube: a ray from above met its bottom). Every triangle that's drawn becomes a triangle to collide with, which does for a test room and is far too much for a level.

## build
at: 68-189
sym: pub fn build()
kind: usage
concepts: media-rendering
hash: 8db295f2ad14
up: 3b501f9e

What the numbers after the transform mean: a colour, then a *surface*. Only the snow drift has surface 1. It's the one `tuning.toml` calls soft ([[crates/winter-cli/src/sandbox.rs#tuning]]).

Parts that share an object number and a surface have no line between them unless the shape itself has an edge there. Both walls are one object, as are the two cylinders of a pillar. See it with `winter shot --show objects` ([[crates/winter-render/src/renderer.rs#view]]).

The floor's top is at y = 0. The walls stand from −0.2 to 4.2 and reach below the floor, so `sandbox/climb.script` ends on top of one, at a height of 4.2.

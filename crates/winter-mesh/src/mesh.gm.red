Notes on the model of a mesh.

## file
at: file
kind: overview
concepts: graph-model mesh-as-graph
hash: 06e75231a932
up: 43a28ec4

Four classes, and that's all a mesh is: a `Face` has three `Corner` edges to `Point`s. A rule file starts with `#using` and the path to this file, then a model of its own that extends these classes, as [[horizon:rules/horizon.grg]] does.

Rust finds all of it by name ([[crates/winter-mesh/src/skin.rs#names]]). **Renaming anything here breaks `Skin` and `add_mesh` when they run, not when they compile.**

## point
at: 4-8
sym: node class Point
kind: usage invariant
concepts: attribute inheritance
hash: cb4b00b0edff
up: e2b66704

`color` is one number, 0xRRGGBB, white unless set. The three parts are **linear** light, not the sRGB values that a paint program shows, so a colour copied from one comes out too pale ([[crates/winter-render/src/mesh.rs#vertex]]). `glow` runs from 0 to 1 and becomes the vertex's alpha.

Normals aren't here. They follow from the faces, and a stored copy could only be wrong.

## mover
at: 10-18
sym: // A point on its way from x, y, z
kind: usage invariant pitfall
concepts: path-in-time
hash: 5a2cec6f78c6
up: f5336879

A point with a whole path ahead of it: from `x, y, z` to `tx, ty, tz`, leaving with `vx…` and arriving with `wx…`, both in units per second. `start` and `lasts` are in seconds of the *scene's* time ([[crates/winter-render/src/scene.rs#scene-struct]]), not in ticks.

What a rule has to keep to:
- **`x, y, z` is where the path began, not where the point is now.** To know where it is, work out the cubic.
- **Something must happen when the path ends**: another path, or `x = tx` and so on with `lasts = 0`. Left alone, the point doesn't wait at its goal ([[crates/winter-render/src/mesh.rs#motion-at]]).
- A new path should begin at the place and with the velocity the old one ended with, or the join shows.

Finding what has ended is the game's affair. Horizon keeps a clock of 32 ticks and an edge from each point to the tick it is due on ([[horizon:rules/horizon.gm]]).

## face-and-corner
at: 20-23
sym: node class Face;
kind: invariant pitfall
concepts: edge-class
hash: 7cfec8b531f1
up: 0716c719

`at` numbers a face's corners 0, 1, 2, counter-clockwise from outside. The number carries the winding, since a node's edges have no order of their own. A face that lacks a corner or has a number outside 0 to 2 isn't an error: it just isn't drawn ([[crates/winter-mesh/src/skin.rs#corners]]).

**Pitfall:** extend `Point` and `Face` as you like, but not `Corner`. A `Skin` compares an edge's class with `Corner` itself in some places and allows subclasses in others. Tried with `edge class Sharp extends Corner`: the triangle came out empty and the normals pointed straight up.

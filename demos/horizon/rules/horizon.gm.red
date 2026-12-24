Notes on the model: what horizon's world is made of.

## file
at: file
kind: overview
concepts: graph-model subgraph mesh-as-graph
hash: 84d28d59b8db
up: 9a02a056

Two levels of graph. The outer one holds 369 nodes, one `Land` and 368 `Prop`s, and no edges at all. Each has a `shape`, and that is a graph of its own with the points and faces in it ([[#things]]).

An inner graph holds `Ground` points ([[#ground]]), the engine's `Face` nodes and `Corner` edges ([[winter:crates/winter-mesh/src/mesh.gm]]), and one clock ([[#clock]]).

There's no `#using` for the engine's `mesh.gm` here, though `Mover` comes from it. The rule file reads that one first ([[rules/horizon.grg#using]]), so this model can't be loaded by itself.

You aren't in the graph, and neither is the hole. Where you stand is in [[src/game.rs#you]], and the hole is only a number in a formula ([[rules/horizon.grg#pull]]).

## things
at: 4-10
sym: abstract node class Thing
kind: purpose invariant
concepts: shared-shape inheritance attribute
hash: 031439a2242d
up: ebebf3d8

`Land` and `Prop` share one attribute, `shape`, so that Rust can treat them alike ([[src/world.rs#advance]]).

- `root` names a node **in another graph**: the `Ground` point of the land nearest to the thing. A pattern can't follow it, as patterns never cross from one graph to another. All it's used for is the question "has that point let go?" ([[rules/horizon.grg#uproot]]).
- `face` is a node of the land's graph as well: the face that the thing stands on, in the middle. It is asked how high it lies when the thing is torn loose ([[rules/horizon.grg#uproot]]).
- `px, py, pz, yaw, size` say where the thing was put **in the flat world**, and never change. The ground may since have been raised or dug, so `py` isn't always its height now.
- `free` is false for as long as the thing shares its shape. Rust watches it to know when to make a mesh for it.

## ground
at: 13-18
sym: node class Ground extends Mover
kind: purpose invariant
concepts: rest-and-now path-in-time
hash: 4cbd947058eb
up: 3870dc19

A point of a mesh, with three sets of places:
- `rx, ry, rz`: where it belongs in the flat world. The bend is always worked out from here;
- `x, y, z` (from `Point`): where its present path **began**;
- `tx, ty, tz` (from `Mover`): where that path ends ([[winter:crates/winter-mesh/src/mesh.gm#mover]]).

`pace` is the length to try for the next path, in ticks. It is remembered from one path to the next, as the right length changes slowly ([[rules/horizon.grg#middle]]).

`loose` says that the point has let go and falls. It is never set back to false. `falls` counts the stretches it has fallen, and three rules read it: [[rules/horizon.grg#spread]] wants exactly 1, [[rules/horizon.grg#crack]] more than 1, [[rules/horizon.grg#break]] more than 0.

## clock
at: 20-25
sym: // Every mesh has a clock
kind: purpose rationale invariant
concepts: due-clock
hash: b13f9505b054
up: 0b872ad4

The clock is 32 `Tick` nodes and an array to find them by number. A `Due` edge from a point to a tick means "look at me then". A point with no `Due` edge is at rest, and the rules rely on that: "at rest" is written `negative { p -:Due-> :Tick; }` ([[rules/horizon.grg#loosen]], [[rules/horizon.grg#lift]]).

A point has at most one `Due` edge. Two would make it start two paths.

`End` extends `Due`, so a point on its last stretch still counts as due everywhere, and [[rules/horizon.grg#swallow]] can pick it out by its class. The 32 is written again in Rust, where the nodes are made ([[src/world.rs#wound]]).

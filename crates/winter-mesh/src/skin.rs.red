Notes on turning a graph of points and faces into triangles, and keeping up.

## file
at: file
kind: overview subgoals
concepts: skin mesh-as-graph changes-since
hash: 7705e801be83

A `Skin` is the bridge from graph to GPU. Make one, and it works out the whole mesh; after that call [[#update]] whenever the graph may have changed, and it gives back a `Patch` with only what became different.

`new` has no code of its own for "the whole mesh": it pretends to have seen an empty graph, and updates. So there is one way to work out a mesh and not two that could disagree, and the test `patches_lead_to_what_starting_over_gives` can compare them.

Reading order: [[#places]] (which node has which vertex), [[#update]] (what depends on what), [[#normal]], [[#runs]].

How fast, on the machine this was written on (`cargo test --release -p winter-mesh -- --ignored --nocapture`): with 491,401 points the whole mesh takes 2.2 s and moving one point 0.5 ms. [[docs/meshes.md]] has faster figures from another run. The proportion is the point.

## names
at: 11-51
sym: /// Where the model keeps what makes up a mesh.
kind: rationale invariant
concepts: attribute
hash: 5919f44f3fa9

Every class and slot, looked up by name once so that each point can be read by number. All are looked up on `Mover`, and used on any `Point` too. That works because an attribute has the same slot in every class that has it ([[docs/graph-engine.md]], under *Storage*). Movers' own attributes are read only from nodes that are Movers.

A model without `mesh.gm` panics here.

## places
at: 53-88
sym: /// Which vertex or triangle each node has.
kind: rationale invariant
concepts: skin
hash: 2384a3d30112

A vertex buffer has no holes, but a graph loses nodes from its middle. If the rest moved up to close a gap, one deleted point would mean sending everything after it. So a node keeps its place in the buffer for life, and a place left free is given to the next node that comes, the latest freed first.

`of` is a list by the node's own place in the graph, not a hash map, and so is as long as the highest place in use.

The buffers never shrink. After half the faces are gone their triangles are still sent once, as three times vertex 0, which draws nothing.

## skin-struct
at: 98-142
sym: #[derive(Clone)]
kind: usage
hash: 965d3b25fcf5

`seen` is a snapshot, so remembering the graph costs next to nothing until it changes ([[concept:snapshot]]).

`two_sided` is on for every skin, as meshes that rules tear have edges and backs. `vertex` and `triangle` say what a node became, for a game that wants to do something to it by itself.

A `Skin` belongs to **one** graph and what follows from it. For another graph make another skin.

## update
at: 144-256
sym: /// Catches up with the graph
kind: runtime subgoals invariant
concepts: skin changes-since
ask: activity:predict-normals
hash: 8532e532b7c9
up: 4bbc4ca9

1. **Ask what differs** from last time: places of nodes and edges, by comparing pages ([[concept:changes-since]]).
2. **Clear out what has gone.** Its place is given up before anything new asks for one, so a rule that replaces a point leaves the buffer the same size.
3. **Follow changed edges** in the old graph *and* the new. A corner that was moved from one point to another concerns both, and only the old graph knows the first.
4. **Read the points**, and note whose neighbours need a new normal.
5. **Read the faces.**
6. **Work out normals** for everything noted (`relit`).
7. **Gather what to send** ([[#runs]]).

The order of 4, 5 and 6 matters: a normal is worked out from `self.mesh`, not from the graph, so all places and triangles must be in it first.

A moving point has two normals, one for each end of its path, and the GPU blends between them.

**The one liberty taken:** if a point changes course and a neighbour is on the move, the neighbour's normal isn't redone. It is right again when its own path ends. [[docs/meshes.md]] lists that under *Worth looking over*.

A `Patch` is worth nothing unless it's applied, and in order. Each describes the step from the update before ([[crates/winter-render/src/scene.rs#patch-mesh]]).

## read
at: 258-296
sym: /// Copies a point
kind: runtime pitfall
hash: 47212a061a95
up: 3f2422c5

Says whether the point is or goes somewhere else now. Only then do normals have to be redone, so recolouring half a million points costs no normals at all.

An attribute of an unexpected type is read as 0 instead of panicking.

**Pitfall:** `across` and `along` are never filled in ([[crates/winter-render/src/mesh.rs#motion]]). A game that brings its own `Settings::surface` gets `s.mark` = 0 everywhere on a skin.

## still-neighbours
at: 298-317
sym: fn faces_at
kind: runtime pitfall
hash: f7eeac14bb2e
up: 44fd38f6

From a point to its faces and on to their corners, the point itself among them, and each neighbour once for every face they share. Sorting and removing doubles comes later (`tidy`).

Both functions compare an edge's class with `Corner` exactly, while [[#update]] allows subclasses. A class that extends `Corner` is therefore noticed and then not found ([[crates/winter-mesh/src/mesh.gm#face-and-corner]]).

## corners
at: 319-336
sym: /// The vertices of a face
kind: rationale
hash: b077dcab3153

A face in the middle of being built or torn may have two corners. It becomes vertex 0 three times: a triangle of no size, which the GPU skips and which adds nothing to any normal. So a rule may leave a mesh unfinished between ticks, and a game doesn't have to know.

The same three zeros fill a triangle's place after its face is deleted ([[#places]]).

## normal
at: 338-354
sym: fn normal(&self
kind: rationale
concepts: path-in-time
hash: 757b1388fec8
up: 81a9f305

The sum of the cross products of the faces round the point. They aren't made to have length 1 first, so a face counts by its area, and slivers left over from tearing hardly matter.

`time` is there because neighbours move: to know how a point is lit when its path *ends*, its neighbours are followed to that moment too ([[crates/winter-render/src/mesh.rs#motion-at]]). A point with no faces gets straight up.

## runs
at: 356-372
sym: fn tidy(places
kind: rationale
hash: d468f1141672
up: dbf13c66

What changed, as stretches to send. If two changes are 16 or fewer apart, what lies between goes along: a few hundred bytes are cheaper than another write to the GPU. (16 looks like a round guess; no measurement is given.)

`wide` is 3 for triangles, since a triangle is three entries of the index list.

They end up as the runs of a `Patch` ([[crates/winter-render/src/mesh.rs#apply]]).

Notes on world.rs: the graph that is the world, the tick, and the land it starts with.

## file
at: file
kind: overview subgoals
concepts: host-graph subgraph skin
hash: a33023b2aed2

Three things in one file:
1. **The world as a graph**: [[#new]] builds it, [[#advance]] takes it a tick on and says what changed, [[#go-back]] returns it to how it was when the hole woke.
2. **The land before anything happens**: hills from noise ([[#noise]], [[#height]]), points in rings ([[#land]]), and where things stand ([[#place]]).
3. **Three small shapes**: tree, rock and house ([[#shapes]]).

The second part explains itself only if you know the third act: the flat land is laid out so that it is even *after* it has become a ball ([[#stretch]]).

Nothing here draws. What leaves this file are a `Start` and then a `Frame` for each tick ([[#frame]]).

## constants
at: 12-23
sym: const RULES
kind: invariant
concepts: numbers-twice
hash: f2384df9b7fe
up: 381420a8

`HOLE`, 40 m, is both how high the hole is and how large the ball becomes. The rules have it twice more: as `40.0` in [[rules/horizon.grg#pull]] and as `0.0125`, 1/(2 × 40), in [[rules/horizon.grg#bent]].

`TICKS` is the `30.0` of the rules. `EDGE`, the radius of the land, goes with the `165.0` of [[rules/horizon.grg#breaking]].

`NEVER` is 2³⁰, about 414 days in ticks. Not the greatest `i32`, because the rules add to ticks and must not overflow (inferred).

`RULES` is a path fixed when compiled, to a file read when run. Changes to rules need no rebuild.

## placed-and-start
at: 25-43
sym: /// Something standing on the land.
kind: invariant
hash: 9f510d939e64
up: c7c0b1b4

`Start` has everything the game needs to know once. **The order of its lists is a promise**: vertex `i` of the land is `points[i]`, and triangle `f` is the face `placed[k].face` speaks of.

It holds because a new [[winter:crates/winter-mesh/src/skin.rs#places|Skin]] gives out places in the order of the nodes, and `add_mesh` made those in the order of the mesh. [[src/game.rs#heave]] uses it to find the node you point at.

## frame
at: 45-60
sym: pub enum Change
kind: purpose
concepts: skin
hash: bfc1700bb71c
up: 092bf0d3

What one tick did, as patches for meshes. `Torn` carries a whole mesh, for a thing that has just got one, and it is boxed so that every other `Change` needn't be as large.

`seconds` is how long all of the tick took, rules included. The window's title shows it ([[src/game.rs#show]]).

## state
at: 61-78
sym: #[derive(Clone)]
kind: rationale invariant
concepts: snapshot undo-patches
hash: 3f7dbfa352c2

`State` is what has to be put back when time returns: graph, skins and tick count together. A skin without its graph would compare the new graph with one from the future.

`Clone` on it is cheap for the graph, whose pages are shared until written to. The skins copy their meshes in full, about 6,900 vertices, once per waking.

What isn't in `State` stays as it is: the engine, and the node ids. Engines remember where searches stopped ([[winter:concept:match-order]]), and still the second end of the world is the same as the first: 700 ticks after waking both had equal vertices and triangles.

## world
at: 69-78
sym: pub struct World
kind: purpose
hash: 3f58feb9aada

`things` is in the order of `Start::placed`, so `Change::Torn(i, …)` means the i-th thing in the game too. `shape_slot` is looked up once, as it's needed for each of 369 things in every tick.

`kept` holds the `State` from when the hole woke. It is empty while the hole sleeps.

## new
at: 80-162
sym: impl World
kind: subgoals
concepts: subgraph shared-shape rest-and-now
hash: 65b601116e9a
up: dc6790c0

1. **Load the rules**, and look up what is needed by name.
2. **Set the globals**: the random seed, so each run is the same, and `begun = NEVER` ([[rules/horizon.grg#globals]]).
3. **Make the land**: a graph with a clock ([[#wound]]), the mesh added to it, and each point's place copied into `rx, ry, rz` ([[concept:rest-and-now]]).
4. **Make three shapes**, each a graph once ([[#shared]]).
5. **Place the things**, with the face of the land they stand on, and the nearest of its points as `root`.

Slots are asked for by class *and* name, as in `slot(prop, "px")`. A name that the model doesn't have panics here and never later.

Note that the points of the three shapes get no `rx, ry, rz`: they stay 0 until [[rules/horizon.grg#plant]] works them out.

## shared
at: 107-116
sym: // Everything of one kind shares one graph.
kind: rationale
concepts: shared-shape
hash: 1bb6885bc97e
up: 0fa1ba75

Three graphs for 368 things. Each `Prop` gets the *number* of its kind's graph, so a wood of 239 trees costs one tree ([[winter:crates/winter-graph/src/graph.rs#within]]).

The shapes have a clock already, though nothing in them moves. When one is copied the clock comes along, with the right edges to the right ticks, and no rule has to make one.

## apply
at: 165-181
sym: pub fn apply(&mut self
kind: usage pitfall
concepts: subgraph
hash: 3429bedeef4f

Two ways in. `apply` works on the outer graph (`Advance`, `Wake`). `apply_to_land` goes inside the land first, for rules about points such as `Heave`, and uses `within` so that they see the right `::tick`.

**Pitfall:** a mistake is printed to stderr and otherwise ignored. Misspell a rule's name and the game runs on with nothing happening: `Level: there is no rule 'Level'`. With `Advance` that would be 30 lines a second.

A rule that doesn't match isn't a mistake, and says nothing at all.

## advance
at: 183-234
sym: /// Lets a tick pass
kind: runtime subgoals
concepts: skin changes-since
hash: 4ad35dc29cef
up: dbd6bc68

1. **Apply `Advance`**: all of the rules for this tick ([[rules/horizon.grg#advance]]).
2. **Ask the land's skin** what is different ([[winter:crates/winter-mesh/src/skin.rs#update]]).
3. **Ask each thing that is loose** the same. One that has *just* been freed has no skin yet: make one, and send its whole mesh.
4. **Report** patches, work and time.

Things that still share a shape cost one look at `free`. That is all it takes to know that they haven't changed.

`self.now.tick` and the graph's `::tick` are two counts of one thing. Both go up by one here, and both start at 0. The time given to the skins comes from Rust's, the times in paths from the graph's.

Taking `self.now` apart with `let State { … } = &mut self.now` lets the graph be read while the skins are changed.

## go-back
at: 234-245
sym: pub fn wake(&mut self)
kind: purpose rationale
concepts: undo-patches snapshot
ask: activity:explain-undo
hash: 6cc3aa0edc21
up: 0d2cd24b

`wake` keeps a copy of everything *before* applying `Wake`. `go_back` puts it in place. No rule runs backwards.

The assertion checks that the copy is from before: `::begun` must be `NEVER` again. It's a `debug_assert`, so a release build, as the demos and the README use, doesn't check it. If `wake` made its copy a line later, the world would come back with the hole awake.

This is only the graph's half. The picture gets there by another road, patch by patch ([[src/game.rs#go-back]]), and the two meet at the tick of waking.

## test-helpers
at: 247-265
sym: #[cfg(test)]
kind: usage
hash: b1a5dc6af817

Two ways for tests to look inside. The comment over `land_skin` is about what the test does with it ([[#tests]]). The checks for the activities use both ([[activity:modify-bend]]).

`is_free` looks up its slot by name each time it's called, up to 368 times a tick. The other slot used there is kept in `shape_slot`.

## wound
at: 267-284
sym: /// A graph with nothing in it but a clock.
kind: purpose invariant
concepts: due-clock numbers-twice
hash: 166f338564b9
up: 434a43cb

"Wound" as a clock is. 32 ticks and the clock that lists them: 33 nodes, which is also what the tests expect to be left when everything has been swallowed.

`n` has to be the same as the place in the array, since rules use both: [[rules/horizon.grg#pass]] finds the tick by `t.n`, and appointments are made through `c.ticks[…]`. The 32 is in the rules as `% 32` in eight places, and as `31`, the longest wait.

## noise
at: 286-299
sym: fn noise(p: Vec2)
kind: purpose
hash: 4ddcec90765f

Smooth random hills without any stored numbers: each corner of a grid gets a value made from its coordinates by multiplying and mixing bits, and places between are blended. The same place always gives the same height, so the land is the same in every run.

The odd numbers added to the place where it is called (31, 7, 50, 90 and 11) move each use to another part of the noise, so that woods don't follow hills.

## stretch
at: 301-310
sym: /// How much larger things are at a distance
kind: rationale invariant
concepts: bend-map
hash: bbbecc6b2465

The bend shrinks a place `r` metres out by 1 + r²/6400. `grown` is that number, and everything is made larger by it beforehand: spacing, hills, things. 170 m out that is 5.5, so a tree there is built 5.5 times as large as one in the middle. Once the world is a ball, all are of one size.

`on_ball` turns a flat place into its place on a map of the ball, where distances are those you'd walk. Noise is asked for there, so hills are equally wide all over the ball.

Both have `HOLE` in them. Someone who changes the bend in the rules and not here gets a ball with giants on top.

## height
at: 312-318
sym: fn height(p: Vec2)
kind: runtime
hash: efe2fa666e04

Three layers of noise: 65% broad hills, 27% smaller ones, 8% roughness. Taking off 0.38 puts the plains near zero, `max(-0.12)` stops hollows from getting deep, and the squared part makes high ground steep. The result runs from −7 to 66 m, the greatest height being far out where all is enlarged ([[#stretch]]).

The power 0.9 instead of 1 keeps distant mountains a little lower than their size would make them (why isn't said).

## land
at: 320-389
sym: /// Rings of points
kind: subgoals runtime
concepts: bend-map
hash: 0b54f9d88b2f

The land is made of rings round the middle, each with as many points as fit at 1.55 m *on the ball*:
1. **How many rings**: the angle the land covers on the ball, divided by the step.
2. **Where each ring is** when flat: `r = 80 tan(angle / 2)`. This is the bend, backwards.
3. **Points along it**, begun at a random angle and moved a little, so that no pattern shows.
4. **Colour**: three greys by height, over `grown`. Alpha 0 means no glow of its own.
5. **Triangles** to the ring before ([[#weave]]).

A square grid would be simpler, but bent into a ball it would be crowded at the bottom and thin at the top. As it is, triangles are of about equal size where you end up looking at them.

## weave
at: 357-386
sym: // Around both rings at once
kind: runtime
concepts: mesh-as-graph
hash: 79bca09beac7
up: 44fd38f6

Two rings with different numbers of points are joined like a zip. At each step, look at the next point on either ring, and make a triangle with whichever comes first by angle. In the end each ring has been gone round once: `count + old` triangles.

The middle is one point, `old == 1`. It has no steps of its own, which is what `old_steps` is for.

Most of the arithmetic before the loop finds a good place to begin, as each ring starts at an angle of its own. Corners go counter-clockwise seen from above, so that normals point up ([[winter:crates/winter-mesh/src/mesh.gm#face-and-corner]]).

## place
at: 391-422
sym: fn place(land: &Mesh)
kind: runtime
concepts: bend-map
hash: 824ab5b0e978
up: e5caeb54

Looks at every face and lets noise decide whether something stands there: houses on low ground outside the woods, trees inside them, rocks anywhere. The `match` arms are read from the top, so a place that suits a house is never a tree.

Three reasons to leave a face empty: it is near where you start, something else is too near (2.2 m, or 5 for a house, measured *on the ball*), or it is within 14 m of the rim.

The numbers 0, 1 and 2 are the order of `vec![tree(), rock(), house()]` in [[#new]]. The widths in [[src/game.rs#walk]] follow the same order. Nothing checks either.

The result is 239 trees, 109 rocks and 20 houses.

## shapes
at: 424-520
sym: fn around(k: usize
kind: usage
hash: 2c878f44ca93
up: 0e21ffb2

Built face by face at size 1, standing at the origin. Each reaches a little below ground, so no gap shows on a slope.

`Mesh::face` adds new vertices for each face ([[winter:crates/winter-render/src/mesh.rs#face]]). So the sides of a tree share no points with each other, and only the two halves of a four-cornered side do. When a tree falls each side goes its own way from the start, with next to nothing for [[rules/horizon.grg#break]] to split.

## tests
at: 522-604
sym: #[cfg(test)]
kind: usage
concepts: bend-map
hash: dcaab844168a
up: 6e452ccd

`cargo test -p horizon`. Use `--release`, as the first test plays a whole minute of the world.

- `the_world_ends_and_every_patch_is_right` applies every patch to a copy and compares at the end, so a change that [[#advance]] forgot to report would show. It expects 33 nodes to be left. With `-- --nocapture` it prints how much each part of the story costs.
- `space_bends_as_the_formula_says` works out the bend in Rust and compares places halfway between ticks. The `9.0` and `60.0` there are copies of those in [[rules/horizon.grg#progress]], so changing the rules' numbers makes it fail, and rightly.
- `what_is_torn_loose_does_not_jump` raises or digs the ground by 2 m under five rocks, wakes the hole, and compares the middle of each when it comes loose with where it was drawn until then ([[rules/horizon.grg#uproot]]).

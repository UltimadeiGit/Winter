Notes on look.rs: from a graph to everything there is to see.

## file
at: file
kind: overview subgoals
concepts: look-not-graph
hash: f6c127725808

`Look::new` reads a world once and gives back all the game needs to know about it: a mesh, a list of instances, the things in reach, the folds, the sea. After that, nobody asks the graph ([[concept:look-not-graph]]).

It runs on the threads of [[src/flow.rs#file]], so the time it takes doesn't hold up a frame, and the present and the forecast go through the very same code.

Start with [[#look-struct]] and [[#new]]. [[#plant]] is the longest part. [[#fold]] is small and worth reading for how a way through is done.

## object-numbers
at: 17-24
sym: /// Objects with a number of their own
kind: invariant pitfall
hash: 67dc3bb6c700
up: 9d6ace68

Ink lines are drawn where the object number changes ([[winter:crates/winter-render/src/scene.rs#instance]]). Equal numbers melt together, so all web dots and motes share one number, and each plant has its own.

The numbers have a second job. The solid world uses them too, and `contact.object == SEA` is how the game knows it's on the mirror ([[src/game.rs#walk]]).

**Two of them collide.** The game adds 100,000 to make variants. The lamp in your hand is `PLAYER + 100_001` and the ring of a fold is `FOLDS + 100_000`: both are 100,005. Where one is drawn right in front of the other there's no line for the change of object, though one for depth may still appear. Worked out from the constants, not seen in a picture.

## shapes
at: 47-60
sym: /// The shapes everything is made of
kind: invariant
concepts: two-clocks
hash: 30ae59970c42
up: 9a6d78c3

Nine mesh numbers, the same in every scene that was given its meshes by `Shapes::new`, because meshes are numbered in the order they're added. The game does that for two scenes: the one you see and the one beyond the mirror ([[src/game.rs#new]]). Then the instances of a forecast, made on another thread with no scene at hand, fit into either.

Add a mesh to one scene only, before calling this, and the mirror shows the wrong shapes.

## shapes-new
at: 62-143
sym: impl Shapes {
kind: runtime
hash: e689fcfd4fd2
up: 9aaac6da

Everything but the ground is built here, once. `ground` starts empty and is replaced ten times a second.

- The disc and the leaf have faces on **both sides**, by adding each a second time in the opposite order. A face is only drawn from the front.
- The clod is an uneven, eight-sided spinning top. The solid version of it is built separately, in [[src/game.rs#clod-shape]], from the same 1.15 and 1.3.
- The fourth number of a colour is glow, not alpha: `white` has 0.

## fold
at: 165-197
sym: /// Two places that are one
kind: purpose runtime
concepts: fold
hash: c433248cbeb7

Both ends face the *same* way, along the line from one to the other. So going through is a plain shift: no turn of your view, your speed or the camera.

`crosses` asks whether a step went through. The two points must be on opposite sides of the plane, and the place where the line meets it must be inside the ellipse. As it takes the whole step, a fast walker can't jump over it between two ticks.

`reach` grows with `size`: 1.25 by 1.6 metres in half-width and half-height when fully open.

## look-struct
at: 199-221
sym: pub struct Look {
kind: purpose
concepts: look-not-graph
hash: 55953dc5c904
up: af396e41

One moment of the world, in the terms of a player: *what can I pick up, stand on, go through?* The `NodeId`s in it are the link back. They aren't read here, only handed to a rule later ([[src/game.rs#act]]).

`floating` has for each plant the range of `instances` that belongs to it, so the game can move a whole plant up and down between two ticks without knowing its parts.

`ripe` holds bulbs, each at the place of its plant. `planted` holds plots, not plants. Only its length is used: for numbering outlines, and in [[src/game.rs#describe]].

## new
at: 223-306
sym: impl Look {
kind: runtime subgoals
concepts: look-not-graph
hash: 892f9cc83e69
up: 06616825

1. The land, from plots and seams ([[src/land.rs#new]]).
2. Every plant ([[#plant]]).
3. Lamps and seeds on plots, told apart by the class of the node at the `On` edge.
4. What you carry: whether a lamp, and how many seeds.
5. Folds. Each end stands 1.9 to the side of its lamp and 1.65 up.
6. The sundial, and the graph view if it was asked for ([[src/web.rs#web-new]]).

`sea` is `None` while the mirror holds 1 unit or less. The rules for melting use the same limit ([[rules/seasons.grg#melt]]).

Here, reading the graph is all done with `edges_of(class)` and the two ends of each edge. No rule is needed just to look.

## sky
at: 308-327
sym: /// The colour of the sky over
kind: runtime
concepts: season-by-place
hash: 954f6b93062c

Two answers from two clocks. The **colour** comes from the season *where you are*. The **sun** goes by the year of the whole island, so shadows point the same way everywhere. Walk across the island and the sky changes, but not the way the shadows fall.

`seasons` looks for the closest plot nearby, and for the closest of all when you are far out at sea.

## sundial
at: 352-379
sym: /// Four stones for the seasons
kind: runtime
hash: fa586c09abbf

Turns once a year ([[concept:season-by-place]]): a stone at the height of each season, and a hand at now. It goes by the year where nothing lags. The dial itself lies on a plot that is about a tenth of a year behind, so the hand is a little ahead of what you see around it.

## plant
at: 381-500
sym: fn plant(&mut self
kind: runtime subgoals
concepts: body-of-nodes
hash: f33ba1df561e
up: 8022fcbd

1. **Which plot holds it, and how?** The edge says whether it floats, and then `height` lifts everything.
2. **If it floats**, add its clod and the thin line it's still tied by.
3. **Find the root**: the part that no other part `Bears`.
4. **Walk up the tree** from there ([[#tree]]).
5. **Is a bulb ripe?** If the ripest is above 0.5, it is offered for picking. [[rules/seasons.grg#pick]] has the same number.

`expect("every plant is held by a plot")` relies on the rules: Sprout makes the edge, LiftOff and Land only change its class, and Wither deletes the plant.

## tree
at: 421-489
sym: let parts: Vec<NodeId>
kind: runtime
concepts: body-of-nodes
hash: 847f2dfdebc5
up: 2374af66

A walk over a tree with a list of what is left to do, instead of a function that calls itself. Each entry is a part and the *frame* it grows from. A part turns the frame by its `turn` and `lean`, draws itself in it, and passes on the frame at its end to whatever it bears. This is how a skeleton of bones is done, and it's why the graph can do without positions.

Each step also notes where the part is, in `places`, for the graph view ([[src/web.rs#web-new]]).

## risen
at: 504-515
sym: /// How far each floating plant
kind: runtime
concepts: two-clocks
hash: 243260edd895
up: cd54c8c1

Compares two looks by plant, and gives how far each has come up since. The game draws a plant this much lower just after a tick, and less and less until the next ([[src/game.rs#furnish]]). A plant that has only now lifted off counts as not having moved.

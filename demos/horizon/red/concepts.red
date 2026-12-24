Ideas particular to horizon. General ideas about Winter, meshes and GrGen are in the engine's concepts: [[winter:red/concepts-play.red#mesh-as-graph]].

## due-clock
kind: concept rationale
needs: concept:subgraph concept:path-in-time
up: 3620b355

**Each point says when it wants to be looked at next, and nobody looks before.** A mesh has 32 `Tick` nodes that stand for the ticks to come, and come round again. A point under way has a `Due` edge to the one on which its path ends ([[rules/horizon.gm#clock]]).

At tick 100 the current node is number 100 % 32 = 4. The rules follow its incoming edges and find, say, 170 points. The other 6,704 aren't skipped: they are never come across.

The usual way is a condition, "all points whose path has ended". It gives the same answer and looks at 6,874 points for it, 30 times a second. In other words, the clock is an *index* on time, kept as edges in the graph. Programmers know the same thing as a timing wheel.

Its limit is its size: nothing can be put off by more than 31 ticks. Where that shows: [[rules/horizon.grg#stir]]. Used by every rule in [[rules/horizon.grg#pass]].

## rest-and-now
kind: concept
needs: concept:due-clock
up: cc0707ad

**A point keeps where it belongs apart from where it is.** `rx, ry, rz` is its place in the flat world as it was at first. `x, y, z` is where its present path began, and `tx, ty, tz` where that will end ([[rules/horizon.gm#ground]]).

As the bend is worked out from the first of these each time, errors can't add up. After twelve paths a point is as exactly in its place as after one.

It also makes "raise the ground" easy when the world is a ball. Add to `ry` and bend again, and up turns out to be towards the hole ([[rules/horizon.grg#lift]]).

Only falling gives it up. There is no formula for where a falling point should be, so each path starts where the last one ended, and `r` is no longer read ([[rules/horizon.grg#fall]]).

## bend-map
kind: concept
up: e6198a82

**One formula turns the flat land into a ball round the hole, and keeps every angle on the way.** For a flat point `x`, with `up` pointing up:

x′ = (x + b|x|² up) / D,  D = 1 + 2b(x · up) + b²|x|²

`b` goes from 0 (nothing happens) to 1/80 (a ball of radius 40 m). Worked example for a point 80 m out at height 0, with b = 1/80: |x|² = 6400 and D = 2, so it goes to 40 m out and 40 m up. That is level with the hole, a quarter of the way round.

What follows from keeping angles:
- everything at one place turns and shrinks alike, by D, so a tree can be drawn as one instance ([[src/game.rs#draw]]);
- the land can be laid out so that it is even *afterwards*, by making everything larger by D first ([[src/world.rs#stretch]]).

The formula is in [[rules/horizon.grg#bent]], how `b` grows is in [[rules/horizon.grg#progress]], and why it works is in [[winter:docs/meshes.md]]. A place that ends at the angle a from the bottom was 80 tan(a/2) out when flat.

## fitted-path
kind: concept rationale
needs: concept:path-in-time concept:bend-map
up: 7b4906a8

**Make each path as long as it can be while still being right to 2 cm.** The GPU can only follow cubics. The true way of a point isn't one, but a short piece of it nearly is. So: try a length, measure how wrong the cubic is in the middle, and lengthen or shorten ([[rules/horizon.grg#middle]]).

What makes it quick is knowing *how* the error grows: with the fourth power of the length. One try is enough to work out what length would have been right. If a path of 8 ticks is wrong by 32 cm, 16 times too much, then half the length would do, and the rule tries 0.9 of that.

Points in a hurry get short paths, slow ones long. The whole bend takes a point about 12 paths instead of 270 separate steps.

Solvers for differential equations choose their steps in the same way.

## shared-shape
kind: concept
needs: concept:subgraph
up: a71371da

**All trees are one graph until something happens to one of them.** A `Prop` has an attribute `shape` of type `graph`, and 239 trees hold the same one ([[src/world.rs#shared]]). When a tree is torn loose, `x.shape = copy(x.shape)` gives it a graph of its own, and rules can work on its points ([[rules/horizon.grg#uproot]]).

The picture follows the same division. A tree with a shared shape is an instance of a shared mesh; a torn one has its own ([[src/game.rs#draw]]).

It is copy-on-write, done by hand and for a reason of the game's: not "when someone writes" but "when its ground lets go". The memory below does it a second time by itself, as copies of graphs share pages ([[winter:concept:paged-storage]]).

## coming-apart
kind: concept
needs: concept:due-clock concept:mesh-as-graph
up: e54d682a

**The land falls apart by a few rules about neighbours, and no one directs it.**
1. The rim lets go, 14 s after waking ([[rules/horizon.grg#breaking]]).
2. Whoever has fallen for one stretch frees its neighbours ([[rules/horizon.grg#spread]]). The break runs down the ball from the top.
3. A face stretched past 3 m gets corners of its own, and comes away from the rest ([[rules/horizon.grg#break]]).
4. Whatever stood on a point that let go is torn loose ([[rules/horizon.grg#uproot]]).
5. What comes near the hole glows, and is gone ([[rules/horizon.grg#near-the-hole]]).

From breaking until nothing is left takes 769 ticks, about 26 s. For step 3 a mesh made of nodes and edges pays off: to tear a face is to move an edge from a point to its copy.

## world-ahead
kind: concept rationale
needs: concept:fixed-step
up: e915438a

**The world is worked out on another thread, four ticks before it's needed.** The picture asks for ticks in advance and takes them when their time comes ([[src/game.rs#go-on]], [[src/flow.rs]]). A tick may take longer than the 8 ms between two game ticks, and nobody notices as long as it's ready within 133 ms.

This is possible because of what comes back: paths, each with the time it starts at, rather than positions. A path worked out early is still right when it's used.

The price is that your own actions come late by the same time. They stand in line behind the ticks already ordered. For raising ground that is fine. For your feet it wouldn't be, so walking is done in the game's own ticks, on the mesh as shown ([[src/game.rs#walk]]).

It is as repeatable as doing it all on one thread, because the game waits for frames by number and never asks "is it ready yet?".

## undo-patches
kind: concept rationale
needs: concept:skin concept:snapshot
up: cded4595

**Time runs backwards because every change to a mesh says how to undo it.** Applying a patch swaps the new values with the old, and the old ones are a patch too ([[src/game.rs#show]]). Kept in a list and applied last to first, they lead back to the beginning exactly ([[src/game.rs#go-back]]).

Between two patches nothing is needed, as a path can be followed either way.

There are two halves, brought back in two ways:

| | How | Why so |
|---|---|---|
| The picture | patch by patch | it has to be *shown* going back |
| The graph | one copy, taken on waking ([[src/world.rs#go-back]]) | nobody sees it, so the way doesn't matter |

It costs memory that grows for as long as the hole is awake: over a million updates of points in one whole end of the world.

## face-and-weights
kind: concept
up: 03e67f75

**Say where you are by a face and how near you are to each of its corners.** Three weights that add up to 1 name any point of a triangle: (1, 0, 0) is the first corner, (½, ½, 0) the middle of an edge. They are called barycentric coordinates.

Move the corners and the same three numbers name the corresponding point of the moved triangle. So the ground can bend, turn over and fall with you on it, and your place needs no updating ([[src/game.rs#you]]).

Walking changes the weights. When one reaches 0 you are on an edge, and go on in the next face ([[src/walk.rs#walk]]).

## numbers-twice
kind: concept pitfall
needs: concept:bend-map concept:due-clock
up: 70c46c7e

**Some numbers are written in several places, and nothing checks that they agree.** Before you change one, look here:

| What | In the rules | Elsewhere |
|---|---|---|
| 40 m, the height of the hole and radius of the ball | `0.0125` twice in [[rules/horizon.grg#bent]], `40.0` in [[rules/horizon.grg#pull]] | `HOLE` in [[src/world.rs#constants]] |
| 30 ticks a second | `/ 30.0`; `/ 2.0` in [[rules/horizon.grg#stir]] (60 m/s ÷ 30); `+ 12` and `0.4` in [[rules/horizon.grg#lift]] | `TICKS` |
| 32 ticks on the clock | `% 32`, and `31` as the longest wait | `0..32` in [[src/world.rs#wound]] |
| 9 s to bend | `9.0` in [[rules/horizon.grg#progress]] and in [[rules/horizon.grg#bent]] | a test in [[src/world.rs#tests]] |
| when the end begins | `420` in [[rules/horizon.grg#breaking]], after 9 s + 170/60 s | `75.0` in [[src/game.rs#tick]], after all has fallen |
| the rim | `165.0` in [[rules/horizon.grg#breaking]] | `EDGE`, 170 |
| the hole's size | `4.5` in [[rules/horizon.grg#near-the-hole]] | `LARGE`, 4.2, in [[src/game.rs#constants]] |

Most fail quietly: the land simply never falls, or curves swing wide. [[activity:modify-bend]] has you change one and find the others.

Notes on horizon's README: where to begin, and what its claims come to when measured.

## file
at: file
kind: overview
concepts: mesh-as-graph due-clock undo-patches
hash: ef5c25db4965
up: 434a43cb

horizon is the demo of `winter-mesh`: a land whose points and faces are nodes in a graph, bent and torn by rules. About 310 lines of rules ([[rules/horizon.grg]]) decide everything the land does. About 1,500 lines of Rust build it, run it on a thread, let you walk on it and draw it.

**To learn it, follow the path [[path:how-horizon-works]].** It goes from watching the land bend to changing how it does, in twelve steps.

If you'd rather explore, good entry points are:
- the model, to see what a point carries about with it: [[rules/horizon.gm]];
- the rules, starting at one tick of a mesh: [[rules/horizon.grg#pass]];
- how the world is made and stepped: [[src/world.rs]];
- how a picture is kept in time with a world that runs ahead of it: [[src/game.rs]];
- walking on a surface of triangles, whatever shape it takes: [[src/walk.rs]].

The maths is written out in [[winter:docs/meshes.md]]. Several numbers are written in more than one file and nothing checks that they agree: [[concept:numbers-twice]].

## closes-overhead
at: 3-5
sym: A land of hills
kind: pitfall
concepts: bend-map
hash: 57ac8c04979e
up: 33a95dff

"Closes overhead" is nearly true. The land is a disc of radius 170, and the bend carries its rim to 129.6° from the bottom of the ball, not 180°. A round opening about 30 m in radius stays open at the top, and you can see sky through it ([[demo:the-whole-story]], picture 5). You work it out in [[activity:trace-overhead]].

So "walk all the way round" holds for some ways round and not for others. Going straight on from where you begin would lead you over the edge of the opening, where [[src/walk.rs#walk]] stops you. It's the same for every straight way from there: you begin 24 m from the middle, which the bend carries 34° up the ball, so at its far side a straight way comes to at least 146°, past the rim's 129.6°. You'd first have to walk to about 38 m from the middle, and set out at right angles to that. A full round is then 251 m, or 31 seconds at your 8 m/s, and the land begins to give way 14 seconds after waking. (This is geometry. Only the walk straight ahead was tried.)

## numbers
at: 7-14
sym: **Everything is a graph.**
kind: runtime
concepts: due-clock changes-since
ask: activity:predict-idle
hash: 1dba544e6349
up: eef6ab98

Measured by stepping the world on its own, from the tick the hole wakes:

| Claim | Measured |
|---|---|
| 6,874 points, 13,621 faces | the same, and 368 things: 239 trees, 109 rocks, 20 houses |
| about 200 points a tick while bending | 253 on average over the 356 ticks with any, 170 in the median of all 386, and **4,195 in the 31st** |
| none once it has bent | none from tick 387 until the land gives way at 420 |
| raising ground: 20 points, 40 normals | 13 to 21 points and 24 to 41 normals over 71 places |

The peak at tick 31 is a side effect of the clock: see [[rules/horizon.grg#stir]].

The third claim is about bending only. While the land falls, mostly 800 to 2,700 points are worked out in a tick, and some ticks took over 33 ms on the machine these notes were checked on. That is longer than a tick lasts, so the picture may stutter there ([[src/flow.rs#ask-and-take]]).

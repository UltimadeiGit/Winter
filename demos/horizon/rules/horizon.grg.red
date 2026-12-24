Notes on the rules: all that the land and the things on it can do.

## file
at: file
kind: overview subgoals
concepts: mesh-as-graph due-clock exec sequence
hash: cccddc0162ed
up: 13f5ca05

All of the world's behaviour. Rust calls three rules by name: `Advance` 30 times a second, `Wake` once, and `Heave` when you raise or dig ([[src/world.rs#apply]]).

Read it in this order:
1. **The formulas**: where a flat point goes as space bends ([[#bent]], [[#progress]]) and how the hole pulls ([[#pull]]). No rule here, only arithmetic.
2. **One tick**: [[#advance]] for the world, [[#pass]] for one mesh. The order in `Pass` matters.
3. **Bending**: [[#wake]] and [[#stir]] get points going, and [[#bend]] gives each its next path.
4. **Falling**: [[#breaking]] starts it, [[#spread]] carries it on, [[#crack]] and [[#break]] tear faces apart, [[#fall]] moves the points, [[#swallow]] ends them.
5. **Things on the land** let go when their ground does: [[#uproot]], [[#plant]].
6. **Your own changes**: [[#heave]], [[#lift]].

The idea behind all of it is that no rule asks "what is moving?". Each starts from the `Tick` node that is current and follows its edges to the few points due now ([[concept:due-clock]]).

Two times run through the file: `::tick`, a whole number, for the clock, and `::tick / 30.0`, seconds, for the paths the GPU follows ([[winter:concept:path-in-time]]).

## using
at: 1-2
sym: #using
kind: pitfall
concepts: graph-model
hash: e130de672301

The first path leads out of the demo, into the engine's crate, relative to this file. A copy of the demo elsewhere can't load its rules until the path is mended. RED's sandboxes are such copies, so the activities here begin with [[red/activities/checks/sandbox.js]], which writes the full path in.

The order counts too: `horizon.gm` extends `Mover`, which is in the first file ([[rules/horizon.gm]]).

## globals
at: 4-6
sym: var ::tick:int;
kind: purpose invariant
concepts: computation subgraph
hash: ebc9c56980a4
up: 37cf55c4

These belong to the outer graph. While rules are at work inside a shape, by `in` or by `within`, the inner graph is lent them ([[winter:crates/winter-graph/src/graph.rs#within]]), so every mesh sees the same time.

`::begun` has to be far in the future while the hole sleeps. Its default would be 0, which would mean "woke at the start", so Rust sets it to 2³⁰ ([[src/world.rs#constants]]). [[#bend]] tests `::begun > ::tick` for this.

`::slipped` carries news from one graph to another. It is filled inside the land's graph and read by [[#uproot]] outside it, in the same tick, and then emptied.
## bent
at: 8-28
sym: // ---- The shape of space
kind: purpose usage
concepts: bend-map computation
hash: c3c0277a8fbc
up: 7bf953e2

Where a flat point is at a time, and how fast it moves there. Six numbers come back: place, then velocity.

`b` is how bent space is at this point, from 0 to 0.0125. That is 1/80, and the ball has radius 1/(2b) = 40 m: the height of the hole ([[src/world.rs#constants]]).

`faster` is how fast `b` rises, worked out by hand from the line above it: `u² (3 − 2u)` has the slope `6u (1 − u)`, and `u` rises by 1 in 9 seconds. So **the 9.0 here must be the 9.0 in [[#progress]]**. If they differ, points still begin and end each path in the right place, but swing wide between ([[activity:modify-bend]]).

`d` is also how much smaller everything is at that place. 170 m out it is 5.5.

## progress
at: 30-34
sym: // How far the bend has come
kind: runtime invariant
concepts: bend-map
hash: e937d8696261
up: 2e3984e5

The bend spreads outwards at 60 m/s, and takes 9 s wherever it arrives. The rim, 170 m away, starts 2.8 s after the hole wakes and is done at 11.8 s. That end has to come well before [[#breaking]].

`::begun` is a tick and `time` is in seconds, hence the division by 30.

The test `space_bends_as_the_formula_says` has this formula a third time, in Rust ([[src/world.rs#tests]]).

## pull
at: 36-42
sym: // The pull of the hole
kind: purpose
concepts: computation
hash: f977b0fa17c1

How the hole accelerates a point, and how far away it is. The strength falls with the square of the distance: 5200/r², which is 3.25 m/s² at the 40 m where the ground is.

The terms with 0.35 push sideways, round the vertical axis, by about a third of the pull. That is what makes falling land swirl instead of dropping straight in. It is written to look like the dragging of space round a spinning hole, not to be exact ([[winter:docs/meshes.md]], *Coming apart*).

Nearer than 1.5 m the distance counts as 1.5, so nothing is ever flung out by a division by nearly zero.

## advance
at: 44-53
sym: // ---- The world
kind: runtime invariant
concepts: exec subgraph
hash: 723247a5324d
up: 6a131707

One tick of everything. The order is what makes news arrive in time:
1. the tick moves on **first**, so all that follows works at the new time;
2. the land does its [[#pass]], and may put points in `::slipped`;
3. [[#uproot]] frees things that stood on those;
4. every free thing does its own `Pass` ([[#drift]]), those freed a moment ago included;
5. `::slipped` is emptied.

If `::slipped` weren't emptied it would only grow. Nothing would be freed twice, since `Uproot` asks for `!x.free`.

Rust counts ticks too, in `State::tick`, and never compares its count with this one ([[src/world.rs#advance]]).

## uproot
at: 55-66
sym: // Something torn loose gets
kind: purpose runtime
concepts: shared-shape subgraph
hash: 161c9b1e1aa0
up: 1aeadb2c

`x.shape = copy(x.shape)` is the moment a tree stops being "a tree" and becomes *this* tree. Until then all 239 are one graph ([[concept:shared-shape]]).

The `exec` copies the thing's attributes into sequence variables before it goes inside. In `in x.shape { … }` the graph in hand is the shape, and `x` is a node of the outer one, so its attributes are brought along by value. `under` is a node of the *land's* graph that `x` only remembers, so it means the right face once inside `w.shape`, and nowhere else ([[winter:crates/winter-graph/src/rewrite.rs#inside]]).

The height is not simply `x.py`. That is where the thing was put at first, and its ground may have been raised or dug since. `Height`, applied inside the land to `under`, gives the middle of the thing's face as it lies now in the flat world, which is where the thing has been drawn. If the face weren't there any more, `py` would keep the value of `x.py`.

`x.root in ::slipped` compares nodes of the land's graph. Neither the thing nor its shape is in that graph, and the comparison doesn't need it to be.

## plant
at: 76-93
sym: rule Plant
kind: runtime
concepts: rest-and-now bend-map
hash: c39cc4c29879
up: f7931956

A shape's points are where they are on a tree of size 1 standing at the origin. This turns, scales and moves each to where it belongs in the flat land (`rx, ry, rz`), then bends it. From here on the tree is no longer drawn as one instance with a turn and a size but as a mesh with points of its own ([[src/game.rs#draw]]). The two agree roughly, not exactly: an instance is turned and scaled as a whole, while here each point is bent by itself. In a run in which no ground was raised, the point of a thing that jumped furthest moved by 0.28 m for the median thing, and by 1.4 m for the worst of all 368.

The points are loose at once, and due next tick.

Ground that was raised on one side also tilts what stands on it, for as long as it is drawn as an instance. Here it is planted upright, at the right height, so a tall thing straightens as it comes loose. With one corner raised by 3 m, a point of a house near the middle still moved by 2.2 m, and one of a rock by 0.4.

## drift
at: 95
sym: rule Drift
kind: runtime
concepts: subgraph all-bracket
hash: f0ce0162d46a

A `Pass` for every free thing, for ever, also once all of its points have been swallowed: its clock is still there. With nothing left of the land or of the 368 things a tick still took about 3 ms.

## pass
at: 97-109
sym: // ---- One mesh
kind: runtime subgoals invariant
concepts: due-clock sequence all-bracket
ask: activity:predict-idle
hash: c5c7d2b4b7b9

What one tick does to one mesh. The pattern finds the current `Tick`, and everything else starts from it.

In order:
1. `Swallow(t)*`: points that have reached the hole go, one at a time until there are none;
2. `[Spread(t)]`: points that let go a moment ago free their neighbours;
3. `[Crack(t)]`: stretched faces come apart;
4. `[Dust(t)]`: points that no longer have a face go;
5. `[Bend(t)]` and `[Fall(t)]`: each point still due gets its next path. One takes the points that aren't loose, the other those that are;
6. on one tick only, `[Rim]` starts the end ([[#breaking]]).

**Why the paths come last:** 5 moves the `Due` edge to a later tick, and rules 1 to 4 find their points by that edge. After step 5 this tick has no edges left. `Spread` also reads `falls` before `Fall` adds to it.

Every point due must leave the tick, by moving on, by coming to rest or by being deleted. One left behind would be found again 32 ticks later, about a second.

## wake
at: 111
sym: rule Wake
kind: runtime
concepts: exec
hash: 17fd57052da0
up: f7931956

Notes the time, then gets every point of the land going. Things on the land need no stirring: they are drawn on whatever the ground does ([[src/game.rs#draw]]).

`eval` stands before `exec` for a reason. The rules called later must see the new `::begun`.

## stir
at: 113-125
sym: rule Stir
kind: runtime rationale
concepts: due-clock negative
ask: activity:trace-stir
hash: 9327ace9fd3f

Gives each point at rest its first appointment: about when the bend reaches it. At 60 m/s and 30 ticks a second the bend goes 2 m a tick, hence `/ 2.0`.

A clock of 32 ticks can't say anything later than 31 from now. So the 3,799 points that are 62 m away or further are **all due at tick 31**, long before the bend comes to most of them. Together with those already moving, 4,195 points are worked out in that one tick. Echoes follow: 3,930 at tick 35, when the first paths of 4 ticks end, and 2,018 at tick 55, after paths of 20.

The `negative` leaves out points that are on their way already, say because you were raising the ground. They have an appointment, and [[#bend]] will notice then that the hole has woken.

## bend
at: 127-169
sym: // The next stretch of a point's way
kind: runtime subgoals
concepts: path-in-time bend-map due-clock
hash: 7649e32ca25d
up: 2e3984e5

A point's path has ended, and it needs another. In steps:
1. **Work out exactly where it is now**, from its flat place and not from where the last path left it. Errors therefore never add up.
2. **Stop if there's nothing to do**: the hole sleeps, or the bend here is complete. `rem(d)` takes the appointment away and `lasts = 0` means at rest.
3. **Find a length** for which a cubic is good enough ([[#middle]]).
4. **Make the next appointment** by moving the `Due` edge to the tick the path ends on. `redirectTarget` keeps the edge and changes its end ([[winter:concept:redirect]]).

Over the whole bend a point takes about 12 paths. More than half of all paths have the greatest length, 31 ticks, for which the clock has room. The test `space_bends_as_the_formula_says` checks places *between* ticks, to within 5 cm ([[src/world.rs#tests]]).

## middle
at: 146-163
sym: for(i:int in [1:3])
kind: rationale runtime
concepts: fitted-path
ask: activity:explain-middle
hash: b7db23b3f32b

Tries a length of `h` ticks, and compares the cubic with the truth at the middle, where the error is greatest. `off` is the error in units of 2 cm, so 1 is the most allowed.

The error grows with h⁴. So if it is `off` for this length, it would be 1 for a length `off^(-1/4)` times as great, and 0.9 of that is a safe guess. The guess goes into `pace`, for the next path if this one is good and for another try if not. As `off` counts as at least 0.001, a path is at most about 5 times as long as the one before.

**What the check can't see:** it uses `vx - wx`, the *difference* of the two velocities. If both are wrong by the same amount, the middle is still right and the rest of the path isn't ([[#bent]]).

### deeper
After a third failure the loop ends with `h` made smaller once more, while `tx` and `lasts` belong to the longer try. The point is then due before its path is over. No harm comes of it, because step 1 of [[#bend]] starts from the truth. It happened for 1,395 of 83,089 paths in one whole bend.

## breaking
at: 171-179
sym: // ---- Falling
kind: runtime invariant pitfall
concepts: numbers-twice
ask: activity:modify-bend
hash: a1368e2d4d86

The end begins 420 ticks (14 s) after the hole wakes, at the 125 points further out than 165 m. After the bend that is the edge of the opening at the top.

**It happens on one tick, and is never tried again.** [[#loosen]] refuses a point that is still under way. So if the bend isn't over by then, not one point lets go, and the land hangs there until the game turns back time 75 s after waking. That isn't a guess: with a bend of 15 s and 420 left as it is, all of the land was still there at the end.

The last path ends 386 ticks after waking, so there are 34 ticks to spare.

## loosen
at: 181-195
sym: rule Loosen
kind: purpose invariant
concepts: coming-apart negative random
hash: 66acf4773bae

A point lets go. It doesn't move yet: it is given an appointment 1 to 4 ticks from now, at random so that a front of points doesn't move in step, and [[#fall]] does the rest.

`p.tx = p.x` looks useless for a point at rest. It is there because `Fall` begins with `p.x = p.tx`, "you are where your last path ended", and there was no such path.

It fails for points under way or loose already. The callers rely on that: [[#spread]] finds the same neighbour through several faces, and only the first call counts.

`::slipped.add(p)` tells the things standing here ([[#uproot]]).

## spread
at: 197-203
sym: // What has just let go
kind: runtime
concepts: coming-apart all-bracket
ask: activity:parsons-spread
hash: d439b26e9cb5

How the break travels: from a point to all that share a face with it, and so on, ring by ring.

`falls == 1` is a delay. A point's first appointment finds `falls` at 0, and [[#fall]] then gives it a first stretch of 8 to 12 ticks. When that is over, it is due with `falls` at 1, and takes its neighbours along: once, since after that `falls` is 2. With 0 in place of 1 the land was all gone 7 s after breaking instead of 26.

## crack
at: 205-216
sym: // Faces stretched too far
kind: runtime
concepts: coming-apart
hash: fb133b62f482

9.0 is 3 m squared, compared with a squared distance to save a root. What is compared is where the two points **will be** at the end of their paths, at whatever times those end.

Once the land is bent and at rest, its edges are 1.9 m long on average, so a typical one has to stretch by more than half.

A face can match several times in one pass, once for each stretched edge. Later calls of [[#break]] find little or nothing left to do.

## break
at: 218-230
sym: // Each corner that others share
kind: runtime pitfall
concepts: coming-apart iterated isomorphic
ask: activity:trace-break
hash: 903083d10c6c
up: 4e4d1511

Gives a face corners of its own: for each corner that other faces use too, the `Corner` edge goes and a `clone` of the point takes its place, with all its attributes and the same appointment. No face is ever made or remade here, and the rest of the program counts on it ([[src/walk.rs#whole-and-gone]]).

`n.at = c.at` keeps the corner's number. Without it all new corners would be number 0, and the face would lack two and not be drawn.

**Pitfall, and probably a slip:** `t` is part of what is repeated, and one match may not use a node twice, in different repetitions either ([[winter:concept:isomorphic]]). So **of the corners that are due on the same tick, only one is split off**. In a test with two faces sharing an edge, both points due on one tick, the first `Break` made one new point instead of two. With different ticks it made two. In play this only delays a tear, since a face that is still stretched cracks again.

## dust
at: 232-236
sym: rule Dust
kind: purpose
concepts: negative delete
hash: aadf1083fcda

A point without faces draws nothing, but would go on falling and being worked out. They come from [[#swallow]], which deletes a point's faces and leaves the other two corners.

## fall
at: 238-280
sym: // The next stretch of a point's orbit
kind: runtime subgoals rationale
concepts: path-in-time due-clock
hash: 760bddb082e0
up: a5f80ee3

Moves a loose point on by one stretch:
1. **You are where your path ended**, with the speed it ended with. Unlike [[#bend]] there is no formula for the truth, so each path builds on the last.
2. **Choose a length**: `0.08 r^1.5` ticks and a half, between 1 and 20. Orbits take a time in proportion to r^1.5, so this is a fixed part of an orbit. From 40 m it's 20 ticks, from 15 m 5, from 9 m 2.
3. **Leapfrog**: half the change of speed, then the whole move, then the other half with the pull *at the new place*. It keeps orbits from gaining energy, which the plainer way (move, then change speed) doesn't.
4. **Close in**: slow down, glow, and end ([[#near-the-hole]]).

The first stretch is 8 to 12 ticks whatever the distance, which sets how fast the break spreads ([[#spread]]).

A point that isn't at rest is worked out again at every stretch, and near the hole at every tick or two. That is why falling costs ten times what bending does ([[README.md#numbers]]).

## near-the-hole
at: 260-277
sym: if (r < 20.0)
kind: runtime invariant
concepts: numbers-twice
hash: ec8215b5d23a
up: 3fa9747f

What happens by distance at the end of the stretch:
- under 20 m, speed is lost, up to half in one stretch. Without this, much would swing past the hole and out again (inferred from the comment);
- under 15 m, it glows, fully at 6 m. `16738860` is the orange `FF6A2C`, and under 9 m `16756320` is the paler `FFAE60`;
- under 4.5 m, this is the last stretch: the `Due` edge is replaced by an `End`, and [[#swallow]] is waiting there.

4.5 has to be a little more than the hole's final radius, 4.2, which is in Rust ([[src/game.rs#constants]]). Much more and things would vanish in plain sight.

## swallow
at: 282-286
sym: rule Swallow
kind: runtime
concepts: iterated delete
hash: 75afd7ac668c

The point has arrived, and it goes with every face it has. Deleting a node takes its edges too ([[winter:concept:delete]]).

`Pass` calls it as `Swallow(t)*`, one after another, not `[Swallow(t)]`. Two points that arrive together may share a face, and with `[ ]` both matches are found before either is applied. The author may have wanted to be safe from deleting that face twice (inferred: the comment doesn't say). In Winter it makes no difference that could be measured: with `[Swallow(t)]` the land ended the same way, on the same tick, with no error.

## heave
at: 288-302
sym: // ---- Changing the land by hand
kind: runtime rationale
concepts: all-bracket exec
ask: activity:predict-heave
hash: 4453352e4647
up: 3cda5713

Your hill: the point you aim at by the whole amount, its neighbours by 0.7 of it, and theirs by 0.3.

`[Beyond]` finds every point two faces away, and that includes the neighbours. `[Around]` finds each neighbour twice. No rule sorts this out. Instead **the order does**: the first `Lift` gives a point an appointment, and the next ones fail because it has one ([[#lift]]). Swap `Around` and `Beyond` and the neighbours would rise by 0.3.

Rust applies this to the land's graph directly ([[src/world.rs#apply]]), with ±1.3 ([[src/game.rs#heave]]).

## lift
at: 304-322
sym: // Only points at rest
kind: runtime usage pitfall
concepts: rest-and-now due-clock
ask: activity:investigate-dig
hash: 564de5ba0366

Raises a point **in the flat world**, by changing `ry`, and then bends the result. So "up" is right after the bend as well: once the land is a ball, a raised point comes nearer to the hole. How much nearer depends on where it is, since the bend shrinks what's far out ([[#bent]]): raised by 1 m, a point in the middle came 1.03 m nearer, one 21 m out 0.80 m, one 96 m out 0.40 m, and one near the rim 0.15 m.

The way there takes 0.4 s, and `+ 12` is the same 0.4 s in ticks. It leaves fast (the speed is 6 times the distance per second, so it would cover it in a sixth of a second) and arrives at rest.

When the 12 ticks are over, [[#bend]] takes the point, finds nothing to do and sets it to rest. Nothing special is needed for the end of a lift.

**Pitfall:** it does nothing to points under way. While space bends that is nearly all of them, so clicks have no effect for about 12 s and nothing tells you.

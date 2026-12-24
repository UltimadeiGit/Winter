Activities for horizon, roughly in the order of [[path:how-horizon-works]]. They follow PRIMM: *predict* before reading or running, *run* to check, *investigate* what's surprising, *modify* working code, then *make* something new.

Those with a sandbox need one step first: `node red/activities/checks/sandbox.js` mends a path that the copy breaks ([[rules/horizon.grg#using]]), and gives the copy's files today's date, so that Cargo builds them anew. The checks do it by themselves.

## trace-overhead
kind: activity trace
about: [[concept:bend-map]]
demo: [[demo:the-whole-story]]

The README says that the ground "closes overhead". Does it? Take a point on the rim: 170 m out, at height 0, with the bend complete, so b = 1/80.

1. Work out |x|², D, and where the point goes: how far out, and how high.
2. The hole is 40 m up and the ball has a radius of 40 m. What is there at the very top of the ball?

Then look at picture 5 of the demo.

### hints
x′ = (x + b|x|² up) / D, with D = 1 + 2b(x · up) + b²|x|². For a point at height 0, x · up is 0.

The top of the ball is 80 m up. Which flat point goes there?

### answer
1. |x|² = 28,900. D = 1 + 28,900 / 6400 = 5.52. It goes to 170 / 5.52 = **30.8 m out**, and 28,900 / 80 / 5.52 = **65.5 m up**.
2. **Nothing.** There's a round opening with a radius of about 31 m, and you see the sky through it.

Only a point infinitely far away would arrive at the top. A larger land would make the opening smaller and never close it. The likely mistake is to take "the plane becomes a sphere" for "the land becomes a sphere". The land is only a disc cut from the plane.

Measured, the highest point of the bent land is at 66.4 m. It is a little more than 65.5 because the rim has hills.

## predict-idle
kind: activity predict
about: [[rules/horizon.grg#pass]]
up: 434a43cb

Before reading how a tick works, predict how many of the 6,874 points of the land are worked out, on average or at all, in one tick (a thirtieth of a second):
1. before the hole wakes, with you walking about;
2. while the whole land bends;
3. between the end of the bend and the breaking, 13 to 14 s after waking.

Then run `cargo test --release -p horizon the_world_ends -- --nocapture` and look at `points` in the lines for 4.0, 8.0 and 12.0 s. It counts from waking.

### hints
The land on your screen moves smoothly at any frame rate. Does that mean someone works out where it is for each frame?

### answer
1. **None.** Walking changes nothing in the world's graph.
2. **About 250** in a tick that has any, or 170 in the median of all 386 ticks. The test prints samples: 316 at 4 s, 17 at 8 s and 29 at 12 s, so they vary a lot.
3. **None.** The last paths end 386 ticks after waking, or 12.9 s. The breaking comes at 420.

The usual guess for 2 is all 6,874, since every point is moving. They are, but the GPU moves them. A point gets a path and is left alone until it ends ([[winter:concept:path-in-time]]), and the clock means that nobody even has to ask the others ([[concept:due-clock]]).

## trace-stir
kind: activity trace
about: [[rules/horizon.grg#stir]]
up: d93a93a2

The hole wakes at tick 100. `Stir` gives each point at rest an appointment. For points 10 m, 50 m, 62 m and 170 m from the middle, work out:
1. `wait`, after `min` and `max`;
2. the number of the `Tick` node its `Due` edge goes to;
3. the tick at which that is.

Then: what do you expect the busiest tick of the whole bend to be?

### hints
`(::tick + wait) % 32`. The land's rim is 170 m out, and most of its points are far from the middle.

### answer
| Distance | wait | node | at tick |
|---|---|---|---|
| 10 m | 5 | 105 % 32 = 9 | 105 |
| 50 m | 25 | 125 % 32 = 29 | 125 |
| 62 m | 31 | 131 % 32 = 3 | 131 |
| 170 m | 85, cut to 31 | 3 | 131 |

**The busiest is 31 ticks after waking.** All 3,799 points at 62 m or more are due then, and with those under way 4,195 points are worked out. The bend reaches the rim only 85 ticks after waking, but a clock with 32 ticks can't say "in 85".

It does no harm, only work: these points find that nothing has happened yet, and get another path. If you thought that the load is even, that's what "about 200 in any tick" in the README suggests.

## explain-middle
kind: activity explain
about: [[rules/horizon.grg#middle]]
up: 5d6f1211

`Bend` compares its cubic with the truth at **one** time, the middle of the path. In your own words: why is that enough? And what kind of mistake in the code would it *not* notice? Ask the tutor to check your explanation.

### hints
The curve is right at both ends by construction. Where can an error be largest?

For the second question, look at what the test does with `vx` and `wx`. When does the result not change?

### answer
Both ends are exact, and the velocities at the ends too. Between them the error rises from 0 and falls to 0 again, and for a smooth path it's greatest near the middle. So the middle stands for all of it.

This rests on the velocities being right. The formula for the middle has `(vx - wx) * s / 8`: only their **difference** counts. If both are too large by the same amount, the middle is exactly right while the curve swings out before it and back after it. The swing is greatest about a fifth of the way along, where it's a tenth of the error in speed times the length of the path. Nothing in the rule would notice. A test at other times would, and [[src/world.rs#tests]] looks half a tick after each tick, so at all sorts of places along paths.

[[activity:modify-bend]] lets you make that very mistake.

## predict-heave
kind: activity predict
about: [[rules/horizon.grg#heave]]
demo: [[demo:raising-ground]]
up: 0534cd56

You raise the ground by 1.0. In the middle of the land each point has six neighbours, and there are about twelve points next to those.

`[Around]` lifts by 0.7 every point that shares a face with the middle one, and finds each of them **twice**, once through each face they share. `[Beyond]` lifts by 0.3 every point two faces away, and that includes the six neighbours too.

By how much does a neighbour rise in the end? How many points change in all? Predict, then run the demo and read the last line it prints.

### hints
What does the first `Lift` leave on a point? What does `Lift` ask for before it does anything?

### answer
**0.7**, and **about 19 points**: 1 + 6 + 12. Measured for the point nearest to where you begin: one rose by 1.0, six by 0.7, twelve by 0.3 and no others. Over 71 places in the land it was 13 to 21 points, fewest at the rim.

If you added up everything that applies, 0.7 + 0.7 + 0.3 and more, you'd have a neighbour higher than the middle. `Lift` prevents it: it gives the point a `Due` edge, and its own `negative` refuses points that have one. So the first lift wins and the order in `Heave` decides which is first ([[rules/horizon.grg#lift]]).

A second click within 0.4 s does nothing for the same reason. Two in one tick raised the ground by 1.0, not 2.0.

## investigate-dig
kind: activity investigate
about: [[rules/horizon.grg#lift]]
demo: [[demo:raising-ground]]
up: b9bbdd6c

What happens if you raise the ground *while* it bends? Use the demo with these scripts, and compare the pictures:

```
0    motion look 0 0.45
10   tap wake
370  tap raise
400  tap raise
520  shot during.png
521  end
```

and the same without the two `tap raise` lines. Then again with one `tap raise` at 1560 and the picture at 1640.

1. Did the clicks at 370 and 400 do anything?
2. Did the one at 1560?
3. Why? And which way is "up" the second time?

### answer
1. **Nothing at all.** The pictures with and without the clicks are the same, byte for byte.
2. **Yes**, a hump appears in front of you.
3. `Lift` only takes points at rest, and while space bends every point nearby is on a path. At tick 1560, 13 s in, they have all come to rest again. A second later the land begins to break.

"Up" is towards the hole. `Lift` changes the height in the *flat* world and bends the result ([[concept:rest-and-now]]). A point raised by 1 m came about 1 m nearer to the hole in the middle of the land, 0.8 m where it was 20 m out, and less and less further on, as the bend shrinks what's far away.

You might have expected the lift to be lost only for a moment, or to be done later. But a rule that doesn't match leaves nothing behind, and no message says so.

## explain-undo
kind: activity explain
about: [[src/world.rs#go-back]]
up: 67a5cdb2

When time runs back, the picture undoes hundreds of patches, one after another. The graph does nothing of the kind: `World` just puts back a copy it made when the hole woke.

Explain in a few sentences: why two different ways? Could the picture use the copy as well? Could the graph use the patches? Ask the tutor to check.

### answer
They have different needs. The **picture has to be seen going back**, so it must pass through every state in between. A copy of the beginning would only let it jump there. The patches are already at hand, and each costs little.

The **graph isn't seen**. All that matters is that it ends up as it was, and a copy does that in one step. It is cheap, because a snapshot shares its pages with the original until they're written to ([[winter:concept:snapshot]]).

The graph couldn't use the patches: they hold vertices and triangles, not which points are due when, which are loose, or what `::begun` was. With only the picture put back, the land would look whole while the rules went on tearing it.

They have to meet at the same tick, and that is what `(self.asked, self.shown) = (woke, woke)` is for ([[src/game.rs#go-back]]).

## parsons-spread
kind: activity parsons
about: [[rules/horizon.grg#spread]]
up: 6fa3cba4

Put these lines in order to make `Spread`: a point that let go **one stretch ago** frees every neighbour that hasn't let go yet. One line doesn't belong.

### lines
```
rule Spread(t:Tick) {
    p:Ground -:Due-> t;
    p <-:Corner- :Face -:Corner-> q:Ground;
    if { p.loose && p.falls == 1 && !q.loose; }
    modify { --- exec(Loosen(q)); }
}
    if { p.loose && p.falls == 0 && !q.loose; }  //! distractor
```

### answer
The distractor would work, only too fast. At a point's first appointment `falls` is still 0, 1 to 4 ticks after it let go. Its first stretch, 8 to 12 ticks, has yet to come. With 0 the break runs over the land in 3 seconds and everything is gone 7 s after breaking. With 1 it takes 21 s, and 26 until all is gone. (Both were run.)

The pattern reads: from the tick to the point due on it, from there back to its faces, and out to their other corners. The first two lines of the pattern can go either way round, as a pattern is a picture and not a list of steps.

## trace-break
kind: activity trace
about: [[rules/horizon.grg#break]]
up: 563a83e3

Two faces share an edge. A has the corners p, q and r. B has q, p and s. All four points are falling (`falls` is 2), and each is due on a **different** tick.

1. `Break(A)` is applied. How many points are there now?
2. Then `Break(B)`. How many now?
3. Start again, but with all four due on the **same** tick. How many after `Break(A)`?

### hints
`countIncoming(p, Corner) > 1` asks whether another face uses this point too.

For 3, look at what is inside `iterated`, and remember that different elements of a match are different nodes.

### answer
1. **Six.** p and q belong to both faces, so A gets a clone of each. r is A's alone and stays.
2. **Still six.** After the first break only B uses p and q. That face is free already.
3. **Five.** `t:Tick` is part of what's repeated. The first repetition takes the tick, and the second may not match it again, so q isn't split off. The next `Break` of either face does it.

All three were checked by running the rule on just these two triangles. If you said six for the third as well, you read the rule as it was surely meant. In play the difference is small: a stretched face is found again by [[rules/horizon.grg#crack]] at the next tick one of its corners is due.

## modify-bend
kind: activity modify
about: [[rules/horizon.grg#breaking]]
demo: [[demo:the-whole-story]]
sandbox: yes
up: b0aacbbd

**Make the land take 15 seconds to bend instead of 9**, and have the rest of the story still happen: the bend must be smooth, and afterwards the land must break and vanish.

You work in a copy of horizon, so the real one isn't changed. Before you press **Check**, predict what would go wrong if you changed only the most obvious number.

All of it can be done in [[rules/horizon.grg]].

### hints
Find where 9 seconds is written. It's in two places, for two different reasons: [[rules/horizon.grg#progress]] and [[rules/horizon.grg#bent]].

If the check says that the land isn't gone, work out when the bend now ends at the rim, and compare with [[rules/horizon.grg#breaking]].

[[concept:numbers-twice]] lists what depends on what.

### check
```
node red/activities/checks/bend.js 15
```

### answer
Three numbers:
1. `9.0` → `15.0` in `progress`: how far the bend has come.
2. `9.0` → `15.0` in `bent`, in the line for `faster`: the speed that goes with it. Without this, each path has the right ends and the wrong velocities. The rule's own test in the middle can't see it ([[activity:explain-middle]]), but the check finds points more than 5 cm off.
3. `420` → **570** in `Breaking`, or later. The rim starts to bend after 170 / 60 = 2.8 s and is done after 17.8 s, or tick 535. Its last path may end up to 31 ticks later still, at 566. With 420, `Rim` finds every point under way, frees none and never runs again. The land hangs there whole until, 75 s after waking, time turns back.

The number 75 itself needs no change, as the land is gone long before.

`cargo test` in the copy will now fail in `space_bends_as_the_formula_says`. That's right: the test has the 9 in it too.

## make-level
kind: activity make
about: [[rules/horizon.grg#heave]]
demo: [[demo:raising-ground]]
sandbox: yes
up: e2c898fe

**Add a tool that levels the ground.** Point at a place, press a button, and the points around the nearest one come to its height, so that there is a small flat place, for a house, say. Call the rule `Level` and give it one parameter, the point.

Plan first. Which rule already moves a point up by a given amount, with the right path and an appointment? What amount brings `q` to the height of `p`? How do you do it for all neighbours, if Rust applies `Level` just once?

The check looks at the rule. Then bind it to a key and try it: an action in [[src/game.rs#bindings]], a line in [[src/game.rs#tick]], and something like [[src/game.rs#heave]].

When it works, ask the tutor to look at it. A question to discuss: should a house that stands on levelled ground still be upright when it's torn loose? ([[rules/horizon.grg#plant]])

### hints
`Lift` changes the height in the flat world, and that is `ry`, not `y`.

`Heave` has the shape you need: a rule with only a parameter, whose `exec` applies another in brackets.

### check
```
node red/activities/checks/level.js
```

### answer
One way, checked by the script:

```
rule Level(p:Ground) { modify { --- exec([Even(p)]); } }

rule Even(p:Ground) {
    p <-:Corner- :Face -:Corner-> q:Ground;
    modify { --- exec(Lift(q, p.ry - q.ry)); }
}
```

`[Even(p)]` finds each neighbour twice. The second `Lift` finds the point under way and fails, as in `Heave`.

With `y` in place of `ry` it would pass on the flat land and go wrong on the ball, where `y` is a height in space and has nothing to do with up. Try to say why before you look at [[concept:rest-and-now]].

In Rust, `.action("level", &[key(KeyCode::KeyF), pad(PadButton::West)])` in the bindings. The part of `heave` that finds the point can be made a function of its own that returns `Option<NodeId>`, for both to use. Then `self.flow.act("Level", vec![Value::Node(point)])`.

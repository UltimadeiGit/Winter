Notes on the rules: how everything on the scroll grows, finds each other and carries you.

## file
at: file
kind: overview subgoals
concepts: rule stroke-as-seed check-again one-coin
hash: 01c55bbeec1e

All that happens in Downstroke's world, in about a hundred rules. Rust plants a stroke ([[#plant]]) and then applies one rule, `Tick`, ten times a second. The rest follows from that.

In reading order:
1. **The clock and the order of things**: [[#tick]], [[#look]], [[#dress]].
2. **The brush**: planting, washing, ink: [[#plant]], [[#wash]], [[#refill]].
3. **Bamboo**: it grows ([[#lengthen]]), leans ([[#lean]]), lands and becomes a way ([[#land]], [[#onward]]), and drinks ([[#drink]]).
4. **Mountains**: a line gets rough ([[#ridge-line]]) and becomes a way ([[#foot]]), then folds, pines and a spring ([[#spring]]).
5. **Water**: a river looks for its way down ([[#run]]).
6. **The moon** and what it opens: [[#open]].
7. **Birds**: who comes to what ([[#cranes]], [[#other-birds]]), and the bridge they make ([[#gather]]).

Two habits run through the file. Rules that must happen only once find candidates first and then call a second rule that checks again ([[concept:check-again]]). And chance is asked once for a whole rule, not for each match ([[concept:one-coin]]), which isn't what most readers expect.

## globals
at: 5-9
sym: var ::tick
kind: purpose invariant
concepts: computation snapshot
hash: d9ab649b599e
up: 3f84dcf6

Three numbers that belong to the whole graph: the time in ticks, how many birds there are now, and how many places of the bird bridge are laid.

`Begin` sets them once, from [[src/world.rs#new]]. The world then runs 80 ticks before you see it, so that the old pines have grown. **When play begins `::tick` is 80, not 0**, and Rust starts its own clock at 8.0 seconds to match.

They are kept in the graph, so a copy has its own. A stroke that is grown ahead on a copy ([[src/world.rs#look-ahead]]) doesn't push the real clock on.

## tick
at: 11-29
sym: rule Tick
kind: runtime invariant subgoals
concepts: sequence exec all-bracket fixed-step
hash: f6f8627b2c74

One tenth of a second. `[R]` applies R at every match, `;>` goes on whatever happened ([[winter:concept:sequence]]), so each rule gets its turn in every tick. The order carries meaning:
1. **Bamboo**: what it leans to and drinks is decided before it grows, so new culms already know. `Sway` moves the culms before `Land` looks where the tip is.
2. **Mountains and pines.** `Lift` turns points into ridges, and only then `Crease` can turn the lines between them into slopes. `Echo` comes before `Split`, so the first range behind copies a line that is still coarse.
3. **Water**, in the same way: `Pour`, then `Course`, then `Run`.
4. **The moon and the lake's flowers**, then stones.
5. **Birds**, and then `Count`. `::birds` is set to 0 at the top of the tick and counted at the end, so [[#gather]], right after it, sees the true number.
6. **`[Look]*` last**, once all ways of this tick exist ([[#look]]).

`Alight` is the one rule without brackets: one bird at a time goes to the bridge ([[#alight]]).

**Adding a rule means adding it here.** A rule nobody calls is no error.

## look
at: 31-37
sym: // Where the ways lead
kind: purpose runtime invariant
concepts: furthest-ahead ways
ask: activity:explain-forget
hash: cf38ba2f20f3
up: e55a0fd6

Works out `ahead`, the greatest x that can be reached from each place. A place takes over the number of the place its way leads to, if that is greater, and `[Look]*` repeats this until nothing changes.

It must end, because a number can only grow and never beyond the greatest one there is. That holds even if the ways form a circle. The 0.001 keeps rounding from causing another round.

The other side of "can only grow": when a way is **removed**, `ahead` is too high and `Look` can't lower it. That's what `Forget` is for. It sets every place back to its own x, and the next tick works it all out again. `Wash` and `Slip` call it, and **any new rule that takes a `Way` away has to do so too**.

Rust uses the result to choose at a fork ([[src/game.rs#walk]]) and to know where you're stuck ([[src/game.rs#advice]]).

## dress
at: 39-47
sym: rule Dress
kind: runtime pitfall
concepts: one-coin random all-bracket
ask: activity:predict-tufts
hash: 8e0854f42a9f
up: 3a8cfece

Grass on the ground, at the very beginning.

**Pitfall:** it reads like "each piece of ground has an even chance". It is one toss for the whole scroll. `random() < 0.5` doesn't mention `g`, so it's asked before any ground has been looked at ([[winter:crates/winter-graph/src/plan.rs#random-once]]). Measured on seeds 1 to 6, of 88 pieces of ground: 0, 0, 88, 88, 88 and 0 tufts. The scroll everyone sees first (seed 1) has no grass at all.

It looks unintended here, as a scroll with every tuft or none looks odd (inferred). For a chance each, write `random() < 0.5 + 0.0 * g.x`. Try it in [[activity:modify-tufts]].

## plant
at: 49-111
sym: // ---- The brush
kind: usage invariant
concepts: stroke-as-seed rule-parameters ink-economy
hash: 6c4ef6d9d5d1
up: b643ce00

One rule for each kind of stroke. They make the *start*, and return it so that Rust can hang points on it. All are called from [[src/world.rs#plant]].
- Arguments go **by position**, so a changed list of parameters must be changed in Rust too. If the types no longer fit, the game panics when that stroke is planted, not when it starts.
- Bamboo begins as one culm of length 0, pointing up (1.5708 is a quarter turn). It hangs on a `Place` by `Roots`.
- A stone brings its `Top`, the place to stand on, 0.55 of its size up.
- Mountains and rivers begin with no points. [[#dots]] adds those.

They take the ink but don't check that there is enough. Rust does ([[src/game.rs#paint]]). `PlantDistance` and `PlantPine` make what was on the scroll before you, and cost nothing.

## one-moon
at: 89-98
sym: // There is only one moon
kind: runtime
concepts: iterated grown-of
hash: 85e2de03c5b4

`iterated` finds every moon there is, 0 or 1, and each brings a `Remove` along, so painting a moon while there is one moves it. You pay in full again and get nothing back for the old one.

Its clouds go with it, as they are `Of` the moon, and so do its geese ([[#wash]]). **The lotus leaves it opened on the lake stay.** They belong to the lake. Tested: with the moon washed away, all ten leaves are still there and the way across is still open.

## dots
at: 112-120
sym: rule Dot
kind: usage
concepts: retype
hash: 8edc03c29f47
up: 51c1236b

Rust calls `Dot` for each point of a line and `Join` between neighbours ([[src/world.rs#plant]]). At this moment a mountain and a river look the same: a chain of `Mark` nodes. What they become depends on what they are `Of`: `Lift` takes the marks of a `Mountain` ([[#ridge-line]]), `Pour` those of a `River` ([[#river-start]]), and `Fade` those of a `Distance` ([[#echo]]).

## wash
at: 122-135
sym: // Water takes a stroke
kind: runtime invariant
concepts: grown-of ink-economy negative exec
hash: 5c36a7154c2b
up: c66a2283

Takes back a stroke and everything that grew from it, and returns 80% of its ink.

`Remove` works from the outside in:
1. `RemoveChild`: strokes `Of` this one, such as pines, a spring or young bamboo. Each is removed in the same way, so this goes down as many levels as there are.
2. `RemovePart`: everything else that is `Of` it.
3. `Shoo`: birds that came for it, except those already holding up the bridge.
4. `RemoveLast`: the stroke itself.

**So whatever a stroke makes must be `Of` it**, or it's left behind when the stroke goes.

The first `negative` refuses while you stand on a part of it, and the second while you stand on bamboo that is rooted in it. They look one `Of` deep and only at the place you last came to. Rust checks the place you're walking to as well ([[src/game.rs#wash]]).

**Bamboo that grew on it goes too.** `Uproot` washes away each stand rooted in the stroke, which only a mountain can have, and gives its ink back as well. It comes before `Remove`: with the ridge gone, the `Roots` edge would be gone and nobody could tell where the bamboo stood.

**What other strokes took from this one stays.** Bamboo keeps the length it drank. Its `Drinks` edge is gone, so it can drink again from the next river, but it grows no longer by that ([[#drink]]).

## stand-sip
at: 143-147
sym: rule Stand
kind: usage
concepts: delete ink-economy
hash: 44378d035315
up: cf5b5ae7

`Stand` moves the one `Stands` edge. It's called each time the traveller comes to a place ([[src/game.rs#walk]]). `optional` is there for the very first call, when there is no edge to delete.

`Sip` is a drop of dew: 14 ink, never above 100. Rust decides when you're near enough ([[src/game.rs#tick]]).

## refill
at: 149-150
sym: // Never so little ink
kind: purpose rationale
concepts: ink-economy
hash: 8babbc02c258
up: fc6fc3a6

Below 45, ink comes back by itself at 3.5 a second. From empty that takes about 13 seconds, and then it stops, a little above 45 (45.15 from empty).

So you can never be stuck for good: 45 pays for any bamboo by the edge (a stroke of 5 costs 20), a moon (22) or a stone (9). It doesn't pay for the largest mountain, which costs 62 ([[src/gesture.rs#read]]). For more than 45 you have to find dew or wash something away.

## lengthen
at: 152-167
sym: rule Lengthen
kind: runtime invariant
concepts: eval match-order
ask: activity:predict-culms
hash: 57948f4231d6

The heart of bamboo: at the topmost culm, if there are fewer than wanted, another one. The tip is found by its number, `c.n == b.has - 1`, and never by "nothing grows on it".

`::tick - c.born > 1` lets a culm rest for two ticks before it bears the next. Ten culms take 18 ticks: 1.8 seconds.

Look at the two `eval` blocks. The first runs before `---` and sets what must be right at once, such as `has`. The second uses the clock and `random()`, and GrGen allows global variables only after `---`.

A culm has a fixed length of about 1.02 to 1.14, less 0.012 for each one below it. The first one is only the foot and has no length. So **a stand of ten is a little over nine long** (9.0 to 9.3 on 40 scrolls). The first gap is 5.5 wide and the second 10, and that is the whole puzzle ([[activity:predict-gap]]).

## lean
at: 169-198
sym: // Beside a drop
kind: runtime subgoals
concepts: eval
hash: c395ace1ae39
up: 3a5432aa

Once it is full-grown, bamboo by a drop bows over it:
1. `Overhang`: is there a brink within 3.2 along and 1.5 in height? Lean the way it faces. A stroke that was painted at a slant already has its side ([[src/gesture.rs#read-up]]).
2. `Bow`: 0.028 more each tick, up to 1.25. From upright to the end takes 45 ticks.
3. `Sway`: each culm turns 40% of the way to where it should point, then sits on the end of the one below it.

The aim in `Sway` grows with `c.n / b.want`, so the top bends much more than the foot, which gives the arch. A culm also needs three ticks to reach its full length.

`want` is in that formula, so bamboo that has just drunk straightens: the same culm is now a smaller part of the whole.

## land
at: 200-219
sym: // Where the tip comes to rest
kind: runtime invariant
concepts: check-again ways
ask: activity:predict-gap
hash: 5a8d8d88b046

When the tip comes near a place, the stalk is held there and becomes a bridge. Near means closer than 1.55 (2.4 is that number squared). The place must be more than 3 away from the root on the side it leans to, and not a culm.

**Why two rules?** `[Land]` finds all its matches before changing anything, and a tip is often near two or three places at once. `Hold` asks `!b.held` again, so only the first counts ([[concept:check-again]]). Without that, one bridge would lie on several places.

**Not every place will do.** A stone on the ground has a `Top` but no ways ([[#hop]]), and nor have flowers on a river. A bridge onto one of them would lead you to a place you can't leave. So the first `negative` asks that the place has a way, in either direction. A `Top` is let off, as a stone in water may be laid before the next one, and gets its ways when that comes. The second `negative` takes this back for stones on the ground.

## onward
at: 223-234
sym: rule Onward
kind: runtime
concepts: ways alternative
hash: ae303ca74386

Here a plant becomes a way. `Way` edges always point onward, towards greater x, so bamboo that fell forward and bamboo that fell back need different rules: `Onward` runs root, culm, culm, place, and `Back` the other way round.

`Onward(b, g, p) || Back(b, g, p)` tries the second only if the first didn't match. That's why `Back` doesn't check the side.

Nothing about the bridge's *shape* is asked. It can be walked on because of these edges alone ([[concept:ways]]).

## mount
at: 236-254
sym: // It can be stepped on
kind: purpose runtime
concepts: check-again negative
hash: 4fefb34d4ead
up: a5d0654a

Bamboo is often painted a step back from the edge. Its bridge then begins at a piece of ground behind you, and someone standing at the very edge would have to walk back to find it. `Mount` also joins the edge to a culm that passes within 1.38.

The three negatives leave out brinks that are already its root or its rest, and brinks that have a culm. `?-:Way-?` means an edge in any direction.

If you do pass a bridge by, the game says so: "there is a way on, and it begins a few steps back" ([[src/game.rs#missed]]).

## rest
at: 256-267
sym: // A bridge sinks into an arch
kind: runtime
concepts: eval
hash: cb2a5a725852
up: 3f4fda7e

Until it lands, a culm's place follows from its angle ([[#lean]]). From then on each is drawn towards a point on a parabola between root and rest, 16% of the way each tick. `4 * s * (1 - s)` is 0 at both ends and 1 in the middle, so the arch is `0.3 + 0.12 * distance` high there: about 1.3 for bamboo that spans 8.

`Sway` stops at `held`, so the two never pull at the same culm. The edges exist from the first tick, so you can walk on it while it is still sinking. [[src/game.rs#feet]] follows the culms as they move.

## slip
at: 268-276
sym: // What it rested on has gone
kind: runtime
concepts: iterated ways furthest-ahead
hash: 092a445775ec
up: 075f2035

If the place it rested on is washed away, deleting that place deleted the `Reaches` edge too. `Slip` notices, takes the ways off the stalk, and lets it fall further. It may land again.

`Untread` takes the ways in *both* directions, `?-w:Way-?`. Those that lead from the ground onto the bamboo have to go too: from the root to the first culm, and from the brink to the culm `Mount` chose. Otherwise one could still walk out onto a stalk that hangs in the air.

If you stand on it when that happens, [[src/game.rs#walk]] puts you down on the nearest place with a way.

## drink
at: 278-287
sym: rule Drink
kind: runtime invariant
concepts: check-again inheritance
ask: activity:parsons-feed
hash: ef69a493c78b

Bamboo within 4.5 along and 4 in height of water drinks once, and wants **7 more culms**. That's how you cross the second gap, and the rule knows nothing of gaps.

A river has many `Water` nodes near one root, and `[Drink]` finds each pair. `Feed` looks for the `Drinks` edge again, so only the first counts. Without that, five pieces of water would give 35 more culms.

- **Seven more, once in its life.** If its river is washed away, the `Drinks` edge goes with it. `Again` lets the bamboo drink from other water, so it gets dew and cranes as before, but `drunk` says that it has had its culms. `Again(b, w) || Feed(b, w)` tries `Feed` only if `Again` didn't match.
- It also lets go of 60% of its bow, so it straightens and grows on before leaning again.
- A held bridge no longer drinks, not even if it drank before and its river was washed away. **Paint the water first, or soon after.**
- `w:Water` is also a `Lake`, and also the spring of a mountain ([[#spring]]).

## leaf-sucker
at: 296-322
sym: rule Leaf
kind: runtime
concepts: one-coin grown-of
hash: 28513af9005c
up: a4d2dd71

`Leaf` gives culms from the third one up a spray of leaves, three in the upper half and one below. `Sucker` sends up young bamboo on the pieces of ground beside the root, if it has water.

Suckers can't spread any further: they never drink, and only bamboo that drinks has suckers. So one stand gets two at the most. They're `Of` the parent and go when it goes. Their culms are 0.6 long and not 1.02, and drawing tells young bamboo by that length ([[src/draw.rs#culm]]).

Both ask `random()` once for all bamboo ([[concept:one-coin]]), so leaves come in bursts: in 12% of ticks every culm that may have one gets one.

## drip
at: 324-330
sym: // Water that has gone through
kind: purpose runtime
concepts: ink-economy
hash: f5ce4c0fcef8

A drop of dew every 4 seconds from each full-grown bamboo that drinks, unless its last one still hangs there. This is the way to have more than 45 ink. A drop holds 14, so one stand gives up to 3.5 a second to someone standing by it.

`::tick % 40 == 0` makes them all drip in the same tick.

## ridge-line
at: 332-361
sym: rule Lift
kind: runtime subgoals
concepts: retype stroke-as-seed
hash: 4b2dc08d6421

A painted line becomes rock in four steps:
1. `Lift`: each point becomes a `Ridge` and starts with its goal `ty` at its own height. `Ridge<m>` changes the class and keeps the node and its edges.
2. `Crease`: each `Then` edge becomes a `Slope`.
3. `Split`, every second tick: between two points further apart than 0.95 a new one appears, near the middle.
4. `Ease`: each point moves 20% of the way to its goal.

Step 3 is *midpoint displacement*, a well-known way to make coastlines and mountains. The new point is off by an amount in proportion to the distance, so large bends come first and small ones later. `random() - 0.42` is above 0 a little more often than below, so mountains grow somewhat taller than they were painted.

A line of 3 points had 5 after two ticks, 9 after four, 16 after six, and stopped near 20.

## echo
at: 363-411
sym: // Behind it stand others
kind: runtime invariant
concepts: exec retype
hash: c8c2851c5333
up: 9ef1ff89

Two larger, fainter copies of the ridge line behind it, 4 and 12 ticks after planting. `EchoPoint` makes a `Peak` for each `Ridge` and remembers the pair with an `Echoes` edge. `EchoLine` then joins two peaks if their ridges are joined. That is how to copy a shape with rules: copy the nodes, keep a thread to each, and copy the edges along the threads.

`m.echoes` goes up first, so `k` is 1 and then 2. `SplitFar` roughens them as `Split` does.

**Invariant:** `::tick - m.born == 4 + ...` asks for exactly that tick. If ticks were ever skipped for a mountain it would have no echoes.

`Fade` and `Horizon` do the same for the ranges that were always there. They aren't in `Tick`; [[src/world.rs#new]] calls them once.

## foot
at: 413-431
sym: // Its feet, and any drop
kind: runtime
concepts: ways
hash: 43bc6ceae71c
up: 5157f4b8

15 ticks after planting the ridge becomes a way, once: along all slopes, and from its two ends to a place within 0.9.

- Points that `Split` adds later aren't on the way. The traveller walks straight past them, which can't be seen as they are less than 1 apart.
- Until then nothing can be painted *on* the mountain either. Rust finds a floor only between places joined by a `Way` ([[src/world.rs#floor]]).
- `Place\(Ridge + Culm)` means any place except those two classes.

## meet
at: 432-450
sym: rule Meet
kind: runtime pitfall
concepts: check-again computation
hash: a90ec0bc0f82

A brink that the mountain passes within 1.14 joins it as well, even in the middle of a slope. That's how the mountain at 31 leads up to the ledge at 31.7: `MeetHere` for a drop that faces back, `MeetThere` for one that faces on. The `negative`, asked twice, allows one ridge for each brink.

**Pitfall:** `near` gives the distance *squared*, though its name doesn't say so. `near(r, p) < 1.3` is a distance of 1.14, and `near(e, c) < 1.9` in [[#mount]] is 1.38. Compare with squares when you use it.

## folds
at: 452-482
sym: // Folds run down
kind: runtime
concepts: negative
hash: a19f2924913a

The dark lines down a mountain's face. `Wrinkle` starts one at a ridge point, and `Deepen` lets it go on up to three more times, exactly 5 ticks after the last.

The second `negative` in each leaves out folds that would run into the ground. It holds a node `g:Ground` with no edge to anything, so it searches *all* ground for one that is too near.

Both draw one lot for all points ([[concept:one-coin]]). In one run 12 folds came in the same tick.

## seedling
at: 484-500
sym: rule Seedling
kind: runtime
concepts: check-again one-coin
hash: 91b91fcd2d5a

Pines on the flatter parts: four on a mountain at most, and never two within 1.9 of each other.

`Root` repeats both conditions of `Seedling`. The chance of 2% is asked once a tick, so when it comes, every flat place matches at once. Without the second check they'd all get a tree in the same tick.

`r.ty` is where the ridge will be once it has risen, so the tree doesn't hang in the air later.

## spring
at: 502-532
sym: // High ground catches mist
kind: purpose runtime
concepts: check-again grown-of
hash: c64b98e47116

A chain of three causes: a peak that stands 1.2 above the start of the line catches mist, mist that is 3.5 seconds old brings a spring, and a spring is a `River`. From there on [[#run]] takes over, and no rule needs to know that this water came from a mountain.

It means **a tall mountain can feed bamboo with no river painted**. It also brings one drop of dew.

`Well` checks again that there is no spring yet, since a mountain may have several mists.

## pines
at: 534-590
sym: // ---- Pines
kind: runtime
concepts: stroke-as-seed alternative
hash: fa8a1a35cf45
up: 21f7ee98

`Sprout` makes the first bough and `Extend` the next ones up to `tall`. `Side` puts a side bough on each but the lowest, and `Tuffet` puts needles on the ends.

- In `c.a = 1.5708 + (1.5708 - b.a) * 0.6 + ...` each bough leans to the *other* side of upright from the one below. That gives the zigzag of an old pine.
- Side boughs go right and left in turn by `b.n % 2`.
- The first bough is `0.75 * p.size` long. [[src/draw.rs#bough]] divides by 0.75 to find the size of the tree again, so change both or neither.

## river-start
at: 592-598
sym: rule Pour
kind: runtime
concepts: retype
hash: 1c43e7e76f8f
up: 4575b777

As for mountains ([[#ridge-line]]): points become `Water` and lines become `Flow`. A river that was painted onto the ground has only one point, since [[src/gesture.rs#read-wave]] cuts the line where it meets the ground and lets the rules do the rest.

## run
at: 600-653
sym: // Its end finds the way down
kind: runtime subgoals invariant
concepts: alternative check-again
ask: activity:trace-river
hash: def4f6c49d7d

Every two ticks the last piece of a river takes one step. Six rules are tried in order, and the first that matches is taken:
1. `Along`: to the next piece of ground in the river's direction, if that is no more than 0.22 higher.
2. `Down`: to a lower neighbour on either side.
3. `Over`: it's at a brink, so out over the edge and 1.5 down.
4. `Drop`: it's in the air with ground near below, so onto that ground.
5. `Plunge`: in the air with nothing below, so down to -7.5, off the paper. Finished.
6. `Pool`: no way on. It stands still.

Water may never enter ground that has water of the same river, or it would run to and fro. The same `negative` in `Drop` does something less plain: after `Over`, the water is 0.55 from the edge and 1.5 below it, and `Drop` also takes ground up to 2.5 *above*. The edge would qualify. It's only refused because the river is already on it.

`r.left` ends it all after 16 steps.

## sedge
at: 655-660
sym: rule Sedge
kind: runtime
concepts: one-coin check-again
hash: f69d6c3b67a9

Reeds along water that lies on ground. No reed grows by a piece of water that has one within 0.8 already. With one chance for all ([[concept:one-coin]]), a whole river gets its reeds in one pass, and `[Sedge]` finds all its matches before the first reed stands. So `Tussock` asks again ([[concept:check-again]]).

The 0.8 is from a reed to the *water* of the next, and a reed stands up to 0.5 to either side of its water. Two reeds can still be closer than 0.8 to each other.

## haze
at: 667-683
sym: rule Haze
kind: runtime
concepts: eval
hash: 49fe99129724

Nine clouds, one every second tick. `m.clouds * 2.4` turns each about 137 degrees on from the last, the angle at which seeds sit in a sunflower. It spreads any number of things evenly round a middle without knowing how many will come.

## open
at: 685-713
sym: // Water that the moon shines on
kind: runtime invariant
concepts: one-coin ways
hash: a6b5e6c2c5b2
up: 9ef1ff89

A lotus on each of the lake's ten pieces of water within 9.5 of the moon. The lake is 13 wide, so a moon over its middle opens all of it and one near the shore doesn't.

`Link` copies the lake's own structure: water that flows to water gives leaf to leaf. `LinkHere` and `LinkThere` use `Shore` for the two banks. [[src/world.rs#new]] lays those edges once, so the leaves know their order without comparing places.

With one toss for all ([[concept:one-coin]]) the ten open together, in the first 7% tick that comes. On seeds 1 to 6 that took from 2 to about 30 ticks.

The leaves are `On` the lake but `Of` nothing, so they outlive the moon ([[#one-moon]]).

## bloom
at: 714-724
sym: rule Bloom
kind: runtime
concepts: grown-of
hash: 7fbbe5fe2a0c

The same on running water, only for show: small, always in flower, and `Of` the river. `ahead = -99` says that it leads nowhere. ([[#look]]'s `Forget` overwrites that at the first washing. It has no ways, so nothing comes of it.)

## hop
at: 726-737
sym: // Stones in water
kind: runtime
concepts: ways check-again
hash: 11c6c1ffd983
up: 51c1236b

A stone's top is joined to places within 3.3 along and 1.6 in height, if they're brinks, bird places or other stones. `typeof(p) != Ground` leaves out plain ground, but not its subclasses.

It's a second way across the lake, without a moon: four stones did it in a test. Each costs 9, so four of them are dearer than the moon's 22.

A stone `On` the ground is left out, so its top has no ways at all. `Set` makes that edge, called from [[src/world.rs#plant]]. Bamboo doesn't rest on such a stone either ([[#land]]).

## cranes
at: 739-753
sym: // ---- Birds come to what suits them
kind: runtime invariant
concepts: seven-birds negative
hash: 2653bab2edc3

One crane comes to each full-grown bamboo that drinks, and 2.5 seconds later its mate comes to the *river* it drinks from. The mate `Likes` the river so that the two can be told apart, and so that bamboo by the lake gets only one: a lake isn't `Of` a river.

**Invariant:** `negative { :Bird -:Likes-> r; }` means any bird at all. If another rule gave a river a bird, no mate would come. [[activity:make-heron]] is about that.

**Pitfall:** `Mate` makes the bird itself and doesn't ask again ([[concept:check-again]]). Two stands that drink from one river and are full-grown at the same time get their cranes in the same tick, since the chance is one toss for all ([[concept:one-coin]]). Then `[Mate]` matches both at once, and two mates come to one river. Run on 16 scrolls each: planted together there were two mates every time, 2 seconds apart on 7 scrolls, 6 seconds apart on 4, and 10 seconds or more apart never.

## other-birds
at: 754-785
sym: rule Magpie
kind: runtime invariant
concepts: seven-birds check-again negative
ask: activity:count-birds
hash: 6acab5851a85

| Bird | Comes to | At most |
|---|---|---|
| Magpie | a pine on a painted mountain | one a pine, two a mountain |
| Swallow | a held bridge of bamboo | one a bridge |
| Goose | the moon | two |

"At most two" is written as a `negative` with two birds in it: it fails once two *different* ones can be found ([[winter:concept:isomorphic]]). To allow three, put a third in ([[activity:modify-geese]]).

The old pines get no magpies. They aren't `Of` a mountain.

`Fly` starts the flight, 9 to 15 behind and at a height of 7.5, for 28 ticks. `Count` runs last ([[#tick]]).

## gather
at: 787-809
sym: rule Gather
kind: runtime invariant
concepts: seven-birds ways
hash: 7e910a1a5d93
up: a2c2e6d4

When you stand at the edge of the gulf and seven birds have come, seven places are laid in an arc over it, once. They're places without ways as yet.

`{ ::laid = 0; } ;> LaySpan(a, b)*` is a loop: `LaySpan` applies until `::laid` is 7.

**The number seven is written in four places here**: `::birds >= 7`, `::laid < 7`, `s.n == 6` in [[#link-spans]], and 7.2, which spreads them. Rust has it in [[src/game.rs#advice]] again. For another number, change all of them.

You have to *stand* on `Last`. Seven birds do nothing while you are elsewhere.

## alight
at: 810-821
sym: rule Alight
kind: runtime
concepts: match-order negative
hash: b59000785435

Every fourth tick one bird leaves what it liked and flies to the lowest place that is still free. The `negative` inside a `negative` says "there is no lower place that nobody holds".

There are no brackets round it in [[#tick]]. With `[Alight]` every free bird would match the same place.

Which bird goes is whichever the engine finds first ([[winter:concept:match-order]]). It keeps its `Likes` edge, so nobody comes to take its place where it was.

## link-spans
at: 822-839
sym: rule LinkSpan
kind: runtime invariant
concepts: ways
hash: 7539a2845b9f
up: f2fb14ab

The bridge can be walked on from bird to bird as they arrive. A bird has arrived once `::tick > since + lasts`, 3.5 seconds after it set out. The same two numbers move it on the screen ([[src/draw.rs#flight]]), so what you see and what you can walk on agree.

`FirstSpan` and `LastSpan` tie the ends to `Last` and `Far`. They look for numbers 0 and 6 ([[#gather]]).

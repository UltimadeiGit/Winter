Notes on world.rs: the graph that is the scroll, and the plain copy of it that is drawn and walked on.

## file
at: file
kind: overview subgoals
concepts: host-graph picture-copy
hash: a501cc27c41a
up: 984146ca

The bridge between the rules and the game. It holds the graph, the engine that applies rules to it, and `now`, a copy in plain Rust of all that can be seen or stood on.

In the order a scroll meets it:
1. **Load the rules** and look up every class and attribute by name, once: [[#laws]].
2. **Build the world**: ground, lake, old mountains and pines: [[#new]], from the data in [[#land]].
3. **Plant** strokes, always by rules: [[#plant]].
4. **Tick**, and read everything out again: [[#read]].
5. **Look ahead** on a copy, in the background: [[#look-ahead]].
6. **Answer questions** about the copy: where is ground here ([[#floor]]), which stroke is near ([[#stroke-near]]).

The graph changes only through rules. `now` is written only by reading the graph, with one exception in [[src/game.rs#tick]].

## constants
at: 17-25
sym: /// How far the journey goes
kind: invariant pitfall
hash: 03d1822a78a2
up: a2c2e6d4

Places on the scroll that several parts must agree on, all in the same units: one unit is about one culm.

**Two of them are compared with `==` in [[#new]]**: a stretch of land that ends exactly at `GULF` gets a `Last`, and the lake looks for brinks exactly at `LAKE.0` and `LAKE.1`. So 90.0, 64.0 and 77.0 have to be in [[#land]] too, or the game panics at start ("it is there"), or the edge of the gulf is a plain brink where no birds ever gather. 64 is also written as a plain number in [[src/game.rs#advice]], and 90 as 89, just short of it.

`HOME` is where the seal may be set. `LAKE.2` is the height of the water.

## land
at: 27-61
sym: /// Stretches of ground
kind: purpose rationale
concepts: ways
hash: e56d8d2bce6c
up: 835482d0

The level design: six stretches of ground and the gaps between them. Each gap is made for one kind of stroke.

| From | To | Gap | Meant for |
|---|---|---|---|
| 14 | 19.5 | 5.5 wide | bamboo |
| 31 | 31.7 | a wall 4.2 high | a mountain |
| 42 | 52 | 10 wide, 2.7 down | bamboo that has drunk |
| 64 | 77 | the lake | the moon, or stones |
| 90 | 114 | the gulf | seven birds |

The two flags say whether a stretch begins and ends at a drop. The second one has none at 31, below the ledge, so bamboo there doesn't lean. That is part of the puzzle: without a brink near its own height it stays upright ([[rules/downstroke.grg#lean]]).

## read-list
at: 94-104
sym: /// A class of the graph
kind: purpose
hash: 0304ca2f40a5

For one class of the graph: which Rust `Class` it is and in which slots its values are. `n`, `flag` and `more` mean something different for each class, and the table in [[#laws]] says what.

## thing
at: 106-143
sym: /// One thing on the scroll
kind: purpose usage
concepts: picture-copy blend
hash: da15f3fd816f
up: ab1627e4

`Thing` is something to draw, `Place` something to stand on. A culm is both, so it's in both lists.

- `at` and `was`: where it is now and where it was a tick ago. The world ticks 10 times a second and the picture is drawn 60 times or more, so drawing blends between them ([[src/game.rs#view]]).
- `root` is the stroke everything goes back to ([[concept:grown-of]]); `None` if it is one itself, or came by itself.
- `after` is what it hangs on: the culm below, the ridge before, or what it sits on.
- `more` has up to four numbers, by position. **`more[0]` is the bow of a `Bamboo`, the angle of a `Culm` and the size of a `Moon`.** Look in [[#laws]] before using one.

## laws
at: 170-246
sym: impl Laws
kind: invariant usage pitfall
concepts: picture-copy attribute
hash: 3fec02349a74
up: 0cb5aeac

Loads the rules and turns names into numbers. The rules are read when the game *starts*, from the source folder, so changing them needs no new build, and a built game can't find them if the folder has moved.

**The table is the second half of the model.** For each class: its name in the rules, its `Class`, then the attributes that become `n`, `flag` and `more`. To make a new kind of thing visible:
1. declare it in [[rules/downstroke.gm]];
2. add it to `Class` and to this table (and raise the 29);
3. say in [[src/draw.rs#layers]] and [[src/draw.rs#group]] where and how it's drawn.

If you forget step 2 there's no error, it just can't be seen. A *wrong* name does panic at once ("the class has it").

`Last` and `Far` are both read as `Brink`: for walking and drawing they are only edges. `follows` is the order in which edges are tried for `after`. `On` is the last of them, so a piece of river that has water before it follows the water and not the ground.

## read
at: 248-353
sym: /// Reads a graph
kind: runtime subgoals pitfall
concepts: picture-copy grown-of inheritance
hash: eee7e8ce5d32

Copies the graph into a `Picture`, all of it, every tick. For each class in the table and each node of it:
1. follow `Of` edges up to the first stroke: that's `root`;
2. if only one stroke is wanted, skip the rest (for [[#look-ahead]]);
3. read place and values by slot, and find the old place by id for `was`;
4. find what it follows;
5. if it has `ahead`, write down its ways as well.

`nodes_of` also gives nodes of subclasses. **The check `graph.node_class(id) != read.id` keeps a `Brink` from being read twice**, once as `Ground` and once as itself.

Two classes get a value that isn't an attribute: for `Water`, `more[0]` says whether it lies on ground, and for `Bird` `flag` says whether it holds up the bridge.

A whole game ends with about 700 things, and nothing here tries to be clever about what changed. For how one could, see [[winter:concept:changes-since]].

## plant
at: 369-440
sym: /// Writes the start symbol
kind: runtime invariant
concepts: stroke-as-seed rule-parameters
hash: 8ae5671f6ad4
up: 3229c7cc

The only place where shapes from the brush become nodes. It takes the engine and the graph as arguments and isn't a method, so that [[#look-ahead]] can use the very same code on a copy.

The values in each `on` list must be in the order of the rule's parameters and of its types: `want` is an `i32` for `var want:int`, all else is `f64`. See [[rules/downstroke.grg#plant]].

`apply` above it panics if a rule *fails to run*, which means that Rust and rules don't fit. A rule that merely doesn't match gives `None`.

## new
at: 442-540
sym: pub fn new(seed: u64)
kind: runtime subgoals
concepts: ways furthest-ahead random
hash: 4349d0abaf53

Builds the scroll as it is before you touch it:
1. ground, about one node for each unit, with its height from [[#along]] plus a small wave;
2. ten pieces of lake, with `Flow` between them and `Shore` to both banks;
3. `Way` edges along each stretch;
4. `Begin` and `Stand`;
5. six faint ranges from [[#ranges]], point by point through the same `Dot` and `Join` as your own strokes;
6. two old pines;
7. **80 ticks**, so that the pines are grown when you arrive.

Step 7 is why the first `read` is told it is 8.0 seconds. `born` is in ticks and time is in seconds, so if one changes the other must too, or everything would seem not yet born, or be drawn at once.

The seed decides all chance in the rules. In steps 1 to 3 Rust makes nodes itself, without rules: at that point there is nothing for a rule to find.

## tick
at: 542-554
sym: pub fn apply(&mut self
kind: runtime
concepts: fixed-step picture-copy
hash: 5a4581fe761c
up: 984146ca

`tick` applies the rule `Tick`, then reads everything. [[src/game.rs#tick]] calls it ten times a second.

**`apply` alone doesn't refresh `now`.** Between a call to it and the next read, the copy is out of date. `plant` and `wash` therefore read again themselves, while `Stand` doesn't need to (nothing in the copy shows it), and `Sip` is handled by hand in the game.

## look-ahead
at: 569-581
sym: /// Grows a stroke on a copy
kind: purpose runtime
concepts: foresight background-job snapshot
hash: f8d8406b1b3d
up: 092e1a93

Plants the stroke on a copy of the whole world, on another thread, and lets it grow for so many ticks. Then it reads out only what came of that stroke.

- The cost is 0, since the copy's ink is of no interest.
- `seconds` is 2 more than the ticks passed, so that what was born last is drawn fully and not just beginning ([[src/draw.rs#shown]]).
- A new `Engine` is needed as an engine can't be shared between threads. It is made from the same compiled `Program`.

**It shows what *might* become of it, not what will.** Two things part them:
- The world goes on using random numbers while you paint, so by the time you let go the copy's are old.
- **Even planted at once, it can differ.** The copy has the same random numbers, but its `Engine` is new and makes its own plans for searching. With other plans, matches are found in another order, and the numbers fall to other culms ([[winter:concept:match-order]]).

Run on 12 scrolls, planted at once: 6 times the tip ended exactly as foretold, twice within 0.005, and 4 times on the next piece of ground, about 1 away. That the engine is the cause was tried too: two worlds with the same seed stay the same, and part in those same cases if one is given a new engine. Nothing in the game depends on it but the faint picture.

## wash
at: 583-588
sym: /// Takes a stroke back
kind: usage
hash: 9ce3d1523275
up: 6dfcc184

`false` means the rule refused because you stand on it ([[rules/downstroke.grg#wash]]).

## floor
at: 598-612
sym: /// The solid ground
kind: runtime pitfall
concepts: ways
hash: babde78478ea
up: 65e621cc

The ground at some x, found as a pair of places joined by a way with x between them. If there are several heights (ground under a mountain), the one nearest to the point wins.

It gives a node *and* a height. The node is the nearer of the two and is what bamboo gets its `Roots` in. That's why bamboo painted at 13.4 is rooted in the ground at 13 and not in the brink at 14.

**Pitfall:** only ground, brinks and ridges count as solid. You can't plant on a bridge, a stone or a lotus. And a ridge counts only once it has ways, 1.5 seconds after planting ([[rules/downstroke.grg#foot]]).

## stroke-near
at: 622-650
sym: /// The nearest stroke
kind: runtime
concepts: grown-of
hash: 576598d0fe14

What the washing brush would take. It looks at every *part* and answers with the stroke at its root, so touching a leaf washes away the whole bamboo.

`made` allows only the five kinds you can paint, and only those with no root of their own. The old pines and ranges are safe, and a spring or a pine on your mountain counts as the mountain. Left out as targets: birds, dew, mist, clouds and the echoes in the background, which reach far beyond what one means to point at.

## ranges
at: 653-699
sym: /// Faint ranges
kind: purpose
hash: 6f6a86a9df77
up: 5f7c506e

Six ranges in the distance, a few points each. The rules roughen them ([[rules/downstroke.grg#echo]]), so every seed has slightly different mountains. They begin and end low and overlap the gaps, so there's something to see over each.

## along
at: 701-707
sym: fn along(points
kind: runtime
hash: 60ba41958608

The height at x between given points, eased with `3t² - 2t³` so that the ground has no corners. It is flat at every given point: ground rises and falls only between them.

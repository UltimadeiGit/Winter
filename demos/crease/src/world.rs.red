Notes on crease's world: the page as a graph, a plain copy to walk on, and the search for a way.

## file
at: file
kind: overview subgoals
concepts: scraps-and-places host-graph thinking-ahead
hash: c64e6d80db5c

Where Rust and the graph meet. Everything else in the game asks a [[#world-struct|World]] and never touches the graph. In reading order:
1. **Numbers for places**: which quarter of which square a point is in ([[#scrap-at]], [[#middle]]).
2. **Building** the graph from a page ([[#new]]).
3. **Applying** rules ([[#apply]]) and **copying** the result out ([[#read]]).
4. **Folding**: what would happen ([[#outcome]]), doing it ([[#fold]], [[#unfold]]), and taking it back if you would drown ([[#keep-dry]]).
5. **Walking**: what is on top, what is next to it ([[#top-next]], [[#reach]], [[#route]], [[#step]]).
6. **Solving**: a search through folds nobody has made ([[#solve]], [[#moves]]).

There are three kinds of position, and mixing them up is the easiest mistake to make here: see [[concept:three-positions]].

## constants
at: 13-18
sym: const RULES
kind: invariant
hash: 8e8cc71771ef
up: 9bee4b31

`DESK` and `BEFORE`: a desk of 24 × 24 squares, with the page in the middle 8. The room round it is for flaps that land outside the page. There has to be enough, as a scrap with nowhere to go would stay behind without a word ([[rules/crease.grg#swing]]) while Rust believed that it had moved. Only page 4 ever has paper outside the page's own square, by up to 4 squares, so 8 on each side is plenty (checked by going through all situations one can reach).

`WAYS` sets the numbering that everything shares: **0 up, 1 right, 2 down, 3 left**. A quarter, a rim ([[src/pages.rs#half-struct]]) and the corners of a triangle ([[src/sheet.rs#corners]]) all count this way. `(q + 2) % 4` is therefore always the opposite side.

## line
at: 22-51
sym: /// A line that the page
kind: runtime
hash: d972ad94e30f
up: 293827bc

A crease in Rust. `beyond` gives the distance from it, positive on the side that `normal` points to. The same numbers are put on the `Crease` node ([[rules/crease.gm#crease]]).

`mirror` is the reflection in the line: p goes to p - 2 (n · p - far) n. As a matrix that is I - 2 n nᵀ, and a shift of 2 far n. Example: for x + y = 6 it takes (x, y) to (6 - y, 6 - x).

Twice the same mirror is no change at all. Both [[#carry]] and [[rules/crease.grg#return]] build on that.

## lies
at: 53-63
sym: /// Where a scrap is
kind: invariant
concepts: three-positions
hash: 975977e8a63f

One scrap's situation. All but `to` is copied from the graph by [[#read]]. **`to` isn't in the graph.** It is the whole movement since the page was flat, as a matrix, and is kept up to date by [[#carry]].

So a scrap's position is held twice: `place` (from the rules) and `to` (from Rust). Applying `to` to the scrap's middle must land in `place`. The rules' answer is exact but coarse, enough to say what touches what. The matrix can place any *point* of the paper, which is what drawing and walking need. If they ever disagreed, you would see paper in one place and walk on it in another. In all 93 situations that one can reach on the four pages, they agree for every scrap (checked in a test).

Why not work `to` out from `place` and `up`? A place says where the triangle went, and its triangle has a mirror symmetry of its own that `up` settles, so it could be done. Multiplying is simpler (inferred).

## outcome-enum
at: 65-74
sym: /// What folding along a crease
kind: usage
hash: 7dc9410d2812

The answer of [[#outcome]]. `Folds` carries the side that would *move*, 1 or -1, which is always the one you aren't on.

It doesn't cover everything. A fold can be possible and still be refused, because it would leave you in the water ([[#keep-dry]]).

## move-enum
at: 76-81
sym: pub enum Move
kind: usage
hash: 7eafbe04cf8e
up: 980435b0

One step of a solution, with the scrap to stand on while doing it: `Fold(crease, scrap)` and `Unfold(scrap)`. Standing is part of the move, because it decides which side folds and whether you ride. The hint draws its ring there ([[src/game.rs#draw-page]]).

## world-struct
at: 91-114
sym: pub struct World
kind: invariant rationale
concepts: snapshot three-positions
hash: 6c8e87ea7d71

What it holds, by how it is shared:
- `graph` is the truth. Cloning it is cheap ([[winter:concept:snapshot]]).
- Everything in an `Arc` is the same for all copies: ids, creases, types.
- From `lies` on: plain copies of what the graph says, and the two things only Rust knows (`Lies::to` and `folds`).

A clone took 2 µs in a loop, and up to 50 µs when a thousand of them were kept. That is what makes "try it and see" the normal way of answering a question here ([[concept:try-and-keep]]).

**Ids in the shared lists must stay valid.** Scraps, places and creases are never deleted by any rule. Half pictures are, which is why [[#is-left]] asks before using one.

**`folds` and the graph's own stack must stay in step.** They change in just two functions, [[#fold]] and [[#unfold]], which also put both back together if the move is refused.

The engine is shared between clones behind a `Mutex`, so clones on *one* thread take turns. For another thread use [[#split]].

## program
at: 116-123
sym: fn program() ->
kind: runtime pitfall
concepts: rule
hash: aa6e503e2f3c

Reads and checks the rules once for the whole run, however many worlds are made. In a release build the first world took 7 ms in a test, and later ones 4 ms.

`RULES` is a path into the source folder, fixed when compiling, and the file is **read when the game starts**. So a change to a rule needs no compiling, only a restart. It also means that the finished program doesn't run on a computer without this folder.

## scrap-at
at: 125-148
sym: /// The scrap at a point of the page
kind: usage pitfall
concepts: three-positions
hash: 6a9c23e1f0cd

From a point to a number. `quarter` finds the square, then compares how far the point is from its middle each way: the larger one decides which triangle.

There are two functions because there are two numberings. A **scrap** is `(y * 8 + x) * 4 + q`, counted on the page. A **place** is `(y * 24 + x) * 4 + q`, counted on the desk, with the page's corner at square (8, 8). Both are `usize`, so the compiler won't notice if you pass one for the other.

`scrap_at` clamps and always answers. `place_at` gives `None` off the desk.

## middle
at: 150-164
sym: /// The middle of a quarter
kind: invariant
hash: 9486c578869a

The middle of a triangle is a third of a square from the middle of the square. Every question of side is asked about this point. It is never on a crease, so [[#outcome]] can take the sign without thinking about 0.

## new
at: 167-311
sym: pub fn new
kind: subgoals runtime
concepts: host-graph scraps-and-places
hash: 48083d8fee03

Makes the graph of a page:
1. Closures to look up classes, slots and enum values by name. A misspelt name is a panic here.
2. One `Page`, one `You`, and all [[#beside|places with their neighbours]].
3. For each crease, a node and an [[#across|`Across` edge]] from every place to its mirror image.
4. [[#scraps|The scraps]], each lying where it belongs, in layer 0.
5. [[#halves|The half pictures]].
6. You, on the first scrap of the start square.
7. `Settle`, for what touches what on a flat page, and a first [[#read]].

Step 7 is why no part of this function says where one can walk. The rules work it out for a flat page just as they do for a folded one.

The graph is about 2,600 nodes and 10,500 to 14,500 edges, most of them the desk's.

## beside
at: 188-197
sym: for i in 0..count
kind: runtime
hash: fababa819d41
up: e4c8a13b

Each quarter has three neighbours: the two next to it in its own square, `(q + 1) % 4` and `(q + 3) % 4`, and the one across its outer side, which is the *opposite* quarter of the next square.

Every place adds its own three edges, so each pair is joined twice, once from each end. [[rules/crease.grg#join]] turns that into `Touch` edges both ways.

## across
at: 198-225
sym: let crease = node
kind: runtime
concepts: fold-as-rewrite
hash: 20a5767036a6
up: 4ada69b3

All the geometry of folding, done once: mirror the middle of each place and see which place that is. After this, folding is following edges.

`along` on the edge says which crease it is for. It is a node kept as an attribute, and [[rules/crease.grg#swing]] compares it with the crease it was given.

## scraps
at: 226-245
sym: let scraps: Vec
kind: runtime
concepts: scraps-and-places
hash: a65df5bb4e3d

Scrap number i is at index i, with `None` for a hole, so the numbers never shift. Ground letters become enum values by name. Anything that isn't `~` or `S` is land, a typing mistake included.

`At` gets no level here. 0 is what a new `int` attribute starts with.

## halves
at: 246-269
sym: let half = node
kind: runtime
concepts: halves-and-wholes
hash: 786064581aa8

Joins each half to the four scraps of its square and marks one of them as the rim. `q == h.rim` works because rims and quarters are numbered alike ([[#constants]]).

It panics for a half in a hole. That is the one mistake in a page that is caught at once.

## split
at: 313-319
sym: /// A snapshot that another
kind: usage
concepts: background-job snapshot
hash: 3b7e37a9ae0e
up: f191dc8b

A copy with an engine of its own, for another thread. With a plain `clone()` the two would share one engine, and the game would wait for the hint's search at each rule it applied. Used in [[src/game.rs#hint]].

The new engine starts without plans or anything learnt. The program is the same one, already checked.

## apply
at: 321-325
sym: fn apply
kind: usage
concepts: rule rule-parameters
hash: a72655643e26

The only place where rules are applied. It says whether the rule matched. `Fold` and `Settle` always do, as they only ask for things that are always there.

An error in a rule ends the game (`expect`). That is a deliberate choice for a game whose rules never change while it runs (inferred): they are right, or the tests fail.

It does **not** call [[#read]]. Whoever applies a rule that moves something must do so. [[#step]] and [[#at-seal]] move no paper, so they don't.

## read
at: 327-385
sym: /// Copies what is needed
kind: runtime subgoals invariant
concepts: host-graph three-positions
hash: de8eef488f24
up: 5fcf9c73

After every fold, copies the graph's answer into plain vectors and sets:
1. for each scrap, its place, level, side and whether it shows;
2. all `Way` edges, as pairs of scrap numbers;
3. whether the page is turned;
4. which pictures are whole.

Everything is replaced, apart from `Lies::to`, which it carefully carries over: the graph doesn't know it.

A place is found again *by its coordinates*: read `x` and `y`, ask `place_at`. A map from node to number, like the one for scraps, would do as well.

`[halves[0], halves[1]]` trusts that each `Whole` has two halves. That is up to [[rules/crease.grg#meet]], and this is the line that panics if that rule is changed carelessly ([[activity:predict-meet]]).

## level-slot
at: 353-356
sym: let level = match graph.edge_value(at, 0)
kind: pitfall
concepts: attribute
hash: bfba5d73d79f
up: ec2e9135

Slot 0 of an `At` edge, by number. All other attributes here are looked up by name ([[winter:crates/winter-graph/src/model.rs#slot]]). It is right as long as `level` is the first attribute of `At` in [[rules/crease.gm#at-edge]]. If it isn't an `int`, the level silently becomes 0 and the pile looks flat.

## is-left
at: 401-404
sym: /// Whether half of a picture
kind: runtime
concepts: halves-and-wholes
hash: 715bb706b7d5
up: 409a6dad

A half is used up when its node is gone. The ids in `halves` are kept, so this asks the graph whether the node behind one still exists. The page is then printed again without it ([[src/game.rs#reprint]]).

## sees
at: 406-414
sym: /// Whether one would see
kind: usage
concepts: turned-over
hash: c84e28bd4b03
up: 52002a30

The question to ask of a scrap, if you want to know what can be seen: is it on top, and is this the side that faces you? It is [[rules/crease.grg#seen]] in Rust. For the ground you look at, take `sees(s, true)` as the `front` of [[src/pages.rs#ground]].

If the scrap is covered, both sides give false. Don't read "not the front" as "the back".

## moving
at: 416-423
sym: fn moving
kind: invariant
concepts: fold-as-rewrite
hash: 919b0d46d2be
up: 332c8515

The scraps that a fold would move, by the same test as the `if` in [[rules/crease.grg#swing]]. **The law is written twice**, here and there. The game's picture of the flap has it a third time ([[src/game.rs#flap]]). Rust needs the list before the rule runs, to ask whether folding is allowed, and after it, to move the matrices.

## outcome
at: 425-442
sym: pub fn outcome
kind: runtime invariant
concepts: fold-as-rewrite
ask: activity:predict-on-you
hash: 9d849726f550
up: a5e2a2a6

What folding a crease would do, without doing it. The far side moves: `-signum` of the side you are on. Then one question decides: is anything about to land on *your* place? It would, if your own mirror image lies on paper.

So "stand further from the crease" means "further from it than the paper on the other side reaches". A crease through the middle of a flat page can never be folded, since every spot has paper opposite. That is page 2's second crease.

This goes by place, a whole triangle, and not by the exact point where you stand. [[src/game.rs#aim]] adds a rule about the point.

## fold
at: 444-457
sym: /// Folds the far side
kind: runtime subgoals
concepts: try-and-keep fold-as-rewrite
hash: bd8d1df8631c
up: cc51dc3d

1. Ask [[#outcome]], and give up if it isn't `Folds`.
2. Note which scraps will move, *before* they do.
3. Keep a copy.
4. Apply the rule, move the matrices ([[#carry]]), push the fold, [[#read]].
5. [[#keep-dry|Go back]] if you would now be in the water.

The arguments must be in the rule's order, and side must be an `f64`: the engine doesn't convert, and doesn't check numbers given from Rust ([[winter:crates/winter-graph/src/engine.rs#accepts]]).

One fold took about 1.5 ms in a test, most of it settling and reading.

## keep-dry
at: 459-473
sym: /// Goes back to a snapshot
kind: runtime invariant
concepts: try-and-keep halves-and-wholes
hash: 61c49e0b6a61
up: 6e5f5422

Folding away the other half of a bridge you stand on would leave you in the water. Instead of predicting that, the fold is made and then looked at. If it's bad, `*self = before` undoes everything in one assignment: graph, matrices and stack of folds.

It is needed because paper that isn't under you can still matter to you. Nothing lands on you and your scrap doesn't move, yet the ground changes.

**It repeats [[rules/crease.grg#dry]] in Rust**, from the page's maps. The two must agree about what is dry.

## rides
at: 475-478
sym: /// Whether you are on
kind: runtime
concepts: turned-over
hash: 6f20b68e5d4f

Are you on what the *last* fold moved? Not "on a flap": after two folds, standing on the first flap doesn't count, if the second one didn't move it.

## unfold
at: 480-489
sym: pub fn unfold
kind: runtime
concepts: undo-by-record turned-over
hash: b7afb2cea0b4
up: e8f868fb

Mirrors [[#fold]]. The copy is made before `pop`, so that going back also restores the fold on the stack.

`carry` with the same crease takes the matrices back, as mirroring twice is no change. It moves the flap whether or not you ride, just like the rule. The turning over is only the flag `turned` here, and a matrix in [[src/game.rs#frame-turn]].

## carry
at: 491-498
sym: fn carry
kind: invariant
concepts: three-positions
hash: 818366e8e45c

Puts the mirror *in front of* what was there: `mirror * to`. The scrap has been taken somewhere by earlier folds, and the crease is a line on the desk, so its mirror comes last. The other way round would mirror the paper before the earlier folds, which is only the same for the first one.

## top-next
at: 500-517
sym: /// The scrap on top at a point
kind: runtime
concepts: three-positions
hash: acb40e88c680

`top`: from a point of the desk to the scrap one would stand on there. `next`: the scraps one can walk to from one.

Both go through all 256 scraps. That is fine for a few calls each tick. For `next`, which the search calls for every scrap it reaches, a distance is compared first, which is cheaper than a look into the set of ways. `0.5` is a squared distance, so 0.71 of a square. Neighbours are at most 0.47 apart.

## reach
at: 519-534
sym: /// Every scrap one can walk to
kind: usage runtime
hash: d63a7851d5d3
up: 4a119410

A breadth-first search over the ways. The result says for each scrap which one comes before it, so following it back from a goal gives the shortest route, as [[src/play.rs#walk]] does. Your own scrap points at itself.

`keys()` alone is the piece of land you are on. The solver uses it like that ([[#key]]).

## route
at: 536-556
sym: /// Whether a short step
kind: rationale runtime
hash: a155523353a2
up: 4cbcf0f7

A step of the walk is about 0.02 squares, but near a corner where triangles meet it can go from one to another that doesn't touch it. This finds a way of up to three scraps, so that corners don't catch you.

Three doesn't cover every case: round the middle point of a square, four triangles meet, and two steps are always enough. Round a corner of the grid, eight meet, and the opposite one is four steps away. Then the walk is refused for that tick, and one of the slides in [[src/game.rs#walk]] usually works (read from the code, not seen happening).

## step
at: 558-568
sym: /// Steps onto a scrap
kind: runtime invariant
hash: 31450c770ced
up: af716be1

Moves you in the graph, and `on` with you. It is the one change that needs no [[#read]]: nothing else in the copy depends on where you stand.

**`on` and the `Stands` edge must agree.** Both are set here and in [[#put]]. [[src/game.rs#open]] sets `on` alone, from the point where you start, and gets away with it because that point is in the same triangle.

## take
at: 570-580
sym: /// Takes a key, and lets
kind: runtime pitfall
concepts: halves-and-wholes
hash: 49dca2b19696

The `|` is on purpose, and isn't a slip for `||`: both rules must be tried, even if the first one matched. With `||`, a moth that is made while you stand on a key would have to wait.

It's asked on every tick you walk while something is whole, so it leaves early if nothing is.

## at-seal
at: 582-584
sym: pub fn at_seal
kind: runtime
hash: b1026ca9c3bb
up: 849082e4

A `test` in the rules, applied like a rule. It is asked every tick that you walk. See [[rules/crease.grg#sealed]].

It takes `&mut self` although it changes nothing you can see, because applying needs a mutable graph: the engine keeps its place in the search there ([[winter:concept:match-order]]).

## put
at: 590-599
sym: /// For the solver, which
kind: pitfall
concepts: thinking-ahead
hash: db86c9cba873

Sets you down on a scrap *without asking the rules*. The solver knows that you could have walked there. It moves the `Stands` edge from Rust, the only change to the graph outside the rules once a page is made.

Don't use it in play. It would let you stand in water.

## key
at: 601-607
sym: /// What tells apart situations
kind: rationale invariant
concepts: thinking-ahead
hash: fb353a678c9e

Two situations with the same key are treated as one, and only the first is looked into. So the key must hold everything that can matter later, and nothing that can't, or the search never ends or misses a way.
- **Folds**, each as its crease and the first scrap it moved. That one number tells the two sides apart.
- **Turned** or not, and whether you have the key.
- **Land**: the lowest scrap number you can reach. Every spot of one piece of land gives the same number, so walking about makes no new situations.

The moth isn't in it. The solver doesn't care about moths.

This `key` has nothing to do with the key to the cage, [[#take]]'s and `has_key`'s.

## gather
at: 609-624
sym: /// Picks up what can be had
kind: runtime
concepts: thinking-ahead halves-and-wholes
hash: 219b533fd432
up: f58712c3

If a whole key can be walked to, take it at once. Having it is never worse than not having it, so the search needn't try both.

It goes there with [[#put]], and comes back. The player has to walk, which is why the script writer looks for keys first ([[src/play.rs#page]]).

`take` also frees a moth if one is whole. That doesn't matter on a copy.

## done
at: 626-634
sym: fn done
kind: invariant
concepts: thinking-ahead
hash: 64e03d2d3cc4
up: 849082e4

The solver's idea of the goal: no half of a key left, and a seal that you can reach and that faces you. It is [[rules/crease.grg#sealed]] again, asked of all the land instead of one scrap. If you change when a seal opens, change this too, or hints will lead to nothing.

## moves
at: 636-680
sym: /// Every situation that one move
kind: runtime subgoals rationale
concepts: thinking-ahead try-and-keep
hash: 4c3721691079

For each crease, and then for unfolding, all situations one move can lead to:
1. Try it from every scrap you can stand on.
2. Skip scraps from which nothing new can come (`lands`).
3. Do it on a clone, with the real rules.
4. Pick up what can be had, and keep the result if its [[#key]] is new.

**Why from every scrap?** The same fold leaves the same paper, but you may end up on different pieces of land, and where you stand decides which side moves or whether you ride.

**What `lands` saves.** After a move, all land reachable from where you ended up is noted. A later scrap in that land would give the same situation, so it needn't be tried. That way most of the up to 256 scraps are passed over.

It holds scraps by number: you keep standing on the same scrap through a fold, wherever that goes.

## solve
at: 682-708
sym: /// The shortest way
kind: runtime usage
concepts: thinking-ahead snapshot
ask: activity:modify-hint
hash: 23a399130501
up: f191dc8b

Breadth first over [[#moves]], so the first solution found is one with the fewest moves. `queue` is never shortened: each entry has the number of the one it came from, and the solution is read back along those.

In a test it took 3 ms for page 1 and 0.1 to 0.3 s for page 4, starting from the beginning. A debug build is slower. That is too long for one frame, so the game does it on another thread ([[src/game.rs#hint]]).

`None` means that no way exists. A test makes sure this never happens on the four pages, whatever has been folded.

The solver uses the real rules, not a model of them. If you change a law, hints and tests follow by themselves, except for what [[#done]] and [[#keep-dry]] repeat.

## tests
at: 711-764
sym: #[cfg(test)]
kind: usage
concepts: thinking-ahead
hash: 1f35c317b187

Three tests that guard the puzzles more than the code:
- each page takes exactly as many moves as intended, so a change of rules that opens a short cut is noticed;
- from **every** situation of every page there is still a way to the crane, and somewhere on each page the moth can be freed. This goes through all 5 + 13 + 12 + 63 situations;
- folding and unfolding puts back every scrap and every way. This one is weaker than its name: it only folds from the *start* of each page, and passes over creases that can't be folded from there. So it tries one crease on pages 1 and 3, two on page 4, and none at all on page 2. (Tried in a copy for every crease in every situation of all pages, 77 folds: all was put back each time.)

`cargo test --release -p crease` runs them in seconds. The second one is the slowest.

Notes on world.rs: the graph that holds the world and its laws, and the engine that makes it obey them.

## file
at: file
kind: overview subgoals
concepts: laws-in-the-graph law-as-rule host-graph
hash: 72b3ea9acd6c

`World` is the only file that touches the graph. In the order it does things:
1. **Compile** the player's rules and the laws' rules into one program: [[#compile]].
2. **Build** the picture from [[#map]], with blocks and their laws, and let it settle: [[#new]].
3. **Step**: every law is obeyed once, wherever it reaches: [[#step]].
4. **Read back** the class of every plot into `cells`: [[#read]].
5. **Read and change laws**: [[#law]], [[#enact]], [[#turn-swap]].
6. **Copy** itself, for proofs and undoing: [[#split]].
7. **Answer questions** about places: [[#questions]], [[#cell]].

A class of plot changes in the graph and is copied out, never the other way. Walking, drawing and the captions read `cells` only.

## constants
at: 10-14
sym: const MODEL
kind: runtime pitfall
concepts: reach
hash: cd598983e1c1
up: bb928cc1

`include_str!` puts both rule files into the program when it is *built*, so editing them needs a build and not only a restart.

`SWEEP` is the stride of [[concept:reach]]: 2.6 a step. A step happens every 0.175 s ([[src/game.rs#constants]]), so a law spreads at about 15 a second, more than twice the 6.2 that you walk at. You can't outrun one.

`ROW` is √3, the distance between rows of hexagons whose middles are 2 apart.

## map
at: 18-65
sym: /// The picture, seen from above
kind: purpose invariant
concepts: kept-twice protected-ground
hash: aa6235963bb9
up: 908a40b7

The level, as text. The digits are the five blocks and `@` is you, all on `Nothing`, since a letter that [[#new]] doesn't know is empty ground. North is up, and you begin near the bottom.

What holds it together:
- the wood (rows 30 to 40) meets the river (26 to 29, and part of 30) and never the open ground, so growing trees have nowhere to go;
- the river keeps the wood from the fire (17 to 21), which would eat it;
- the wall (8 to 10, and pieces in 11) crosses the picture from side to side;
- the frame is one plot thick at the sides and two at the top and bottom.

**Pitfall:** the row numbers are written again as numbers in [[src/game.rs#story]], and in [[whole.script]] as distances walked. Insert a line in this map and both are wrong without any error, although the test that plays the script will probably notice.

## laws
at: 65-77
sym: pub const BLOCKS
kind: purpose rationale
hash: b7a39ce07b9a

The five laws at the start, in the order of the digits on the map. Between them they keep the world as it is:

| Block | Law | What it does at the start |
|---|---|---|
| 0, wood | tree, nothing → tree, tree | keeps the wood full |
| 1, river | water, nothing → the same | nothing at all; no rule is written for it |
| 2, fire | fire, tree → fire, fire | waits for a tree |
| 3, wall | you, you → stone, nothing | waits for a likeness of you |
| 4, edge | frame, frame → the same | nothing at all |

The puzzle needs pictures that these laws *have*, as none can be made ([[concept:pictures-kept]]). A law that seems useless is a store of pictures. Block 1 brings a second NOTHING, and block 4's FRAMEs are what lets a law speak of the edge.

Note that blocks are numbered from 0 in the code and from 1 on the map.

## world-struct
at: 79-100
sym: #[derive(Clone, Copy, Debug)]
kind: invariant
concepts: host-graph
hash: d5d8813a8798
up: c385aac9

`cells[i]` is always the same plot, because no rule makes or deletes plots ([[src/law.rs#rule]]). `places` and `by_plot` find a cell by its row and column or by its node. Both are fixed after [[#new]] and are shared by all copies through `Arc`.

`fired` counts, for each block, every time its law was obeyed since the world was made. [[src/game.rs#step]] compares it before and after. `now` is the number of the latest step ([[concept:one-change-a-step]]).

`program` and `engine` go together. When the laws change both are replaced ([[#enact]]), while the graph lives on.

## compile
at: 102-107
sym: fn compile
kind: purpose runtime
concepts: law-as-rule
ask: activity:trace-write
hash: 7b093cb9a122
up: 93e8f534

A program is made from text in memory: the fixed rules, then what [[src/law.rs#write]] gives for each law. `syntax::parse` takes (name, text) pairs. The first line of the rules says `#using "bylaw.gm"`, and that name is found among the pairs rather than on the disk.

Everything is checked as if it had been in a file: parsed, typed and planned ([[winter:crates/winter-graph/src/check.rs#program-new]]). There is no shortcut for laws. The median in a release build was about 1 ms, with other builds running beside it.

**An old graph works with a new program.** Classes get their numbers from the model, and the model's text is the same every time. That is what lets [[#enact]] change the laws under a living world.

## new
at: 109-194
sym: impl World {
kind: subgoals runtime
concepts: attribute either-direction laws-in-the-graph kept-twice
hash: 69faca403104
up: fff48dec

1. **Compile** the starting laws ([[#laws]]) and look classes up by name.
2. **Add you, the blocks, then a plot for each letter** of the [[#map]], setting `x` and `z` through slots found by name.
3. **Stand** you and the blocks on their plots with `At` edges.
4. **Join neighbours**: each plot to the next in its row and to two in the row below, so every pair is joined once. The places come out of a `HashMap`, whose order differs from run to run, so they are sorted first. The order of edges decides which match is found first ([[winter:concept:match-order]]), and scripts need the same laws to do the same thing every time.
5. **Hang four pictures on each block.** The two `0`s here are slot numbers: `of` is the only attribute of `Picture`, and `place` of `Shows`. If you give either class another attribute, look the slots up by name instead ([[winter:crates/winter-graph/src/model.rs#slot]]).
6. **Let it settle for 80 steps**, "the laws have held for a long time". 80 × 2.6 = 208, just enough for every reach to pass 200. So at the start no law is still spreading. The counts are then set back to 0.

All of it took 25 ms in a release build, on a busy computer. [[src/game.rs#tick]] does it again whenever you start over.

## split
at: 196-211
sym: /// A copy, to try things in
kind: purpose rationale
concepts: snapshot proof
ask: activity:predict-proof
hash: 713c6d4dcd3d
up: 6d67ba92

One function serves for both proofs and undoing. The graph is a snapshot, which shares its pages until one side writes ([[winter:crates/winter-graph/src/graph.rs#snapshot]]). As the laws are in the graph, they come along. `cells` is the one part that is really copied, all 731.

The program is shared too, so a copy needs no compiling. Only the engine is new: an engine remembers where its searches stopped, and two worlds must not share that ([[winter:crates/winter-graph/src/engine.rs#engine-struct]]).

## step
at: 213-229
sym: /// Lets every law be obeyed once
kind: runtime subgoals
concepts: one-change-a-step reach recorded-causes match-order
ask: activity:explain-ends
hash: 619b25d02742
up: c29f15a1

1. `now` goes up by one. That makes every plot free to change again.
2. All standing laws reach 2.6 further ([[rules/bylaw.grg#sweep]]).
3. The laws are obeyed **one after another, block 0 first**. Each runs until it fits nowhere.
4. The classes are read back.

Step 3 gives the laws a pecking order. A plot changed by block 0's law is out of play for the others until the next step. Where two laws want the same plot, the block with the lower number has it.

The engine records only between the two `record` calls, so `Sweep` isn't in the history. What is counted are the `Law…` rules that ran *inside* `Obey…`, each a change somewhere. That tells the game which block should jump, with no code in any rule for it ([[winter:crates/winter-graph/src/engine.rs#history]]).

A step takes about 0.3 ms at the median with two lively laws ([[#flood-test]]).

## read
at: 231-242
sym: fn apply
kind: runtime pitfall
hash: a5bc78ed78e5
up: e9ff90fb

`read` runs once a step and not after every rule, unlike redraw's. That is enough because the player's rules never change what a plot is. A new rule that does must be followed by `read`, or the game will draw and collide with the old ground.

`apply` panics on an *error* (an unknown rule, wrong arguments) and gives `false` when nothing matched, which is an ordinary answer. [[src/game.rs#put]] counts on it.

## law
at: 249-273
sym: /// The pictures on a block
kind: usage pitfall
concepts: laws-in-the-graph kept-twice
hash: 329cffd43338
up: d1536bd7

Reads a law out of the graph: follow the four `Shows` edges, put each picture at the index its `place` says, turn its number into a `Kind`. No other copy of the laws exists in Rust. The captions, the drawn blocks and the compiler all ask here.

**Pitfall:** `found` starts out filled with your own node, just to have something in it. If a place were ever missing you'd get no clear error, only a wrong node. The rules keep all four places filled ([[rules/bylaw.gm#picture]]).

## enact
at: 275-279
sym: /// Reads the laws off the blocks
kind: purpose runtime
concepts: law-as-rule laws-in-the-graph
hash: e85a0554ebd6
up: 1db86f81

**The moment when data becomes law.** Changing pictures alters nothing by itself. This reads all five laws, writes them out, compiles them, and puts a new engine in place of the old.

`expect("every law can be written")` is a strong promise about text that a player composes. [[#flood-test]] backs it by trying all 2,401.

It runs on every change to a *draft*, while you're still thinking ([[src/game.rs#edit]]). Cutting the law compiles nothing: the finished draft becomes the world.

## turn-swap
at: 281-292
sym: pub fn turn
kind: usage invariant
hash: e674928c2582
up: 1db86f81

Each applies a rule and then [[#enact]]s. If you add another way to change pictures, it must do the same, or the block will say one thing and the world do another.

`swap` takes (block, place) pairs and looks up the two pictures first. With twice the same picture the rule wouldn't match and nothing would happen; [[src/game.rs#edit]] doesn't ask for that.

## cell
at: 332-341
sym: pub fn cell
kind: runtime
hash: e13ad41f8a3f
up: 94f5c587

Which plot is under a point. It guesses the row, tries that and the rows on either side, three columns in each, and takes the nearest middle. If the nearest *place* isn't on the map the answer is `None`, and for [[src/game.rs#walk]] that means you are out of the picture.

## questions
at: 317-352
sym: /// Where a block stands
kind: usage pitfall
hash: 9b6b85c36266
up: f615977f

What the game asks the graph: where a block stands (`None` while it's carried), which one you carry, whether you are out, which row a point is in, where you stand.

**Pitfall:** `start` promises "where you stand, or stood last", but once you have left there is no `At` edge and it gives (0, 0), the north-west corner. It's only called on new worlds, so nothing goes wrong today. Your real position is [[src/game.rs#bylaw-struct|feet]].

## chance
at: 367-370
sym: /// A number from 0 to 1
kind: usage
hash: b475857d2089
up: ed3f229f

Not random: a hash of a place, the same on every run and in every frame. [[src/draw.rs#plots]] uses it so that each tree keeps its shape and lean without anything being stored. The shader has a `chance` of its own, which is a different function ([[src/print.wgsl#noise]]).

## flood-test
at: 417-455
sym: fn no_law_can_flood_or_hang
kind: usage invariant
concepts: one-change-a-step
hash: 9135b5494919
up: 47b88bd6

The proof by trying everything that players can't break the engine. For each of the 7⁴ laws it puts that law on block 4 and a restless one (water, nothing → nothing, water, which never comes to an end) on block 3, then compiles and takes 12 steps. It asserts that no law is obeyed more often in a step than there are plots, and that the number of nodes and edges is the same afterwards.

It took 8 to 27 s here, depending on what else was running. Run it with `cargo test --release -p bylaw -- --nocapture flood`, and it prints how long steps and compiling took. If you change [[src/law.rs#rule]], this is the test to run.

The 7 is written out three times, so after adding a kind it still tests only the first seven ([[activity:make-thing]]).

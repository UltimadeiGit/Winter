Ideas particular to Keepsake. General ideas about Winter and GrGen are in the engine's concepts: [[winter:red/concepts.red#host-graph]].

## shelf
kind: concept
needs: concept:host-graph concept:subgraph
up: 6f9e22b5

**All worlds are kept in one more graph, the shelf.** It has a `Glass` node for each world, holding that world as an attribute, and one `Here` node, which refers to the world you're in ([[rules/keepsake.gm#shelf]]).

```text
shelf:   Glass n=0 ──inside──▶ world A ◀──place── Here
         Glass n=1 ──inside──▶ world B

world A: You, a rock, trees, a globe with glass=0, a globe with glass=1
world B: a twin, a rock, trees, a globe with glass=0
```

So there are two sorts of rules. Some run on the shelf and move things between worlds ([[rules/keepsake.grg#put-in]]), others run inside one world ([[rules/keepsake.grg#lift]]). In Rust the whole of it is the struct `World`, and one world is a `Place` ([[src/world.rs#world-struct]]).

The shelf isn't part of the story. It's where the program keeps worlds, so that none of them has to be "inside" another in memory.

## glass-number
kind: concept
needs: concept:shelf
up: 85a0de57

**A globe doesn't hold a world. It holds a number, and the glass with that number holds the world.** It's one step of indirection, like a file name instead of a file.

Three things come of it:
- two globes can show the same world, by having the same number;
- a world can have itself in it, because a number inside world A can lead back to A ([[concept:self-held-world]]);
- copying a world copies the *numbers* in it, so the globes in the copy show what they showed before ([[rules/keepsake.grg#print]]).

A graph attribute in the globe itself would do the first two as well, as it's a reference too. The number is also something that Rust can index with and that you can read in a printout. What the reason was isn't written down.

Beware: rules that carry a thing from world to world don't carry the number, and so refuse globes ([[rules/keepsake.grg#held-and-picked]]). Think about it in [[activity:explain-glass]].

## self-held-world
kind: concept
needs: concept:glass-number
ask: activity:predict-one-rock
up: ebec753b

**The first world contains a globe that shows the first world.** There are not two worlds that are kept the same, nor a row of ever smaller ones. There's one graph, seen in many places.

So whatever you do in the globe has *already* been done to you. Take the rock out of the globe and the rock beside you is gone, since it was that rock. Put a pencil in and one comes down from your sky. Pick up the person who stands there and you've picked up yourself ([[rules/keepsake.grg#lift-yourself]]).

It's made by one line that refers to a graph twice ([[src/world.rs#new]]), and needs no upkeep at all: no copying, no syncing, no case for it in any rule. Only the first world is like this. A print never has itself in it ([[src/world.rs#lift-yourself]]).

See it in [[demo:a-rock-out-of-the-globe]].

## power-of-nine
kind: concept
up: 17729209

**A size is a whole number of steps, each nine times the last.** Level 0 is usual, -1 a ninth, 1 nine times ([[rules/keepsake.gm#body]]). Out of a globe takes one off, and into one adds one.

| | -1 | 0 | 1 |
|---|---|---|---|
| pencil | a splinter, 8 cm | 70 cm | a bridge, 6.3 m |
| rock | a pebble | in the way | a mountain |
| you or a twin | a doll | you | a giant |

(In units, called metres here.)

A whole number can be compared with `==`, which rules do ([[rules/keepsake.grg#tread]]), and going in and coming out gives back *exactly* the same size. Multiplying a `double` by 9 and dividing again wouldn't promise that. The nine is in Rust alone ([[src/world.rs#grown]]).

Going *in* yourself changes no level. You shrink, but so does all that you measure with.

## across-worlds
kind: concept
needs: concept:shelf concept:sequence concept:exec
up: 88d64861

**A rule can match in only one graph. To move something between two, read it into variables in one, and make it anew from them in the other.**

```text
in h.place  { (k, l, r, yaw) = Held && Drop } => ok      read and delete here
if { ok; in g.inside { Make(k, l + 1, r, …) } }          make there
```

`in g { … }` in a sequence runs the rules in the braces on the graph `g`. In them you can't read attributes of nodes outside, but you can use variables. That's why there are so many small rules that only return or only take values ([[rules/keepsake.grg#held-and-picked]], [[rules/keepsake.grg#make-and-hand]]).

What it costs:
- the node isn't the same afterwards, so anyone who kept its ID has a stale one ([[src/game.rs#settle]]);
- what you forget to pass along is lost;
- the outer rule succeeds even if the inside did nothing ([[activity:predict-empty-hands]]).

If both graphs happen to be one, it works all the same.

## picked-mark
kind: concept
needs: concept:across-worlds
up: 3de9ccb3

**To tell a rule on another graph *which* node you mean, mark the node.** `TakeOut` runs on the shelf. A node in a world isn't on the shelf, so it can't be its parameter. Instead Rust sets `picked` on the node, `TakeOut` goes into the world and takes whatever is marked, and Rust clears the mark ([[src/world.rs#take-out]]).

It's a message left in the graph for a moment. The rule for it: never more than one mark at a time, and always tidied up, or the next hand takes the wrong thing.

[[rules/keepsake.grg#lift-yourself]] uses the same mark, and so "what I picked" and "who picks" can meet in one node.

## print-parts-ways
kind: concept
needs: concept:self-held-world
up: bb6f588d

**A copy is the same world only at the moment it's made.** `copy(g)` gives a new graph, and from then on nothing connects the two ([[rules/keepsake.grg#print]]). It's cheap, as the engine shares pages until one side is written to ([[winter:concept:snapshot]]).

Globes in the copy are ordinary things, and keep their numbers. So the print contains the original, and the original contains the print, and you can walk round in a circle by always going *in*. To leave a print you don't go out, you go further in.

There must be one `You`. The copied one is retyped to a thing, a twin ([[rules/keepsake.grg#double]]), and that's what the press is for in the game: you need two pairs of feet. See [[demo:the-press]].

## shown-and-true
kind: concept
needs: concept:fixed-step
up: 773aa1bd

**The graph says where a thing is. A pose says where it's shown, and follows.** Rules change things in one step: a pencil is over your head, and then it lies across the canal. A [[src/draw.rs#pose|Pose]] in Rust remembers where you last *saw* it, and [[src/game.rs#settle]] lets it fall there.

- Rules stay simple. None of them knows about speed or falling.
- Nothing has to wait for an animation. You could walk onto the bridge while it's still in the air.
- When a thing crosses between worlds, its new pose starts where the old one was *on the screen*, put into the other world's coordinates.

The price is that the two disagree for a while. Sheep show it best: the graph has one where it's going ([[rules/keepsake.grg#wander]]), so whatever asks what you bump into must ask for the picture instead ([[src/game.rs#seen]]).

In Unity terms: the rules set `transform` at once on an invisible object, and the visible model chases it.

## drawn-again
kind: concept
needs: concept:self-held-world
up: 3a9473c0

**What's in a globe isn't a picture of a world, it's the world, drawn once more with a smaller matrix.** [[src/draw.rs#world]] calls [[src/draw.rs#globe]] for each globe, which calls `world` again with `m` times `into_globe`. The world around you is drawn the same way with the inverse, nine times as large.

The great effects of the game are not programmed anywhere:
- your giant hand in the sky is just your arm, in the drawing of your world that's around you ([[src/game.rs#hand]]);
- what happens in one drawing happens in all of them in the same frame, as they're made from the same data.

The other way would be to render each globe to a texture, which costs memory and sharpness, or to cut holes with a [[winter:concept:window]], of which there can be three. Drawing again costs 3,000 to 6,000 instances instead. It's kept down by a depth of three and by leaving out what's under a pixel ([[src/shapes.rs#is-seen]]).

## four-inks
kind: concept
needs: concept:finish-shader
up: 37821cd7

**Every colour is an amount of pink, teal, yellow and blue, from 0 to 3 each**, as on a risograph, a printer with one drum for each ink ([[src/shapes.rs#inks]]).

A recipe takes this way: `[0, 2, 3, 0]` in Rust → packed to the number 56 in the instance's `surface` ([[src/shapes.rs#add]]) → through the engine's map of IDs → unpacked in the finish ([[src/riso.wgsl#recipe]]) → four grids of dots, multiplied onto paper ([[src/riso.wgsl#finish]]).

Light isn't a brighter or darker colour. It's more or less *blue*. And a print of a world needs no new colours, only the drums in another order ([[src/shapes.rs#printed]]).

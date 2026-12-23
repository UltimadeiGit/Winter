Notes on the model: what a window is made of.

## file
at: file
kind: overview
concepts: window-graph winter:graph-model
hash: 4e9fe33f7fd7
up: a2e98809

This file names everything a window can hold. Read it with one picture in mind: a **spot** is a corner, a **side** joins two spots, a **chip** is a piece of glass with sides all round, and a **pane** is one or more chips with one colour.

- the shape: [[#spot]], [[#sides]], [[#chip]];
- what the glass is: [[#panes]] and the [[#parts]] of the picture they belong to;
- what moves in it: [[#you]], [[#sparks]], [[#tip]].

**The class of a node is its state.** A side is `Hot`, then `Lead`, then `Drip`, then `Weld`, and stays the same node all the while ([[concept:lead-life]]). Panes do the same ([[concept:pane-life]]). So "every hot side" is a class to search for and not a condition on all sides.

The rules are in [[rules/leadlight.grg#file]], and [[src/world.rs#new]] builds the first graph.

## colour-comment
at: 4-5
sym: // Colours are what light
kind: purpose
concepts: colour-bits
hash: 29736ac36ffb
up: 7f243fc8

The three primaries are red, **yellow** and blue, as in paint, so mixing is adding bits: 1 + 2 = 3 is orange. 7, all three, is never the colour of anything. See [[concept:colour-bits]].

The same numbers are written out in Rust as constants ([[src/picture.rs#constants]]), as indices into the names ([[src/game.rs#constants]]) and into the table of real colours ([[src/glaze.rs#hues]]).

## spot
at: 7
sym: node class Spot
kind: purpose invariant
concepts: window-graph
hash: 0dc3794e7406
up: 0d3b9be8

A corner, shared by every side that ends there. Because it is shared, a crack that puts a new spot in the middle of a side changes both chips along that side at once, and no gap can open between them ([[rules/leadlight.grg#cut-side]]).

No rule deletes a spot, and none moves one. Cutting only adds: 1,273 at the start, 2,873 at the end of the recorded game.

## sides
at: 9-17
sym: // Between two chips
kind: purpose invariant
concepts: lead-life winter:inheritance
hash: 2ac55c9a71a0
up: 15ebcef9

A side has two `End` edges to its spots and one or two `Rim` edges to its chips. One `Rim` means it's on the outer edge of the window, which is how [[src/glaze.rs#make]] knows to draw a thick frame there.

A side is a **node**, not an edge between chips, because it has to touch four things: two spots and two chips. An edge has only two ends.

`Hot` and `Bar` extend `Lead`, so a rule that asks for `Lead` takes all three. That matters in [[rules/leadlight.grg#loosen]], where lead still hot from a crack melts like the rest. `Drip` and `Weld` are not `Lead`: glass is already joined there.

`heat`, `opens` and `left` are a countdown, a tier and a countdown. The countdowns are in rule ticks of 1/30 second ([[rules/leadlight.grg#tick]]).

## chip
at: 19-23
sym: node class Chip
kind: purpose invariant pitfall
concepts: window-graph
hash: 3ef253d61b66
up: 1d7b279f

One convex piece. Everything assumes **convex**: the glass is drawn as triangles from the middle ([[src/glaze.rs#make]]), and a straight crack can only cut a convex shape in two.

`sx`, `sy` and `n` are a sum of corners and how many there are, so the middle is `(sx / n, sy / n)`. [[rules/leadlight.grg#middle]] counts every corner twice, once for each side that ends at it. `World::new` doubles its sums to agree ([[src/world.rs#new]]).

`size` is the true area only at the start. Each cut halves it for both pieces, wherever the crack went ([[rules/leadlight.grg#cut-chip]]). It is used to refuse to cut small glass and to make lead finer, and is good enough for that.

**Pitfall:** the edge to the pane is called `In` here and `names.within` in Rust, while `Within` is a different edge, from a shape to its tier ([[src/world.rs#names]]).

## panes
at: 25-32
sym: abstract node class Pane
kind: purpose
concepts: pane-life winter:retype
hash: 1d5702a98b88
up: 7956dadb

What a pane is just now. `hue` is its colour in bits. `tint` only picks one of five shades of it, and counting it up is the cheap way to make a pane look different ([[rules/leadlight.grg#stroll]]). `jewel` marks the one bright chip in a dark shape that shows what it waits for ([[src/picture.rs#picture]]).

`Gap extends Loose`, so a hole is still yours to melt into and crack. `was` keeps the colour for when new glass is put in ([[rules/leadlight.grg#drop]]).

At the start each chip is a pane of its own: 334 `Shut`, 179 `Loose`, 253 `Dark`.

## parts
at: 34-46
sym: // What a pane belongs to
kind: purpose invariant
concepts: tiers night
hash: 794190da0484
up: f4be1d2e

Every pane has exactly one `Of` edge, to a `Shape` if it is in a figure or to a `Tier` if it is background. Cutting a pane copies the edge ([[rules/leadlight.grg#crack]]), so the pieces of the whale stay the whale.

- `number` ties a `Shape` node to its place in Rust's list of shapes ([[src/world.rs#shape]]). **0 is the heart**, which [[rules/leadlight.grg#fade]] relies on.
- `wants` is what it waits for, and 8 is any colour but clear. `hue` is what it got.
- `ate` counts the panes its night has taken, at most 14 ([[rules/leadlight.grg#seep]]).
- `gx`, `gy` say which way light cuts it when it is lit: along that direction, or away from the middle if both are 0 ([[rules/leadlight.grg#adorn]]).
- `By` goes from a murky pane to the shape whose night is in it. The pane keeps its `Of` as well.
- `Beside` is in both directions, two edges for each pair, so the rule that needs it can look along one arrow only ([[rules/leadlight.grg#bring]]).

## you
at: 48-49
sym: node class You
kind: purpose rationale
concepts: colour-bits
hash: b943fa5a188a
up: 70a5cdd1

You are in the graph as a colour and an edge to the chip you are in. Your exact position is not: it's in Rust ([[src/game.rs#struct]]), as it changes 120 times a second and no rule needs it. Rules ask only "are you in this pane?", for instance so as not to fill a gap you are flying in ([[rules/leadlight.grg#drop]]).

You have a `hue` of your own because the glass you are in may have none, or be finished. Then you keep the colour you came with ([[rules/leadlight.grg#enter]]).

## sparks
at: 51-55
sym: // Light that has just
kind: purpose
concepts: spark-wave
hash: 42cbb940e695
up: 3fcf48e2

A `Spark` sits on a pane for 3 ticks after light has reached it, and is where light goes on from ([[concept:spark-wave]]). A `Glint` stays for good, and wanders from one finished pane to the next ([[rules/leadlight.grg#stroll]]). Both use the edge class `On`, so [[src/glaze.rs#color]] has to ask what is at the other end.

## tip
at: 57-59
sym: // The end of a crack
kind: purpose runtime
concepts: crack-line
hash: f4e2024b7bee
up: 9443d542

One end of a crack that is still running: where it is, which way it goes, and how many panes it may still enter (`left`). `Tops` holds it to the spot it has reached, and that spot is how it finds the next pane ([[rules/leadlight.grg#run]]). `far` is only for working out how far it got in this pane ([[rules/leadlight.grg#land]]).

Tips are gone within about 9 ticks. Rust never looks at them.

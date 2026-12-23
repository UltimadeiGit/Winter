Notes on crease's graph model: what the paper is made of.

## file
at: file
kind: overview
concepts: graph-model scraps-and-places
hash: f83355936d70
up: 31a10da0

Everything the rules know about paper, in one short file. There are two layers of nodes, and the whole game is in how one lies on the other:
1. **The desk**: 2,304 [[#place|places]] that never change, joined by `Beside`, and by `Across` for each [[#crease]].
2. **The paper**: up to 256 [[#scrap|scraps]], each lying `At` one place. Folding moves these edges and nothing else ([[rules/crease.grg#swing]]).
3. **What follows from that**: `Shows`, `Touch` and `Way` ([[#follows]]), all thrown away and worked out again after each fold.
4. **Memory**: [[#folds]], so that they can be undone.
5. **Things on the paper**: [[#half|half pictures]], and [[#you|you]].

Nothing here says how large a page is or where its water lies. That is data in [[src/pages.rs#pages]], put into the graph by [[src/world.rs#new]]. The laws are in [[rules/crease.grg]].

## place
at: 3-7
sym: node class Place
kind: rationale invariant
concepts: scraps-and-places edge-class
hash: ddcb8c2e716a
up: c8d0fcc8

Why a *quarter* of a square? Cut a square along both diagonals and you get four triangles. A crease that runs along the grid, or along a diagonal of its squares, goes between such triangles and never through one. So folding is always "this whole triangle goes there", and a rule can do it by moving an edge.

**That limits what a crease can be.** A line at any other angle, or one through the middle of a square, would cut triangles in two, and the model has no way to say so. Nothing checks this when you write a page ([[src/pages.rs#page-struct]]).

`x` and `y` are the middle of the triangle, not of its square. That matters too: the middle never lies *on* a crease, so "which side is it on?" always has an answer ([[rules/crease.grg#swing]]).

`Across` holds, ready made, where each place's mirror image is for each crease. The rules do no geometry beyond asking for a side. There are 1,920 of them on page 1 and 6,160 on page 4 (counted), and a place whose mirror image is off the desk has none.

## crease
at: 9-10
sym: // The line where
kind: usage
concepts: attribute
hash: 898474ac434f
up: c9b70783

A line, as "how far along this direction": `nx, ny` is a direction of length 1 at right angles to the line, `d` how far the line is from the origin. For any point, `nx * x + ny * y - d` is its distance from the crease, positive on one side and negative on the other. The [[rules/crease.grg#fold|rules]] take that sign, 1 or -1, as "side".

[[src/world.rs#line]] is the same line in Rust. The lengths are made 1 there, so `[1.0, 1.0, 6.0]` in a page becomes `0.707, 0.707, 4.243` here.

## ground
at: 12
sym: enum Ground
kind: invariant
hash: 8b0730919d5f
up: 36ca370b

What one *side* of a scrap is. The names are looked up as strings when the graph is built ([[src/world.rs#scraps]]), from the letters `.`, `~` and `S` in [[src/pages.rs#page-struct]].

A hole isn't a kind of ground. It is the absence of a scrap, on both sides at once, and then the place under it shows whatever lies below, or nothing.

## scrap
at: 14-19
sym: node class Scrap
kind: purpose pitfall
concepts: scraps-and-places turned-over
hash: 632abb697c6b
up: b118bc6e

A triangle of paper. It has two sides with ground of their own, and they never change. What changes is `up`, and only by folding.

**`up` does not mean "you can see its front".** It means that the front faces the ceiling *as the graph counts*, and the graph's ceiling becomes the floor once the page is [[#page|turned]]. Every rule that wants to know what is seen compares the two: `s.up != h.turned` ([[rules/crease.grg#seen]]).

`bridged` is not a property of the paper but of the moment: a whole bridge lies here. It is cleared and set again on every fold ([[rules/crease.grg#span]]).

## at-edge
at: 20
sym: edge class At
kind: invariant
concepts: layers
hash: a2164c67541c
up: c53ae03c

Where a scrap lies, and in which layer. Each scrap has exactly one, always. [[src/world.rs#read]] panics if it doesn't.

`level` is the first and only attribute, and Rust reads it as slot 0 without asking for its name ([[src/world.rs#level-slot]]). **If you add an attribute to `At`, put it after `level`.**

## follows
at: 21-23
sym: edge class Shows
kind: purpose
concepts: settled-anew
hash: 8583aee560f7
up: a10a6271

Three edges that say nothing new. They are conclusions from where the scraps lie:
- `Shows`: this scrap is the top one here;
- `Touch`: two top scraps are side by side;
- `Way`: and you could walk from the one to the other.

They exist so that each later rule can be a short pattern on the one before it. `Way` is all that walking needs, in the rules ([[rules/crease.grg#step]]) and in Rust ([[src/world.rs#reach]]).

## folds
at: 25-29
sym: // Folds are remembered
kind: purpose
concepts: undo-by-record
hash: c2ceb78167b1
up: 7357ee97

A stack made of nodes. `Page -Last-> Fold` is the top, and each `Fold` points `After` to the one before it. A `Moved` edge goes to every scrap that fold moved, and keeps the `level` it had.

The level is all that has to be kept. Place and side can be worked out by mirroring again, but how the layers lay before can't always be ([[rules/crease.grg#return]]).

Rust keeps a second stack of its own, `World::folds`. The two must have the same folds in the same order ([[src/world.rs#world-struct]]).

## page
at: 31-33
sym: node class Page
kind: purpose
concepts: turned-over
hash: 1938b2bffc8d

There is one `Page`. `turned` says from which side everything is looked at, and is the only thing that changes when the whole world turns over: no scrap moves ([[activity:predict-ride]]).

It is also an anchor: rules that need "the page" write `h:Page;` and find it, rather than being given it.

## half
at: 35-42
sym: // Half of a picture
kind: purpose invariant
concepts: halves-and-wholes
hash: e61a1713a73b
up: 1d64f487

A half picture is `On` all four scraps of its square, and its `Rim` is one of those four: the triangle along the side where the other half belongs. Two halves meet when their *rims* touch ([[rules/crease.grg#meet]]). `front` says on which side of the paper it is printed.

A `Whole` is made and deleted by rules and never by Rust. It is `Of` exactly two halves, and [[src/world.rs#read]] indexes both without checking.

`BRIDGE, KEY, MOTH` are matched by name with `Picture` in [[src/pages.rs#picture]].

## you
at: 44-45
sym: node class You
kind: runtime pitfall
hash: e3c95844cdb7
up: 8eadd4b7

You stand on a *scrap*, not on a place. That one choice gives the rule of the game that is hardest to see coming: when paper moves with you on it, you go with it, and no rule has to say so.

Where on the scrap you are is not in the graph. It is a point in Rust ([[src/game.rs#walk]]).

**`key` and `moth` are only ever set by the rules, never read by them.** The seal doesn't look at your key ([[rules/crease.grg#sealed]]). Rust reads both, to draw the cage and to know that something has happened.

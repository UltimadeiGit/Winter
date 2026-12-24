Notes on the graph model: the shelf, and what is in a world.

## file
at: file
kind: overview
concepts: shelf glass-number graph-model
hash: 12df61681fa9
up: 4f5c480f

One model file describes **two kinds of graph**, and the comments that divide it say which class belongs where:
- **the shelf**, the outermost graph, holds only `Glass` nodes and one `Here` ([[#shelf]]);
- **a world** holds a `Sheet`, plates, gates, an exit, things and perhaps you ([[#sheet]], [[#body]], [[#thing]], [[#plates-gates-exit]]).

Nothing stops a rule from making a `Glass` in a world. GrGen has one model for all graphs of a program, so the division is a convention that the rules keep ([[rules/keepsake.grg]]).

Notice what is **not** here. Hedges, the canal, the press, the table and the lever have no nodes. They never change, so they are constants in Rust ([[src/world.rs#places-in-the-world]]), and no rule can see them.

## shelf
at: 6-9
sym: On the shelf
kind: purpose rationale invariant
concepts: glass-number shelf subgraph
ask: activity:explain-glass
hash: d716081de32d
up: 43c2f013

`Glass.inside` is a whole graph held in an attribute ([[winter:concept:subgraph]]). Copying the value copies the *reference*. That's what the comment on `Here` means: `here.place = g.inside` leaves both naming one and the same world.

`n` is the glass's number, and it is how a globe says which world it shows ([[#thing]]). Rust relies on more than the type says. The numbers must be 0, 1, 2... with none missing, because [[src/world.rs#read]] sorts the glasses by `n` and from then on uses `n` as an index into a `Vec`. It holds because only [[rules/keepsake.grg#print]] makes a glass, it counts up, and no rule deletes one.

There is exactly one `Here`, and it always refers to the world that has `You` in it. [[rules/keepsake.grg#enter]] changes both together.

## kind
at: 13
sym: enum Kind
kind: invariant pitfall
hash: 7ae4308b3857
up: b2f23abd

**The order of these eight words is repeated in Rust and nothing checks all of it.** [[src/world.rs#kind]] has an enum `Kind`, an array `ALL` and a list of names, each in this order. Going into the graph, Rust looks an item up by name. Coming out, it takes the item's number and indexes `ALL` with it ([[src/world.rs#read]]). Insert a kind in the middle here only, and trees quietly turn into rocks.

An enum fits because a thing's kind changes nothing about *which* attributes it has. The one place where a rule needs to know what a thing is, [[rules/keepsake.grg#tread]], compares `kind`. The other way is a class for each kind of thing, which pays once rules want to match on them ([[winter:concept:node-class]]).

## sheet
at: 15
sym: node class Sheet
kind: purpose
concepts: four-inks
hash: 132ad9d4fb2f
up: 01bf8dc2

One per world. `run` says which print run the world is: 0 for the first, 1 for a print of it, 2 for a print of a print. [[rules/keepsake.grg#recolor]] adds the 1, and [[src/shapes.rs#printed]] turns the number into a different loading of the four inks. It has no effect on play.

It's a node only because an attribute has to be *on* something: a graph has none of its own.

## body
at: 17-22
sym: abstract node class Body
kind: purpose invariant
concepts: power-of-nine picked-mark inheritance
hash: be686053ff5c
up: fe03df8b

What you and things have in common, so that a rule can say "someone or something" once: [[rules/keepsake.grg#tread]] matches `b:Body`, and [[rules/keepsake.grg#pick]] marks one.

- `level` is a power of nine, never a size: -1 is a ninth, 0 is usual, 1 is nine times ([[concept:power-of-nine]]). Only those three occur.
- `run` is the ink run of the world the body *came from*, not of the one it's in. A twin you bring home stays teal in your pink world. That's how you tell the two of you apart.
- `picked` is a mark set for a moment, to tell a rule in another graph which one you mean ([[concept:picked-mark]]).

**Invariant:** `x`, `y` and `z` are where a body *is*, which can be far from where it's drawn. A pencil that has just been let go of lies on the ground here while its picture is still up in the sky ([[concept:shown-and-true]]). While something is held they are stale: it's wherever your hand is.

## thing
at: 24-28
sym: node class Thing extends Body
kind: purpose pitfall
concepts: glass-number
hash: 43ef14a75ea6
up: edc5980c

`glass` matters only for globes. The `-1` for all others is a guard of a sort: used as an index by mistake, it makes Rust panic at once instead of showing the wrong world. [[rules/keepsake.grg#make-and-hand]] makes things without a `glass`, so a globe put through it would come out with -1. That's why [[rules/keepsake.grg#held-and-picked]] won't have globes, and the game says so before it comes to that ([[src/game.rs#act]]).

`hx` and `hz` are a sheep's home, around which it wanders ([[rules/keepsake.grg#wander]]). Every thing has them, and [[rules/keepsake.grg#put]] sets them for every thing, because giving sheep a class of their own would cost more than two numbers do (inferred).

## plates-gates-exit
at: 30-35
sym: node class Plate
kind: purpose
concepts: edge-class
hash: e93709281f5e
up: a3e85d9e

The parts of the puzzles that rules need to see. Two edge classes tie things together:
- `Holds` goes from you to what you hold. It ends at a `Body`, not only at a `Thing`, and that is what makes the ending possible: you can hold *yourself* ([[rules/keepsake.grg#lift-yourself]]).
- `Opens` goes from a plate to its gate. A gate opens when all plates with an edge to it are down, so "this gate needs two" is just two edges ([[rules/keepsake.grg#open]]).

A `Plate`'s `level` is the size of the feet it waits for. A `Gate` has no position: Rust knows gates by their order ([[src/world.rs#read]]). Position, reach and level of plates are written into the graph from Rust's constants when the first world is built ([[src/world.rs#new]]), so the graph and the constants agree as long as no rule moves a plate.

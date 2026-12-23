Notes on the model: the kinds of thing bylaw's graph can hold.

## file
at: file
kind: overview
concepts: graph-model laws-in-the-graph
hash: 4573c105e906

The vocabulary of the world, in GrGen's model language ([[winter:concept:graph-model]]). It has three parts:
- **the ground**: [[#plot]] and the seven [[#kinds|classes a plot can have]], joined by `Beside` edges;
- **what stands on it**: [[#body|you and the blocks]];
- **what the blocks say**: [[#picture|pictures]].

The third part is the unusual one. A law of this world is *data in the world*, four `Picture` nodes hung on a `Block`, so the rules in [[rules/bylaw.grg]] can move pieces of laws about as easily as anything else.

At the start there are 757 nodes: 731 plots (43 rows of 17), 5 blocks, 20 pictures and you. The number never changes while you play. Pictures and plots change hands or class, but none is made or deleted.

## plot
at: 3-8
sym: // A piece of the world.
kind: purpose invariant
concepts: node-class inheritance retype one-change-a-step
hash: 2d56bccc2166
up: 20df732b

"Its class is what is there, and laws change the class." In redraw a plot *has* a medium, a number. Here a plot *is* a Tree or a Fire. A law can then name what it looks for simply by class (`a:Tree`), and to change a plot is to retype it: `d:Fire<b>` makes node `b` a `Fire`. The node keeps its identity, its edges and the values of `x`, `z` and `turn` ([[winter:concept:retype]]). [[src/world.rs#world-struct]] relies on that, as it holds on to the node of every plot for the whole game.

`turn` holds the number of the step in which a law last changed this plot. It starts at 0, and steps count from 1. It isn't there to be shown. It is what makes every step end ([[concept:one-change-a-step]]).

`x` and `z` are read by the laws, to work out how far a plot is from the block. Nothing writes them after [[src/world.rs#new]].

## kinds
at: 9-18
sym: node class Nothing extends Plot;
kind: invariant pitfall
concepts: kept-twice likeness
hash: 1fb08cbea2ba
up: bc8a4f3c

Seven classes, in an order that matters outside this file. A [[#picture]]'s `of` is a number, "numbered as the plots are above", and [[src/law.rs#kinds]] keeps the same order as a Rust enum. The class *names* are written out again in [[src/law.rs#names]]. To add a thing you change all of these places ([[activity:make-thing]]).

`Nothing` is a class like any other. Empty ground is a node, so a law can match it, and "tree beside nothing" needs no `negative`.

`Someone` is what a law with you on its right-hand side makes. It isn't you: see [[concept:likeness]].

`Beside` is directed but its direction means nothing. Laws match it both ways ([[winter:concept:either-direction]]).

## body
at: 20-26
sym: // Laws leave the plot
kind: purpose invariant
concepts: inheritance protected-ground reach
hash: 238085c6a189
up: a01e4dd2

`Body` exists so that a law can say "nobody stands here" once, for you and for blocks: `negative { :Body -:At-> a; }` ([[src/law.rs#rule]]).

A `Block` carries its own `x` and `z`, although it stands `At` a plot that has them too. The laws measure from the block without having to match its plot. [[rules/bylaw.grg#put]] copies them across each time a block is set down. While it is carried they are out of date, which does no harm because a law that isn't `At` a plot isn't obeyed.

`At` and `Carries` tell a waking law from a sleeping one. A block has an incoming `Carries` edge or an outgoing `At` edge, never both ([[rules/bylaw.grg#lift]]).

## picture
at: 28-31
sym: // What a law shows
kind: purpose invariant
concepts: laws-in-the-graph pictures-kept attribute
ask: activity:predict-turned
hash: 42583e8e5a28
up: 40b587fd

A law such as *tree beside nothing becomes tree beside tree* is four `Picture`s. What is on a picture (`of`) belongs to the node. Where it stands on the block (`place`) belongs to the **edge**. That split makes the two edits small: turning a law rewrites four `place`s and touches no picture ([[rules/bylaw.grg#turn]]), and a trade hangs two pictures on each other's edges ([[rules/bylaw.grg#swap]]).

Places 0 and 1 are before, 2 and 3 after, and 0 becomes 2 while 1 becomes 3. The same numbers index the Rust type `Law` ([[src/law.rs#law-type]]).

Both numbers are `int`s, so the model doesn't stop a picture of 9 or two pictures in one place. Rust would then panic or misread the law ([[src/world.rs#law]]). The rules never make either.

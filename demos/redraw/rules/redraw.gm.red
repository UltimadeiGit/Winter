Notes on the model: the kinds of thing redraw's world graph can hold.

## file
at: file
kind: overview
concepts: graph-model host-graph
hash: 30574d232294
up: 0566893b

This file declares the world's vocabulary. It has no behaviour. The behaviour is in [[rules/redraw.grg]], and [[src/world.rs#new]] builds the graph from these classes. It's GrGen's model language, which Winter reads itself ([[winter:concept:graph-model]]).

The whole world comes down to three ideas:
- **Ground** ([[#plot]]): hexagonal plots joined to their neighbours by `Beside` edges.
- **Things standing on the ground** ([[#things]]): walls, water, trees and stars, attached to a plot by an `On` edge.
- **You** ([[#you]]): what you carry and which stars you've found, again as edges.

Where you are is *not* in the graph. Your position, speed and camera are plain Rust fields in [[src/game.rs#redraw-struct]]. The graph only holds what the rules need to reason about. That split is a design decision you'll meet again: see [[concept:graph-is-truth]].

## plot
at: 3-11
sym: // A piece of ground
kind: purpose invariant
concepts: node-class attribute edge-class
ask: activity:predict-model
hash: c3a9ca2d4137
up: 4878bb6a

A `Plot` is one hexagon of ground, and every plot stays in the graph for the whole game. The rules only ever change a plot's attributes, never add or delete plots. [[src/world.rs#world-struct]] relies on that: it keeps a Rust list of cells "in the order of the plots, which are never made or destroyed".

- `x`, `z` and `base` are where the plot is and how high. No rule reads them. They're here so that one graph holds the whole world, and so [[demo:stepper]] can draw plots in place.
- `medium` is 1 (ASCII), 2 (pixels) or 3 (pencil). The numbers are deliberate: they match `Medium::Ascii`/`Pixel`/`Pencil` in [[winter:crates/winter-render/src/media.rs#medium]], so the game can hand the number straight to the renderer ([[src/game.rs#medium-fn]]).
- `wet` and `soon` are for the spreading wave of a redraw. `wet` is how far the wave can still travel from this plot *now*. `soon` is what `wet` becomes on the next tick. Why a wave needs two numbers is the central trick of the rules: see [[rules/redraw.grg#dry]] and [[concept:double-buffer]].

`Beside` has no attributes and no direction of its own meaning. [[src/world.rs#beside-edges]] adds each pair of neighbours once, in one arbitrary direction. Rules then match it both ways with `<-:Beside->`.

### deeper
GrGen attributes are typed (`double`, `int`, ...) and every `Plot` has all of them, starting at 0. Winter keeps attributes in slots, and an attribute has the same slot in every class that has it. That's why [[src/world.rs#new]] looks up each slot once by name and then indexes by number.

## things
at: 13-19
sym: // What stands on the ground
kind: purpose rationale
concepts: node-class inheritance
hash: f84767aa46d1
up: e4c42a79

`Thing` is abstract, so no node is ever just a `Thing`. It exists so that rules can say "any thing" once. For example, [[rules/redraw.grg#take]] takes `t:Thing`, which matches a `Wall`, `Water`, `Tree` or `Star` node ([[winter:concept:inheritance]]).

"Its class is the word it is written with" is meant literally. In the ASCII medium a wall is drawn as the letters W-A-L-L ([[src/game.rs#draw]]), and taking the word really moves the `Wall` node's `On` edge. The model is the fiction.

Only stars carry data. `gives` records which medium a star gives its colour back to. [[src/world.rs#found]] reads it by slot number 0 rather than by name, which is a small trap: see the pitfall there.

## you
at: 21-23
sym: node class You
kind: purpose
concepts: edge-class
hash: d5db610f8f7b
up: d2167793

There is exactly one `You` node, made in [[src/world.rs#new]]. Its edges are its state:
- `Carries` points to the one word you hold, if any. [[rules/redraw.grg#take]] refuses to give you a second.
- `Has` points to each star you've collected ([[rules/redraw.grg#collect]]). [[src/world.rs#found]] turns those into "which media have their colour back".

Holding state in edges, not in attributes like `carrying:int`, means rules can *match* on it. "You carry nothing" becomes a pattern that must be absent ([[winter:concept:negative]]).

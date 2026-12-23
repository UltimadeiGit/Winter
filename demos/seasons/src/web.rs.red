Notes on web.rs: the graph view, where you see the nodes and edges themselves.

## file
at: file
kind: overview
concepts: look-not-graph host-graph
hash: 13859eaadbd2

The view behind the G key. Every node is a dot, every edge a line, at the place of what it stands for. Nothing is a drawing *of* a graph laid out for the purpose, and you can still walk about and do things in it.

It's the best tool there is for understanding [[rules/seasons.grg]]. Whatever a rule has just made flashes white, seams turn from blue to orange as they strain, and rifts are red. See it in [[demo:a-year-from-one-spot]] and [[demo:through-a-fold]].

[[#web-new]] makes the dots and lines on a world's thread, [[#draw]] places them in each frame, and [[#news]] remembers what is new.

## place
at: 21-26
sym: /// Where a node is
kind: purpose
concepts: two-clocks
hash: fd49ec2f6944

`floats` is the number of the floating plant a node moves with. The dots of its parts then glide between ticks like its picture does.

## key
at: 28-33
sym: /// An element and its class
kind: rationale
concepts: retype
hash: 18dc6ae31534
up: 2e232939

A seam that breaks is the *same* edge with a new class ([[rules/seasons.grg#crack]]), so its id alone would not count as new. With the class in the key, a crack flashes, and so does a tip that becomes a stem.

## web-new
at: 58-135
sym: pub fn new(world: &World
kind: runtime usage
hash: 2a041daeb516
up: 5d946def

Dots come from `look.places`, lines from the classes in `names.edges()` ([[src/world.rs#names-new]]). A line is only drawn if both ends have a place. You have none, so your `Stands` and `Carries` edges are left out, along with what you carry. The game draws your own edge itself, since you move between ticks ([[src/game.rs#furnish]]).

The colours are explained in the text of `seasons help` ([[src/main.rs#help]]). Change both.

A new class of node gets the dark green of the last `else`, meant for stems.

## draw
at: 142-176
sym: /// Adds what there is to draw.
kind: runtime
hash: f72a16a9e9f1

Called every frame. What is fresh ([[#news]]) is whiter and larger. `fallen` has, for each floating plant, how far it still is below its place.

## line
at: 179-194
sym: /// A straight line
kind: usage
hash: a306c9c6bcf0
up: cd54c8c1

A cylinder stretched from one point to the other, for edges here and for your own in [[src/game.rs#furnish]]. Between two equal points there's no direction, so there it gives `None`. [[#draw]] can pass the answer straight to `into.extend(...)`, because an `Option` counts as a list of at most one.

## news
at: 196-213
sym: /// What rules have made lately
kind: runtime
hash: 02512322f578
up: 231f4b7f

Compares the keys of two webs, tick by tick, and keeps the time of each new one for 1.2 seconds. Nothing in the engine is asked. Winter could tell which rule made something ([[winter:crates/winter-graph/src/engine.rs#history]]), but this only says *that* it's new.

When the view is switched on there's no earlier web to compare with, so nothing flashes at first.

## tests
at: 215-234
sym: #[cfg(test)]
kind: usage invariant
hash: 156a14e50709
up: e5d9eaff

At year 0.62 there is some of nearly everything, and the counts must match: a dot for each node but yours, a line for each edge. It fails if a class of edge is missing from `names.edges()` ([[src/world.rs#names-new]]), or if a node has no place ([[src/look.rs#new]]).

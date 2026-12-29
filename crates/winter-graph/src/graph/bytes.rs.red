Notes on bytes.rs: writing a graph down and reading it back.

## file
at: file
kind: overview rationale usage
concepts: graph-model snapshot random
hash: 6c371f264149
up: 86f87efb

`to_bytes` and `from_bytes`, for a program that makes something large by rules and does not want to make it again each time it starts. What comes back is not a graph with the same content but **the same graph**: rules find the same matches first in it and draw the same luck, so everything done to it goes the way it would have gone. A [[crates/winter-graph/src/graph.rs#snapshot]] is that within one run of a program, and this is it between two.

```rust
let bytes = graph.to_bytes();
let again = Graph::from_bytes(model, &bytes)?;   // the model that the graph had
```

That is why it writes what a list of nodes and edges would leave out: deleted places with their generations, the order of free places ([[crates/winter-graph/src/graph.rs#storage]]), the lists by class with where the next search begins ([[crates/winter-graph/src/graph.rs#class-list]]), and the state of `random`.

It is not a format to exchange or to keep for years. There are no names in it, only numbers of classes and slots, so **it can be read only with the very same model**; anything else is an error and never another graph. Keep the means to make the graph again.

## to-bytes
sym: pub fn to_bytes(&self)
kind: usage pitfall
up: 02b5805d

Not from within a rule that is at work inside an inner graph: that one is taken out meanwhile, and this panics as [[crates/winter-graph/src/graph.rs#within]] says of others.

An engine is not part of it. Its plans for searches ([[crates/winter-graph/src/engine.rs#planned]]) can decide which match is found first, so for the same course begin with a new engine both times.

## model-mark
sym: fn model_mark(
kind: invariant

Covers names, slots and defaults of all classes, and the enums. Defaults count, since elements that still have them are written as "the usual" ([[#values-written]]). What is not covered is which class derives from which: a model in which only that differs is taken for the same.

## values-written
sym: fn write_values(
kind: rationale

One byte says none, the class's defaults, or values of its own. Defaults are recognised by being the very same array and not by comparing, so an element that was changed and changed back is written out in full. Nothing depends on it but the size.

## mark
sym: struct Mark(
kind: rationale

A checksum against files that were cut off or damaged, and no protection against anybody who means harm. It is written out here because the standard library's hashers may change between versions of Rust. `only_whole_graphs_of_the_same_model_are_read` flips a bit in every byte ([[crates/winter-graph/tests/storage.rs]]).

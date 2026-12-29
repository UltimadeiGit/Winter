Notes on testing images.

## file
at: file
kind: overview
concepts: graph-model
hash: 6b2a16ac7fda

Images of graphs ([[crates/winter-graph/src/graph/image.rs]]) read by a program that isn't the one that wrote them, and images that make no sense. That a graph read back by the *same* program goes on just alike is tested among random changes, in [[crates/winter-graph/tests/storage.rs]].

`BEFORE` and `AFTER` are two versions of one model. If `restore` learns to convert something else, give an attribute of `Beast` that change of type.

## spoiled
at: 121-160
sym: /// Whatever is wrong in an image, it is an error
kind: rationale
hash: 70364c6d3e40
up: c47972c6

20,000 images, each with one to three things changed at random. It also takes an image again of whatever was accepted and deletes a node with all that is in it, since a graph with a broken list would only panic then. `failed` has to lie well inside its bounds: if nearly all or nearly none failed, `spoil` would no longer be testing anything ([[crates/winter-graph/src/graph/image.rs#restore]]).

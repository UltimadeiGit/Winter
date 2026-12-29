Notes on graphs as plain data.

## file
at: file
kind: overview rationale
concepts: graph-model match-order
hash: db467e2bc1b1
up: f1d990e1

An [[#image-struct|`Image`]] is a graph as plain data, to be kept in a file and read back: `program.image(&graph)` and [[#restore|`program.restore(&image)`]]. For a copy within the same program a snapshot is the thing ([[crates/winter-graph/src/graph.rs#snapshot]]): it costs nearly nothing, and this looks at every element. For another run of the very same program `to_bytes` is ([[crates/winter-graph/src/graph/bytes.rs#file]]): it is smaller and quicker, but refuses any other model.

Two promises shape it:

- **What is read back goes on exactly as the first would have.** Not only the same elements, but the same ids, the same order of matches, the same places for what is made next, and the same luck. So free places, generations and the order of each list are in it. An `Engine` is not: it remembers sizes to choose its plans by, and whoever wants two graphs to go on alike has to begin both with a new one ([[crates/winter-graph/src/engine.rs#planned]]).
- **Another version of the program can read it.** Classes, attributes and items are there by name. What is gone is left out and [[#losses|reported]], and what is new has its default.

It lies under `graph` as it needs the private fields of `Graph`. The feature `serde` makes images writable, and nothing else in the crate needs serde.

[[crates/winter-graph/tests/image.rs]] tests other versions and nonsense, and `a_graph_read_back_goes_on_like_the_first` in [[crates/winter-graph/tests/storage.rs]] the first promise.

## image-struct
at: 18-38
sym: /// All that a graph is, in plain data. Classes, attributes
kind: invariant rationale
concepts: match-order
hash: 9eb631ad8c29
up: 36406799

Every list here is in the order in which rules meet it: `places` of a group as its class list has them, `around` as each node has its edges, and `free` with the next one to be used at the end ([[crates/winter-graph/src/graph.rs#lists]], [[crates/winter-graph/src/graph.rs#class-list]]). Sorting any of them would lose nothing that a comparison of graphs sees, and send a run another way.

`start` is where a stopped search goes on. A list that was searched to its end can say so in more than one way, so it is written only when it lies inside, and two equal graphs have equal images.

## column
at: 65-77
sym: /// One attribute of all that differ from the class's defaul
kind: rationale
hash: 90a1b652dbaf
up: f07ed81e

By attribute and not by element, and only what differs from the default, as most attributes of most nodes are at it. That is much smaller. What the defaults are is in [[crates/winter-graph/src/graph.rs#defaults]].

It has a consequence between versions: **a value that was at the default is not in the image**, so if the default changes, it changes along. One that was set to something else stays.

## exact
at: 110-141
sym: /// JSON has no infinity, and makes nothing of it without a
kind: pitfall
hash: 7293dd88486d

`serde_json` writes infinity and NaN as `null` and says nothing. Those are written as their bits, in text, and [[#read-values]] never sees the difference. For the others, reading back the very same number takes `float_roundtrip` in `serde_json`, which is for whoever writes the file to switch on ([[docs/graph-engine.md]]).

## losses
at: 139-148
sym: /// What the program that reads an image has no place for, w
kind: usage
hash: 4ebd55ab7744

Not an error: whoever loads decides which of these they can do without. An edge that goes because its node's class is gone is not in here by itself.

## restore
at: 274-287
sym: /// Makes a graph from an image, and says what of it had no
kind: invariant
hash: 952fa6950ac6
up: 9ef773a3

**An image is not to be trusted.** It may come from a file that somebody changed, so every place, count and end is checked before use, and a contradiction is `Damaged`. No number in it decides how much memory is taken: things are only made for what is listed. Graphs lie in each other eight deep at most, as this calls itself.

In order: graphs inside, nodes, edges, objects, and only then attributes, since those refer to all of the others.

What is left out gives up its place with a generation more, so an id of it that is kept somewhere finds nothing, rather than whatever comes to that place ([[crates/winter-graph/src/graph.rs#ids]]).

## put-edges
at: 424-428
sym: fn put_edges<'a>(
kind: subgoals
hash: 3eb97caa12d3
up: 62196c70

Edges are made first and linked after, in the order of `around`: linking puts each at the end of its node's list, so that order becomes theirs. Each edge has to come up exactly once for each end. One of a lost node is counted there and not linked. How edges are kept is in [[crates/winter-graph/src/graph.rs#lists]].

## read-values
at: 560-566
sym: /// None if there is no such thing any more, and the default
kind: rationale pitfall
hash: cf80a559e18e

What becomes of a value whose attribute has another type now. Numbers and booleans turn into each other where it makes sense, an enum item goes by its *name*, even if its number is another, and an item that is gone means the default. The rest is `Unsuitable`, since guessing would hide a mistake. What is left out for good is in [[#losses]].

An id of an element that was deleted stays as it is: rules may still hold it, and it must go on finding nothing. One whose element has a class that no longer fits becomes null.

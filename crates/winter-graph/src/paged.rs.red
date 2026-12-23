Notes on the array that makes copying a graph cheap.

## file
at: file
kind: overview rationale
concepts: paged-storage snapshot
hash: e8f1247c9523
up: c2b10d32

A growable array in pages of 256, each behind an `Arc`. Everything in a [[crates/winter-graph/src/graph.rs#storage|Graph]] is kept in these. A clone copies one pointer per page. Nothing else in the engine knows about sharing: you read with `get` and write with `get_mut`, and the rest follows.

[[docs/graph-engine.md]] has the measurements behind the choice, and [[crates/winter-graph/examples/storage.rs#file]] repeats them.

## get-mut
at: 38-41
sym: pub fn get_mut
kind: runtime pitfall
concepts: paged-storage
hash: 31fba5415a96

`Arc::make_mut` is the whole trick: if the page has one owner it hands out a reference, and otherwise it copies the page first.

**So asking for `get_mut` costs a page copy even if you then change nothing.** In code that may leave things as they are, read with `get` first and write only if it differs. Otherwise a snapshot's memory is copied for nothing, and [[#changed-since]] has more to go through.

## push-pop
at: 43-56
sym: pub fn push
kind: runtime
hash: 5d1955cb678d
up: c2b10d32

A new page is filled with defaults at once, hence `T: Default`. `pop` only lowers the length: the item stays in memory until its place is used again, and the page is not freed. That does no harm in the graph, which only ever pops lists of numbers ([[crates/winter-graph/src/graph.rs#storage]]).

## changed-since
at: 63-76
sym: /// The indices at which this may differ
kind: invariant usage
concepts: changes-since
hash: 4f2cb74ad6b5
up: 2b18f255

**May** differ. A page with a different address gives all 256 of its indices, most of which are equal. Callers have to compare the items: [[crates/winter-graph/src/graph.rs#changes]] and [[crates/winter-graph/src/job.rs#changes]] both do.

It can never miss a change, because writing to a shared page always gives it a new address, *as long as the other copy still exists*. The earlier graph is what keeps the old page alive and shared.

It walks *this* array's pages. Items that only the earlier one had, because this one has shrunk, are not reported. Nodes and edges never shrink (dead places are kept and used again), so it does not matter for them. The lists by class do shrink, and are never compared.

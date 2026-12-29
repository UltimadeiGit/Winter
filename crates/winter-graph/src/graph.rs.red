Notes on the graph: nodes, edges, attributes, and cheap copies.

## file
at: file
kind: overview
concepts: graph-model snapshot
hash: b1254a93124a

A `Graph` is typed nodes and edges, each with attribute values, stored in pages that copies share until written ([[docs/graph-engine.md]]). Games mostly use it to build the starting world, read attributes, follow edges, and take [[#snapshot]]s. Rules do the changing.

From Rust, in the order you are likely to need them:
- build: [[#nodes]], [[#edges]], and [[#values]] to set attributes;
- look: [[#lists-by-class]], [[#edges]], `global`;
- copy and compare: [[#snapshot]], [[#changes]];
- graphs in graphs: [[#within]].
- keep ids elsewhere, as numbers: [[#id-numbers]];
- keep all of it elsewhere, as bytes, for the very same model: [[crates/winter-graph/src/graph/bytes.rs#file]];
- keep it in a file by name, also for another version of the program: [[crates/winter-graph/src/graph/image.rs#file]].

Inside: [[#ids]] and [[#slots]] say what is stored, [[#storage]] where. [[#lists]] and [[#class-list]] keep the *order* that rules rely on, and [[#resume]] changes it.

## snapshot
at: 245-255
sym: /// A copy that neither sees
kind: usage runtime rationale
concepts: snapshot random
hash: f56e6da175af

`snapshot()` is a clone, and cloning is cheap by design: pages of 256 items are shared between the copies, and a page is only copied when one side writes to it. A snapshot of a large world costs about as much as the parts you then change.

Uses: undo (keep a stack of snapshots), forecasting (apply rules to a copy: [[redraw:src/game.rs#lens]]), and background work ([[docs/graph-engine.md]]).

`seed` sets the generator behind `random()` in rules. The generator's state lives *in the graph*, so a snapshot carries on with the same sequence of random numbers as the original would ([[concept:random]]).

## values
at: 560-574
sym: /// The slot comes from
kind: usage pitfall
concepts: attribute
hash: e3eb6f1a158e
up: b36c0478

Attributes are read and written by **slot number**, not name. Look the slot up once with `model.nodes[class].slot("name")` ([[crates/winter-graph/src/model.rs#slot]]) and keep it. `node_value_mut` returns a `&mut Value`, so you assign with `*graph.node_value_mut(n, slot) = 3.into()`.

A value's type must match the attribute's: an `int` attribute wants `Value::Int`, which comes from an `i32`. **Pitfall:** writing the wrong variant isn't caught here, as you write through a `&mut Value`. A rule that does arithmetic with it later stops with an error that gives the value, such as `Int(1)`, but not where it came from.

**Pitfall:** `node_value` of a node that is gone is only caught in a debug build. In a release build you get the values of whatever node has the place now. `node_value_mut` always checks. If a node may have died, ask `has_node`.

## ids
at: 22-53
sym: macro_rules! id {
kind: invariant
concepts: graph-model
hash: 2ab4145c62c9
up: 1aeadb2c

A `NodeId` is a place (`index`) and a `generation`. When a node is deleted, its place's generation goes up at once, and the place is given to the next new node. So an old id never means the new node: `has_node` says no. Ids can be kept for as long as you like.

**An id says nothing about which graph it belongs to.** Used in another graph, it means the node with the same place and generation there, if there is one. That is right for a snapshot, which has the same nodes, and wrong for a graph inside another, where rules are kept from doing it ([[crates/winter-graph/src/rewrite.rs#inside]]).

`ObjectId` and `GraphId` have no generation, because objects and inner graphs are **never removed**. A rule that does `x.inside = copy(...)` every tick makes the outer graph bigger every tick.

## id-numbers
sym: macro_rules! numbers {
kind: usage rationale
up: 65353d5e

The numbers inside the ids, for a program that keeps what a graph was like somewhere else: a recording of it, a file, a viewer. Before these, such a program had to read them from what `Debug` prints. `to_bits` is the one stable way to write an element's id down: place in the low 32 bits, generation in the high, which `from_bits` reads back. `number` of a `GraphId` or `ObjectId` is all there is to those, since they are never reused ([[#ids]]). A `TypeId`'s number is in [[crates/winter-graph/src/model.rs#type-id]].

**An id made from numbers is only as good as the graph it is used in.** `from_bits` can make an id that no graph has, or one that meant something else in another graph; `has_node` tells. Nothing here makes ids comparable across graphs that were not copied from each other.

## slots
at: 55-115
sym: pub(crate) struct NodeSlot {
kind: rationale
concepts: paged-storage
hash: 5df8d2d7879e

What is stored for each node and edge. Numbers only, so it is small and quick to copy, and apart from the attributes, so that a search which only follows edges reads little memory.

Edges at a node are two **linked lists** through the edges themselves: `first` and `last` in the node, `next` and `previous` in the edge. Each is a pair: 0 for the end where an edge begins (source), 1 for where it ends (target). Linked lists make adding and removing an edge the same small cost however many a node has. An edge costs 36 bytes, and 16 more for the pointer to its attributes.

An undirected edge is stored like any other, with a "source" and "target" that mean only which was given first.

## changed
at: 120-143
sym: pub struct Changed {
kind: usage
concepts: changes-since
hash: d5cd01ec23f4

`place()` is the number to use for a table with an entry per node, as in the mesh code ([[crates/winter-mesh/src/skin.rs#file]]). Places are small and used again, so the table stays as small as the graph has ever been.

"Gaining or losing an edge does not alter a node." If what you keep for a node depends on its edges, look at `edges` too, and mark the nodes at both ends, in the old graph and the new one.

## storage
at: 195-239
sym: pub struct Graph {
kind: purpose invariant
concepts: paged-storage
hash: 7336a62a5520
up: f5c34488

Everything a world is. Cloning copies this struct, which is lists of pointers ([[crates/winter-graph/src/paged.rs#file]]). What is in here goes with a snapshot, and what is not, does not. So the state of the random numbers and the global variables are part of the world, while an engine's recorded history is not.

**`Graph::new(model)` makes a graph without global variables.** A rule that uses one then panics with "index out of bounds". Use `program.new_graph()` ([[crates/winter-graph/src/code.rs#program]]).

`deletions` counts every element ever deleted. Its only use is to see quickly whether any has been, in [[crates/winter-graph/src/engine.rs#apply-matches]].

## last-values
at: 266-280
sym: /// Attribute values, including those of an element
kind: invariant
concepts: delete
hash: 8cdfdcee69a4

Lets a rewrite read what it has just deleted. The place is dead and its generation one higher, but the values are still there until a new node takes the place. So reading a deleted node in an `emit` after `---` works, *unless* an `exec` before it has made a new node. Then it is an error.

## nodes
at: 282-313
sym: // Nodes
kind: usage
concepts: node-class
hash: 6c452cf21831

`add_node(class)` gives a node with the defaults from the model. The defaults are shared until something is written ([[#defaults]]). Set attributes afterwards with [[#values]].

It panics for an abstract class. Classes come from `model.nodes.find("Name")`.

The place of the node deleted **last** is used first. Places say nothing about age.

## delete-node
at: 315-336
sym: /// Deletes a node and every edge touching it.
kind: runtime pitfall
concepts: delete
hash: 246e1d0a158a

Takes the node's edges with it, one by one. Deleting something that is gone already does nothing, so code can be careless about it. Other methods are not so kind: `node_class`, `outgoing` and `source` panic with "is gone".

## retype-node
at: 352-371
sym: pub fn retype_node(
kind: runtime
concepts: retype
hash: 589fb7457e40
up: f17a533a

Changes the class in place. The id, the place and the edges stay. New values are made from the new class's defaults, with those copied that both classes have. "Both have" means the same *declaration*, inherited by both. Two attributes that are only called the same are different ([[crates/winter-graph/src/model.rs#lay-out]]).

The node is put where the next search of its new class will begin, so it is looked at first, as if it were new. If a search has stopped partway through that list, this is not its end.

## lists-by-class
at: 377-409
sym: pub(crate) fn list(
kind: usage
concepts: inheritance match-order
hash: fee1afc5b268
up: 1dc75cd1

`nodes_of(class)` gives the class and all derived from it, `exactly_nodes` only counts the class itself. Neither looks at the rest of the graph.

**The order of `nodes_of` is not the order a search uses**: it goes through the list from the front, and a search from the end. Do not take it for the order in which nodes were made either: deleting moves others about, and so can adding ([[#class-list]]).

`has_none` and `listed` are for the shortcuts of a search ([[crates/winter-graph/src/engine.rs#matches]], [[crates/winter-graph/src/plan.rs#rare]]): whether there is anything of some classes, and where in its list an element is.

## edges
at: 432-459
sym: pub fn add_edge(
kind: usage
concepts: edge-class
hash: b8b189b26257

`add_edge(class, source, target)`. Several edges of one class between the same nodes are allowed, and so are loops. If there should be only one, the rule or the code must look first.

To follow edges: `outgoing(node)` and `incoming(node)` give directed edges, `incident(node)` gives all, with a loop once. Then `source(edge)` and `target(edge)`. `incident` gives those that leave and then those that arrive. Within each list they go from the oldest to the newest, unless a search has turned the list ([[#resume]]). An edge that was moved counts as new.

## within
at: 629-662
sym: /// Puts a graph inside this one.
kind: usage runtime pitfall
concepts: subgraph
hash: 227463f1bd76
up: 151988d6

`add_graph` puts a graph inside this one and gives the id to store in an attribute. The memory is shared until something changes, so a thousand copies of one tree cost little.

`within(id, work)` is the way to run rules inside it. It takes the inner graph *out*, lends it the globals and random numbers, and puts it back. While it is out, any attempt to look at it gives `None` or panics with "nothing else is at work in the graph".

- **`graph_mut` is not the same**: rules run through it see the inner graph's own globals and random numbers. In a graph from `program.new_graph()` the globals still have their first values, such as 0. One from `Graph::new` has none, and a rule that uses one panics ("index out of bounds").
- If `work` panics, the inner graph is lost, and the globals are left swapped.
- Entering a graph gives it memory of its own if a snapshot shares it, even if nothing in it changes. For a merge that is no change ([[crates/winter-graph/src/job.rs#same]]).

## changes
at: 680-715
sym: pub fn changes_since(
kind: runtime usage pitfall
concepts: changes-since
hash: 82cdcc8b40e6
up: 22557223

What differs from an earlier snapshot *of this graph*. Pages give a list of what may differ ([[crates/winter-graph/src/paged.rs#changed-since]]), and comparing each item gives what does.

Both lists have places, sorted. For each, `node_at(place)` in the old and the new graph tells the story: only in the new, it was added. Only in the old, removed. In both, compare the ids: if they differ, one node died and another took its place.

**It says nothing about globals, objects or inner graphs.** A node whose mesh is in an inner graph is not "changed" when the mesh is. Call it on each inner graph, as [[horizon:src/world.rs#file]] has to.

**The order matters.** Call it on the newer graph: `now.changes_since(&before)`. Places past the end of the graph it is called on are not looked at. In a test, 600 nodes were added after a snapshot: the graph reported 600 changes since the snapshot, and the snapshot reported none since the graph.

## lists
at: 764-816
sym: /// The edges with one particular end
kind: invariant
concepts: match-order
hash: 2e4f4b4266b1

Adding an edge at the end, taking one out, and moving an end. **New edges go last, so a node's edges are searched from the oldest to the newest.** For nodes of a class it is the other way round ([[#class-list]]). Both follow GrGen, and rules rely on both. An edge that is moved counts as new at the end that moved.

If you change this, the comparison with GrGen fails ([[crates/winter-graph/tests/rules.rs#file]]).

## resume
at: 850-864
sym: /// Makes the next search of a node's edges
kind: runtime rationale
concepts: match-order
hash: 4ce4fa73b322

**Where a search carries on from is stored by turning the list round.** After a search stopped at edge 3 of 1, 2, 3, 4, 5, the list becomes 4, 5, 1, 2, 3. The next search needs to know nothing: it starts at the front and gets 4.

So a search *writes* to the graph, even one by a `test`. Three results:
- `apply` needs `&mut Graph`. `find` and `apply_all` share its code and need it too, though they go through everything and never move the place;
- a snapshot takes the turned lists with it, and goes on in the same way;
- `changes_since` does not mention it, as the order of edges is not part of a node or edge.

Why at all: a rule applied again and again would otherwise go through everything that did not fit each time. It also spreads rules about: a rule that takes one thing per tick takes another thing next tick.

## class-list
at: 867-956
sym: pub(crate) struct ClassList {
kind: runtime invariant
concepts: match-order
hash: bde2652e0223
up: 011e19c1

The elements of one class. Searched from the newest to the oldest, going *down* from `start`, and then from the end down to `start`. `start` plays the part that turning the list plays for edges ([[#resume]]).

A new element must be the next one looked at, and nothing may be looked at twice or left out. That is why adding and removing in the middle move others about. `add` puts the new element at `start` and moves the one that was there to the end. `remove` may move two. Each move gives a new `place`, which has to be written into the element's slot: that is what `list_node` and its three companions do. If a place is wrong, a later deletion removes the wrong element from the list.

`step` is `place` backwards: when a search would come to a given place. [[crates/winter-graph/src/plan.rs#rare]] sorts by it. **Change the order in one, and change the other.**

[[crates/winter-graph/tests/storage.rs#file]] tries this with thousands of random changes.

## defaults
at: 969-993
sym: fn defaults<C: ClassTable>
kind: runtime
hash: 02aabd9fcd8d

A new element shares its class's default values, and they are copied at the first write. A node that never changes costs one pointer. `converted` keeps that up when retyping: if all values are still the defaults, nothing is copied.

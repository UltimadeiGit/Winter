Notes on the model: classes and their attributes.

## file
at: file
kind: overview
concepts: graph-model node-class inheritance
hash: 0a3b374d702f

The model is the compiled form of a `.gm` file: node classes, edge classes, enums, and which attributes each class has. Games use it to turn names into IDs once: `model.nodes.find("Plot")` gives a `TypeId`, and [[#slot]] gives where an attribute lives.

Making it has three stages: name every class ([[#names]]), lay each kind out ([[#lay-out]]), and turn types and defaults from text into values ([[#types]]). A mistake in a model stops at the first one, unlike in rules.

## slot
at: 80-83
sym: /// Where an attribute is kept.
kind: usage invariant
concepts: attribute inheritance
hash: 43b63f3dc3e0

An attribute's slot is where its value is kept in every node that has it, in every class. That's what "derived classes keep it in the same place" means: code that reads a slot works on any subclass, without looking up the node's class.

Slots are handed out across the whole model when it's compiled, like colouring a graph: two attributes that never meet in one class may share a number. So a slot is **not** "the nth attribute of this class", and adding an attribute anywhere in the model can change which number another one gets. Reading a slot by a literal number instead of looking it up by name works only until the model changes ([[redraw:src/world.rs#found]]).

## type-id
at: 13-45
sym: pub struct TypeId
kind: invariant pitfall
concepts: node-class edge-class
hash: da18f49edf4a

A class as a number. **Node classes and edge classes are numbered apart**, so `TypeId(1)` can be a node class and an edge class. Nothing in the type stops you from asking `model.nodes` about an edge's class. You get a wrong answer or a panic.

Numbers follow the order in the file. They are the same in every run with the same model, and shift when a class is added. Do not store them in a save. `number()` gives it, which is also the class's place in `model.nodes` or `model.edges` ([[crates/winter-graph/src/graph.rs#id-numbers]]).

## ancestors
at: 92-150
sym: pub struct Classes {
kind: runtime
concepts: inheritance
hash: a5840a2b279d

Whether one class derives from another is one look at a table of bits: a row for each class, a bit for each ancestor. Multiple inheritance therefore costs nothing when running. `subclasses` leaves out abstract classes, as nothing can be of exactly that class.

## names
at: 168-237
sym: pub fn new(source: &ast::Model)
kind: invariant
concepts: inheritance
hash: 10009c395cd4
up: 976e4a9a

Classes are all named before anything is worked out, as a class may use one further down the file.

**The built-in roots come first and have fixed numbers**: `Node` is 0. Among edges `AEdge` (any edge) is 0, `Edge` (directed) is 1 and `UEdge` (undirected) is 2. The checker writes these as plain numbers when an edge is drawn without a class ([[crates/winter-graph/src/check.rs#path]]). Changing the order here breaks `-->` and `--` there, and no test of types would notice.

## lay-out
at: 272-403
sym: fn lay_out(
kind: runtime subgoals
concepts: inheritance attribute
hash: 307e1147706b

Works out, for every class of one kind, with parents before children:
1. its ancestors, as bits;
2. its attributes: those of its parents, then its own. The same attribute reached by two ways is one. Two *different* ones with one name are a mistake;
3. a [[#slot]] for each declaration: the first number not used by any attribute it meets in some class;
4. defaults. **The first parent that has the attribute decides**, then the class's own `name = value`.

Slots leave gaps. A class may have attributes in slots 0 and 2 only, and its values array then has three entries, the middle one null.

An experiment: with `P { a; b; }` and `Q { c; }`, `c` is in slot 0. Add `class R extends P, Q`, and it moves to slot 2.

## types
at: 445-514
sym: pub(crate) fn value_type(
kind: usage
concepts: attribute
hash: 7066a370eab2

What can be a type: `boolean`, `int`, `double`, `string`, `graph`, `array<T>`, an enum or a class. GrGen's `set`, `map` and `deque` are refused with "Winter does not support this container type yet". [[docs/graph-language-coverage.md]] has the list.

Starting values: false, 0, an empty array. **A string starts as null and not ""**, and an enum at 0 even if none of its items is 0.

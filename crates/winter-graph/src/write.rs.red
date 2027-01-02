Notes on writing Rust for rules.

## file
at: file
kind: overview
concepts: condition eval compiled-rule
hash: 1754f9136c6c
up: f43df0c3

Turns checked rules ([[crates/winter-graph/src/code.rs#file]]) into the text of Rust functions. [[#write-rust]] is called by a program's `build.rs`, and by the program itself as it starts, to see what still fits ([[crates/winter-graph/src/compiled.rs#with-compiled]]).

In reading order:
1. [[#held]]: how a number, a node or any value is held in the Rust. Everything below is asked for "this expression, held like that".
2. [[#spots]]: the places in a rule that there can be Rust for.
3. [[#function]]: functions of the language, which become functions in Rust.
4. [[#eval]]: statements that change the graph.
5. [[#types]] and [[#expressions]].

**To leave something out is always right.** Whatever returns `None` here is interpreted. So an expression that isn't worth it, such as `random()` or making an array, simply has no case.

What it gains is in [[crates/winter-graph/examples/compiled.rs]]: a rule over every pair of plants, with a distance as its condition, ran 3.2 to 3.6 times as fast, search included, and one with many sums in its `eval` 1.9 to 2.2 times.

To change it: see what comes out with [[crates/winter-graph/examples/write_rust.rs]], and keep [[crates/winter-graph/tests/compiled.rs#file]] in mind, which has every kind of expression in it.

## held
at: 21-36
sym: enum Held {
kind: rationale
concepts: compiled-rule
hash: a88e0a99cb99

Most of the gain is here: a number is an `f64` in a register and not a `Value` of 16 bytes with a tag to look at.

`Node` and `Edge` are for what can't be null. Whatever may be null is `Any` or `Lent`, and becomes a node where one is needed, with `?`, which gives up. An enum's item is held as its number. Its enum is known from the type, as is whether a class is one of nodes.

## write-rust
at: 139-185
sym: pub fn write_rust
kind: usage
concepts: compiled-rule
hash: 04b4f46e47c6

Give it only the rules that matter, if building takes too long. Rust for hundreds of rules is tens of thousands of lines, and minutes to build. Rules that a game applies once a minute gain nothing by it.

The text has no `#![allow]` of its own, as it is meant for `include!`, where that isn't allowed. Put `#[allow(warnings, clippy::all)]` on the module.

Pieces are sorted by their marks, and two that are the same are written once, so the same rules always give the same text.

## spots
at: 225-228
sym: fn spots(
kind: invariant pitfall
concepts: compiled-rule
hash: 1fff066b333a
up: dae56a96

**The order of this walk is the address of a piece.** [[#marks]] numbers the places as it goes, and `take_in` walks the same way to put the Rust in. Both use this one function, so that they can't disagree. That is also why looking goes through a copy of the rule: the walk hands out `&mut`.

Left out on purpose:
- An `Equal` that says which element a name is. The planner looks for these ([[crates/winter-graph/src/plan.rs#search]]), and can't see into a `Ready`.
- Single variables, constants and attributes as values: the interpreter reads them where they are, and a call through a pointer would take longer.

## marks
at: 187-192
sym: /// The mark of the Rust for each place in a rule
kind: purpose
concepts: compiled-rule
hash: 013a01d62628

Runs for every compiled rule each time a program starts, so it has to stay quick.

## set-in
at: 341-371
sym: /// Every slot that is set by something that the Rust leaves to the interpreter
kind: purpose
concepts: compiled-rule
hash: 21c59e6fe5b0
up: 84d68289

With `all` false it finds what only the interpreter sets, as the output of a procedure or a rule does. Those variables are never held in the Rust, only read from the frame ([[crates/winter-graph/src/compiled.rs#work]]).

## is-element
at: 408-424
sym: /// Whether something given to a function is only ever asked for what just a node
kind: rationale
concepts: compiled-rule
hash: ce7f6077b9b4

Decides whether a function takes a `NodeId` or a `&Value`. With a `NodeId` whoever calls it has to have a node, and gives up on null. That is only right if the function would have gone wrong with null anyway, so one that says `if (n == null)` or gives `n` back must take the value.

It looks no further than this function: a node that is only handed on to another counts as needed. If that other one does accept null, the interpreter is asked, which is slower and still right.

## mark
at: 588-599
sym: /// Another number whenever the Rust would be another
kind: invariant
concepts: compiled-rule
hash: f6053ad2834d

A hash of the *text* of the Rust, so that nobody has to think of what it depends on: numbers of classes and attributes, constants, which statements are interpreted, and the version of this file are all in it. That it doesn't compare the rules themselves is a gain: what comes out the same is the same.

What the text doesn't say are the statements that are interpreted. Those are taken from the program as it is now, by their path, so they can change without the mark.

The functions are in it with all that they call. They are known by their names, so moving one in its file changes nothing.

## function
at: 619-630
sym: /// How a function takes and gives things, if it can be written.
kind: runtime
concepts: computation compiled-rule
hash: fd2e7e41249a
up: 00172605

Each is written once, when something first calls it. Before that it is put down as one that can't be, so that **a function that calls itself finds itself missing** and is interpreted, with everything that calls it. Recursion would need the check for a full stack that the interpreter has ([[crates/winter-graph/src/engine.rs#outside]]), and is rare.

A function may only change its own variables. One that draws a random number can't be written, as giving up afterwards would draw it twice.

## eval
at: 775-808
sym: /// Returns how many of them the Rust does itself.
kind: runtime invariant
concepts: eval compiled-rule
hash: e3435a7e491a
up: 84d68289

Each statement is a step of its own: **everything in it is worked out first, and only then is something changed.** So a step that gives up has done nothing yet, and the interpreter can do all of it ([[crates/winter-graph/src/compiled.rs#work]]).

What can't be written becomes one line, `if w.long(&[2, 0, 1]) { return; }`. If nothing is left but such lines, there is no Rust for the whole. `break` and `continue` count as written, as otherwise an `if` around one might be interpreted, which can't leave a loop of the Rust.

A variable lives in two places, `s3` and slot 3 of the frame. `loose` are those that only live in the frame.

## types
at: 982-1062
sym: fn type_of(
kind: purpose
concepts: compiled-rule
hash: 9b428cd35f1e
up: 8dfd378b

The checker knows the type of every expression but doesn't keep it, so it is worked out again here from what it does keep: the type of each variable ([[crates/winter-graph/src/code.rs#rule]]). `None` is always allowed, and means a whole `Value`.

## expressions
at: 1079-1092
sym: /// Rust that gives something held in this way.
kind: runtime pitfall
concepts: compiled-rule condition
hash: 825d9c01a830
up: 227e6841

**What could be told apart from the interpreter, and isn't:**
- `min` and `max` of 0.0 and -0.0, which Rust's own leave open ([[crates/winter-graph/src/value.rs#least]]).
- Whole numbers wrap round, and a division by zero gives up, so that the interpreter says what is wrong.
- Numbers are written with all their digits (`{:?}`), and come back as the same bits. An endless one is written as its bits.
- `&&`, `||` and `?:` leave out what the interpreter leaves out. A null behind a `&&` that is false is no mistake.
- `==` between two kinds of things, or with null, compares whole values.

Sines and powers are the ones of `libm`, as everywhere ([[docs/graph-engine.md]]).

## read-once
at: 462-496
sym: /// What is read more than once of a node or an edge is looked up once
kind: rationale
concepts: compiled-rule paged-storage
hash: d9f959422725

To find the attributes of a node takes some five steps from pointer to pointer: its page, its place there, whether it is still the same node, the page of its attributes, and those. A distance reads eight attributes of two nodes. The compiler doesn't see that the graph stays the same all the while, and did that eight times. Looked up twice instead, a rule over every pair of plants took a tenth less.

It works on the finished text, as only then is it known what is read how often. What is looked up is an `Option`, and only asked with `?` where it was before, so a part behind a `&&` that is false still can't make the whole give up.

In an `eval` it is done for each statement alone, never across two: a statement may copy the page that it writes to, and then what was looked up before is the old one ([[concept:paged-storage]]).

**Searching as Rust was tried by hand, and isn't done.** For every pair of plants it was no faster than the engine's own search, as nearly all the time goes into the condition. For walks along three edges with nothing to ask it was 1.9 times as fast, and for one edge with a condition and a `negative` 1.2 to 1.5 times. It would need a function for each order in which a pattern can be searched, known before the program runs ([[concept:search-plan]]).

Notes on what compiled rules call, and how a program takes them in.

## file
at: file
kind: overview usage
concepts: condition eval compiled-rule
hash: dd870edab705

Rules that run as machine code. A program that is built with its rules has [[crates/winter-graph/src/write.rs#file]] write Rust for them, compiles that, and hands it over with [[#with-compiled]]. What it runs is in this file: small functions that read a value, or say `None`.

In a `build.rs`, with `winter-graph` among the build dependencies:

```
let program = Program::new(&syntax::load("rules/game.grg")?)?;
fs::write(out.join("rules.rs"), program.write_rust(program.rule_names(), "winter::graph"))?;
```

and in the game, where the rules are loaded:

```
#[allow(warnings, clippy::all)]
mod rules { include!(concat!(env!("OUT_DIR"), "/rules.rs")); }
let (program, fit) = program.with_compiled(&rules::COMPILED);
```

Put `rules` in a crate of its own. Otherwise every change to the game compiles all of them again, which takes longer than the rest.

**The interpreter still decides everything.** It chooses the search, applies the rules and runs sequences. Only what it works out on the way is Rust: conditions, values, and the statements of an `eval`. And whenever that says `None`, the interpreter does the same thing from the tree, which is kept beside it ([[#ready]]).

## piece
at: 14-19
sym: /// A condition. None if anything is not as expected
kind: rationale
concepts: compiled-rule
hash: c2c0ae394e41

Plain function pointers, no trait and no state, so a table of them can be a `static`, and a compiled crate needs nothing at the start.

A rule is compiled in pieces, and not as one function, because the order of its parts is not known when it is built: the engine plans each search by what is in the graph ([[concept:search-plan]]), and a condition is asked wherever the plan puts it.

## with-compiled
at: 48-66
sym: /// Uses compiled rules wherever they still say what the program does.
kind: invariant usage
concepts: compiled-rule
hash: 6b87c57b5496
up: 9f606894

**Nothing here can use Rust that no longer suits the rules.** The program that was just read is asked what Rust it *would* write for each place, and a piece is taken only if its mark is the same. The mark is a hash of the text, and of all functions that it calls ([[crates/winter-graph/src/write.rs#mark]]). So a changed number in a function two calls away is noticed, as is an attribute that moved to another slot because its class got a new one. A changed comment is not.

That costs writing all of it once more at the start: 2 to 3 ms for the 30 pieces of [[crates/winter-graph/tests/compiled.rs#file]], reading the file included.

`Fit::changed` lists the rules that don't fit, for a log. They work, only slower. If a game must not start with any, check that it is empty.

## twin
at: 68-72
sym: /// Has every engine that runs this do everything both ways
kind: usage rationale
concepts: compiled-rule
hash: b72c631792a7
up: 00172605

To find out *which* rule is wrong, once two runs are seen to differ. Every condition is asked both ways, and every `eval` is run as Rust on a copy of the graph and then interpreted on the real one. The two graphs are compared as bytes, and the variables to the last bit: 0.0 and -0.0 are equal, but 1 divided by them is not.

The first difference is an error like any other ([[crates/winter-graph/src/engine.rs#outside]]), with the name of the rule. What is interpreted counts, so a run goes the same way with this on.

## work
at: 138-145
sym: /// What an `eval` works with.
kind: runtime invariant
concepts: eval compiled-rule
hash: de8c350dcecc

The Rust for an `eval` can't be all or nothing, as a condition is. It changes the graph step by step, and in the middle there may be a statement that only the interpreter can do, or a value that is null. Starting over would do the first steps twice. So the Rust keeps the original statements at hand, and `long` interprets *one* of them, found by its path.

**This holds because every variable is also in the frame.** The Rust keeps a number in a variable of its own, for speed, but writes each change of it to the frame as well. After `long` it reads back what that statement may have set.

`long` says whether something went wrong. Then the Rust must return at once, as the interpreter would stop there too.

## refuse
at: 207-215
sym: /// A variable was given something that is not of its type
kind: pitfall
concepts: compiled-rule
hash: 18b9ba885602
up: 8f9df181

Needs a game that puts an `Int` in a `double` attribute ([[crates/winter-graph/src/value.rs#from]]). The interpreter carries such a value on until something can't use it, and reports it there. Here the variable itself can't hold it, so the error comes earlier and in other words. It is the one place where a *wrong* program behaves in another way when compiled.

## of-node
at: 295-299
sym: /// The attributes of a node, which may have been deleted just now.
kind: invariant
concepts: compiled-rule
hash: 73975dc7a8f0
up: 22891086

The same rule as `peek`: a node that was deleted can be read until its place is used again ([[crates/winter-graph/src/rewrite.rs#expressions]]). Reading through `has_node` instead would be quicker to write and wrong, as rewrites rely on this.

## around
at: 387-398
sym: /// The edges at a node, and the nodes beyond them, by their places.
kind: purpose runtime
concepts: compiled-rule match-order
hash: 320c2a6cc77f
up: bba65b49

`for (n:Thing in adjacent(...))` without making an array first. A function that looks for one neighbour can then stop at the first.

The order is the interpreter's: edges that leave, oldest first, then those that arrive. An edge from a node to itself comes once, among those that leave. `adjacent` gives a node once even if several edges lead to it, so it looks back through those before. That is quadratic, but nodes have few edges, and it takes no memory.

In an `eval` what is gone through is collected before the loop begins ([[crates/winter-graph/src/write.rs#eval]]), as its body may delete an edge that the walk stands on.

## ready
at: 525-531
sym: /// An expression or a condition that there is Rust for
kind: purpose
concepts: compiled-rule
hash: a3f484ec002a
up: 89131b88

Takes the place of the expression in the checked rule. `long` is the original, also for the planner, which asks what it is worked out from ([[crates/winter-graph/src/code.rs#op]]).

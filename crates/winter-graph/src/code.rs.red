Notes on checked rules: what the checker makes and the engine runs.

## file
at: file
kind: overview
concepts: rule pattern
hash: d5aa706ceffb

The language between the two halves. [[crates/winter-graph/src/check.rs#file]] turns text into these types, [[crates/winter-graph/src/plan.rs#file]] and [[crates/winter-graph/src/engine.rs#file]] run them. Compare [[crates/winter-graph/src/syntax/ast.rs#file]], the same rules *before* checking. Here names have become numbers, types are settled, and every shorthand is spelled out.

It is a good place to begin if you want to add something to the language: decide first what it should look like here.

## slot
at: 7-20
sym: pub(crate) type Slot
kind: purpose
concepts: rule
hash: 122385c68b76
up: ab1f7b89

Two meanings of "slot" meet in this crate. Here it is where a **variable** is kept, counted from the start of a frame ([[crates/winter-graph/src/engine.rs#frames]]). In [[crates/winter-graph/src/model.rs#slot]] it is where an **attribute** is kept in an element. In `NodeAttribute(Op::Slot(3), 5)` the 3 is the first kind and the 5 the second.

`ClassSet` is all classes an element may have, worked out in advance. The matcher only looks up a bit, however complicated `T\(A + B)` was.

## builtins
at: 52-84
sym: pub(crate) enum Builtin {
kind: usage
concepts: computation
hash: 87bb129a568d
up: 7c6503df

Functions built into the language. `Way` says which edges: `countIncoming` is `Count(Way::In)`. For the steps to add one, see [[crates/winter-graph/src/rewrite.rs#builtins]].

## op
at: 86-160
sym: pub(crate) enum Op {
kind: purpose invariant
concepts: eval condition
hash: 6cea8ce19955
up: 498de51a

An expression, as a tree. `CompareDoubles` and `DoubleArithmetic` say the same as `Compare` and `Arithmetic`, but promise that both sides are doubles, which is much faster.

**`slots` must report every slot an expression reads.** The planner puts a condition where all of them are known ([[crates/winter-graph/src/plan.rs#settle]]). An `Op` that forgets one is tested too early, on a leftover or null. The match has no catch-all, so the compiler asks you about a new `Op`. It cannot see whether your answer is right.

## sequence
at: 210-252
sym: pub(crate) enum Sequence {
kind: rationale
concepts: sequence
hash: b8dc1f958b70
up: 8048e181

`A ;> B ;> C` is one `Each` with a list, and not nested pairs as it was parsed. A game's tick can be a long row of rules, and nested pairs went as deep into the stack as the list was long ([[crates/winter-graph/src/check.rs#sequences]]).

## element
at: 259-305
sym: pub(crate) struct Element {
kind: purpose
concepts: pattern isomorphic negative
hash: 1ff3028ff96e
up: 67d92b2c

A pattern, taken apart: `elements` to find, `links` that say which edge joins which nodes, `checks`, and nested parts.

- `accepts` and `classes` are the same set twice, as bits to test and as a list to go through.
- `may_equal` comes from `hom`. `given_may_equal` is the same for parameters, which are not elements of the pattern.
- `either_way` in a `Link` is for `<-->` and undirected edges.
- `mentioned` in an `Absence` has the outer elements it names, which it must not use again. Those it does *not* name it may match ([[crates/winter-graph/src/engine.rs#lock]]).

## parts
at: 307-327
sym: pub(crate) enum Part {
kind: purpose
concepts: alternative iterated subpattern
hash: ecc94605fb8a
up: 8289b930

Nested patterns with results of their own. `site` is the number under which [[crates/winter-graph/src/engine.rs#found]] keeps what was matched. The rewrite has the same tree in `PartRewrite`, with the same sites: that is how a rewrite finds its match.

`slots` in `Repeated` is the range of variables that belongs to one repetition and is saved for each.

## rewrite
at: 384-405
sym: pub(crate) struct Rewrite {
kind: purpose
concepts: rule
hash: 9aca7e32cd00
up: ab1c10df

A `modify`, sorted into lists by kind. The source order is gone, except within each list. That is the whole reason for the fixed order of [[crates/winter-graph/src/rewrite.rs#phases]]. There is no `replace`: the checker turned it into deletions.

`only_evaluates` is a promise that the rest is empty.

## rule
at: 413-430
sym: pub(crate) struct Rule {
kind: purpose
concepts: rule
hash: e6b540e3b5c2
up: c87c5d29

A rule and a subpattern are the same thing here. A `test` is a rule with `changes` false. The word `test` is not kept: the parser has seen to it that its `modify` is empty but for a `return`, and that those of nested patterns are too ([[crates/winter-graph/src/syntax/parser.rs#rule-item]]).

## program
at: 432-467
sym: pub struct Program {
kind: usage
concepts: host-graph
hash: 94f768432896

A checked rule file. It never changes, so put it in an `Arc` and share it between threads and engines.

Make graphs with `new_graph()`, which adds the global variables. `global("tick")` gives the number to pass to `graph.global(n)`. `model()` gives the classes.

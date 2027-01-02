Notes on checked rules: what the checker makes and the engine runs.

## file
at: file
kind: overview
concepts: rule pattern
hash: 17cd3e4ceffa

The language between the two halves. [[crates/winter-graph/src/check.rs#file]] turns text into these types, [[crates/winter-graph/src/plan.rs#file]] and [[crates/winter-graph/src/engine.rs#file]] run them. Compare [[crates/winter-graph/src/syntax/ast.rs#file]], the same rules *before* checking. Here names have become numbers, types are settled, and every shorthand is spelled out.

It is a good place to begin if you want to add something to the language: decide first what it should look like here.

## slot
at: 11-24
sym: pub(crate) type Slot
kind: purpose
concepts: rule
hash: 122385c68b76
up: ab1f7b89

Two meanings of "slot" meet in this crate. Here it is where a **variable** is kept, counted from the start of a frame ([[crates/winter-graph/src/engine.rs#frames]]). In [[crates/winter-graph/src/model.rs#slot]] it is where an **attribute** is kept in an element. In `NodeAttribute(Op::Slot(3), 5)` the 3 is the first kind and the 5 the second.

`ClassSet` is all classes an element may have, worked out in advance. The matcher only looks up a bit, however complicated `T\(A + B)` was.

## builtins
at: 56-88
sym: pub(crate) enum Builtin {
kind: usage
concepts: computation
hash: 87bb129a568d
up: f5b715b5

Functions built into the language. `Way` says which edges: `countIncoming` is `Count(Way::In)`. For the steps to add one, see [[crates/winter-graph/src/rewrite.rs#builtins]].

## op
at: 115-189
sym: pub(crate) enum Op {
kind: purpose invariant
concepts: eval condition
hash: 9654b8fd5640
up: e054c99f

An expression, as a tree. `CompareDoubles` and `DoubleArithmetic` say the same as `Compare` and `Arithmetic`, but promise that both sides are doubles, which is much faster.

`Flat` is a condition with a faster way to the same answer ([[crates/winter-graph/src/flat.rs#file]]). It is only made for whole conditions of patterns, after checking ([[#program]]). An `Equal` is left alone, since the planner looks for one: it can say which element something is ([[crates/winter-graph/src/plan.rs#search]]).

`Ready` is the same again, with Rust that the program was built with ([[crates/winter-graph/src/compiled.rs#ready]]).

**`parts` must give everything an expression is worked out from.** `slots` and `is_quiet` go through it. The planner puts a condition where all of them are known ([[crates/winter-graph/src/plan.rs#settle]]). An `Op` whose `parts` forget one is tested too early, on a leftover or null. The match has no catch-all, so the compiler asks you about a new `Op`. It cannot see whether your answer is right. An `Op` that draws a random number or changes the graph must also be named in `is_quiet`, and there the compiler does *not* ask ([[#quiet]]).

## sequence
at: 266-308
sym: pub(crate) enum Sequence {
kind: rationale
concepts: sequence
hash: b8dc1f958b70
up: 8048e181

`A ;> B ;> C` is one `Each` with a list, and not nested pairs as it was parsed. A game's tick can be a long row of rules, and nested pairs went as deep into the stack as the list was long ([[crates/winter-graph/src/check.rs#sequences]]).

## element
at: 315-361
sym: pub(crate) struct Element {
kind: purpose
concepts: pattern isomorphic negative
hash: 3f59886b99d0
up: 67d92b2c

A pattern, taken apart: `elements` to find, `links` that say which edge joins which nodes, `checks`, and nested parts.

- `accepts` and `classes` are the same set twice, as bits to test and as a list to go through.
- `may_equal` comes from `hom`. `given_may_equal` is the same for parameters, which are not elements of the pattern.
- `either_way` in a `Link` is for `<-->` and undirected edges.
- `mentioned` in an `Absence` has the outer elements it names, which it must not use again. Those it does *not* name it may match ([[crates/winter-graph/src/engine.rs#lock]]).
- `is_quiet` says whether a search for it may be cut short ([[#quiet]]).

## quiet
at: 383-401
sym: /// Fills in `is_quiet`
kind: invariant rationale
concepts: random search-plan negative
hash: 5335039223c2
up: 4350a26b

**A search may only be cut short if nobody can tell.** Conditions can draw random numbers, and a function called from one can even change the graph. If a search that cannot succeed were given up before such a condition is asked, the next random number in the graph would be another, and a game would play out differently from the same seed ([[concept:random]]). So a pattern is `is_quiet` only if none of that is in its conditions, its `def`s or its `negative`s.

It leaves out nested patterns and `yield`s, as those only run once every element of the outer pattern has been found ([[crates/winter-graph/src/plan.rs#plan]]), and then no search was cut short. A `negative` is different: it runs early, so one with either in it counts as not quiet.

Three shortcuts rest on it: [[crates/winter-graph/src/engine.rs#matches]], [[crates/winter-graph/src/engine.rs#absence-panic]] and [[crates/winter-graph/src/plan.rs#rare]].

## parts
at: 414-434
sym: pub(crate) enum Part {
kind: purpose
concepts: alternative iterated subpattern
hash: ecc94605fb8a
up: 8289b930

Nested patterns with results of their own. `site` is the number under which [[crates/winter-graph/src/engine.rs#found]] keeps what was matched. The rewrite has the same tree in `PartRewrite`, with the same sites: that is how a rewrite finds its match.

`slots` in `Repeated` is the range of variables that belongs to one repetition and is saved for each.

## rewrite
at: 491-512
sym: pub(crate) struct Rewrite {
kind: purpose
concepts: rule
hash: 9aca7e32cd00
up: ab1c10df

A `modify`, sorted into lists by kind. The source order is gone, except within each list. That is the whole reason for the fixed order of [[crates/winter-graph/src/rewrite.rs#phases]]. There is no `replace`: the checker turned it into deletions.

`only_evaluates` is a promise that the rest is empty.

## rule
at: 520-537
sym: pub(crate) struct Rule {
kind: purpose
concepts: rule
hash: 6116f44b7502
up: c87c5d29

A rule and a subpattern are the same thing here. A `test` is a rule with `changes` false. The word `test` is not kept: the parser has seen to it that its `modify` is empty but for a `return`, and that those of nested patterns are too ([[crates/winter-graph/src/syntax/parser.rs#rule-item]]).

`types` says what each variable holds, where that is known. `None` is no mistake: an element without a name has none.

## program
at: 561-596
sym: pub struct Program {
kind: usage
concepts: host-graph
hash: 9d86423c2a63
up: b2cacf9b

A checked rule file. It never changes, so put it in an `Arc` and share it between threads and engines.

Make graphs with `new_graph()`, which adds the global variables. `global("tick")` gives the number to pass to `graph.global(n)`. `model()` gives the classes.

`prepare` is the last step of checking. It finds what is quiet ([[#quiet]]), going round until nothing changes, as functions can call each other, and then the faster conditions. A function whose body is one `return` of one value has a `value()`, which both [[crates/winter-graph/src/flat.rs#maker]] and [[crates/winter-graph/src/rewrite.rs#calls]] use to skip the ceremony of a call.

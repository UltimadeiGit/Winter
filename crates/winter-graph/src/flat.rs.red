Notes on conditions as flat code.

## file
at: file
kind: overview rationale
concepts: condition search-plan
hash: c8a8238a168c
up: 44891634

A condition is asked once for every partial match, so a rule about pairs asks it tens of thousands of times in one search. Walking a tree of `Value`s for that was most of what such a search cost. Here a condition that needs only numbers, truths and attributes becomes a short list of steps over `f64`s: [[#maker]] writes it when the program is checked, and [[#truth]] runs it.

**The tree is kept beside it, and is what decides what a condition means.** `Op::Flat` in [[crates/winter-graph/src/code.rs#op]] holds both. Whatever cannot be done here is left as it was, and whatever turns out different while running, such as null where a node was expected, is worked out again by the tree, which then gives the error. So this file never has to report a mistake, and may give up at any point.

300 × 300 pairs with a distance test in a function of its own took 46 ms by the tree and 21 ms with this, search included. Only the conditions of patterns are done this way. `eval` still walks the tree ([[crates/winter-graph/src/rewrite.rs#expressions]]). A program that is built with its rules has Rust in place of both ([[concept:compiled-rule]]).

## do
at: 13-44
sym: /// What a number stands for where it is used
kind: purpose invariant
concepts: condition
hash: f27b1ba6858c
up: abcad1cc

What can be done. The numbers in a step are places among `ROOM` (32) kept results.

Everything is an `f64`, as an `i32` and a truth both fit in one exactly. **What does not fit is whole-number arithmetic**: it wraps round at 2^31 and fails when dividing by zero ([[crates/winter-graph/src/rewrite.rs#arithmetic]]). So whole numbers can be compared here and turned into doubles, but not added.

`As` says what a value must be where it is read. A wrong one makes the tree take over: an `Int` that a game put into a `double` attribute must be an error, and not quietly work.

## truth
at: 70-117
sym: /// None if anything is not as expected
kind: runtime
concepts: condition
hash: e63838348e70

Runs the steps. `None` means "ask the tree", not "false". A step has no way to change anything, so starting over is safe.

`% ROOM` is there so that the compiler can see that no index is out of bounds and leaves out the check. The maker never gives out a place beyond it.

## maker
at: 137-300
sym: struct Maker
kind: runtime invariant pitfall
concepts: condition random computation
hash: 585147fb49ca
up: f036b440

Turns a tree into steps. Two things make it more than a translation:
- **Functions are written out in place**, if all they do is return an expression ([[crates/winter-graph/src/code.rs#program]]). A parameter stands for what was passed, which is what `Within` is for: it finds its way from a parameter back to the slot in the rule's own frame. `patience` ends this for functions that call themselves.
- **What has been worked out is not worked out again.** `known` has each step taken and where its result is, so `g.x` in four places is read once.

Two things are easily got wrong:
- What is worked out behind an `&&`, `||` or `? :` may have been skipped, so `put_if` forgets it afterwards. Without that, a later part of the condition reads a place that nothing was put in.
- **Written out, an argument that a function does not use is never worked out**, but the tree works out every argument first. For `first(b.weight, random())` that would leave out a random number, and everything drawn after it in the graph would be another ([[concept:random]]). So arguments that change anything are refused. [[crates/winter-graph/tests/rules.rs#shortcuts]] has the case.

One difference is left on purpose: if such an argument is a *mistake*, such as an attribute of null, the mistake is no longer noticed.

Constants are compared by their bits since 0.0 equals -0.0 but dividing by it does not give the same. The checker leaves `-0.0` as a negation today, so nothing comes here that needs it.

## says
at: 311-321
sym: /// What something must be, going by its looks
kind: rationale
concepts: condition
hash: dd7d50c5b339

`==` works on any two values, so the tree of one does not say what its sides are. If neither side gives it away, as in `a.n == b.n`, the condition stays a tree. The checker knows the types and could pass them on, which would let those in as well. I left it, as equality is seldom what a slow search spends its time on (inferred, not measured).

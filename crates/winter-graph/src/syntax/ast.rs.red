Notes on the syntax tree.

## file
at: file
kind: overview
concepts: rule pattern
hash: 4ec7261853a8

Rule files as written, with nothing looked up. A node called `Plot` is still just that word. The parser makes it, and there are three readers: the checker, the linter's advice and the linter's names ([[crates/winter-lint/src/names.rs#file]]). **A new kind of item has to be added to all three**. The compiler reminds you only where a `match` has no catch-all.

It is also the shortest full description of the language: each variant has an example in its comment. Compare what comes out of the checker, [[crates/winter-graph/src/code.rs#file]].

## shape
at: 119-132
sym: pub enum Shape {
kind: usage
concepts: edge-class either-direction
hash: a126ea07bfd1

Five ways to draw an edge. Mind the difference: `--` is an edge of an *undirected class*, while `<-->` is a *directed* edge that may point either way. In Winter's games neighbours are nearly always the second.

## pattern
at: 134-159
sym: pub struct Pattern {
kind: purpose
concepts: pattern
hash: edb1945d579b

What stands between `{` and `}`, in the order written. `late_items` come after `---` and can only be `def` and `yield`.

## element
at: 191-218
sym: pub struct Element {
kind: purpose
concepts: retype redirect
hash: fb7981bc8f64

One form for four meanings: `x` alone is a mention, `x:T` something new, `x:T<y>` a cast in a pattern and a retype in a rewrite, and `x:T<y, z>` a merge. Which it is depends on where it stands, and is for the checker to say.

## sequence
at: 378-480
sym: pub enum Sequence {
kind: usage
concepts: sequence
hash: 69e0504bc297
up: e9692bd7

All of the language of `exec`, with an example for each. `Apply` has the ways to apply a rule: `R`, `?R`, `[R]`, `[?R]`, `$[R]`, `$3[R]`. What each does when run is in [[crates/winter-graph/src/rewrite.rs#sequences]].

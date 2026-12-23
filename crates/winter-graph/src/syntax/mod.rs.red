Notes on reading rule files.

## file
at: file
kind: overview
concepts: rule graph-model
hash: bf6adb2e5402
up: 384ca4dd

The way in for text. `syntax::load(path)` gives a tree of everything a file and its includes contain, to be passed to [[crates/winter-graph/src/check.rs#program-new]]. Inside, one file at a time goes through [[crates/winter-graph/src/syntax/lexer.rs#file]] (letters to tokens) and [[crates/winter-graph/src/syntax/parser.rs#file]] (tokens to a tree). [[crates/winter-graph/src/syntax/load.rs#file]] follows the includes. The tree is described in [[crates/winter-graph/src/syntax/ast.rs#file]].

This stage knows only the *shape* of the language. Whether names exist and types fit is for the checker.

## position
at: 12-40
sym: pub struct Position {
kind: invariant
concepts: lint
hash: 77a37dfa871c
up: 61dd46f2

Lines and columns begin at 1 and count characters. The linter gives editors what they want: from 0, in UTF-16 units ([[crates/winter-lint/src/lib.rs#place]]). Do not mix the two.

A `Name` carries its position everywhere, through the tree and into the checker, so any later mistake can point at the word. `Deref` lets it be used as a `str`.

## error
at: 50-66
sym: pub struct Error {
kind: usage
hash: 737a8c1f5527
up: 0405db7a

One type for all mistakes, in reading and checking. `at` is empty only when the first file cannot be read. Printed, it is `file:line:column: problem`, which editors and terminals can open. The linter turns it into an underline ([[crates/winter-lint/src/lib.rs#to-place]]).

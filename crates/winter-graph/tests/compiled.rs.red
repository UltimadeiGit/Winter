Notes on the tests for compiled rules.

## file
at: file
kind: overview usage
concepts: compiled-rule
hash: 1ffe37565d58

Rules run as Rust, compared with the same rules interpreted: the graph as bytes, what was emitted and every error, after each step. `fixtures/meaning.grg` is the one that GrGen was asked about ([[crates/winter-graph/tests/rules.rs#file]]). `fixtures/sums.grg` has every kind of expression and statement that there is Rust for, and the places where it must hand over: null, a division by zero, recursion, a loop whose body deletes what it goes through.

The Rust is in the repository (`fixtures/meaning.rs` and `sums.rs`), so that a change to what is written can be read in a diff. After one, make them again as [[crates/winter-graph/examples/write_rust.rs]] says. Until then `writes_the_same_rust_as_before` fails.

When you add a kind of expression to [[crates/winter-graph/src/write.rs#file]], use it in `sums.grg` as well.

## changed
at: 124-146
sym: /// What was compiled is only used where
kind: purpose
concepts: compiled-rule
hash: 611242bb628c
up: f43df0c3

The promise that a changed rule file always counts ([[crates/winter-graph/src/compiled.rs#with-compiled]]).

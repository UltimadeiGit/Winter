## file
at: file
kind: overview usage
concepts: compiled-rule
hash: 52640cd51096

Shows the Rust for a rule, and makes that for the tests ([[crates/winter-graph/tests/compiled.rs#file]]). In a real program a `build.rs` does this ([[crates/winter-graph/src/compiled.rs#file]]).

It is an example and not a test that overwrites its own file, as Rust that doesn't compile would keep the test from being built.

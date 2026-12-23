Notes on the values that attributes, variables and arguments hold.

## file
at: file
kind: overview usage
concepts: attribute rule-parameters
hash: ab74fcb8c6ff

One type for everything a rule can handle. Text and arrays are behind an `Arc`, so copying any value is quick.

From Rust, make them with `.into()`: `3.into()`, `true.into()`, `node.into()`. Read them with a pattern: `let Value::Int(n) = *value else { ... }`. There are no methods for it, since the right thing to do with the wrong kind depends on the caller.

## from
at: 26-41
sym: impl From<&str> for Value
kind: pitfall
concepts: attribute
hash: 436790d3de7a
up: bc899c6f

**Only `i32` and `f64` convert.** An `f32`, `u32` or `usize` does not compile, which is a help. This does compile and is wrong: `1.into()` for a `double` attribute gives `Int(1)`. Nothing complains until a rule uses it in a sum ([[crates/winter-graph/src/graph.rs#values]]). Write `1.0`.

Enums have no conversion. Use `model.enum_item("Kind", "SHEEP")`.

## equality
at: 7-24
sym: pub enum Value {
kind: invariant
hash: 249ba161188c
up: 9ef773a3

`==` on values is what `==` means in a rule. A node equals a node if place and generation agree, whatever graph they are from ([[crates/winter-graph/src/graph.rs#ids]]). `Int(1)` is not equal to `Double(1.0)`. The checker prevents that comparison in rules by converting first. Rust code has to take care itself.

## file
at: file
kind: overview
concepts: lint
hash: 58f132cc7b03
up: 3154d427

Works out what every name in a set of rules refers to, for hovering and going to a definition ([[crates/winter-lint/src/lib.rs#meaning]]).

The checker in winter-graph also resolves names, and could not be used here: it stops at mistakes, and keeps slots and numbers rather than where things were written. This walk **never fails**. A name that means nothing is left out, as an editor needs answers most while a file is half typed.

The price is a third reader of the syntax tree, beside the checker and [[crates/winter-lint/src/lints.rs#file]]. New syntax has to be added to each. The compiler reminds you of a new kind of item, as the `match`es are complete, but not of a new field where the pattern has `..` in it.

## symbols
at: 41-45
sym: pub struct Names
kind: invariant
hash: e934976f0955

Two lists that have to agree. `symbols` has each declaration by its place. `mentions` has each use, with the place of its declaration. A place is the key because names repeat: two rules can each have an `a`.

A declaration is a mention of itself. That is what makes hovering over `rule Over` work, and why the extension has to filter it out when asked for references without the declaration.

## resolve
at: 56-68
sym: pub fn resolve
kind: rationale
hash: 64a2bbafc31f

It reads everything **twice**. A `for` over the matches of a rule reads names from that rule (`m.a`), and the rule may be further down the file. The first pass fills `matches` with the names in every rule; its mentions are thrown away, and the second does the real work. Symbols are keyed by place, so finding them twice does no harm.

## locals
at: 163-168
sym: fn declare
kind: runtime
hash: 1c1232d2ca0c
up: 134169e1

Scopes are a stack of maps, searched from the innermost out (`local`), as in the linter ([[crates/winter-lint/src/lints.rs#declare]]). Each local keeps its type if known, so that `a.v` can be followed to the attribute `v` of `a`'s class or of what it derives from (`fn attribute`).

If the type is not known, nothing is said about the attribute, and nothing goes wrong.

## expr
at: 479-556
sym: fn expr
kind: runtime
hash: 892869eba90f

Does two jobs at once: it notes every name in an expression, and returns the type so that the next `.` can be followed. Only types that could lead to attributes matter, so numbers and the like come back as `None` and need no care. An attribute whose owner has no known type is simply not mentioned ([[#locals]]).

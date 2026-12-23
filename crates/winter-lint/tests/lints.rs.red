## file
at: file
kind: overview
concepts: lint
hash: f698b9fee625
up: db5bb714

What the linter says, on small pieces of rules held in memory. **What GrGen refuses was found by giving it the same text**, says the header: keep to that when you add a `differs` lint.

A template for your own:

1. `found("rule ...")` gives `lint:line:start-end` for everything but hints, and `hints(...)` the texts of the hints.
2. Each starts with `#using "m.gm"`, so your first line is line 1, counting from 0.
3. `MODEL` has a class of each awkward kind: `C` is const, `U` is an undirected edge, `Nothing` is abstract with no children.

The most useful test when you change something is `says_nothing_about_what_is_fine`. A linter that cries wolf gets turned off. `a_mistake_does_not_cause_others` guards the checker rather than the linter ([[crates/winter-graph/src/check.rs#file]]).

The files live in a folder `nowhere` that does not exist, which is why paths have to be tidied without the disk ([[crates/winter-lint/src/lib.rs#tidy]]).

## file
at: file
kind: overview
concepts: graph-model
hash: 912e2c2ef172

Reading files and building models: what the parser gives, how classes inherit, and what is refused.

A template for two things:

- **A mistake in a model.** `mistake("node class ...")` gives the message with its place, such as `test.gm:1:22: 'B': there is no class with this name`. Compare all of it when the place matters, and part of it when it does not.
- **A new kind of declaration.** Add it to `fixtures/town.grg` and count it in `reads_every_kind_of_declaration`.

`town.grg` is for the parser only. It uses a global variable that is declared nowhere, so `winter check` refuses it. Do not borrow it for a test that runs rules: use `meaning.grg` ([[crates/winter-graph/tests/rules.rs#file]]).

## shared-slots
at: 70-80
sym: Inn has both
kind: invariant
concepts: inheritance
hash: 8e6572373306

Guards what makes attributes fast. A class puts each inherited attribute in the slot its parents use, so a rule compiled for `House` reads the right value from an `Inn` without looking at the class ([[crates/winter-graph/src/model.rs#file]]).

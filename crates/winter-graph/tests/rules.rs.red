## file
at: file
kind: overview
concepts: rule
hash: e9f38ee7ac79

What rules mean, tested by running them. Two of the tests compare the engine's output with text that GrGen 8.6 printed for the same rules. **Those texts decide what is right.** If one of them fails after your change, change the engine and not the text.

A template for your own:

1. Put a rule in `fixtures/meaning.grg` that prints what it found with `emit`.
2. Try it: `winter graph crates/winter-graph/tests/fixtures/meaning.grg Chainlet YourRule`.
3. Add its name to the list in [[#as-grgen]] and what GrGen prints to `meaning.txt`. If you have no GrGen to ask, write a test of its own instead, so that the text stays GrGen's.

For something short, `syntax::parse` takes rules from a string: see [[#long-sequence]].

## as-grgen
at: 10-34
sym: fn means_the_same_as_in_grgen
kind: invariant
concepts: match-order
hash: a2b064933601

The whole output is compared, order included. So this test also fixes *which* match is found first, which no rule file states and many come to rely on. Making a search faster by another order fails here, and should: games would play out differently from the same seed.

The rules run on one graph, one after another. Adding a rule in the middle can change what all later ones print.

### deeper
`meaning.grg` says that the text was written by GrGen 8.6 itself. I had no GrGen to run, so I have only seen that the engine agrees with the text.

## copy
at: 36-50
sym: fn a_copy_develops_like_the_original
kind: invariant
concepts: snapshot
hash: 83583cfc4829

A snapshot with a **fresh** engine goes the same way as the original with a used one. This is what looking ahead relies on, as in redraw. Here the used engine had run only `Chainlet`, which searches for nothing. An engine that has searched before can find another match first: see [[crates/winter-graph/src/engine.rs#file]].

## records
at: 73-97
sym: fn records_nested_matches_and_no_leftovers
kind: invariant
concepts: recorded-causes
hash: bb792ae13dbd

The counts are the point: 7 for a chain of four things and the three ropes between them, matched by a pattern that uses itself, and 9 for a star. What was tried and dropped, or only looked at by a `negative`, must not be in the record. If it were, a game that shows why something happened would blame bystanders.

## long-sequence
at: 140-163
sym: fn long_sequences_fit_on_the_stack
kind: rationale
concepts: sequence
hash: a8d8c77c87ad
up: e9692bd7

3,000 rules in a row, joined by `;>`. Read as a tree, that is 3,000 levels deep, and following it level by level once used up the stack. The engine now goes along such a chain in a loop ([[crates/winter-graph/src/rewrite.rs#sequences]]).

It is also the shortest example here of a program made from strings.

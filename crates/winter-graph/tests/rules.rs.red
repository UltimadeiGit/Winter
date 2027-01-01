## file
at: file
kind: overview
concepts: rule
hash: ad6c4aeb2fd8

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

## sums
at: 609-633
sym: fn sums_come_out_the_same_everywhere
kind: invariant
concepts: computation
hash: c0ecac1381a7
up: e106321b

The number at the end is what [[crates/winter-graph/src/rewrite.rs#sums]] came to when this was written, to the last bit. Each round goes into the next, so that one bit anywhere is seen. If it fails on one computer only, something there still uses the system's sums. If it fails everywhere, `libm` has changed, and **whatever was recorded before will go another way**: that is a decision, and not a number to put right.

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
up: 72514bb4

3,000 rules in a row, joined by `;>`. Read as a tree, that is 3,000 levels deep, and following it level by level once used up the stack. The engine now goes along such a chain in a loop ([[crates/winter-graph/src/rewrite.rs#sequences]]).

It is also the shortest example here of a program made from strings.

## trace
at: 463-575
sym: fn a_trace_tells_the_steps_and_changes_nothing
kind: invariant usage
concepts: recorded-causes subgraph
hash: 5d1dc11729c0
up: 7d59c397

Runs one program twice from seed 7, once with a trace and `on_step` and once without, and compares the graphs node by node, graphs inside included (`describe`). The program has what tends to differ between the fast and slow ways of applying a rule: an `eval`-only rule, a random `$2[Spawn]`, a deletion, and an `in`.

The expected trace is written out in full, so that its order is fixed: `Fired(Main)` first, as `Main`'s own rewrite comes before its `exec`; `Stage("seed")` as a step with one firing and its argument; `Never` as a step with `count 0`; and `entered` ... `left` around the inner steps, whose firings say they are one graph deep. Why steps come last is in [[crates/winter-graph/src/engine.rs#event]].

If this fails after a change to matching, the first thing to look at is whether the *graphs* still agree. The trace lines change with the match order (how many `Grow`s, whether `Cull` found one), and may be rewritten if the graphs agree.

## shortcuts
at: 635-642
sym: /// A pattern in which this is a condition
kind: invariant rationale
concepts: search-plan match-order random
hash: 5bb89a603d33
up: 3b80e9b5

The tests from here on compare a shortcut with the long way, without needing a second engine. **A condition with `random()` in it switches the shortcuts off** ([[crates/winter-graph/src/code.rs#quiet]]), so adding one that always holds gives the same rule done the long way:
- `what_is_rare_is_found_in_the_usual_order` plays seven rules over a graph that keeps changing, and compares every first match and the order of all of them. It fails if candidates are sorted wrongly, or if a search forgets where to carry on ([[crates/winter-graph/src/engine.rs#run-from]]).
- `a_shorter_search_draws_as_many_random_numbers` does the opposite: the shortcuts must stay off here.
- `a_quick_condition_means_the_same` tries conditions with zeros, infinities and NaN ([[crates/winter-graph/src/flat.rs#file]]).

I broke the engine in six ways to see that one of them notices each. If you add a shortcut, add a pattern to `RARE` or a condition to the list.

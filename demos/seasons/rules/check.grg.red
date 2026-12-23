Notes on check.grg: a second island, small enough to run in GrGen itself.

## file
at: file
kind: overview purpose
concepts: rule sequence
hash: 3d848e27ff08
up: 471bbdc8

Proof that Winter's engine and GrGen agree. `Go` builds an island of 49 plots, lets two years of 60 seconds pass (1,200 ticks) and prints eight totals. [[rules/check.txt]] is what GrGen 8.6 printed. The test `two_years_go_as_they_do_in_grgen` ([[src/world.rs#tests]]) wants the same text from Winter, to the last digit.

`#include "seasons.grg"` brings in the real rules, so there is no copy that could fall behind.

**Any change that affects these totals breaks this test**, as it should: check.txt then no longer describes these rules. The cure is to run `Go` in GrShell again and keep what it prints, not to paste in what Winter prints. (Curing the double spending of sap in Lengthen, for one, changes the water from 23.97 to 23.99: see [[rules/seasons.grg#grow]]. Curing it in [[rules/seasons.grg#fork]] alone changes nothing here, as no plant on this small island forks with too little sap for all its tips.)

## build
at: 4-11
sym: rule Zero
kind: runtime
concepts: sequence condition
hash: bc3d44eac395
up: 16aa701c

What [[src/world.rs#lay-out]] does in Rust, done with rules, as GrShell has no Rust to call:
- **Row** uses `::plots` as a loop counter and works out a place from it, seven to a row. It is applied 49 times.
- **JoinAll** compares every plot with every other and joins those less than about 2.1 apart. The first condition keeps each pair from matching twice.
- **Lamps** and **Seeds** go by exact coordinates. Comparing doubles with `==` is safe here because they were made from whole numbers.

## totals
at: 12-17
sym: rule Sum
kind: runtime pitfall
hash: bd3d0a984cb8
up: 9591ba92

Adds up the island in the global sums of [[rules/seasons.grg#globals]], so the names mislead: at this point `::plots` is water, `::warm` is heat, `::cold` is how far the ground has sunk, `::depth` is the plants' heights and `::below` their sap.

`level` at the end has the width of every rift added to it.

## go
at: 18-19
sym: rule Go
kind: usage
concepts: sequence all-bracket
hash: 8444c601b026

The whole test as one sequence. `Row[49]` and `Tick[1200]` repeat a rule that many times. `[JoinAll]`, with the brackets outside, applies it to all matches at once. They look alike and mean different things.

The random numbers of the two engines differ. The test can only work because they only set the angles of stems, and those aren't in the totals.

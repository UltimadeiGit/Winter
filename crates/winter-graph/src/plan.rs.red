Notes on the planner: in what order the parts of a pattern are looked for.

## file
at: file
kind: overview rationale
concepts: search-plan match-order
hash: edecad4c20a5
up: bffe99b2

Turns a pattern into a list of steps for [[crates/winter-graph/src/engine.rs#run]]. The same pattern can take 3 steps or 3 million, depending on where the search begins, so this file decides the speed of the rules more than any other.

It has two aims that pull apart: **be quick**, and **find the same match first as GrGen would**, since rules come to rely on that. The compromise is in [[#plan]]: follow GrGen's order unless it looks slow.

How it works: [[#search]] builds a plan greedily, asking [[#cheapest]] for the best next step, and [[#take]] to add it. After each, [[#settle]] adds everything that has become free, such as conditions. [[#rare]] then makes the first step shorter without changing what is found. Two things that are easily got wrong here are in [[#cast-fault]] and [[#absence-ready]].

## steps
at: 15-92
sym: pub(crate) struct Bind {
kind: purpose
concepts: search-plan
hash: 047f78c2ec33
up: a7fbd01c

The vocabulary of a plan. A pattern like `a:Star -o:On-> p:Plot; if { p.wet > 0; }` might become: `Lookup` every `On` edge, `Ends` to get `a` and `p`, `Check` the condition.

A `Bind` is an element to be reached by a step. `known` says that it has been found already, so the step must only *compare*. If `known` is wrongly true, the engine compares with an empty slot and finds nothing, in silence.

`ends` in `Follow` is 0 for a node's outgoing edges and 1 for incoming, the same numbers as in [[crates/winter-graph/src/graph.rs#slots]].

`needs` in `Absence` is what must exist for the pattern inside to match at all ([[crates/winter-graph/src/engine.rs#absence-panic]]).

## still-suits
at: 122-169
sym: pub(crate) struct Plan {
kind: runtime
concepts: search-plan
hash: f5ec99ec80e8
up: da77cebf

A plan remembers what it was based on: how many nodes and edges there were, and how many elements each `Lookup` would go through. It still suits the graph if each of those is within a factor of 3, give or take 16. The 16 stops tiny graphs from being planned again for every node added.

When this is asked is decided by [[crates/winter-graph/src/engine.rs#planned]], and it is not every time.

## rare
at: 193-254
sym: /// The only elements that the first step can go on from
kind: rationale invariant runtime
concepts: search-plan match-order
hash: 4869c836b07b
up: 2e129b28

`p:Person -:Carries-> b:Bag -:Contains-> k:Key` begins with every `Carries`, as that is what is written first, even if there is one `Key` in the world. Beginning with the key would be far quicker, and would find the matches in **another order**, which rules rely on. [[#plan]] only takes that liberty when a search looks slow.

This gets both. Go from the key *back* along the links of the pattern to the `Carries` edges that could lead to it, sort those into the order the `Lookup` would reach them in, and try only them. The search itself is unchanged, so it finds the same in the same order.

**If one match is enough, the first few places are tried before any of this** ([[crates/winter-graph/src/engine.rs#matches]]). A rule that is applied until nothing is left (`Settle*`) asks for its first match again and again, and mostly it is right there. Listing every candidate each time made that quadratic as soon as the rarest class had at most a quarter as many as the first: with 6,400 small nodes that each point at one of 400 others, each took 17.7 µs to find, and takes 1.3 now. As many are tried as there are of the rarest class (`nth` gives them one by one), since listing would look at that many at least. So at worst both together cost about twice the listing (inferred).

`rare` (the function) finds the ways back once, when the plan is made: a walk through the pattern's links from the first element outwards, so each way is the shortest. Which class is rarest is asked at each search, as that is cheap and changes all the time.

It is only worth it sometimes, and `rarest` says when:
- There must be at least 8 to look through, and the rarest class must have at most a quarter as many. Both numbers are guesses that worked, not the outcome of trying many.
- The way back may pass something with thousands of edges. So it gives up after looking at as many edges as the `Lookup` would have elements, and at worst the search costs about twice what it did.

It leaves out candidates that the search would have rejected, and with them the conditions asked on the way. So the pattern must be quiet ([[crates/winter-graph/src/code.rs#quiet]]). It is run by [[crates/winter-graph/src/engine.rs#run-from]].

## plan
at: 335-401
sym: fn plan(
kind: rationale invariant
concepts: match-order
hash: 13b058371557

Where to begin, and what goes last.

**Begin with the first edge written**, as GrGen does, if nothing in the pattern is joined to something known already (a parameter, or an outer pattern). Only if the work expected is over `SLOW` (2,000) are other starts tried, for patterns of up to 16 elements, and one must be at least twice as cheap to be chosen. So the order in which you write edges matters, and **a rule can begin to find another match first when the graph grows past that point**.

**Nested patterns come last**, after every element and condition of the outer one, in the order written. An `iterated` can therefore never take an element the outer pattern needs. `yield` blocks come after those. Negatives are not here: they are put in as early as possible by [[#settle]].

## search
at: 403-433
sym: fn search(
kind: runtime
concepts: search-plan
hash: 3bd61227fe42

One whole plan from one starting point, with an estimate of its cost. `width` is how many partial matches are expected at this moment and `work` the sum of the widths so far. If an attribute says outright which element something is (`if { a == b.friend; }`), that beats any start, even the first edge.

It is greedy: it never takes a dear step now for a cheaper one later.

## cast-fault
at: 454-469
sym: fn bind(
kind: rationale invariant
concepts: retype
hash: 9d04f16b6b7f

**An edge may be drawn to either name of a node that has two**, and both of these find the same:

```
a:T; x:A<a>; x -e:E-> c:C;
a:T -e:E-> c:C; x:A<a>;
```

In the first, the edge touches `x`, which is `a` seen as an `A`, and the plan gets there before `a` has been found. A cast finds nothing by itself: it only looks at something found already. So `origin` goes back to what is behind the cast, the step binds *that*, and [[#settle]] adds the cast right after. Were `x` given to `bind` as it is, the step would have to say `known`, and compare with an empty slot.

What may be the same (`hom`) is looked up for the origin too, so name `a` in a `hom`, not `x`.

## cheapest
at: 480-561
sym: fn cheapest(
kind: runtime rationale
concepts: match-order
hash: 67c314810160

The best next step. The numbers are costs in "elements to go through":

| step | cost |
|---|---|
| look at a known element as another class (`Cast`) | 0 |
| an attribute says which it is (`Take`) | 0.1 |
| the nodes of a known edge (`Ends`) | 0.2 |
| edges of a known node (`Follow`) | [[#fan-out]] |
| all elements of a class (`Lookup`) | only if nothing else is left |

The last line is a rule and not an estimate, for the reason in the comment: starting afresh might be quicker, but then the first match would depend on what else is in the graph. Among lookups, edges go first in the order written, then nodes in the *opposite* order. That looks arbitrary, and is what GrGen was seen to do. The test against GrGen's own output ([[crates/winter-graph/tests/rules.rs#file]]) fails if you tidy it.

## fan-out
at: 563-579
sym: fn fan_out(
kind: runtime
hash: 51dc54598190

A guess at how many edges a node has of the right kind: edges of the class divided by nodes of the near class, and a tenth of the average number of edges per node, for having to pass over the wrong ones. If the far end is known already, at most 0.5, as the step is then more of a test.

It is an average. A graph in which one node has 10,000 edges and the rest have 1 will be planned badly, and there is no way to say so but to write the edges in another order.

## take
at: 592-697
sym: fn take(
kind: runtime
concepts: search-plan
hash: 3e116b7f8490

Adds one step and marks what it finds as known. The subtle part is `Follow`: if a condition can be decided from the edge alone, the step is split into `Follow` (to the edge only), the check, and `Beyond` (to the node). That saves visiting nodes for edges that fail anyway.

A link from a node to itself is dealt with by hand in `Follow` and `Ends`: the second end is marked `known`, so that it is compared and not locked twice, which would fail.

## settle
at: 709-773
sym: /// Does everything that has become possible
kind: runtime invariant
concepts: condition negative
hash: 24867bb18d36
up: 90d8f5fa

After each step, add everything that costs no searching: casts, `def` variables, "same class as" tests, conditions, then negatives. The order matters: a condition may read a variable, and a negative is the dearest.

**This is why conditions are split at `&&`** by the checker ([[crates/winter-graph/src/check.rs#split]]): each half is put in as soon as *its* elements are known. A condition with `||` cannot be split and waits for everything it mentions. If a rule is slow, look there first.

`random()` is a condition like any other, with a surprising result: [[#random-once]].

## random-once
at: 749-755
sym: for (i, check) in pattern.checks.iter()
kind: pitfall
concepts: random all-bracket condition
ask: activity:predict-coin
hash: 36dabdf66672

**`random()` in a condition is asked as early as possible, not once for each match.** In `if { random() < 0.5; }` nothing needs to be found first, so it is asked once, before the search. Splitting at `&&` makes the same of `if { a.v > 0 && random() < 0.5; }`. On 1,000 nodes, `[R]` with either finds all 1,000 or none. Measured on ten searches: 1000, 0, 0, 0, 0, 0, 1000, 0, 1000, 0.

To have a chance for *each* match, let the number depend on what must be found last: `random() < b.chance`, or `random() < 0.5 + 0.0 * b.v`. Anything that mentions `b` waits for `b`.

A rule of the first kind that is run with `[ ]` is all or nothing: a fire that spreads this way lights every tile beside it at once, or none. The war in [[redraw:rules/redraw.grg#war]] was like that too, until its chance was made to depend on both plots. Whether GrGen does the same has not been checked.

A rule that is run once for each thing, as `Wander(g)` is by `Stroll` in Leadlight, has a chance for each and is right.

## absence-ready
at: 778-819
sym: /// Whether everything a nested pattern refers to
kind: pitfall invariant
concepts: negative
hash: 22dc0877203d
up: ef9b7608

A `negative` may only run once every outer element it refers to has been found. `mentions` collects those: ends of edges, conditions, casts, arguments, and the same for patterns inside it.

The outer elements in the `mentioned` list of the negative itself count as well. One named alone, as in `negative { a; b:A; }`, is in no edge and no condition, so `mentions` does not give it, but the engine has to lock it before the search inside ([[crates/winter-graph/src/engine.rs#absence-panic]]). Whoever adds a new way to refer to an element must add it to `mentions` too.
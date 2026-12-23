Notes on the model: what knitting is made of, as nodes and edges.

## file
at: file
kind: overview
concepts: graph-model yarn-conserved
hash: 59ce1472159f
up: 97a13a4e

The vocabulary for knitting. Read it as three layers:
- **Yarn** ([[#stitch]]): stitches, and the thread that runs through them.
- **Cloth** ([[#row]], [[#cloth]]): stitches grouped in rows, and rows in a cloth. This is what lets a rule ask "how far out is this?" without counting.
- **Who has it, and what holds it up** ([[#holders]], [[#flower]]).

Places, colours and shapes are not here. A rule never needs to know where a stitch *is*, only what it hangs from. Where it is drawn is in Rust ([[src/world.rs#stitch-struct]]), and [[concept:two-copies]] says how the two are kept in step. The rules are in [[rules/selvedge.grg]].

## stitch
at: 3-7
sym: node class Stitch
kind: purpose invariant pitfall
concepts: node-class edge-class loose-end winding
hash: e2f786664678
up: 540f82ba

One bit of yarn, for the whole game. Its state is its edges:

| Where the stitch is | `Then` to | `Hangs` to | `In` to |
|---|---|---|---|
| in a cloth | the one worked before it | the one below it (or the edge it was cast on to) | its row |
| in a ball | the one wound before it | nothing | nothing |

`Then` points **backwards**, from newer to older, in both. So the end of a thread is the stitch no `Then` points to, and the graph marks it with `Tip` or `Winds` so that no rule has to search for it.

**Pitfall:** `n` and `dye` are written once, by [[src/world.rs#add]], and never read again, by any rule or by Rust. Rust finds a stitch's number from its node through a map, and keeps the dye in a struct of its own ([[src/world.rs#stitch-struct]]). So changing `dye` in a rule would change nothing on the screen. They look like labels, for reading a graph by eye (inferred).

## row
at: 9-12
sym: // How far a row
kind: purpose invariant
concepts: reach
hash: 1c4443dcb045
up: 360cad2d

`reach` is how many rows lie between this one and something solid. It is the one number behind "plain knitting sags". Rows of the land have 0, simply because nothing sets it: [[src/world.rs#add]] leaves the default. A new row gets one more than the row it is worked on to ([[rules/selvedge.grg#next-row]]), and a flower sets it back to 0 ([[rules/selvedge.grg#bloom]]).

It is **not recounted**. If what held a row up goes away, the rows beyond keep the number they were given. There is one way to see it: cast on from the middle of a joined bridge, which counts as solid, then pull the bridge's own end back in. The bridge is no longer joined, and the branch still reaches as far as it did (tried with the rules: 12 rows of plain, before and after).

## cloth
at: 14-23
sym: // The last is for the end
kind: purpose invariant
concepts: loose-end joined pattern-number
hash: 464ce21b0179
up: 3c5488e7

A `Cloth` is anything knitted in one go: an island, a hat on a tree, a bridge. It has two marks into the knitting: `Tip`, the last stitch, and `Last`, the row that stitch is in.

- `loose` is the design in one word. Trees and knolls are loose, and so is all you knit. Islands, sea, hills and sky are not, until the end ([[rules/selvedge.grg#loosen]]).
- `bound` means that its far end is joined to other land ([[concept:joined]]).
- `pattern` is only right for what was knitted during play. The cloths there at the start never have it set, so they all say `plain`, the first of the enum. That is harmless, as only [[rules/selvedge.grg#bloom]] reads it.

An empty cloth is not deleted. Its rows go one by one ([[rules/selvedge.grg#bare]]), and the node stays, with no `Tip` and no `Last`, so [[rules/selvedge.grg#pull]] can't match it. After the last pull all 42 are still there. Rust relies on that, as it numbers cloths by their place in a list ([[src/world.rs#cloth-struct]]).

The enum's order is written out again in Rust: [[concept:pattern-number]].

## holders
at: 25-29
sym: // Whoever has yarn
kind: purpose rationale
concepts: inheritance winding
hash: 0583384e6bb3
up: 6f1f9c67

You and the moth are both a `Holder`, so that [[rules/selvedge.grg#pull]] and the others are written once and work for either. "The moth eats your bridge" is the same rule as "you pull your bridge back", with another first argument ([[src/world.rs#pull]]).

`Winds` goes from a holder to the **outermost** stitch only. The rest hang on behind it by `Then`. So a ball of 30,000 stitches is one edge from its holder, and taking the next one costs the same however big the ball is.

## flower
at: 31-32
sym: node class Flower;
kind: purpose
concepts: reach
hash: 787984e4c735
up: 43d27ab0

A flower that has grown `Holds` one row. There are 27, made at the start and never deleted ([[src/land.rs#flowers]]). An edge does well here because of what happens when the row goes: deleting a node takes its edges with it, so the flower is free again, and no rule has to say so. Rust notices the missing edge in [[src/world.rs#settle]].

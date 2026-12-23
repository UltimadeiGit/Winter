Notes on Selvedge's README: where to begin.

## file
at: file
kind: overview
concepts: yarn-conserved loose-end
hash: 7681fd428611

Selvedge is a game whose whole world is one kind of thing: a stitch. Land, sea, sky, trees and bridges are 33,798 `Stitch` nodes in a graph ([[rules/selvedge.gm]]), and twelve short rules ([[rules/selvedge.grg]]) let you take them apart and put them together elsewhere. Every other part of the game follows from two facts: no rule makes or destroys a stitch ([[concept:yarn-conserved]]), and only the last stitch worked can be pulled ([[concept:loose-end]]).

**To learn it, follow the path [[path:how-selvedge-works]].** It goes from playing, through the rules, to adding a pattern of your own.

If you would rather explore:
- the vocabulary: [[rules/selvedge.gm]], then the laws: [[rules/selvedge.grg]];
- where Rust and the graph meet: [[src/world.rs]];
- the land as it begins: [[src/land.rs]];
- playing it, stitch by stitch: [[src/game.rs]];
- how it is made to look like wool: [[src/look.rs]] and [[src/wool.wgsl]].

## patterns-table
at: 10-15
sym: | Pattern | What it does |
kind: purpose
concepts: reach pattern-number
hash: 0580e79e1063
up: 6ac335a0

Behind the four words are two numbers each, in two languages. **Reach**, in rows, is in the rules ([[rules/selvedge.grg#reach]]). **Cost**, in stitches a row, is in Rust ([[src/look.rs#row]]):

| Pattern | Reaches | Costs a row | What it is for |
|---|---|---|---|
| Plain | 12 rows, 3.4 m | 7 | gaps of about 3 m |
| Rib | 24 rows, 6.7 m | 7 | the 3.2 m cliff at x = 36 |
| Lace | 4 rows, 1.1 m | 4 | nothing, until flowers hold it up |
| Cable | 60 rows, 16.8 m | 11 | the 12 m gap at x = 70 |

A row is 0.28 m deep (`GAUGE` in [[src/world.rs#gauge]]).

## yarn-and-thread
at: 32-37
sym: rules/selvedge.gm
kind: invariant pitfall
concepts: yarn-conserved
hash: a233dbdf16ed
up: ed3c2e20

33,798 is right: it is what `World::count` gives at the start and at the end ([[src/world.rs#count]]). The game's story, and the first line of [[src/main.rs]], say the land is **one long thread**. In the graph it isn't, at first. Each of the 42 cloths there at the start (9 islands, 4 trees, 2 knolls, 9 hills, and sea and sky in 9 parts each) has a thread of its own. They become one only as you wind them up: [[rules/selvedge.grg#pull]] joins each stitch you take to the last one you took.

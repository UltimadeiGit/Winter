Notes on seasons' README: where to begin.

## file
at: file
kind: overview
concepts: season-by-place repeatable-future
hash: 5e693a499c4b

seasons is a small island that runs by itself. Ten times a second, a tick of 41 rules moves light, heat, water, strain and sap about, and floating gardens, ways through, chasms and a mirror of the future come out of that. You are one node in it. Compared with redraw, there is more simulation in the rules, and a second copy of the world on another thread.

**To learn it, follow the path [[path:how-seasons-works]].** It follows one lamp, from the button you press to what it changes in the mirror.

To look around instead:
- see it first: [[demo:a-year-from-one-spot]], [[demo:through-a-fold]], [[demo:into-the-mirror]];
- the rules, where the island's laws are: [[rules/seasons.grg]], with their vocabulary in [[rules/seasons.gm]];
- the drawing you can edit: [[island.txt]];
- two worlds on two threads: [[src/flow.rs]];
- your body and the picture: [[src/game.rs]].

## what-happens
at: 15-30
sym: ## What happens, and why
kind: overview pitfall
concepts: season-by-place
hash: 40e47af0adda
up: 7731b752

Where each line of the table lives in the rules:

| Season | Look at |
|---|---|
| Spring | [[rules/seasons.grg#swell]], [[rules/seasons.grg#float]], [[rules/seasons.grg#lift-off]] |
| Summer | [[rules/seasons.grg#warm]], [[rules/seasons.grg#gather]] |
| Autumn | [[rules/seasons.grg#tire]], [[rules/seasons.grg#tear]], [[rules/seasons.grg#crack]] |
| Winter | [[rules/seasons.grg#condense]], [[rules/seasons.grg#level]], [[src/game.rs#mirror-window]] |

Two sentences don't quite hold. "Standing on dry ground strains it": the rule looks at how much autumn there is, not at how dry it is ([[rules/seasons.grg#tire]]). And "two are always mixed" is true but for the moment when a season is exactly at its height ([[rules/seasons.grg#season-fn]]).

## how-it-runs
at: 32-37
sym: ## How it runs
kind: overview
concepts: repeatable-future two-clocks
hash: 5adcadd457ae
up: 1168b00e

This is the design in five sentences, and [[src/flow.rs#file]] is all of its code. "If nobody interferes" includes *standing about*: the forecast is of an island without you ([[src/flow.rs#look-ahead]]). It also starts over once a minute without your changing anything ([[src/flow.rs#refresh]]).

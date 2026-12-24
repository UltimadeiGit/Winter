Notes on the numbers for how you move.

## file
at: file
kind: overview usage
concepts: season-by-place
hash: 179064b38f89
up: dfe66419

Read by [[src/game.rs#tuning]] and again whenever it's saved, so you can try values while you play. Everything here is about your *body*. How the island works is in [[rules/seasons.grg]], which needs a restart.

What the numbers come to: a jump at 7.0 rises v² / 2g, so 3.8 metres in spring, 1.9 in summer, 1.1 in autumn and 1.6 in winter. Between seasons it lies in between ([[src/game.rs#walk]]).

`sinking` works together with `DEEP` in [[src/game.rs#constants]]: 1.6 / 0.45 is 3.6 seconds.

A mistake made while playing is printed, and the last good values stay. The same mistake at the start stops the game.

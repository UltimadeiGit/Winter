Notes on the drawing of the island.

## file
at: file
kind: overview usage pitfall
hash: 18389210f303
up: aa600f28

The premade part of the world, read by [[src/world.rs#lay-out]]. A place is a digit for its height and a character for what is there. There are 901 places, 4 lamps and 38 seeds.

To change the island, edit this and **build again**. Unlike the rules, it's built into the program ([[src/world.rs#constants]]).

Easy to get wrong:
- Rows are counted from the first line below the comment, and every *second* one is shifted half a step to the right. Add one row at the top, and all the others swap sides. Add two.
- A place starts in an even column, counted from 0. One space too many at the start of a line spoils the whole row.
- `l` isn't `L`. A letter that means nothing is taken as empty ground, without a warning.
- Two lamps must be more than 12.25 metres apart to make a fold ([[rules/seasons.grg#gather]]). In a row of places that means at least seven steps. The two in the middle of the island are 12.21 apart, so those two never pair up.

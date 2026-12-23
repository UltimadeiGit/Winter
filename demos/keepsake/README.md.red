Notes on Keepsake's README: where to begin.

## file
at: file
kind: overview
concepts: shelf self-held-world
hash: 6db0dd3b9c7e

Keepsake is a puzzle game about one idea: a world that has itself in it. The README says how to play, and its second half lists what the engine does. That half is the shortest true account of the code, so read it twice: once now, once at the end.

**To learn it, follow the path [[path:how-keepsake-works]].** It goes from watching the game, through its two graphs and its rules, to changing a rule and adding one, in twelve steps.

To explore instead, start from one of these:
- what a world is made of, and what the shelf is: [[rules/keepsake.gm]];
- everything that can happen: [[rules/keepsake.grg]], 151 lines;
- how Rust builds the first world and reads all of them back: [[src/world.rs]];
- what your hands do, and the ending: [[src/game.rs]];
- how a world gets drawn inside itself: [[src/draw.rs]] and [[concept:drawn-again]];
- the print look: [[src/riso.wgsl]].

Three demos play the real game and take pictures: [[demo:a-rock-out-of-the-globe]], [[demo:the-press]] and [[demo:lift-yourself]].

## rules-of-play
at: 19-24
sym: What you take out of a globe
kind: purpose
concepts: power-of-nine
hash: 9557d386cae7
up: c871bd6e

Each of these three sentences is a few lines of code.
- "Nine times smaller" and "nine times larger" are `l - 1` and `l + 1` in [[rules/keepsake.grg#take-out]] and [[rules/keepsake.grg#put-in]], with the nine itself in [[src/world.rs#places-in-the-world]].
- "The two worlds go their own ways" is `copy` in [[rules/keepsake.grg#print]].
- "Nothing is ever too large to move" is true of what stands in a world that has itself in a globe. It isn't quite a law: a globe can't be taken out of a globe, and neither can something already nine times smaller ([[src/game.rs#under]]).

## what-the-engine-does
at: 29-43
sym: What the engine does
kind: overview
concepts: glass-number print-parts-ways drawn-again
hash: 8afe5614242d
up: 0cf2af36

Where each claim lives in code:

| Claim | Where |
|---|---|
| a globe has the number of its glass | [[rules/keepsake.gm#shelf]], [[rules/keepsake.gm#thing]] |
| going in is `here.place = g.inside` | [[rules/keepsake.grg#enter]] |
| taking and putting work on two graphs, which may be one | [[rules/keepsake.grg#put-in]] |
| the press is `copy(g.inside)` | [[rules/keepsake.grg#print]] |
| the end is an edge from you to you | [[rules/keepsake.grg#lift-yourself]] |
| three globes down and two worlds up | [[src/game.rs#view]], [[src/draw.rs#world]] |

"Some 3,000 to 5,500 instances" was measured again for these notes, in the pictures of a full play-through: mostly 2,700 to 5,700 while you play, with a peak of 6,448 at the end of a fall into a print. They drop to about 1,000 on the bare sheet at the end.

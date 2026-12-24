Ideas particular to Selvedge. General ideas about Winter and its rule language are in the engine's concepts: [[winter:concept:host-graph]].

## yarn-conserved
kind: concept
needs: winter:concept:rule
up: 1a66725b

**No rule makes or destroys a stitch. Yarn only changes places.** There are 33,798 stitches when the game starts, and the same number are in the blanket at the end.

The law isn't enforced by any check in play. It holds because of what is *missing* from [[rules/selvedge.grg]]: no rule has a new `Stitch` on its right side, and none deletes one. You can see that by reading 113 lines, which is one of the things rules are good for.

Much is built on it. A bridge costs exactly what it's made of, and is worth as much when pulled back. A stitch's index in a Rust list can be its name for ever ([[src/world.rs#stitch-struct]]). And the last picture can be designed before the first stitch is moved ([[src/land.rs#blanket]]). Tests count before and after ([[src/world.rs#count]]).

## loose-end
kind: concept
needs: winter:concept:negative
up: 9e140d44

**Knitting comes undone from the last stitch only, and only if nothing hangs from it.** Each cloth has one end, its `Tip`. Pulling takes that stitch and makes the one before it the end ([[rules/selvedge.grg#pull]]). A cloth is a *stack*: last in, first out.

The `negative` in `Pull` adds the puzzle. Cast a bridge on to a stitch, and everything worked before that stitch is stuck until the bridge is gone, though what was worked after it still comes off. So the order in which things can be taken apart is fixed by how they hang together, and nobody had to write it down. The great pull at the end has to follow it ([[src/game.rs#begin-the-end]]).

Example: pull 20 stitches off a tree, knit one stitch on to its new end. The tree won't give, until that one stitch is pulled ([[activity:predict-hanging]]).

## winding
kind: concept
needs: concept:loose-end
up: 6f39cd07

**A ball of yarn is a stack too, so yarn comes out in the opposite order to how it went in.** `Winds` leads from a holder to the outermost stitch, and `Then` from there inwards ([[rules/selvedge.gm#stitch]]). In Rust it's a list with the outermost last ([[src/world.rs#world-struct]]).

You see it in the colours. The tree is pulled from its green point to its red brim, so the red is outermost, on your fleece and at the start of your first bridge ([[demo:first-bridge]]). Pull that bridge back, and your fleece is just as it was.

The last blanket can't take colours as they come, so it reaches into the ball and *splices*: [[rules/selvedge.grg#splice]].

## reach
kind: concept
needs: winter:concept:condition
up: b1701968

**Every row knows how many rows it is from solid ground, and each pattern can go only so far.** A row on land has 0. The next has one more than the row it is worked on to. `NextRow` matches only while the last row's number is below the pattern's limit: plain 12, rib 24, lace 4, cable 60 ([[rules/selvedge.grg#reach]]).

Two things begin the count again: a cloth that is joined at its far end ([[concept:joined]]), and a flower that takes hold of a row of lace ([[rules/selvedge.grg#bloom]]). A change of pattern doesn't.

It is a small number passed from row to row in place of a calculation of forces. No rule ever looks further than one row back. Try it on paper: [[activity:trace-reach]].

## joined
kind: concept
needs: concept:reach
up: 7bfe420a

**A bridge is *bound* once its last row has met land on the other side.** From then on it's as solid as land: what is cast on to it, anywhere along it, starts at a reach of 1.

Rust decides it, as it's a question of places: is there a stitch of another cloth just ahead, at about this height ([[src/game.rs#finish-row]])? Then it tells the graph, by [[rules/selvedge.grg#bind]]. A single stitch pulled, by you or the moth, and it's no longer joined ([[rules/selvedge.grg#pull]]).

The rules believe whatever they're told. When Rust asks about the wrong place, a bridge is joined to nothing: [[activity:modify-rejoin]].

## two-copies
kind: concept rationale
needs: winter:concept:host-graph
up: 7ec60b25

**The graph says how stitches hang together, Rust says where they are, and both know the order of the yarn.** They are kept in step by hand: every method in [[src/world.rs]] applies a rule and then does the same to Rust's lists.

| | In the graph | In Rust |
|---|---|---|
| where a stitch is, its colour | no (its `dye` isn't used) | `Stitch` |
| what hangs from what, and reach | yes | no |
| the order of a cloth or a ball | `Then`, `Tip`, `Winds` | `Vec`s, the end last |
| joined, loose | yes | yes |

Why not read the graph each frame? Drawing and walking look at thousands of places at a time, and a list indexed by number and a grid of squares answer that far faster than following edges (inferred, but the shape of the code says so).

The danger is that they drift apart, without a sound. What guards against it is that rules *return* the stitch they took, and `debug_assert_eq!` compares it with what Rust took ([[src/world.rs#pull]]). It only does so in debug builds.

The other way is to read Rust's copy out of the graph afresh after each change. That is safer, and costs more with each change. Here it would mean looking at 33,798 stitches for every one pulled.

## there-and-back
kind: concept
up: f32f0df0

**One row is worked to the right and the next to the left**, as in real flat knitting. The thread then never has to jump back across the row.

It's in four places that must agree:
- [[src/world.rs#add]] threads the land so, with `order.reverse()` for odd rows;
- [[src/look.rs#stitch-of]] turns `k` round in odd rows;
- [[src/game.rs#knit-one]] finds the stitch below with `n * each - 1 - k`;
- [[src/game.rs#knit-whole]] does both for the last blanket.

Work it out for plain, 7 to a row. Stitch 0 of row 1 hangs from the stitch numbered `1 * 7 - 1 - 0` = 6, the *last* of row 0. Both are at the right-hand end.

## pattern-number
kind: concept
needs: winter:concept:rule-parameters
up: 703cb018

**A pattern crosses from Rust to the rules as a bare number**: plain 0, rib 1, lace 2, cable 3, whole 4. No tool compares the two sides. The list is written out in:

| Where | What goes wrong if it's missed |
|---|---|
| `enum Pattern`, [[rules/selvedge.gm#cloth]] | the rules don't load, if one names it |
| `CastOn`'s `?:`, [[rules/selvedge.grg#cast-on]] | the graph calls it plain |
| `reach`, [[rules/selvedge.grg#reach]] | it never sags |
| `enum Pattern` and `PATTERNS`, [[src/world.rs#pattern]] | it can't be chosen |
| `row`, [[src/look.rs#row]] | the compiler tells you |
| `SWATCHES`, [[src/land.rs#landmarks]] | it can't be learnt |
| the swatch's colours, [[src/look.rs#swatch]] | a panic when it's drawn |
| the words when it's learnt, [[src/game.rs#find]] | it calls itself cable |

Only one of eight is caught by the compiler. [[activity:make-garter]] takes you through all of them.

## owed-stitches
kind: concept
needs: winter:concept:fixed-step
up: 8c7551e0

**A rate in stitches a second, turned into whole stitches a tick.** At 28 a second a tick is worth 0.23 of a stitch, and there's no such thing. So each tick adds what is due to `owed`, and a loop takes stitches while `owed` is 1 or more, and keeps the rest for next time. Nothing is lost to rounding, and at 2,900 a second the same loop does 24 in a tick.

`effort`, the time the button has been held, raises the rate, so that holding on feels like gathering speed. `owed` starts at 1, so that the first stitch comes at once. Used by [[src/game.rs#pull]], [[src/game.rs#knit]] and [[src/game.rs#end]].

## stitch-everything
kind: concept rationale
up: feb7a69e

**Everything is made of stitches, and they're all drawn, one by one.** Land, sea, sky, letters, the moth's wings. There is no mesh of an island and no texture of knitting. A main island is about 1,500 to 4,000 instances of one small mesh, placed by a formula ([[src/land.rs#island]]).

So unravelling needs no special effect: take the last stitch away and there's one less. The ground can be a question about stitches ([[src/world.rs#floor]]), and a hole you pulled is a hole you fall through.

What makes it affordable: the engine draws copies of one mesh together, stitches far off use simpler meshes ([[src/look.rs#stitch]]), and those out of view are left out ([[src/game.rs#draw-cloth]]).

## tone-and-dye
kind: concept
needs: winter:concept:finish-shader
up: 50565c63

**The finish gets a colour already multiplied by the light, and has to divide it out again.** The engine shades in flat tones: 0.05 in shadow, 0.36 in half-light, 1 in full light. Selvedge wants soft light of its own, so it needs the dye by itself.

The trick:
1. everything is given a glow of 0.36 ([[src/look.rs#surfaces]]), and as the engine takes the larger of glow and tone, only 0.36 and 1 are left;
2. the engine puts the *unrounded* light in the colour's alpha;
3. alpha above 0.7 means the tone was 1, otherwise 0.36, so divide by that ([[src/wool.wgsl#wool]]).

Example: a red of 0.44 in shadow arrives as 0.16. Alpha is 0.36, so 0.16 / 0.36 = 0.44.

It rests on two numbers of the engine's, 0.36 and 0.7, copied into two files here. The engine offers a cleaner way, a `surface` of the game's own, which could simply hand the dye over ([[winter:concept:finish-shader]]).

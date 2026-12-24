Notes on the written-down rules: what the player can do.

## file
at: file
kind: overview subgoals
concepts: rule law-as-rule laws-in-the-graph
hash: 53e731e7ce45
up: b68d7b26

**The laws of nature aren't here.** This file has what *you* can do. What the *world* does is written by [[src/law.rs#write]] during play, put on the end of this text, and compiled together with it ([[src/world.rs#compile]]).

In three groups:
1. **You and the blocks**: [[#walk]], [[#leave]], [[#lift]], [[#put]].
2. **Changing a law**: [[#turn]] and [[#swap]]. These change the pictures in the graph and nothing more. The world goes on obeying the old law until Rust writes and compiles the new one ([[src/world.rs#enact]]).
3. **Laws taking hold**: [[#sweep]].

Each is called by name from [[src/world.rs]], so renaming a rule here breaks the game when it runs, not when it is built. The names `Law0`, `Law0By1`, `Obey0` and so on are taken by the written laws.

Unlike redraw's, this file is built into the program (`include_str!`). After an edit you must build again.

## walk
at: 6-9
sym: rule Walk
kind: purpose runtime
concepts: rule-parameters isomorphic protected-ground
hash: 3e36498e8506
up: 2a508642

Moves your `At` edge to the plot you have just stepped onto. Where your feet are exactly is a `Vec2` in [[src/game.rs#bylaw-struct]]. The graph only knows your plot, and only because laws ask: it's the plot they must leave alone, and it counts as *you* in a law with you in it ([[concept:likeness]]).

`to` and the anonymous `:Plot` are different elements, so they can't be the same plot. Walking to where you already are doesn't match. [[src/game.rs#walk]] calls it only when the plot has changed.

There is no check that `to` is empty. [[src/game.rs#may-stand]] sees to that in Rust.

## leave
at: 11-15
sym: // Out of the picture
kind: purpose
concepts: delete
hash: 72add89e62ab
up: a241cce1

The end of the game is one deleted edge. Without `At` you are nowhere, so no law can match you, and [[src/world.rs#questions|is_free]] is just "has no `At` edge". [[src/game.rs#walk]] applies it when your feet are over no plot at all.

## lift
at: 17-21
sym: rule Lift
kind: purpose runtime
concepts: negative delete reach
ask: activity:predict-burn
hash: fe1097bc1793

Swaps the block's `At` for a `Carries` from you, if your hands are empty. That one edge is all there is to a law "sleeping". Both [[#spread]] and the rule that applies a law need `b -:At-> :Plot` to match, and now it doesn't.

A sleeping law stops *acting*. What it has done stays done: lift the law that grows trees and the wood remains.

## put
at: 23-31
sym: rule Put
kind: runtime invariant
concepts: negative eval reach
hash: f0fe8f341366
up: e9ff90fb

Sets the carried block down on `p`. The parameter's type is a condition: `p:Nothing` refuses a plot with a tree on it, and the `negative` refuses one with you or another block. [[src/game.rs#put]] relies on both, trying plots in order until one is accepted.

The `eval` brings the block's own position up to date and sets `reach` to 0, so the law spreads out again from where it now stands ([[concept:reach]]). Without the first part it would spread from where it used to stand.

## turn
at: 33-42
sym: rule Turn(b:Block)
kind: purpose rationale
concepts: condition eval laws-in-the-graph
ask: activity:predict-turned
hash: fb72aa1dd833

Runs a law backwards by renumbering its four edges: 0↔2 and 1↔3. No picture moves.

The four `Shows` edges match in any order (4! = 24 ways), and the condition picks the one in which `p` is place 0, `q` place 1 and so on. It works because the places are always 0 to 3, each once.

Backwards isn't *undo*. "Tree, nothing → tree, tree" turned round is "tree, tree → tree, nothing", which thins a wood but can never clear it. See the prediction.

## swap
at: 44-55
sym: // Two pictures change places
kind: runtime rationale
concepts: hom pictures-kept delete eval
hash: 6ab967193a8c

The trade. Pictures `p` and `q` take each other's place. The two old `Shows` edges are deleted and two new ones made, and each new edge gets the `place` of the edge it stands in for. Reading `s.place` after `delete(s)` looks wrong but is fine: whatever the order on the page, the engine runs every `eval` first and deletes afterwards ([[winter:crates/winter-graph/src/rewrite.rs]]).

`hom(b, c)` lets `b` and `c` be the same block. Without it, two pictures on *one* block could never trade, because different pattern elements must match different nodes ([[winter:concept:hom]]). `s` and `t` aren't in the `hom`, and neither needs to be, as `p` and `q` are different.

Both blocks get `reach = 0`, so in a trade between two laws both start again, also one that you'd call unchanged.

## sweep
at: 57-60
sym: // Word of a law gets around
kind: runtime
concepts: exec all-bracket reach
hash: bdc707e2dbc1
up: 442eebf8

Called once at the start of every step with `by` = 2.6 ([[src/world.rs#constants]]). It has no pattern, so it always applies, and runs [[#spread]] on every standing block.

## spread
at: 62-66
sym: rule Spread
kind: runtime pitfall
concepts: condition reach
ask: activity:trace-reach
hash: 6f0e2171d34a

Grows the circle in which one law is obeyed. A carried block doesn't match, so its reach stands still.

200 means "everywhere": the picture is 33 wide and 73 long, so no plot is more than about 80 from a block. The condition stops the growth at the first value of 200 or more, so that a world at rest isn't written to for ever.

**Pitfall:** it tests *before* adding, so the reach ends up to one stride past the number in the condition. At 200 nobody can tell. If you lower it to 12, laws reach 13.0, not 12 ([[activity:modify-local]]).

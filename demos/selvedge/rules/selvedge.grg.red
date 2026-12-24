Notes on the rules: how wool behaves.

## file
at: file
kind: overview subgoals
concepts: rule yarn-conserved loose-end
hash: 1efc5f1f09ea
up: 4a1d5756

All of the game's laws, each about **one stitch, one row or one cloth**. Rust applies them by name, some thousands of times a second at the end ([[src/world.rs#apply]]). There is no "tick" rule: nothing in this graph happens by itself.

In the order you meet them in play:
1. **Taking apart**: [[#pull]] takes one stitch, and [[#bare]] clears away the row it leaves empty.
2. **Beginning**: [[#cast-on]] starts a cloth at an edge. [[#begin]] starts one from nothing, for the end.
3. **Going on**: [[#knit]] works one stitch, [[#hang]] hangs it on the one below, and [[#next-row]] begins a row, if [[#reach]] allows it.
4. **Being held up**: [[#bind]] when the far side is reached, [[#bloom]] when a flower grows through.
5. **The ball**: [[#give]] moves yarn between balls, and [[#splice]] changes its order.
6. **The end**: [[#loosen]].

Look for `Stitch` on the right of these rules. No `modify` makes one (`s:Stitch` appears only in patterns), and none has a `delete` of one. That is all it takes to prove that yarn is never made or lost ([[concept:yarn-conserved]]).

Many rules share a shape: a required part, then `optional` parts for what may or may not be there, each with its own `modify` ([[winter:concept:iterated]]). A stitch may or may not have one before it. Writing that as `optional` saves a second rule for "the first stitch".

## pull
at: 3-19
sym: // Runs one stitch
kind: runtime invariant subgoals
concepts: negative exec loose-end winding
ask: activity:predict-hanging
hash: 24c19d904df9
up: c0d24e80

Moves the last stitch of a cloth to the outside of a holder's ball.

1. **Find the end**: the stitch at `Tip`, and its row. The cloth must be `loose`.
2. **Refuse if anything hangs from it.** This `negative` is the law that gives the game its puzzles: a bridge cast on to an edge pins that edge.
3. **Let go of what is below** (`iterated`), and **hand the end on** to the stitch worked before it, if there is one.
4. **Wind it on** over the outermost stitch of the ball, if there is one.
5. **Clear up**: `bound` goes false, for the far end of the cloth is no longer where it was. Then [[#bare]] runs, and does something only if that was the row's last stitch.

A stitch hangs from one other at most, so `optional` would do where it says `iterated`. The other direction can be more than one: where a row is longer than the one below it, one stitch carries two or more, and four at the most in this land ([[src/world.rs#add]]).

`exec` is behind `---` and so runs after the rest ([[winter:concept:exec]]). It has to: [[#bare]] asks whether the row is empty, and until `delete(i)` is done it never is.

## bare
at: 21-26
sym: // A row with no stitches
kind: runtime
concepts: negative delete
hash: 8cf05750611d

Deletes a row that has no stitches, and makes the row under it the last one. For a cloth's first row there is no row under it, and the cloth is left without a `Last`.

"Whatever held it lets go" is not in the rule. It comes free with `delete(r)`, which also deletes every edge at the row: `Last`, `Of`, `Above`, and `Holds` from any flower ([[winter:concept:delete]]).

It fails for most stitches pulled (six times in seven, for a plain bridge). That is no error: a rule in an `exec` that finds nothing changes nothing.

## cast-on
at: 28-43
sym: // The first row of something new
kind: runtime invariant pitfall
concepts: reach joined pattern-number computation
ask: activity:trace-reach
hash: 79f7f0c6acd8
up: 01dd884c

Begins a cloth at the edge a stitch belongs to. The new row is empty: Rust knits into it straight afterwards ([[src/game.rs#knit-one]]).

The new row's `reach` goes on **from the row it is cast on to**, unless that cloth is joined at its far end, when it starts again at 1. So you can't get further by changing pattern half way, except to one that can hold more. Tried with the real rules: 12 rows of plain, then 12 more of rib (up to its 24), then 36 more of cable (up to its 60). [[activity:trace-reach]] works through some others.

`on.bound` is asked of the *cloth*, not of the row. Anywhere on a bridge that is joined counts as solid, its middle too. The rule believes Rust about `bound`, which matters because Rust can be wrong: see [[src/game.rs#finish-row]].

**Pitfall:** the long `?:` turns a number into a `Pattern`, and everything it doesn't know becomes `plain`. A new pattern left out here would be knitted, but the graph would call it plain ([[concept:pattern-number]]).

## begin
at: 45-52
sym: // A cloth that hangs
kind: purpose
concepts: rule
hash: c94befbdd048
up: c2774557

For the last blanket. By then nothing is left to cast on to, so this rule has an empty pattern and always applies. The result is a cloth of pattern `whole` with one empty row. Its `reach` is 0, and `whole` may reach a million rows, so [[#next-row]] never refuses it. The blanket has 131. Called from [[src/world.rs#begin]].

## reach
at: 54-57
sym: // How many rows
kind: usage pitfall
concepts: reach computation pattern-number
ask: activity:modify-reach
hash: 4946d26cd6a7
up: 235dfbbe

The game's balance, in one line: plain 12, rib 24, lace 4, cable 60. It is asked in [[#cast-on]] and [[#next-row]], with the pattern as a number from Rust.

They are measured against the land. The gaps of about 3 m need 9 rows of plain. The flowers' gap of 7.2 m took 24 rows of lace, so lace needs flowers. The last gap of 12 m took 42 or 43 of cable, depending on where along the edge one begins (counts from runs of the game). See [[src/land.rs#sheets]].

**Pitfall:** the last branch is for `whole`, but it catches every number that isn't listed. Add a pattern and forget it here, and it reaches a million rows.

Changing a number needs no change in Rust, except that one test counts to 12 ([[src/world.rs#tests]]). Try it: [[activity:modify-reach]].

## next-row
at: 59-68
sym: rule NextRow
kind: runtime
concepts: reach
hash: 0f30886f6213
up: 1b925738

Puts an empty row beyond the last one, if the last one is less far out than the pattern can reach. `<` and not `<=`: from a row at 11 plain makes a row at 12, and from 12 none.

When it fails, Rust reads that as "the pattern won't reach", says so to the player and stops knitting ([[src/game.rs#too-far]]). So a failed match *is* the game's rule about sagging. There is no other check.

## knit
at: 70-81
sym: // Works the yarn's end
kind: runtime
concepts: winding loose-end
ask: activity:parsons-knit
hash: 4c1878582944

[[#pull]] in reverse: the outermost stitch leaves the ball and becomes the `Tip` of the cloth. Each of the two `optional`s mends one of the two threads. The next stitch in the ball becomes its outside, and the new stitch is tied to the one that was the cloth's end.

It isn't quite the reverse, as it makes no `Hangs` edge. Which stitch lies underneath depends on the shape of the row, which only Rust knows, so that is a rule of its own, [[#hang]].

You get yarn back **in the opposite order to how you took it** ([[concept:winding]]). The hat you pulled from its top is knitted from its brim: [[activity:predict-first-colour]].

## hang
at: 83
sym: rule Hang
kind: invariant
concepts: rule-parameters
hash: 1207a65cb064
up: dc5cb712

One edge. It is what makes [[#pull]]'s `negative` mean something, and it is applied straight after [[#knit]], in the same Rust function ([[src/world.rs#knit]]). A stitch knitted without it would hang on nothing, and the one below could be pulled from under it. Only the blanket's first row is made so, on purpose.

## bind
at: 85
sym: rule Bind
kind: usage
concepts: joined eval
hash: 86c645ab5e93
up: 01dd884c

Marks a cloth as joined at its far end. No edge is made to the land there, so **the far side is not pinned**: you could unravel it if it were loose. What `bound` changes is where further knitting counts from ([[#cast-on]]), and that Rust stops adding to this cloth ([[src/game.rs#knit-one]]). Geometry decides when: [[src/game.rs#finish-row]].

## bloom
at: 87-93
sym: // Light falls through lace
kind: purpose runtime
concepts: reach negative
hash: 5aafb4365329
up: e32376ad

A flower takes hold of the last row of a lace cloth and sets its `reach` to 0, as if it were land. The next four rows are then free. Flowers stand 0.78 m apart, a little under three rows, so with lace there is always one in time ([[src/land.rs#flowers]]). See it in [[demo:lace-and-flowers]].

The rule decides *whether* (it's lace, and this flower isn't busy). *Where* is up to Rust, which calls it only for flowers near the row ([[src/game.rs#finish-row]]). The rule itself would let any flower hold any lace.

## give
at: 95-101
sym: // From one winding
kind: usage
concepts: winding inheritance
hash: 3ef8ea9b8df3
up: 6862c7f4

Moves the outermost stitch from one ball to another. It is written for any two holders, but is only ever used from the moth to you ([[src/world.rs#give-back]]). `from` and `to` must differ, as different names always do in a pattern ([[winter:concept:isomorphic]]).

The moth gives back its last bite first. So its first bite, which was the end of your bridge, comes to lie outermost in your ball. Had you pulled the same stitches yourself, it would lie innermost.

## splice
at: 103-110
sym: // Splices the yarn
kind: rationale pitfall
concepts: hom winding
ask: activity:investigate-hom
hash: 5cf4d89f6781
up: de5afffc

Takes a stitch from anywhere inside a ball and makes it the outermost, closing the thread behind it. The end needs this: the blanket's picture wants a certain dye next, and the ball is in the order the world was pulled up in ([[src/game.rs#knit-whole]]).

It's a removal from a linked list. `outer` is the neighbour towards the outside, and `inner`, if there is one, that towards the inside.

`hom(top, outer)` is for one case: the second stitch from the outside, whose outer neighbour *is* the top. Without that line the two names must be two stitches, the rule does not match, and [[src/world.rs#splice]] panics. The outermost stitch itself has no `outer` and would not match either, so Rust returns early for it.

## loosen
at: 112-113
sym: // At the end, everything
kind: runtime
concepts: match-order
hash: 103a9f9e860b
up: 70950656

Takes one cloth that isn't loose and makes it so. Rust applies it until it fails ([[src/world.rs#loosen]]), 36 times for the 36 cloths of the land, sea, hills and sky. `[Loosen]` would do all of them at once ([[winter:concept:all-bracket]]). With a fifth of a millisecond to pay for all of them, once in a game, it makes no difference.

The condition is what ends the loop. Without `if { !c.loose; }` it would match for ever.

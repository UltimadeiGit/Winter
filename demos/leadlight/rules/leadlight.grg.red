Notes on the rules: everything that happens to the window.

## file
at: file
kind: overview subgoals
concepts: window-graph winter:rule winter:host-graph
hash: ca0c4896f93b
up: 16653537

468 lines, and the longest part is about cutting glass. In the order of the file:
1. **The clock**: [[#tick]] runs what goes on by itself, 30 times a second.
2. **Cutting** one pane along a line: [[#crack]], with [[#cut-side]], [[#cut-chip]] and [[#pass]].
3. **Cracks that run on** into the next panes: [[#strike]], [[#land]], [[#run]].
4. **Melting**, the opposite of cutting: [[#melt]].
5. **Falling out** and being replaced: [[#drop]], [[#renew]].
6. **Moving**, as far as rules care: [[#enter]].
7. **Light**: [[#bring]] starts it, [[#catch]] and its three sisters spread it, [[#fade]] cuts the glass finer behind it.
8. **Night**: [[#seep]].
9. **Glints**: [[#stroll]].

Rust calls ten of them by name: `Tick`, `Strike`, `Melt`, `Steep`, `Free`, `Drop`, `Enter`, `Dye`, `Bring` and `Renew` ([[src/game.rs#act]], [[src/game.rs#tick]]). The names are strings, so a rule that is renamed is found out only when Rust asks for it, by a panic ([[src/world.rs#apply]]).

## globals
at: 3-7
sym: var ::tick:int;
kind: purpose invariant
concepts: winter:computation
hash: 87216eb60d48
up: 9b567420

Kept in the graph, not in Rust. `::tick` is the time by which sparks, gaps and night are measured. `::whole` lets the last light loose ([[#crown]]). The three counts are for the text at the end ([[src/game.rs#text]]).

[[src/world.rs#new]] gives each a first value. GrGen insists on that. In Winter an unset one would be 0.

## tick
at: 9-16
sym: rule Tick
kind: runtime rationale
concepts: winter:exec winter:sequence winter:all-bracket spark-wave
hash: 70f310689691
up: d6ab197f

An empty pattern, so it always applies. It is a name for this list, which [[src/game.rs#tick]] calls 30 times a second:

| | |
|---|---|
| `Cool`, `Dripping`, `Mend`, `Settle` | countdowns run out |
| `Race` | each crack enters one more pane |
| `Seep` | night takes a pane |
| `Catch*`, `Lift*`, `Dawn*`, `Crown*` | light moves one pane on |
| `Fade` | sparks that are done go out |
| `Late`, `Later`, `Clear` | what light missed |
| `Stroll` | glints wander |

Two orders in it matter:
- **`Fade` after the four that spread.** They need a spark at least 3 ticks old, and `Fade` deletes sparks at least 3 ticks old. With `Fade` moved to the front, the whale stays dark but for the pane that was touched (tried), until [[#late]] fills it in.
- **`Race` after `Cool`**, so lead made by a running crack keeps its full heat for one tick more.

`[R]` finds all matches and then changes them. The four spreading rules are written `R*`, one at a time, as two sparks often reach for the same pane. After the first has taken it, it no longer matches, where `[Catch]`, having found both matches first, would apply both. Tried with the whale: some panes got up to 10 sparks at once.

## off-along
at: 20-26
sym: // How far a spot is
kind: usage invariant
concepts: crack-line
hash: e8eca18487f6
up: fa6682da

The two coordinates every cut is made in: `along` the line, and `off` to its **right**. Check it once by hand: with the line going up, `(dx, dy) = (0, 1)`, `off` is `v.x - x`, which is positive to the right.

They are distances only if `(dx, dy)` has length 1. Every caller sees to that: [[src/game.rs#act]] passes the direction you face, and [[#adorn]] divides by the length.

## crack
at: 28-41
sym: // Cuts a pane in two along
kind: purpose subgoals invariant
concepts: crack-line winter:exec
ask: activity:predict-crack
hash: 74432d6e0440

One straight cut through one pane. `p` stays the left part and `q`, a copy of it, becomes the right. In order:
1. Put a new spot on every side the line crosses ([[#cut-side]]).
2. Join the new spots across each chip, making two of it ([[#cut-chip]]).
3. Give chips that lie wholly to the right to `q` ([[#pass]]).
4. Where the two parts still meet in unbroken glass, put lead ([[#border]]).
5. Take a mixture apart ([[#unmix]]).
6. Delete whichever part ended up with no glass ([[#empty]]).

**1 has to be finished before 2 begins.** `CutChip` never makes a spot. It looks for two that lie on the line already.

`p:Pane` takes any kind, and the kind is kept, as `clone<p>` copies class and attributes but no edges. That is why the `Of` edge is added by hand, and why a glint, a spark or a `By` stays with `p`.

If the line cuts the chip you are in, that chip keeps its node and the left half, so on the tick of the crack you are in the left part. If the line passes so close to the edge of your chip that it isn't cut, all of the chip can go to `q`, and you with it. Tried from one place, facing 360 ways: 338 times on the left, 22 on the right.

### deeper
`Empty(p)` can delete the pane the caller named, if the line only grazes it and every chip goes to `q`. A `NodeId` that Rust held for it is then dead. `q` is the same glass under a new number.

## cut-side
at: 43-66
sym: rule CutSide
kind: runtime subgoals
concepts: crack-line winter:exec
hash: 202619d7a2aa

A side with one end left of the line and one end right of it gets a spot in between:
1. `s` is cut short, from `u` to the new spot `m`.
2. `t`, a copy with the same class and heat, runs from `m` to `v`.
3. `m` goes where the line crosses, by the ratio of the two distances.
4. `Share` gives `t` the same chips as `s`, however many there are.

Step 4 is what keeps the window whole. The chip on the far side, perhaps in another pane, gets the longer row of sides too. It then has a corner in the middle of what looks like a straight edge, which does no harm, as it's still convex.

The strict `< -0.14` and `> 0.14` make `CutSide*` end: the new spot is *on* the line, so neither half crosses it any more.

## cut-chip
at: 68-87
sym: rule CutChip
kind: runtime invariant pitfall
concepts: crack-line winter:isomorphic winter:negative
ask: activity:modify-hot
hash: 0351ca6c5e83
up: c1f155b3

Finds a chip with a corner on each side of the line (`l`, `r`) and two corners on it (`a`, `b`), and puts a hot side between `a` and `b`.

The four `:Side`s have no names, but they still have to be four **different** sides ([[winter:concept:isomorphic]]). That's always possible, as a convex chip with four such corners has at least four sides.

The `negative` refuses if a side joins `a` and `b` already. That is so when the line runs along the edge of a chip, and it also stops the rule from cutting the same chip twice.

`heat=36` is how long you can pass: 36 ticks, or 1.2 seconds ([[#cool]]). **The number is written again** in [[#border]], and the glow in [[src/glaze.rs#make]] divides by it ([[activity:modify-hot]]).

## over-middle
at: 89-102
sym: rule Over(c:Chip, d:Chip
kind: runtime
hash: 0dafdadeb4c6

After [[#cut-chip]] has split a chip, `Over` moves the sides on the right from `c` to `d`, and `Middle` adds up the corners of each again.

A side that ends on the line at `a` has its other end clearly left or clearly right, so testing for *any* end beyond 0.14 is enough to sort all of them. The new side `w` has both ends on the line and stays with both.

## middle
at: 95-102
sym: rule Middle(c:Chip)
kind: invariant
concepts: winter:all-bracket
hash: d69766fbd956

`[Corner(c)]` has one match for each side and each of its ends, so every corner is counted twice. `n` is then twice the number of corners, and the middle comes out right.

It has to be `[Corner(c)]` and not `Corner(c)*`. The rule changes nothing that its pattern looks at, so with `*` it would never stop.

## pass
at: 104-108
sym: rule Pass(p:Pane, q:Pane
kind: runtime
hash: 2a4647efc0e4

Chips with a corner to the right of the line go to `q`. After [[#cut-chip]] no chip has corners clearly on both sides, except for one that could not be cut, so one corner is enough to tell.

It moves the chip by replacing its `In` edge ([[winter:concept:delete]]), and never touches the chip itself.

## border
at: 110-114
sym: rule Border(p:Pane, q:Pane)
kind: purpose
concepts: lead-life winter:retype
hash: d66bb3772ab8
up: 1cb2fa11

For panes of more than one chip. If the line passes between two chips that were welded together, nothing was cut there, but one is now in `p` and one in `q`. The weld between them turns into hot lead.

Without it, glass would run on from one pane into another, and [[src/world.rs#tests]] checks that this never happens.

## unmix
at: 116-127
sym: // A crack undoes a mixture
kind: runtime
concepts: colour-bits
ask: activity:predict-crack
hash: 92d4d9667ddd

Orange, violet and green come apart into the lower bit on the **left** (red, or yellow for green) and the higher on the **right**. `low` is 2 for green and otherwise 1, because green (6) is the only mixture without red in it.

`typeof(p) <= Loose` means "Loose or a class made from it". It is there because [[#adorn]] cuts finished glass with the same `Crack`, and a violet cloud should stay violet.

`q.hue` is worked out before `p.hue` is changed. The other way round, `q` would get 0.

## empty
at: 129
sym: rule Empty(q:Pane)
kind: usage
concepts: winter:negative
hash: 8af89c53c8c4
up: 11d95bed

Deletes a pane that has no chips. Called after a cut and after [[#melt]]. The test `check` calls what this prevents "a pane of nothing" ([[src/world.rs#tests]]).

After a melt it deletes the pane you were facing, whose id Rust still holds. That is the cause of a real fault: [[src/game.rs#stale-ahead]].

## strike
at: 133-144
sym: rule Strike(p:Loose
kind: purpose runtime
concepts: crack-line
hash: 1a85e753a29c

Your crack: cut the pane you are in along the way you face, then send a tip out at each end. `b` goes backwards along the same line.

`Strike` takes `p:Loose`, so finished and dark glass can't be cracked by you. The crack cuts your own pane at once. The rest follows, one pane each tick for each tip ([[#race]]).

## reach
at: 146-151
sym: // How far a crack has got
kind: runtime
concepts: winter:all-bracket crack-line
hash: 309869afb75f

A maximum over all matches: each match raises `t.far` if its spot is further along. `[ ]` fits, as a maximum doesn't care about order.

The tolerance is 0.145 here and in [[#land]], and 0.14 in the cutting. The extra 0.005 looks like a margin for rounding (inferred), so that a spot the cut took to be on the line is not lost here.

## land
at: 153-169
sym: rule Land(t:Tip, p:Pane)
kind: runtime
concepts: winter:random crack-line
hash: 626af84b59f2

Ties the tip to the furthest spot on its line and turns it by up to 0.15 radians, about 9 degrees, either way. So a crack bends at every lead it crosses, as in real glass.

`t.left` goes down by one each time, the first in your own pane. `t.far > 0.2` refuses a crack that got nowhere. Then `Tops` is never made, [[#run]] can't match, and the tip dies in the next [[#race]].

`def var was` keeps the old `dx`, which the second line of the turn needs after the first has changed it.

## race
at: 171-176
sym: rule Race
kind: runtime
concepts: winter:sequence winter:all-bracket
hash: 913c767ae55e

`Run(t) || Stop(t)`: go on if you can, and otherwise die. `||` tries the second only if the first failed. As `Tick` calls `[Race]`, both tips move once in each tick, and a crack of nine panes takes 0.3 seconds to run.

## run
at: 178-195
sym: // Into the next pane
kind: runtime subgoals invariant
concepts: crack-line window-graph winter:isomorphic
ask: activity:trace-run
hash: 37c3193d8139

How a crack finds its way with no map. From the spot where it stands (`e`), it steps to a side that ends there, to a chip on that side, to its pane. Which chip? The one the line comes *out* of on the far side:
- `s` is another side of that chip, with `u` to the left of the line and `v` to the right;
- `along(u) + along(v) > 0`: the crossing is ahead and not behind.

`u`, `v` and `e` must be different spots, because a pattern never uses one node twice. So the far side can't touch the spot the crack comes from.

Going in needs `p:Loose`. **Cracks stop at dark, finished and shut glass**, and at chips no bigger than 0.35.

`left` starts at 9 and your own pane uses one, so each end enters at most 8 more: 17 panes in all. In 1,536 trial cracks on a window made all `Loose`, 17 was the most.

### deeper
The four numbers are copied into variables of the `exec` before `Crack` is called. Winter doesn't need that: with `Crack(p, t.x, t.y, t.dx, t.dy)` instead, the recorded game goes exactly the same way (tried). That `Land` changes `t` afterwards does no harm, as the numbers were handed over before. Whether GrGen accepts the short form has not been checked.

## cool
at: 197-202
sym: rule Cool
kind: runtime
concepts: lead-life winter:retype
hash: b586a1898414
up: 835b2639

Hot lead loses one degree a tick, and at 0 it turns into plain `Lead`, the same node with the same edges. From then on it stops you ([[src/game.rs#across]]). A crack starts at 36 (1.2 seconds) and an opened bar at 80 (2.7 seconds, [[#unbar]]).

Each step changes a value, so [[src/glaze.rs#update]] draws every hot side again in every tick: 5 sides a tick after one short crack.

## mixed
at: 206-211
sym: // Whether a colour has
kind: usage
concepts: colour-bits winter:computation
ask: activity:trace-mixed
hash: bcdab1924dd5
up: 2bfd4046

`has(hue, 2)` is whole-number division, then odd or even: `6 / 2 % 2` is 1. `mixed` takes, for each of the three primaries, whether either colour has it.

In Rust the same thing is `a | b` ([[src/game.rs#text]], [[src/game.rs#plan]]). The two agree on all 49 pairs (tried, with `Melt` itself). Mixing with clear gives the other colour, and mixing with what you already hold changes nothing.

## melt
at: 213-222
sym: // The lead between your pane
kind: purpose runtime
concepts: colour-bits lead-life
ask: activity:parsons-melt
hash: cdaf209e11a1
up: fa6682da

Two panes become one, in three steps: the lead between them starts to drip, the other pane's chips move over, and the empty pane is deleted. You and the pane take the mixed colour at once. The lead needs 14 ticks to go.

**`Loosen` has to come before `Pour`.** It finds the lead *between two panes*, and after `Pour` there is only one.

If the mixture would be 7, the rule fails and nothing changes. Rust turns that failure into the message "WOULD LET NO LIGHT THROUGH" ([[src/game.rs#act]]).

## loosen
at: 224-228
sym: rule Loosen(a:Pane, b:Pane)
kind: runtime
concepts: lead-life winter:inheritance
hash: f3f49cb6d0c1
up: c1f155b3

All lead between the two, on however many sides they share. `s:Lead` includes `Hot` and `Bar`, so lead that is still hot from a crack melts like the rest. A `Bar` never stands between two loose panes: [[#unbar]] turns it into hot lead before the glass behind it is yours.

`left = 14` is matched by the 14 in [[src/glaze.rs#make]], which draws the drip thinner as it runs out.

## steep
at: 238-242
sym: // From finished glass
kind: rationale
concepts: pane-life
hash: 9a0755f8359d
up: fa6682da

Melting while you are in finished glass. There is no pane to join, as finished glass "stays as it is", so only the glass ahead takes the mixture, and the lead stays. You can then fly into it, as it has your colour.

[[src/game.rs#act]] picks between this and [[#melt]] by whether your own pane is `Loose`.

## drop
at: 246-265
sym: rule Drop(w:You, p:Loose)
kind: runtime
concepts: pane-life
ask: activity:predict-gap
hash: 5923abe429a5
up: 69c273d0

Your pane falls out, and you are clear. The glass is replaced after 420 ticks (14 seconds) in its old colour.

Three ways on from a `Gap`:
- `Mend`: the time is up and you aren't in it. Stay, and it waits for ever (tried for 20 seconds);
- `Settle`: you melted into something from it, so it has a colour, and is plain `Loose` glass on the next tick;
- it can be cracked, taken by night or reached by the last light, as other loose glass can.

Being clear is needed once, for the moon, which waits for 0 ([[src/picture.rs#shapes]]). It's also the quick way to begin a colour afresh.

## renew
at: 267-274
sym: // Should every pane
kind: purpose invariant
concepts: winter:negative
hash: 4084c55cd143
up: d6ab197f

What makes "you cannot lose" true. If no loose pane has any red in it, one of them turns red, and the same for yellow and blue. Rust asks for each every 4 seconds ([[src/game.rs#tick]]).

There are two `negative`s, and both must hold: no such colour anywhere, and you are not in the pane that changes.

At the start none is needed: the sea has no red glass, but 49 violet panes, and violet has red in it.

## enter
at: 278-288
sym: rule Enter(w:You, c:Chip)
kind: runtime
concepts: colour-bits
hash: 5d7f2162bb45
up: 41906576

`Enter` moves your `At` edge and then lets `Dye` make you the colour of the glass. Rust has decided that you may go there ([[src/game.rs#fly]]). The rule does not check.

`Dye` has two conditions that matter: `p:Loose`, so finished glass doesn't change you, and `p.hue != 0`, so a gap doesn't either. You carry your colour through both.

Rust also calls `Dye` on every rule tick, as the glass can change around you ([[src/game.rs#tick]]).

## bring
at: 292-307
sym: // The night in a shape gives way
kind: purpose runtime subgoals
concepts: tiers spark-wave night
hash: 5f8f487518d6
up: 69c273d0

You touch a dark shape with the colour it waits for. If its tier is open, it isn't done yet, and no petal beside it has this colour:
1. put the first spark on the pane you touched, and mark the shape done;
2. if the pane was murk, free it ([[#free]]), and if it was dark, light it (`Start`);
3. if that was the last shape of its tier, open the next ([[#unbar]]).

Everything else about the light follows from the spark in the coming ticks ([[#catch]]).

`h.wants == 8 && w.hue != 0`: "any colour" doesn't include clear. The moon wants 0, and matches the first half of the condition.

`t.n == 5` is the heart's tier, so `::whole` means the heart is lit. **5 is written here and as `tier: 5`** in [[src/picture.rs#shapes]].

### deeper
`n:int ;> { n = t.n + 1; }` works out the number of the next tier first. In Winter `Unbar(t.n + 1)` does the same (tried, with the recorded game). `Finished(t) && Unbar(n)` is `&&`, so the next tier opens only if this one is finished.

## finished
at: 315-318
sym: rule Finished(t:Tier)
kind: runtime
concepts: tiers winter:negative
hash: fac9913c82e9

"All shapes in this tier are done", written as "there is no shape in it that isn't". A rule has no "for all", and this is the usual way to say it.

## unbar
at: 320-339
sym: rule Unbar(var n:int)
kind: runtime subgoals
concepts: tiers lead-life spark-wave
hash: c2c1c02272ec
up: 831f76ef

Opening a part of the window:
1. `Unlock`: its bars turn into very hot lead (80 ticks), which you can fly through as it glows;
2. `Kindle*`: shut panes along the hot bars become yours, each with a spark;
3. from there [[#dawn]] carries it on through the tier.

`Kindle` asks for `:Hot`, so it depends on `Unlock` having run first. A hot *crack* that touches shut glass of this tier would do as well, and helps.

`Show` adds 1 to the tint of each dark pane of the tier. That gives them another shade, and makes [[src/glaze.rs#update]] draw them again. What it is for is not clear: a dark pane's colour does not depend on whether its tier is open. It may be left over from an earlier version (a guess).

## catch
at: 341-352
sym: // Four ways for light
kind: runtime rationale
concepts: spark-wave winter:pattern
ask: activity:explain-sparks
hash: da65ade8c778

The pattern the next four rules share, read from left to right: a spark, on a pane, to one of its chips, over a side, to the chip beyond, to its pane. That's "a neighbour" in this graph. No edge joins neighbours directly, so nothing has to be kept up when glass is cut.

`Catch` takes dark panes of shapes that are done. The new spark's `since` is now, so it has to wait 3 ticks before it goes on. That sets the speed: **one pane every 0.1 seconds**, however often `Catch*` repeats in one tick. The whale's 36 panes take 1 second.

"They cost nothing where nothing happens": with no sparks, there is nowhere for the search to start.

## lift
at: 354-358
sym: rule Lift
kind: runtime
concepts: spark-wave night
hash: bc07f95f3629

As [[#catch]], but through murk of a shape that is done. The pane becomes `Loose` again and not `Lit`: it was never part of the shape, only taken by its night.

## dawn
at: 360-364
sym: rule Dawn
kind: runtime
concepts: spark-wave tiers
hash: 0ad54d2fb8af

As [[#catch]], for the glass of a tier that has opened: `Shut` becomes `Loose`. In the recorded game the hills took 0.7 seconds from the first bar to the last pane.

## crown
at: 366-380
sym: rule Crown
kind: runtime
concepts: spark-wave winter:random
hash: ded957c11da7
up: 5fa2c954

The last light. It takes **every** kind of pane that isn't `Crowned` yet, once `::whole` is set. It is the only one of the four that needs no particular class, so nothing is left out, and the test that plays the game asks that every pane is lit ([[src/game.rs#whole-test]]).

`typeof(q) != Crowned` is what makes it end.

`Seldom` and `Often` are `test`s: rules that change nothing, used here as dice. One new pane in eight or so gets a glint.

## fade
at: 381-392
sym: // A spark that has passed
kind: runtime
concepts: spark-wave
hash: eb4bf9ea8ffd

A spark goes out after 3 ticks, and the pane it leaves is cut finer. `Adorn(p) || Around(p)` picks how:
- a `Lit` pane in a shape is cut by that shape's own grain ([[#adorn]]);
- a `Crowned` background pane is cut away from the middle of shape number 0, the heart, so that the last light leaves rays all over the window.

Loose glass after [[#dawn]] fits neither and stays whole. So does a figure when the last light passes: it is `Crowned` by then, but belongs to a `Shape`, and was cut when it was lit.

The heart is the exception. [[#catch]] lights its panes and [[#crown]] takes them later in the same tick, before their sparks go out, so neither way of cutting fits. Only the pane you touched is cut. In the recorded game the heart has 7 pieces before and 8 after.

## adorn
at: 394-414
sym: // As the light comes through
kind: runtime
concepts: crack-line winter:random
hash: 65a241089acc
up: 69c273d0

Uses [[#crack]], the same rule that you crack with, as decoration. `Adorn` is only for `Lit` panes, and `Cut` works out a line through the middle of one chip:
- `gx == 0`: away from the middle of the shape. The 0.01 keeps the length from being 0 for a chip right in the middle;
- otherwise along `(gx, gy)`, turned a little by chance.

Then the direction is made one long, and in 45% of cases a second cut goes across the first.

**Pitfall:** `gx` alone decides. A shape with grain `(0, 1)`, straight up, would be cut as radial. The shapes that want "up" have `(0.15, 1)` ([[src/picture.rs#shapes]]).

## late
at: 416-426
sym: // What light could not get to
kind: purpose rationale
concepts: spark-wave
hash: 6d60f607aead

Light spreads from pane to neighbour, so an island it can't reach would stay dark for ever, and the window could not be finished. These rules give up waiting: 70 ticks after a shape was lit, or 120 after a tier was opened, what is left changes anyway, with no spark and no cutting. `Clear` does the same for murk ([[#free]]).

In the recorded game light needs neither for the hills: all are open after 0.7 seconds.

## seep
at: 430-436
sym: // While a shape is dark, night
kind: runtime
concepts: night winter:all-bracket
hash: 6917d4cb553e

When night gets a try: the tier has been open for 5 seconds (150 ticks), the shape is dark, and it has taken fewer than 14 panes. Not in the rose (`t.n < 4`).

`(::tick + h.number * 23) % 50 == 0` is a timetable. Each shape gets one try every 50 ticks (1.7 seconds), and 23 times its number keeps them from all trying on the same tick.

## leak
at: 437-448
sym: rule Leak(h:Shape)
kind: runtime pitfall
concepts: night winter:random
ask: activity:predict-leak
hash: 3bec688da517
up: 3a8cfece

`Leak` takes a pane next to the shape itself. If it doesn't, `Creep` takes one next to murk that is there already. So night grows outwards in patches.

**`random() < 0.15` is asked once for each try, not once for each neighbour.** Nothing in the condition depends on what is found, so the engine asks before it searches ([[winter:crates/winter-graph/src/plan.rs#random-once]]). The whale has 32 loose neighbours and the tree has 1 at the start, and `Leak` succeeds equally often for both: 166 times in 1,000 (tried, with the same seeds). Once there is murk to creep from, a try succeeds about 4 times in 10 (15%, and then 30% of the rest).

It is luck, therefore, and it varies: standing still for 66 seconds in the game as it is, the weed takes 14 panes and the whale none.

The `negative` keeps night out of the pane you are in.

## free
at: 449-459
sym: // Any colour burns it out
kind: usage
concepts: night winter:retype
hash: 9c7b246beaca
up: fa6682da

Takes the night out of one pane, and lets its shape take another (`ate - 1`). Called by Rust when you press the melt button at murk ([[src/game.rs#act]]), by [[#bring]] and [[#lift]] for light, and by `Clear` 70 ticks after the shape was lit.

`Freed` checks the class before changing it. That looks like caution: in the rules as they are, only murk is ever freed.

## stroll
at: 461-468
sym: // ---- Living glass
kind: runtime
concepts: winter:random
hash: 5150b82659d7
up: db6d075a

Each glint moves on to a finished neighbour in 12% of ticks, about 4 times a second, and changes the shade of the pane it comes to. Apart from the moving sky in [[src/finish.wgsl#sky]], this is all the shimmer there is in finished glass. The change of `tint` is what makes the pane be drawn again.

`Wander` is called for each glint by itself, so each has its own chance. `[Wander]` with the same condition in one search would move all of them or none, as in [[#leak]].

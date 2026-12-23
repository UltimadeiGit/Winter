Notes on world.rs: the knitting as a graph, and Rust's own copy of it.

## file
at: file
kind: overview subgoals
concepts: two-copies host-graph
hash: de2e7935e8ef

The doorway to the graph. Nothing outside this file touches it: `graph` and `engine` are private, and each law has one method here that applies its rule and then **does the same to Rust's copy**. In reading order:
1. the types that both copies share: [[#pattern]], [[#stitch-struct]], [[#cloth-struct]];
2. [[#world-struct]] and how it's filled: [[#new]], [[#add]];
3. taking apart: [[#apply]], [[#pull]], [[#settle]];
4. knitting: [[#cast-on]], [[#begin]], [[#next-row]], [[#knit]], [[#bind]], [[#bloom]];
5. the ball: [[#give-back]], [[#splice]], and [[#loosen]] for the end;
6. questions about the ground: [[#near]], [[#floor]];
7. [[#count]] and the tests that hold it together ([[#tests]]).

Why two copies? [[concept:two-copies]].

## gauge
at: 14-15
sym: /// Width and height of a stitch
kind: purpose invariant
hash: 3ca986a20971
up: 4b8fb955

0.28 m, for both the width of a stitch and the depth of a row. Most lengths in the game come down to it: how far a pattern reaches (rows × 0.28), how wide a bridge is (7 × 0.28 = 1.96 m, and `HALF` in [[src/look.rs#half]] is half of that), how many stitches an island takes. Halve it and there are about four times as many stitches of land. The hills, sea and sky have larger gauges of their own ([[src/land.rs#sea-and-sky]]).

## pattern
at: 17-33
sym: pub enum Pattern
kind: invariant pitfall
concepts: pattern-number
hash: 59f6438ea5de
up: f22d658e

The order of this enum is used as a number in three ways: `pattern as i32` goes to the rules ([[#cast-on]], [[#next-row]]), `pattern as usize` picks the player's choice out of `PATTERNS` ([[src/game.rs#find]]), and it picks a swatch's colour ([[src/look.rs#swatch]]). Nothing checks that they agree. [[concept:pattern-number]] lists every place.

`PATTERNS` is also the order in which patterns are **learnt**: a player who knows two knows its first two.

## stitch-struct
at: 45-71
sym: /// Where a stitch is
kind: purpose invariant
concepts: two-copies
hash: 70862fad070f
up: 12eeef21

What Rust knows of a stitch and the graph doesn't: where it is, how it's turned, what colour it is, when it was knitted. Its index in `World::stitches` is its name everywhere in Rust and never changes, as stitches are never made or destroyed.

`Place` holds three directions **as long as the stitch is large**, not of length 1. Put side by side they are the columns of its transform ([[src/look.rs#stitch]]), so size, turn and lean need no fields of their own.

`owner` repeats what the graph says with `In`, `Of` and `Winds`. When a stitch is in a ball, `place` is still the last place it had, which [[src/game.rs#pull]] uses to draw the strand from there.

## cloth-struct
at: 85-95
sym: pub struct Cloth
kind: invariant
concepts: loose-end two-copies
hash: fd88cd6ec689
up: 06db99db

`stitches` is the thread as a stack: the last in the list is the loose end, the same stitch as the graph's `Tip`. Pulling is `pop` and knitting is `push`.

The place of a `Cloth` in `World::cloths` is what `Owner::Cloth` and [[src/game.rs#work]] refer to, so cloths are never removed, even when empty. `middle` is worked out once, for cloths that were there at the start. It stays at the origin for those you knit, which is why [[src/game.rs#loose-end]] doesn't use it for them.

## world-struct
at: 97-117
sym: pub struct World
kind: purpose invariant
concepts: two-copies winding
ask: activity:explain-two-copies
hash: c5156f5d860c

- `yours` and `eaten` are the two balls as stacks, the outermost stitch last. That is the reverse of following `Winds` and `Then`, and a test compares the two.
- `numbers` leads from a node back to its index in `stitches`, for reading what a rule returned.
- `ground` is a hash grid with cells of 0.5 m, holding what can be stood on: islands, knolls and whatever you knit. The sea, hills, sky and trees aren't in it, so you fall through the sea and walk under a tree.
- `model` holds three class ids (stitch, cloth, flower) by position. Nothing names them, so mind the order.

## new
at: 119-149
sym: pub fn new() -> Result
kind: runtime subgoals
concepts: host-graph
hash: aabef16f6cf1
up: 6c27a7b5

1. Read and check the rules, **from the source folder, when the game runs**: `RULES` is an absolute path fixed at build time. An edited `.grg` needs no rebuild, and a built game copied to another computer won't find its rules.
2. Look up node classes by name.
3. Make `You` and `Moth`, with nothing.
4. Add 42 sheets of knitting ([[#add]], [[src/land.rs#sheets]]).
5. Add 27 flowers.

That is about 35,000 nodes and 102,500 edges, and there is no snapshot of it anywhere: "start again" builds it all anew ([[src/game.rs#tick]]).

## add
at: 151-241
sym: /// Adds a cloth that was there
kind: subgoals invariant pitfall
concepts: there-and-back loose-end
hash: 0e67911b0ace
up: 986a2db1

Knits a finished sheet into the graph **without the rules**, writing nodes and edges directly. So it has to leave exactly what the rules would have left, or they will not match later:
1. a `Cloth`, and for each row a `Row` with `Of`;
2. for each stitch a node, its `In` edge, and an entry in each of Rust's lists;
3. `Above` from each row to the one below, and `Hangs` from each stitch to one below it. Where the rows differ in length, position is scaled: `k * below / this`;
4. `Then` through all of the stitches, **turning round at each row** ([[concept:there-and-back]]);
5. `Last` and `Tip` at the end;
6. for islands and knolls, places in the `ground` grid.

`n` counts left to right in *every* row, and `all` is in the order of the thread. In odd rows the two run opposite ways, so don't take a stitch's number for its place on the thread.

**Pitfall:** this is a second statement of what a well-formed cloth is, besides the rules. If you add an edge to the model that [[rules/selvedge.grg#knit]] makes, add it here too. Compare [[activity:explain-two-copies]].

## apply
at: 243-254
sym: /// Applies a rule. Gives back
kind: usage
concepts: rule-parameters
hash: 30cd4c2fec43
up: a25678f6

Every change goes through here. There are two ways to fail and they are kept apart. **An error** (no such rule, wrong arguments) is a mistake in the program, and panics. **No match** is `None` and is ordinary: this end can't be pulled, this pattern reaches no further. The engine side is [[winter:crates/winter-graph/src/engine.rs#apply]].

Which rules exist, and what they take, is known here only as strings and lists of values. A renamed rule compiles and then panics when it's first used.

## pull
at: 256-276
sym: /// Pulls the loose end
kind: runtime invariant
concepts: two-copies loose-end winding
hash: bfc60bab392f
up: cf1f2bfc

[[rules/selvedge.grg#pull]], then the same in Rust: pop from the cloth, take it out of the `ground` grid, push on to the ball, change the owner.

`debug_assert_eq!(popped, Some(n))` is the check that the two copies agree: the stitch the *graph* took must be the one *Rust* thought was last. In a release build it isn't there. `cargo test` without `--release` has it, so that is the way to run the tests after touching this file.

`None` covers two cases, nothing left and something hanging from it. The caller tells them apart by looking whether the cloth is empty ([[src/game.rs#pull]]).

It costs about 5 microseconds. All 33,798 stitches took 185 ms, in a release build.

## settle
at: 278-285
sym: /// Lets go of what
kind: runtime
concepts: two-copies
hash: 4f42c7dc0c99
up: 8196cfb7

Rust's copy of "this flower holds something" is brought up to date by asking the graph: a flower with no outgoing edge holds nothing. The rules never say so in as many words, since the edge goes along with its row ([[rules/selvedge.grg#bare]]). It looks at all 27 flowers after every single pull, which is cheap at this size.

## cast-on
at: 287-303
sym: /// Starts something new
kind: usage
concepts: reach pattern-number
hash: fc571d01ae9f
up: a6ba0e6b

`None` means that the pattern can't begin here, as the edge is already too far out ([[rules/selvedge.grg#cast-on]]). A cloth that was begun is always given its first stitch at once by [[src/game.rs#knit-one]]. If it weren't, an empty cloth would stay in the list for good, harmlessly.

## begin
at: 305-320
sym: /// Starts the one cloth
kind: usage
hash: 0a2e05325666
up: 08c6f839

The cloth of the end. Marked `loose` in both copies, though nothing can pull it: the game no longer listens for that. See [[rules/selvedge.grg#begin]].

## next-row
at: 322-326
sym: /// Begins another row
kind: usage
concepts: reach
hash: 4178c27ab94c
up: ead7fcaf

`false` means "this is as far as it goes", decided by [[rules/selvedge.grg#next-row]]. Rust keeps no list of rows here. The caller has one, for where they go ([[src/game.rs#work]]).

## knit
at: 328-351
sym: /// Works the end of your yarn
kind: runtime invariant
concepts: two-copies loose-end
hash: a55e35ec2e31
up: 9430b0d5

Two rules, [[rules/selvedge.grg#knit]] and [[rules/selvedge.grg#hang]], then the same in Rust. **You don't choose the stitch**: it's the outermost of your ball, and the caller says only where to draw it and what it hangs from. To choose, call [[#splice]] first.

`under` is `None` only for the first row of the last blanket. Everywhere else, forgetting it makes cloth that can be pulled from under itself.

Every stitch goes into `ground`, so you can walk on anything you knit, straight away.

## bind
at: 353-356
sym: pub fn bind
kind: usage pitfall
concepts: joined two-copies
hash: f0679a128ecf

`bound` is written in both copies here, and cleared in both by [[#pull]]. It is one of the few facts the game decides in Rust and tells the graph.

## bloom
at: 358-369
sym: /// Lets a flower grow
kind: usage
concepts: reach
hash: ecb4a8a56997
up: 489f5ef2

`height` is for drawing only: how tall the stalk has to grow. The rule decides whether the flower takes hold ([[rules/selvedge.grg#bloom]]), and the caller has seen to it that the flower is near ([[src/game.rs#finish-row]]).

## give-back
at: 371-379
sym: /// Takes back a stitch
kind: runtime
concepts: winding
hash: 5211789fa9e8
up: 9f5b4b73

One stitch from the moth to you, by [[rules/selvedge.grg#give]]. Unlike the others it doesn't check that what it popped from `eaten` is what the graph gave back.

## splice
at: 381-391
sym: /// Brings a stitch from inside
kind: runtime pitfall
concepts: winding hom
hash: 5605595ca09a
up: 70a443b0

`place` is a position in `yours`, not a stitch's number. The outermost stitch is already where it should be, and the rule can't match it, hence the early return.

This is the only method that `assert`s that its rule matched. A failure can only mean that the ball isn't one thread, or that the rule is wrong, never something a player did.

`Vec::remove` moves everything after it along, up to 33,798 numbers. The end does this 29,576 times (counted in a run of the script) and doesn't notice, because [[src/game.rs#knit-whole]] looks from the outside of the ball inwards.

## loosen
at: 393-398
sym: pub fn loosen
kind: runtime
hash: 1c10a78e1f93
up: 9b345f97

Applies [[rules/selvedge.grg#loosen]] until it finds nothing, then does the same to Rust's copy in a plain loop. There is no going back from this.

## near
at: 400-409
sym: /// The stitches that can be stood on
kind: usage pitfall
hash: b00351b47b14
up: 76773d7a

A circle **seen from above**: height isn't looked at. A stitch at the foot of the cliff and one at its top are both "near". Those who care filter by height themselves, as [[#floor]] does.

The order is that of the grid's cells, so `near(..).next()` is *a* stitch close by, not the closest. The tests and [[src/game.rs#walk]] use it so, where any will do.

## floor
at: 411-427
sym: /// The height of the ground there
kind: runtime rationale
hash: 149bf799dda7
up: 76773d7a

What everything that walks stands on, worked out from stitches, as there is no other ground. Of the stitches within 0.36 m and not above `from`:
1. find the highest;
2. average those within 0.3 m below it, the closer the weightier.

The averaging makes bumpy knitting feel smooth. The cut at 0.3 keeps the front of a cliff from pulling its top down. 0.36 is more than half the diagonal between stitches (0.2), so whole cloth has no holes. Lace is wider spaced, 0.52 across, and still holds you.

`from` is what makes this a question about *where you are*: pass the height of your feet and a bit, and a roof isn't a floor. [[src/game.rs#walk]] asks from 0.5 above the feet for the floor and from 2.4 for walls. It gathers a `Vec` each time, and walking and the camera together may call it dozens of times a tick. Each call looks at a few grid cells only.

## count
at: 429-431
sym: pub fn count
kind: invariant
concepts: yarn-conserved
hash: b90c9afa77d9
up: a9f0afc1

Asks the graph, not the list, so it would notice if a rule made or deleted a stitch. Every whole-game test compares it before and after ([[src/game.rs#tests]]), and it's the number in the last message.

## tests
at: 434-526
sym: #[cfg(test)]
kind: usage
concepts: yarn-conserved winding
hash: d0d7c9745055

Three laws, each tried on the real land without a sheep:
- `yarn_is_never_made_or_lost` follows `Winds` and `Then` through the graph and compares that with `yours`, so it tests both copies. It also knits 12 rows of plain and expects the 13th to be refused. **Change plain's reach and this one fails**, rightly.
- `nothing_can_be_pulled_from_under_something_else` knits a single stitch on to a tree and finds the tree stuck until it's gone.
- `only_lace_lets_flowers_grow` also checks that the flower lets go again.

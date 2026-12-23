Notes on crease's rules: all that paper can do.

## file
at: file
kind: overview subgoals
concepts: rule scraps-and-places settled-anew computation
hash: f90cfe4c5e49
up: 02bd28d8

152 lines that hold every law of the game. In reading order:
1. **Folding** ([[#fold]]): measure the pile, swing every scrap on one side across, remember it.
2. **Unfolding** ([[#unfold]]): put the last fold back, and maybe turn the world over.
3. **What touches what** ([[#settle]]): after either, work out afresh which scraps are on top, which touch, which pictures are whole and where one can walk.
4. **You** ([[#step]], [[#take]], [[#sealed]]): walking, picking up, arriving.

Rust applies only seven of them by name, always as strings: `Settle`, `Fold`, `Unfold`, `Step`, `Take`, `Free` and `Sealed` ([[src/world.rs#apply]]). The rest are run by those. A misspelt name in Rust is a panic when it is first used, not an error when compiling.

**Nothing about any page is written here.** No rule knows that page 3 has a bridge. The puzzles come out of these laws and the maps in [[src/pages.rs#pages]].

The file is read while the game runs, not built in ([[src/world.rs#program]]), so after a change you only need to start the game again.

## globals
at: 3-4
sym: var ::way:int
kind: purpose pitfall
concepts: layers computation
hash: 5d8f9425db1a

Two numbers that are the same for a whole fold, kept so that hundreds of matches needn't each find them. `::way` turns "higher" into "nearer to whoever looks": `level * ::way` is larger the closer a layer is to the top *as seen*.

They are only right within a fold or a settling. [[#fold]] and [[#settle]] set `::way` at their start, and nothing keeps it right in between. A new rule that uses it must set it first, or be run by one that did.

## fold
at: 8-17
sym: rule Fold
kind: runtime subgoals
concepts: exec all-bracket fold-as-rewrite
hash: 058f3b216dc0
up: 5de8c0c1

One fold, in order:
1. Make the `Fold` node, joined to its crease.
2. Set the globals. `::top` starts at -1000, lower than any layer.
3. [[#measure]]: how high is the pile?
4. [[#swing]]: move everything on the given side.
5. [[#stack|Put it on the stack]] of folds.
6. [[#settle]]: work out what touches what now.

**Why the `---`?** What stands before it is done first, so `f` exists when `exec` hands it on. GrGen also refuses global variables in an `eval` before `---`, so the two assignments must be after it.

This rule doesn't ask whether folding is *wise*. It would happily bring the paper down on you, or fold a side with nothing on it. Those questions are asked in Rust before it is applied ([[src/world.rs#outcome]]). This is also where side is worked out: the rule only knows 1 and -1.

Called from [[src/world.rs#fold]].

## measure
at: 19-22
sym: rule Measure
kind: runtime
concepts: layers all-bracket
hash: d98b15d55a69
up: bdb7adbd

Finds the top layer of the **whole page**, not only of the part that moves. So a flap lands above everything, even above a pile at the other end of the sheet that it never touches. Layers can therefore have gaps: on page 2, after both folds, one spot has layers 0, 2 and 3 and nothing at 1 (seen in a test).

Rust makes the same choice for the height of the hinge ([[src/game.rs#flap]]). They must agree, or a flap would land in the picture at another height than its layers say.

`[Measure]` is a loop over all scraps that adds up nothing in the graph, only in `::top`. Each match sees what the last one left there, since globals are not part of what was matched.

## swing
at: 24-38
sym: rule Swing
kind: runtime invariant
concepts: layers all-bracket fold-as-rewrite redirect
ask: activity:trace-levels
hash: f67d5f56d382
up: 09785204

The heart of the game. For each scrap on the moving side: write down its level, flip it, give it its new layer and move its `At` edge across the crease.

**The new level is a mirror image.** `2 * top + 1 - level` mirrors the pile in a plane half a layer above its top. With `top = 1`: 1 becomes 2, and 0 becomes 3. The scrap that was on top lands first and ends up lowest of those that moved, as with real paper. For a page that is turned over, `::way` is -1 and new layers go below 0 instead.

**Why a scrap can't be moved twice.** `[Swing]` finds all its matches before changing any. With `Swing*` a scrap that had arrived on the far side would not match again either, as the condition asks for the near one, but every step would search the graph anew.

`redirectTarget(a, q)` moves the end of the edge and keeps the edge itself, with its `level` just set. If a place had no `Across` (its mirror image is off the desk), the scrap would silently stay behind. The desk is made large enough that this doesn't happen ([[src/world.rs#constants]]).

## stack
at: 40-44
sym: rule Earlier
kind: runtime
concepts: undo-by-record negative
hash: f009044d9674

Puts a fold on top of the stack. `Earlier` is written `[Earlier(h, f)]` in [[#fold]], but there is at most one `Last` to find. The brackets mean "if there is one": with no earlier fold there is no match, and the sequence goes on, because `;>` doesn't care whether the left side succeeded ([[winter:concept:sequence]]).

[[#recall]] is the way back.

## unfold
at: 46-55
sym: rule Unfold
kind: runtime rationale
concepts: turned-over undo-by-record exec
ask: activity:predict-ride
hash: 27b6fc5523c4
up: 84383a30

Undoes the last fold, and only the last: the pattern starts from `Last`, so there is no way to ask for another.

**What `ride` does, in one line.** If you stand on the flap, you should stay still while the world turns over beneath you. The graph doesn't do that. It moves *the flap* back, exactly as if you weren't on it, and then says that the page is seen from the other side. The two are the same thing up to how the page as a whole is held, and that is left to Rust ([[src/game.rs#frame-turn]]).

`h.turned != ride` is "flip `turned` if `ride`". Riding twice gets you back to the front.

`ride` comes from [[src/world.rs#unfold]], since Rust knows which scraps the last fold moved. A rule could find it too, with `f -:Moved-> s <-:Stands- y`.

## return
at: 57-61
sym: rule Return
kind: runtime rationale
concepts: layers undo-by-record
hash: 215bf7b688ee
up: a827168b

Sends each moved scrap back across *the same* `Across` edges: a mirror undoes itself. The level can't be had that way, as [[#swing]] used the height of the pile at the time, so it is taken from `Moved`.

This only works because folds are undone last to first. Undo an older one, and later folds would have carried its scraps somewhere else.

A test folds and unfolds, and compares every scrap, but only the creases that can be folded from the start of a page ([[src/world.rs#tests]]).

## recall
at: 63-66
sym: rule Recall
kind: runtime
concepts: iterated delete undo-by-record
hash: 8e777c970950

Takes the fold off the stack. Deleting `f` also deletes every edge at it: `Last`, `Along`, `After` and a `Moved` for each scrap. No clearing up is needed.

The `optional` part has a `modify` of its own: if there was an earlier fold, it becomes the last. On the very first fold there is none, and the rule still applies.

## settle
at: 68-77
sym: // ---- What touches what
kind: runtime subgoals rationale
concepts: settled-anew all-bracket sequence
hash: fc100a48df1d

Works out everything that follows from where the scraps lie. It runs once when a page is made and once after each fold or unfold, never while you walk:
1. **Forget**: `Hide`, `Part`, `Close`, `Halve` delete all conclusions of last time ([[#forget]]).
2. **See**: [[#show]] finds the top scrap of each place.
3. **Touch**: [[#join]] pairs those that are side by side.
4. **Meet**: [[#meet]] makes pictures whole.
5. **Span**: [[#span]] marks what a whole bridge covers.
6. **Open**: [[#open]] says where one can walk.

**The order matters.** Each reads what the one before wrote. `Open` before `Span` would leave bridges as water.

Why forget everything, when a fold changes only part of it? It looks like a choice for simplicity (inferred): there is no way for an old `Touch` to be left behind. It costs little. A whole fold, with this in it, took 1.3 to 1.6 ms on the machine these notes were written on, and the hint makes 47 folds and unfolds at the start of page 4, the hardest (counted; [[concept:thinking-ahead]]).

## forget
at: 79-82
sym: rule Hide
kind: runtime
concepts: settled-anew delete
hash: f3072b0335a6

Four rules in the same shape: find one, delete it, and `[ ]` for all.

`Hide` also clears `bridged`, but only on scraps that have a `Shows`. [[#span]] marks all four scraps of a half, and a `Whole` only needs the two rims to be seen. If a flap covered part of a bridge's square, the covered scrap would be marked, and never cleared. It can't happen today: in all 93 situations that one can reach, every bridged scrap is on top (checked in a test). Only page 3 has a bridge, and its creases run along the grid, so they never split a square. Give a page with a bridge a diagonal crease, and look here first.

`Halve` deletes the `Whole` but not its halves. The halves are print on paper and stay, unless they are used up ([[#take]]). So a picture that comes apart when you unfold can be made again.

## show
at: 84-88
sym: rule Show
kind: runtime pitfall
concepts: layers negative turned-over
ask: activity:parsons-show
hash: 00c3f523f213
up: 67d92b2c

"A scrap shows if no scrap at the same place is higher": a maximum, written as an absence.

**Pitfall:** without `::way` on both sides this would be right on the front and wrong on the back, where the lowest layer is the one on top. Tried: with plain `b.level > a.level`, page 2 has no solution any more.

The scrap in the `negative` may be `s` itself, as nothing there says otherwise ([[winter:crates/winter-graph/src/engine.rs#lock]]). It does no harm, since no level is greater than itself. With `>=` nothing would ever show.

## join
at: 90-93
sym: rule Join
kind: runtime
concepts: settled-anew
hash: 3dd0eaedf569
up: 8d85bd51

Follows one `Beside` edge between two places and joins what shows on each. Because [[src/world.rs#beside]] adds a `Beside` each way, every pair of scraps gets **two** `Touch` edges, one in each direction. That is why [[#step]] can use a plain arrow, and it is also what [[#meet]] has to guard against.

This is where places far apart on the paper become neighbours. The rule doesn't care where on the page a scrap belongs, only where it lies.

## seen
at: 95-97
sym: function seen
kind: usage
concepts: turned-over computation
hash: 7ae265d13e96
up: d872211b

True if a print on the given side can be seen. A front is seen if the scrap is up on an unturned page, or down on a turned one: `up != turned` says "the front is towards you", and `front == ...` asks whether that is the side you want.

It takes three booleans rather than the scrap, so it can serve halves as well. [[#dry]] has the same comparison written out, and so has [[src/world.rs#sees]] in Rust.

## meet
at: 99-105
sym: // Two halves of a picture that meet
kind: runtime invariant pitfall
concepts: halves-and-wholes match-order negative
ask: activity:predict-meet
hash: 20707f4850bf

Two halves become a whole when their rims touch, they are of the same picture, and both can be seen. It doesn't matter which halves they are: two *left* halves of a bridge would do, if a page had them.

**This is the one step of [[#settle]] with a star instead of brackets.** `Touch` goes both ways, so each pair is found twice: `(a, b)` and `(b, a)`. With `Meet(h)*` the first makes a `Whole`, and the `negative` then stops the second. With `[Meet(h)]` both would be found first, and both applied.

The `negative` looks only at `a`. That is enough to stop the swapped pair, because the new `Whole` is `Of` *both* halves: with a and b changed round, the new a has a `Whole` too. It isn't enough for three: if a third half c touched b with its rim, `(c, b)` would still match, as c has no `Whole` yet. Today every picture on a page has exactly two halves, so there is no third.

## span
at: 107-111
sym: rule Span
kind: runtime
concepts: halves-and-wholes
hash: d222c5905711

A bridge is ground by decree: all eight scraps under the two halves become dry, whatever they are. The rule goes over `On`, not `Rim`, so it matches 2 × 4 times.

Key and moth do nothing here. They act when they are used ([[#take]]).

## dry
at: 113-115
sym: function dry
kind: invariant pitfall
concepts: turned-over
hash: 909d2adee831
up: 0c7047de

What you can stand on: a bridge, or any visible side that isn't water. A seal counts as dry, locked or not.

**The same law is written a second time in Rust**, in [[src/world.rs#keep-dry]], from the maps rather than from the graph. If you add a kind of ground that can't be walked on, change both.

## open
at: 117-121
sym: rule Open
kind: runtime
concepts: settled-anew
hash: ed52bd233b31

A way is two dry scraps that touch. As `Touch` goes both ways, so does `Way`. A flat page 1 has 736 touching pairs and 532 ways (counted, each direction once).

For a law about *crossing* rather than standing, such as a wall between two squares, this is the place.

## step
at: 125-128
sym: rule Step
kind: runtime usage
concepts: rule-parameters
hash: c973e02d9185
up: e6cba977

You move by one scrap, along a `Way`. The scrap is given by Rust, and the rule has the last word: with no way there, it doesn't match and nothing happens ([[src/world.rs#step]]).

Rust has already looked for a route in its own copy of the ways ([[src/world.rs#route]]), so in play this always succeeds. If the copy were out of date, this is where it would show.

## take
at: 130-144
sym: // A key is picked up
kind: runtime rationale
concepts: halves-and-wholes exec delete
ask: activity:modify-moth
hash: 9b646b432991
up: 2b07ede8

The two treasures differ in one line of pattern. `Take` asks that you stand on one of the eight scraps of the whole key. `Free` joins `You` to nothing, so a moth is freed wherever you are, at the moment its wings meet. In play that is when the fold lands ([[src/game.rs#look]]).

`Use` deletes the picture *and both halves*. A half that is gone can't meet again, so neither can be had twice, even after unfolding. That the key's halves are gone is also what opens the seal ([[#sealed]]).

`Free` has two parts that nothing joins, which normally makes a search look at every pair. There is one `You` and at most a few `Whole`s, so it doesn't matter here.

## sealed
at: 146-152
sym: test Sealed
kind: runtime pitfall
concepts: negative turned-over
ask: activity:predict-seal
hash: 6ec5eb4a365e
up: 9b829685

You have arrived: you stand on a seal that faces you, and it is open. It is a `test`: it changes nothing, and Rust only asks whether it matched ([[src/world.rs#at-seal]]).

**It doesn't look at `y.key`.** It asks that there be no key *half* left in the graph. That is one condition for two cases: a page that never had a key, and a page whose key has been used. A page with two keys would need both.

The name says the opposite of what it finds. Read it as "at the seal".

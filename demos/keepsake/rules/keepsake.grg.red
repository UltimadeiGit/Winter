Notes on the rules: everything that can happen in Keepsake.

## file
at: file
kind: overview subgoals
concepts: shelf across-worlds rule
hash: 3b3904725e8a
up: 65b15fd9

Twenty-seven rules, most of them two or three lines long. The headings in the file divide them by **which graph they run in**, and that is the thing to keep asking while you read:

1. **Hands, here**: [[#pick]], [[#lift]] and [[#put]] run in one world. Rust starts them with `apply_in` ([[src/world.rs#apply]]).
2. **Hands, across**: [[#put-in]] and [[#take-out]] run on the shelf and reach into two worlds, by way of small helpers ([[#held-and-picked]], [[#make-and-hand]]).
3. **Going in**: [[#enter]].
4. **The press**: [[#print]], the only rule that makes a world.
5. **Time**: [[#turn]], ten times a second, in every world at once.
6. **The way out**: [[#lift-yourself]].

Rules that run on the shelf take `h:Here` and usually `g:Glass`. Rules that run in a world mention `You`, `Thing`, `Plate` and so on. Applied to the wrong graph, a rule isn't an error: its pattern finds nothing and it does nothing.

What's *not* here: walking, collisions, whether there's room to put something, and what is light enough to lift. Those are in Rust ([[src/world.rs#blocked]], [[src/world.rs#can-be-lifted]]).

## glasses
at: 3
sym: var ::glasses:int
kind: runtime
concepts: computation
hash: 18f9de8cbf12
up: 48e2edb3

A global variable, used only to number the next glass ([[#print]]). `World::new` sets it to 1, since the first glass is made in Rust and has number 0 ([[src/world.rs#new]]). It duplicates what counting the `Glass` nodes would say.

Globals belong to the rules, not to one graph. The shelf's value is seen inside `in g { … }` too.

## pick
at: 7-8
sym: rule Pick(b:Body)
kind: purpose invariant
concepts: picked-mark
hash: d1467dfca445
up: 1da7cf69

A mark, set just before a rule that needs it and cleared just after, always by Rust: [[src/world.rs#take-out]] and [[src/world.rs#lift-yourself]] do pick, act, unpick. It exists because a rule on the shelf can't be handed a node that lives in another graph ([[concept:picked-mark]]).

`Unpick` clears *one* mark, which is enough only because there's never more than one. When something has been taken out, it finds none: the marked node was deleted.

## lift
at: 10-14
sym: rule Lift(t:Thing)
kind: purpose pitfall
concepts: negative rule-parameters
hash: 4dbd33cc6b63
up: 1139c164

Lifting adds one edge and changes nothing else: the thing stays in the world, with the place it had. "You hold one thing at most" is the `negative`.

**Pitfall:** the rule doesn't ask whether you *can* lift `t`. Apply it to a house and you carry a house. That law is in Rust ([[src/world.rs#can-be-lifted]]), checked by [[src/game.rs#take-or-put]] before it calls this. So is being near enough.

## put
at: 16-22
sym: rule Put(var x:double
kind: runtime
concepts: delete eval
hash: 2cb6a4cd37b8
up: c56883bf

Deletes the `Holds` edge (`c`) and says where the thing is from now on. It takes no thing as a parameter, because there is only one you can be holding.

`h` is a height, for globes that go on the table or the press ([[src/game.rs#take-or-put]]). `hx` and `hz` are set as well, so a sheep you move makes its new home where you put it ([[#wander]]). Leave that out and it would walk straight back.

## put-in
at: 26-35
sym: What you hold goes into a glass
kind: purpose subgoals
concepts: across-worlds power-of-nine exec sequence
hash: 528d94caa2ec
up: 2d77354c

One thing leaves one world and appears in another, nine times larger. Step by step, after `---`:
1. declare variables (`k:Kind`, `l:int`...) that belong to neither world;
2. in the world you're in: `Held` returns what the thing is, and `&&` goes on to `Drop` only if there was one. `=> ok` keeps whether that worked;
3. if it did, in the glass's world: `Make` a new thing from the variables, with `l + 1`.

It isn't the *same* node afterwards. It's deleted here and made anew there, which is why [[src/game.rs#settle]] has to be told where the new one starts.

**`h.place` and `g.inside` may be one graph**, and nothing here treats that specially. The thing leaves your hand and lands in your own world, nine times as large, and it comes from the sky only because that's where it's drawn ([[concept:self-held-world]]).

## take-out
at: 37-45
sym: What was picked in there is nine times smaller
kind: purpose runtime
concepts: across-worlds power-of-nine picked-mark
ask: activity:parsons-take-out
hash: 477794debead
up: 2bdfee3e

The mirror image of [[#put-in]]: read from the glass's world, delete there, and `Hand` it over here with `l - 1`. Instead of a parameter for *which* thing, it takes whatever is marked ([[#pick]]).

It doesn't check that your hands are empty. Called while you hold something, it would give you a second `Holds` edge. [[src/game.rs#reach]] only comes here when you hold nothing.

With one world in both places this is the game's first surprise: take the rock out of the globe, and the rock beside you is gone, because it was that rock. See it in [[demo:a-rock-out-of-the-globe]].

## held-and-picked
at: 47-58
sym: rule Held : (Kind, int, int, double)
kind: purpose rationale
concepts: across-worlds
hash: 9e00efe9f32f
up: 71e3a571

Two pairs that do the same job: one rule *reads* a thing and returns its attributes, the next *deletes* it. `Held` and `Drop` find it by your `Holds` edge, `Picked` and `Remove` by the mark.

Splitting them looks deliberate (inferred): the values are returned by `return`, and a second rule keeps the deletion a step of its own in the sequence, so `Held && Drop` reads as what it does.

**What is returned is all that survives the crossing**: kind, level, run and yaw. Position is given anew. `glass` isn't in the list, which is why a globe can't cross ([[rules/keepsake.gm#thing]]). If you ever give things another attribute, `Held`, `Picked`, `Make` and `Hand` all need it, and so do the three sequences that pass values along.

## make-and-hand
at: 60-69
sym: rule Make(var k:Kind
kind: usage
hash: d9601cef358b
up: 1706333a

The other half of a crossing: `Make` puts a thing on the ground, and `Hand` puts one straight into your hand. `t:Thing@(kind = k, …)` makes a node with those attributes. Those left out keep the default from the model, so `glass` is -1.

`Hand` gives no place, so x, y and z are 0 until you put the thing down. That's harmless, as a held thing is drawn at your hand and has no body to bump into.

The tests use `Make` to conjure a twin of any size ([[src/world.rs#tests]]).

## enter
at: 73-82
sym: You and what you hold go together
kind: purpose subgoals invariant
concepts: across-worlds shelf
hash: 4a07959c8a05
up: e2a08b28

Goes into a glass, with what you hold:
1. where you are: note and delete what you hold, then `Leave`, which deletes **you** and returns your run;
2. in there: `Arrive` makes a new `You`, and `Hand` gives it what you held, with the **same** `l`. You and it shrink together, so to you it hasn't changed;
3. `h.place = g.inside`, so that `Here` follows.

So `You` is a different node after every trip. Checked by comparing node IDs. Keep one across an `Enter` and it's stale; that's why Rust asks for `self.you().node` each time ([[src/world.rs#where-you-are]]).

The third step comes last because the first two still need `h.place` to be the old world. Going into a glass that shows the world you're in deletes you and makes you again in the same graph, and works without a special case.

## leave-and-arrive
at: 84-87
sym: rule Leave : (int)
kind: invariant
hash: 2a2d6b6b6abe
up: 9139cb7e

Your `run` is carried over by hand, so you keep your own colours in a print. Everything else about you starts at its default: `level` 0 and `yaw` 0. Rust puts your yaw back straight after ([[src/game.rs#arrive]]).

Together these two keep the promise that there's exactly one `You` on the whole shelf. [[#double]] keeps it from the other side.

## print
at: 91-101
sym: Only here do worlds part ways
kind: purpose subgoals pitfall
concepts: print-parts-ways glass-number
ask: activity:predict-print
hash: 0b107b1f9622

Makes a new glass `p` with a **copy** of the world in `g`, then sees to the differences:
1. `p.n` is the next number, and `copy(g.inside)` is a new graph with the same contents;
2. count up for next time;
3. in the copy: other inks ([[#recolor]]), and you become a thing ([[#double]]);
4. where you are: a new globe with that number, in the tray.

The copy is a copy of *everything*, including the globe standing on the press. That globe still says glass 0, and glass 0 is still the first world. So inside the print stands the world it was printed from, and going further in brings you home. No line of code does this. It follows from globes holding numbers ([[concept:glass-number]]).

`n:int ;> { n = p.n }` looks like a detour. It's needed: inside `in h.place { … }` an attribute of `p`, a node of the graph outside, can't be read, but a variable can.

**Pitfall:** `::glasses` is read in the `eval` *before* `---`. Winter allows that; GrGen itself refuses global variables there, according to "Differences to know about" in [[winter:docs/graph-engine.md]]. That page and [[winter:docs/making-a-game.md]] ask for rules that GrGen accepts too, so this line breaks the house rule. (Read, not run: there was no GrGen at hand to try it with.)

## recolor
at: 103-104
sym: rule Recolor
kind: runtime
concepts: four-inks all-bracket
hash: 091ce336f4bf

`[Recolor]` changes the world's run and `[Reprint]` that of every body in it, you included. A print of a print gets run 2 in the same way. Checked: twins in it have the run they had, plus one.

They're separate because the two numbers part later: carry a twin home and it keeps run 1 in a world of run 0.

## double
at: 105-106
sym: There is only one of you. In a copy
kind: purpose runtime
concepts: retype
ask: activity:make-stamp
hash: 358a85e64d53

`t:Thing<y>` **retypes** a node: the very same node, now of class `Thing` ([[winter:concept:retype]]). It keeps its ID and the attributes both classes have, so your twin stands where you stood, and `kind` says what it is.

If the world being copied doesn't have you in it, there's no `You` to match and the print has no new twin. Stand inside a print, print the first world from there, and that copy is without one. Checked by running it.

## deliver
at: 107-109
sym: rule Deliver
kind: usage
hash: 1ca2f760ce11
up: d4f2ac96

Puts the globe for the new glass in the tray, in the world you're in. `y` comes from Rust: 0.21, the top of the tray, worked out from the pieces in [[src/draw.rs#fixed]].

It's the only rule that sets `glass`, and with `World::new` ([[src/world.rs#new]]) the only place that makes globes.

## turn
at: 113-114
sym: rule Turn
kind: runtime invariant
concepts: all-bracket exec
hash: 4c5d7ad5875b
up: 33aa5ed8

One step of time, ten times a second ([[src/game.rs#tick]]). `Turn` advances each `Glass`, and `Advance` goes into that glass's world. So **worlds that nobody looks at go on**: sheep wander in a print you left long ago.

A world gets exactly one step because each glass has a graph of its own. If two `Glass` nodes ever referred to one graph, that world would run at double speed. (Two *globes* for one glass are fine.)

The order inside matters: [[#rise]] lifts all plates, [[#tread]] presses those with feet on them, and only then does [[#open]] look. Swap the first two and no plate would ever be down when it counts.

## rise
at: 116
sym: rule Rise
kind: rationale
hash: 96ded7258f3e
up: c1439eae

Forget, then work out again. There's no rule for "someone stepped off", because every plate is raised each step and pressed again if anyone is on it. Nothing has to notice a twin being lifted, or a world being left.

Between `Rise` and `Tread` a plate that is stood on is up for a moment. Nobody sees it: Rust reads the graph only after the whole `Turn` ([[src/world.rs#read]]).

## tread
at: 118-127
sym: Only feet count
kind: purpose runtime
concepts: alternative condition retype
ask: activity:predict-feet
hash: f09b34515371

Presses each plate that has feet on it: your own or a twin's, and of the right **level**. `b.level == p.level` is an *equality*. A giant doesn't press a small plate, and that isn't about being heavy enough.

The `alternative` says who has feet: `Living` is you, `Printed` is a twin that nobody is holding. A sheep on a plate does nothing. `t:Thing<b>` here isn't a change but a cast in the pattern: "`b`, if it is a `Thing`", needed to reach `kind`.

You're always level 0, so the big plate can only ever be pressed by a twin that went through a globe. That's the last puzzle before the exit, in one `==`.

Distances are flat, and to the middle: it's `x` and `z` inside `reach`, whatever the height.

## open
at: 129-134
sym: rule Open
kind: purpose rationale
concepts: negative
ask: activity:modify-gates-shut
hash: 64cba1042446
up: 4883562f

"All plates of this gate are down", said the only way a pattern can: *there is no plate of this gate that is up*. The number of plates is nowhere in the rule. It's in the edges ([[rules/keepsake.gm#plates-gates-exit]]). A gate without plates would open at once.

**Nothing shuts a gate.** That looks like an omission and is a decision: the first gate needs you and your twin on two plates, so to walk through it you must step off yours. `open` belongs to one world, though, and a print made afterwards starts with it as it was.

## wander
at: 136-141
sym: rule Wander
kind: runtime pitfall
concepts: random shown-and-true
hash: 136ad544df52
up: c750f290

With a chance of 4% a step, so about every 2.5 seconds, the sheep of a world that aren't held get new places, at most 1.2 from their homes each way.

**Pitfall:** `t.x` jumps there at once. The picture walks after it at 0.8 a second ([[src/game.rs#settle]]). Collisions use the graph, so for a second or two you bump into the place a sheep is *going to*, and can walk through the one you see.

**Pitfall, and probably a bug:** all the sheep of a world set off *together*. `random() < 0.04` mentions no sheep, so it's asked once for the whole search and not once for each match ([[winter:crates/winter-graph/src/plan.rs#random-once]]). In 5,000 steps both sheep of the first world moved 203 times, always in the same step. Each world has its own draw, so those in a print move at other times. That each sheep was meant to have its own chance is inferred. `random() < 0.04 + 0.0 * t.x` would give it one.

`random()` draws from the shelf's generator in every world, seeded with 11 ([[src/world.rs#new]]). Scripts play the same each time. An extra world takes numbers too, so making a print changes what the sheep at home do next.

## lift-yourself
at: 145-151
sym: You hold what you picked, and what you picked is you
kind: purpose rationale pitfall
concepts: self-held-world picked-mark isomorphic
hash: ca16e1b2895a
up: d2c6a5fb

The ending: an edge from you to you. The pattern has one `y` for both "the one who picks" and "the one who was picked", so it can only match in a world where they're the same. No rule compares two people.

It's applied *in* the world, not on the shelf, and that's enough: Rust has already made sure that the glass you reach into shows the world you're in ([[src/world.rs#lift-yourself]]). [[src/world.rs#read]] turns the edge into `lifted`.

**Pitfall:** the `negative` means "you hold nothing", but not "you don't hold yourself". Its `:Body` has to be another node than `y`, as different names in a pattern always do ([[winter:concept:isomorphic]]). Checked: applied twice, the rule matches twice and leaves two such edges. The game can't do that, as it leaves `Reach` the first time.

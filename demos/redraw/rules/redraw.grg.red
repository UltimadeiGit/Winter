Notes on the rules: everything that happens in redraw's world.

## file
at: file
kind: overview subgoals
concepts: rule host-graph
hash: 70364d508fe7
up: 340c52f7

These 51 lines are all of redraw's game logic that isn't movement or drawing. Each rule is called by name from Rust through [[src/world.rs#apply]], which passes node arguments and gets back whether the rule matched.

The rules in four groups:
1. **Redrawing**: [[#cast]] changes one plot's medium. [[#tick]] runs [[#spread]], then [[#dry]], which carry the change outwards as a wave.
2. **The end**: [[#turn]] and [[#war]]. Once all stars are found, the media fight forever.
3. **Words**: [[#take]] and [[#put]]. In ASCII a thing is only a word, and words can be picked up.
4. **Stars**: [[#collect]].

None of the rules mention the player's position, jumping or drowning. Those "laws" of the media are ordinary Rust, in [[src/world.rs#cell-floor]]. The rules decide *what medium the ground is in*. Rust decides *what that medium lets you do*.

## cast
at: 3-8
sym: // Each medium
kind: purpose runtime
concepts: rule-parameters eval media-cycle
ask: activity:predict-cast
hash: c699d7af210c
up: 0e4cb724

`Cast(p)` redraws one plot as the medium that beats it, and makes it the source of a wave.

`(p.medium + 1) % 3 + 1` sends 1→3, 2→1 and 3→2: ASCII becomes pencil, pixels become ASCII, and pencil becomes pixels, just as the comment says. The same expression appears in [[#spread]] and [[#war]] as "a beats b", so "beats" and "is redrawn as" are one relation ([[concept:media-cycle]]).

The rule has no pattern to search for. Its parameter `p:Plot` *is* the match, so it applies to exactly the plot you pass. [[src/game.rs#act]] passes the plot under your feet, and [[src/game.rs#lens]] passes the same plot on a copy.

`p.wet = 8` starts the wave. Nothing spreads yet: spreading only happens inside [[#tick]], which the game runs about 11 times a second ([[src/game.rs#tick]]).

## tick
at: 10
sym: rule Tick
kind: purpose runtime rationale
concepts: exec all-bracket sequence
ask: activity:predict-wave
hash: 0df14a21d63c
up: 0bcafcaa

`Tick` is a rule with an empty pattern, so it always matches. All it does is run a *sequence* after it has been applied ([[winter:concept:exec]]). It's GrGen's way of giving a sequence of rules a name that the host can call like a rule.

`[Spread] ;> [Dry]` means:
- `[Spread]`: find **every** match of Spread first, *then* rewrite them all ([[winter:concept:all-bracket]]). Without the brackets, `Spread` would rewrite one match and stop.
- `;>`: then, whatever happened, do the next part ([[winter:concept:sequence]]).
- `[Dry]`: every plot that is wet or about to be gets its next value.

Together these are one step of a cellular automaton ([[concept:double-buffer]]). Because all of Spread's matches are found *before* any of them rewrites, a plot reached this tick can't also spread this tick, so the wave moves exactly one ring per Tick.

The `---` changes nothing here. It only marks where a rewrite stops describing the graph's new shape and starts computing. An `exec` runs last of all, wherever it is written ([[winter:crates/winter-graph/src/rewrite.rs#phases]]).

## spread
at: 12-16
sym: rule Spread
kind: purpose runtime invariant
concepts: pattern isomorphic condition eval either-direction
ask: activity:investigate-overlap
hash: 5807cfbeef12

Spread is the wave front. It matches two neighbouring plots where:
- `a.wet > 0`: `a` is on the front now;
- `b.wet == 0`: `b` isn't already on the front;
- `a.medium == (b.medium + 1) % 3 + 1`: `a`'s medium beats `b`'s.

Then `b` takes `a`'s medium and will be on the front *next* tick, with one step less to go (`b.soon = a.wet - 1`).

The third condition is why a redraw floods only **ground of the medium you stood on**. The cast plot's new medium beats exactly its old medium ([[concept:media-cycle]]). Ground in the third medium beats the new one, so the wave stops at it. The result is a bounded flood fill: up to 8 steps, within one connected patch of one medium.

`a:Plot <-:Beside-> b:Plot` matches a `Beside` edge in either direction. `Beside` is a directed edge class, and `<-->` says the direction doesn't matter ([[winter:concept:either-direction]]). Because matching is isomorphic, `a` and `b` are always different plots ([[winter:concept:isomorphic]]).

### deeper
Two wet plots can both beat the same dry `b`, so `[Spread]` can rewrite one `b` twice in one pass. When both fronts come from the same wave they write identical values, so it doesn't matter. They can never disagree about the *medium*: only one medium beats `b`'s, so every `a` that matches has it. They can disagree about `soon`, when a second cast in the same patch makes a wave with a different `wet`. Then the later rewrite wins, and which one is "later" depends on match order ([[winter:concept:match-order]]). [[demo:stepper]] shows this: cast, Tick once, then list Spread's matches and look for a `b` that appears twice.

## dry
at: 18-22
sym: rule Dry
kind: purpose rationale
concepts: double-buffer condition
ask: activity:explain-soon
hash: c1fa3fe28479

Dry commits the tick: `wet = soon; soon = 0`. A plot that was on the front (its `soon` is 0, because Spread only writes `soon` on plots that were dry when matched) goes dry. A plot that was reached this tick (its `soon` is `a.wet - 1`) becomes the front.

Why not write `b.wet` directly in [[#spread]]? Then Dry couldn't tell "was on the front, should stop" from "has just been reached, should start". `soon` is the second buffer of [[concept:double-buffer]].

The condition `p.wet > 0 || p.soon > 0` keeps `[Dry]` from rewriting all ~1000 plots every tick. Only plots that are part of a wave match.

A consequence worth checking: the plot reached with `soon = 0` (8 steps out) changes medium but never becomes wet, so the wave ends there. That's the wave's reach, and [[activity:modify-reach]] asks you to change it.

## turn
at: 24-25
sym: // Once every star
kind: purpose
concepts: exec all-bracket
hash: c3bd11af85a4
up: f16e3b17

Like [[#tick]], this is a name for a sequence. [[src/game.rs#tick]] runs `Turn` on every rule tick once `found()` is all true, straight after `Tick`.

## war
at: 27-31
sym: rule War
kind: purpose runtime
concepts: random all-bracket media-cycle
hash: e5fe25d956c9
up: 09bc3358

War is Spread without the wave: a plot beats any neighbour its medium beats, all over the world in the same tick. Since every medium beats one other and is beaten by the third, none of them can win. That's "they chase each other around the world for good" in [[README.md]].

**Pitfall:** `random() < 0.45` reads like a chance for each pair of plots. It is one for the whole search. The condition mentions no plot, so it is asked once, before any is looked for ([[winter:crates/winter-graph/src/plan.rs#random-once]]). In about 45% of ticks every pair that can fight does, and in the rest none do. Whether that was meant isn't written down.

`random()` draws from the graph's own generator, seeded in [[src/world.rs#new]] with `graph.seed(5)`. So the same ticks are quiet and the same ticks are war in every game ([[winter:concept:random]]).

**The war itself still differs from game to game.** Matches overlap, and each reads `a.medium` when it is applied, by which time an earlier match may have changed `a`. So the order of the edges decides, and that differs each time a world is built ([[src/world.rs#beside-edges]]). Four runs of the same script with `--finished` ended with four different counts of plots.

## take
at: 33-39
sym: // In text
kind: purpose runtime pitfall
concepts: rule-parameters pattern negative delete
ask: activity:parsons-take
hash: 82449028db96
up: 2e355aed

`Take(w, t)`: you pick up the word `t`. It matches when:
- `t` stands on some plot `p` (`t -o:On-> p`), and names the edge `o` so it can be deleted;
- `p` is ASCII (`p.medium == 1`);
- you don't already carry a thing. `negative { ... }` is a pattern that must **not** be found ([[winter:concept:negative]]).

The rewrite deletes `o` and adds `w -:Carries-> t`. The `Thing` node isn't deleted or copied. It stays the same node, now hanging from you instead of from the ground. The plot, meanwhile, has nothing `On` it, so [[src/world.rs#read]] reports it empty and a wall you took is simply gone.

**Pitfall:** nothing here stops you from taking a `Star`, since a star is a `Thing` too. The game prevents it in Rust: [[src/game.rs#act]] only offers non-star things to Take. If you call `Take` yourself, filter the same way, or exclude stars in the rule itself. GrGen's type exclusion (`Thing\Star`, any thing except a star) works on pattern elements but not on parameters, so Take would have to be given the plot and find the thing on it. [[activity:make-erase]] uses that shape. Which is better is a good question to think about: the rule is the single source of truth for the world's laws, but the choice of what is nearby is already made in Rust.

## put
at: 41-46
sym: rule Put
kind: purpose runtime
concepts: rule-parameters pattern negative delete
hash: 5dbca066edb5
up: 9efcceba

The mirror image of [[#take]]: the word you carry is written onto `p`, if `p` is ASCII and nothing stands on it yet (the `negative` block). `:Thing` with no name means "some thing, which I don't need to refer to again".

After `Put`, the thing *is* whatever its class says. Put a `Wall` on an ASCII plot, redraw it as pencil, and it's now a solid wall 5.2 units high ([[src/world.rs#cell-floor]]).

## collect
at: 48-51
sym: rule Collect
kind: purpose
concepts: rule-parameters delete
hash: c85a31fe06b4
up: 21922fbb

Moves a star from the ground to you: delete its `On` edge, add a `Has` edge. It has no medium condition; stars can be collected in any medium. The challenge is *reaching* them, not taking them. [[src/game.rs#act]] calls it whenever you stand close enough to a star.

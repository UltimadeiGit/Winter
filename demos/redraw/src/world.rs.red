Notes on world.rs: the graph that is the world, and the plain Rust copy the game reads every frame.

## file
at: file
kind: overview subgoals
concepts: graph-is-truth host-graph
hash: b2e9c449ab0f
up: 496300da

`World` owns four things: the graph, the compiled rules ([[winter:crates/winter-graph/src/lib.rs#file|Program]]), an [[winter:crates/winter-graph/src/engine.rs#engine-struct|Engine]] to run them, and `cells`, a Rust `Vec` that mirrors what each plot currently is.

Its jobs, in the order the file does them:
1. **Build the world**, once: [[#new]] lays out a hex grid of plots and decides what stands on each ([[#premade]]).
2. **Change the world**, only ever through rules: [[#apply]].
3. **Read the world back** into `cells` after every change: [[#read]].
4. **Answer questions** the game asks every frame: [[#cell-floor]], [[#cell-lookup]], [[#carried]], [[#found]].
5. **Copy the world** to try things out: [[#split]].

The split between steps 2 and 3 is the most important design idea here: see [[concept:graph-is-truth]].

## rules-path
at: 8-10
sym: const RULES
kind: pitfall usage
hash: 0c593799ff5b

`RULES` is a path fixed when the game is compiled, via `env!("CARGO_MANIFEST_DIR")`, but the file it names is read when the game *runs* ([[#new]]). Editing `redraw.grg` therefore needs no rebuild, only a restart. On the other hand, a built `redraw` binary won't work if the source folder moves.

`ROW` is √3, the distance between rows of a hex grid whose neighbours are 2 apart. `SIZE` is the island's radius.

## media-numbers
at: 14-16
sym: pub const ASCII
kind: invariant
concepts: media-cycle
hash: f469ec7fa907
up: 3171d7c2

These must agree with `Plot.medium` in the rules ([[rules/redraw.gm#plot]]) and with `Medium`'s values in the renderer ([[winter:crates/winter-render/src/media.rs#medium]]). Nothing checks that they do. If you add a medium, change all three together.

## kinds
at: 18-31
sym: pub enum Kind
kind: purpose rationale
hash: 0d7d4e35132e
up: aba12191

`Kind` is the Rust-side name for each `Thing` subclass in [[rules/redraw.gm#things]], and `KINDS` pairs each with its class name in the graph. The game matches on `Kind` (a cheap enum) instead of comparing graph class IDs everywhere. [[#read]] does the one translation from class to `Kind`.

## cell
at: 33-39
sym: pub struct Cell
kind: purpose
concepts: graph-is-truth
hash: 1b49f6df0594

A `Cell` is the Rust copy of one plot: its node, where it is, its medium, and what stands on it. `Copy` and small, so the game can read thousands per frame without touching the graph. Only [[#read]] ever writes `medium` and `thing`.

## cell-floor
at: 41-56
sym: impl Cell
kind: purpose rationale
concepts: media-laws
ask: activity:predict-floor
hash: 53fa8cf2410e
up: e00b4f21

**These eleven lines are the physics of the media.** The rules only decide a plot's medium. What a medium *means* for a body is decided here:
- a wall is 5.2 high, except in ASCII, where it's only a word and adds nothing, so you walk through;
- water is a hole 1.6 deep that `drowns()` you, except in pencil, where it's only drawn and you stand on it at -0.15.

Compare [[src/game.rs#walk]], which adds the third law (pixels jump 4.9 high). The README's table of laws is these two places and nothing else.

Why here rather than in rules? Movement runs 120 times a second and needs floats and collision. Rules run about 11 times a second and decide discrete facts. Keeping each where it's cheap is a recurring Winter pattern ([[concept:media-laws]]).

## world-struct
at: 58-66
sym: pub struct World
kind: purpose invariant
hash: 93d3203ee791

`cells` is kept "in the order of the plots, which are never made or destroyed". That invariant is what makes `Vec<Cell>` safe: cell `i` is always the same plot. If you ever write a rule that creates or deletes `Plot` nodes, this design breaks, and you'd need to rebuild `cells` in [[#read]].

`places` maps hex grid coordinates `(row, column)` to an index in `cells`. It's behind an `Arc` because [[#split]] shares it unchanged with copies. `program` is an `Arc` for the same reason.

## regions
at: 68-72
sym: pub fn regions
kind: purpose
hash: 9e4194190d84
up: a7879ed2

The three regions, as (centre, starting medium). Each star sits at its region's centre ([[#premade]]), and the tests in [[src/game.rs#tests]] start just outside each one.

## new
at: 74-137
sym: impl World
kind: subgoals usage
concepts: host-graph attribute
ask: activity:trace-new
hash: 8358dbadf0ca
up: 76d21484

Building a graph from Rust, in subgoals:
1. **Load and check the rules**: `syntax::load` parses `redraw.grg` (and the model it `#using`s), and `Program::new` checks it ([[winter:crates/winter-graph/src/check.rs#program-new]]).
2. **Look things up by name once**: closures `node`, `edge` and `slot` turn class and attribute names into IDs, panicking at startup if the rules don't define them. The rest of the code then uses the IDs.
3. **Make an empty graph and seed its random numbers** (`graph.seed(5)`), so that [[rules/redraw.grg#war]] has the same luck every time. (Its outcome also needs the edges in the same order: [[#beside-edges]].)
4. **Lay out the grid**: for each hex position inside a ragged circle, add a `Plot`, set its attributes through `node_value_mut(node, slot)` ([[winter:crates/winter-graph/src/graph.rs#values]]), and perhaps add a thing `On` it ([[#premade]]).
5. **Join neighbours** with `Beside` edges ([[#beside-edges]]).
6. **Make the engine, then read the graph into `cells`** ([[#read]]).

Note that `cells` are pushed with `thing: None` even when a thing was added. [[#read]] at the end fills them in, so there's only one place that knows how to turn the graph into cells.

## beside-edges
at: 120-128
sym: for (i, (r, c)) in sites {
kind: runtime rationale
concepts: either-direction
hash: fdc19807909b
up: a6eaa00a

Each plot adds edges to three of its six neighbours: the next one in its row, and two in the row below. The other three neighbours add the edge to it. Each pair is therefore joined exactly once, in an arbitrary direction, and rules match `Beside` either way ([[rules/redraw.grg#spread]]).

Odd rows are shifted half a cell (`middle` adds `r.rem_euclid(2)`), so which two cells are "below" depends on whether the row is odd: `below = c + r.rem_euclid(2)`. `rem_euclid` rather than `%` because `r` is negative for half the grid, and `-1 % 2` is `-1` in Rust.

**Why they are sorted first:** `places` is a `HashMap`, and Rust goes through one in a different order each time. The order of the edges decides the order in which matches are found ([[winter:concept:match-order]]). The redrawing waves come out the same whatever it is, but the war at the end does not ([[rules/redraw.grg#war]]).

## split
at: 142-152
sym: pub fn split
kind: purpose rationale
concepts: snapshot
ask: activity:predict-split
hash: b86a2840f16c
up: 063e17d1

A copy of the world to try things on, used by the lens ([[src/game.rs#lens]]). `graph.snapshot()` is cheap no matter how big the graph is, because pages are shared until either side writes ([[winter:crates/winter-graph/src/graph.rs#snapshot]]).

The copy gets a **new `Engine`**, not a clone of this one. An engine keeps plans for searching, made from the size of the graph it last saw, and a different plan can find a different match first ([[winter:crates/winter-graph/src/engine.rs#engine-struct]]). Where a search stopped is *not* in the engine. That is kept in the graph, so the snapshot carries on from the same place ([[winter:concept:match-order]]).

## apply
at: 154-160
sym: pub fn apply
kind: usage pitfall
concepts: host-graph
hash: 9e9f68d44f00
up: a25678f6

The one way the game changes the world: apply a rule once, then [[#read]] the result back into `cells`.

`on` holds the rule's arguments as `Value`s. Node IDs convert with `.into()` (`self.you.into()`). `Engine::apply` returns `Ok(None)` when nothing matched ([[winter:crates/winter-graph/src/engine.rs#apply]]). That's a normal outcome ("you can't take a word here"), so it becomes `false`.

**Pitfall:** `expect("the rules are right")` panics on a *runtime* error in a rule, such as a wrong number of arguments. That suits a game whose rules are fixed. If you edit rules while experimenting, a typo in a rule name here crashes the game instead of failing quietly.

## read
at: 162-181
sym: fn read
kind: purpose runtime
concepts: graph-is-truth
hash: 5c915f30e5c8

Copies each plot's medium, and what stands on it, from the graph into `cells`. It runs after *every* rule, so it's written to be cheap: it looks up class and slot IDs once, then does one attribute read and one walk of incoming edges per plot.

"What stands on it" means: the source of an incoming `On` edge, translated from graph class to [[#kinds|Kind]]. A `Thing` without a known kind is a bug, hence `expect`.

## carried
at: 188-197
sym: pub fn carried
kind: usage
hash: a239ad063db9
up: bb744eb6

Which word you carry, by following your outgoing `Carries` edge ([[rules/redraw.gm#you]]). It returns the class *name*, which [[src/game.rs#act]] prints in messages like "YOU TOOK THE WORD WALL".

## found
at: 207-219
sym: pub fn found
kind: usage pitfall
concepts: attribute
hash: 23c532a2ba81
up: b36c0478

For each of your `Has` edges, reads the star's `gives` and marks that medium as found.

**Pitfall:** `node_value(..., 0)` reads **slot 0** rather than looking up `"gives"` by name, as [[#new]] does. It works because `gives` happens to be in slot 0. Slots are assigned across the whole model, so adding an attribute to `Thing`, or to any class a star is, could move `gives` and break this silently ([[winter:crates/winter-graph/src/model.rs#slot]]).

`if ... && let Value::Int(m) = ...` is a *let chain* (Rust 2024): the condition holds only if the class matches *and* the value is an `Int`.

## cell-lookup
at: 221-230
sym: pub fn cell
kind: runtime
hash: 4def506e9960
up: e00b4f21

Which plot is at a point in the world. It guesses the row from `z`, then checks the nine nearest grid positions and picks the closest middle. Cheaper than searching all plots, and exact for a hex grid. It returns `None` off the edge of the island, which [[src/game.rs#walk]] treats as a cliff.

## premade
at: 237-287
sym: fn premade
kind: purpose subgoals
hash: fdf1c805bde2

How the world looks at the start, for a point `p`. Not game logic; it's level design written as a function:
1. **Medium**: whichever region `p` faces most, after twisting space a little with distance so borders curve.
2. **Height**: stepped hills from noise, flat near the middle.
3. **Star**: at each region's exact centre, raised onto the table in the ASCII region.
4. **Each region's obstacle**, built so that only the *third* medium gets you through: a walled garden in pencil (walk through walls as ASCII), a high table in ASCII (jump up in pixels), and a lake in pixels (walk on water in pencil).
5. **Scattered trees and walls** elsewhere.

Point 4 is the puzzle design. Each star is "safe from you only in its own medium", and you must redraw the ground twice ([[activity:predict-cast]]).

## tests
at: 299-335
sym: #[cfg(test)]
kind: usage
concepts: host-graph
hash: 3ffc7f18a701
up: b6d2ede7

Tests that drive the world through rules alone, no window. Run them with `cargo test -p redraw`.

`redrawing_twice_opens_every_way` checks the puzzle design in [[#premade]]: cast twice at a region's edge, run ten Ticks after each, and the ground is in the medium that lets you in. `words_can_only_be_taken_from_text` checks [[rules/redraw.grg#take]] from outside. Two more check that in [[rules/redraw.grg#war]] each pair has luck of its own, and that it goes the same way in every game. These are good templates for checking a rule you've changed, and [[activity:modify-reach]] uses the same approach.

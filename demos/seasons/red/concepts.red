Ideas particular to seasons. General ideas about Winter and GrGen are in the engine's concepts: [[winter:red/concepts.red#host-graph]].

## season-by-place
kind: concept rationale
needs: winter:concept:eval
up: 4d472e09

**A season isn't a state of the game. It's four amounts at each place.** Every plot has `spring`, `summer`, `autumn` and `winter`, each from 0 to 1, and a `lag` that says how far behind the year it is ([[rules/seasons.grg#climate]]).

Example: at year 0.25 a plot with lag 0 has 0.71 of spring and 0.71 of summer. One with lag 0.27 has 0.61 of spring and still 0.79 of winter.

Rules multiply by these amounts instead of asking "is it winter?". A few things follow without any code for them:
- seasons cross the island as fronts;
- most things start and stop gently;
- colours, gravity and specks in the air can be mixed from the same four numbers ([[src/land.rs#mix]], [[src/game.rs#walk]], [[src/game.rs#motes]]).

Adding a law means choosing what to multiply by. `if { p.winter > 0.5; }` would bring the hard edges back. One rule does this: a tip becomes a bulb only where `p.spring > 0.25` ([[rules/seasons.grg#grow]]).

## rates-per-tick
kind: concept pitfall
needs: winter:concept:fixed-step
up: 742a100f

**Every rate in the rules is "so much per tick", and a tick is a tenth of a second.** `p.heat + (goal - p.heat) * 0.06` means 6% per tick. No rule scales by how long a year is. Only the *year* moves on by `::dt / ::seconds` ([[rules/seasons.grg#tick]]).

So these two are very different:
- **Hurrying** gives more ticks per second. The same year, sooner.
- **`--length 60`** gives fewer ticks per year: 600 instead of 2,400. Plants have a quarter of the time to grow and seams a quarter of the time to strain. In a year of 60 seconds 8 seams break. In one of 240, over 1,200 do ([[activity:predict-length]]).

Tests use short years to be quick ([[src/game.rs#tests]]). What they show about growth or cracks doesn't carry over.

## closed-water
kind: concept
needs: winter:concept:eval
up: a8954cf2

**Water is moved, never made or lost.** It's in the ground, in the sky (`::sky`) or in the mirror (`::mirror`), and the total stays at about 541 for good.

Round it goes: heat, autumn and winter dry the ground into the sky ([[rules/seasons.grg#weather]]). Winter lets the sky fall as the mirror, spring lifts the mirror up again and rains it onto the ground ([[rules/seasons.grg#condense]]). The mirror isn't an effect that's switched on in winter. It's where the water is.

The rule for writing rules: every `+` has its `-` in the same `eval`. A test adds it all up ([[src/world.rs#tests]]). Heat isn't kept like this, and needn't be: it comes from light and goes again.

## ways-between-plots
kind: concept
needs: winter:concept:edge-class winter:concept:inheritance
up: d3a10a0f

**What lies between two plots is a class of edge, and rules ask for the property they need.** `Seam` means they touch, `Open` means things pass. `Joined` is both, `Rift` only the first, `Fold` only the second ([[rules/seasons.gm#seams]]).

This is what makes the effects of one thing on another come for free. A crack stops heat, water and lamplight, and a fold lets them through between places 18 metres apart. [[rules/seasons.grg#spread]] and [[rules/seasons.grg#shine]] know about neither.

If you add an edge class, say a bridge of ice, deciding what it `extends` decides most of how it behaves.

## body-of-nodes
kind: concept
needs: winter:concept:retype
up: c3574c7b

**A plant is a tree of nodes, and growing means that a node changes class and gets children.** A `Tip` turns into a `Stem` with new tips, or into a `Bulb` ([[rules/seasons.grg#fork]], [[rules/seasons.grg#grow]]).

Each part knows its angle to the part below and nothing about where it is. Drawing walks up the tree and adds the angles ([[src/look.rs#tree]]). It's like a skeleton of bones, or Transforms with parents in Unity, but rules can match on it: "a tip at depth 3 whose plant has sap and whose plot has spring".

What belongs to the whole plant (sap, lift) is on one `Plant` node, which all parts point to.

## player-as-a-node
kind: concept
needs: winter:concept:host-graph
up: e1923d4c

**The world knows you only as a node with two kinds of edge**: `Stands` to a plot, and `Carries` to a lamp or seeds ([[rules/seasons.gm#walker]]). Position, speed and camera are Rust's ([[src/game.rs#seasons-struct]]).

You act on the world in just two ways: by applying a rule ([[src/game.rs#act]]), and by standing somewhere, which strains the ground in autumn ([[rules/seasons.grg#tire]]).

With the `Stands` edge gone, there is nobody. The forecast is run like that, and so are most tests ([[src/world.rs#standing]]).

## check-again
kind: concept
needs: winter:concept:all-bracket winter:concept:exec
up: a7d97415

**A match found by `[A]` can be out of date by the time it's applied. If matches can get in each other's way, look again just before changing anything.** `[A]` finds all matches first. The first rewrite may take away what the second one counted on, and the second is applied all the same. (Only a match that has lost one of its own nodes or edges is passed over.)

The way to look again is to do the change in a second rule, called by the first:

```
rule Gather { ...find two lamps...; modify { --- exec(Bring(a, b)); } }
rule Bring(a:Plot, b:Plot) { ...check once more...; modify { ... } }
```

An `exec` runs after each rewrite, so every `Bring` sees what the one before it did.

In this game it's done right once, in [[rules/seasons.grg#gather]], done by half in [[rules/seasons.grg#sprout]] (neighbours aren't checked again), and missing in [[rules/seasons.grg#fork]], where two tips spend the same sap, and in [[rules/seasons.grg#wither]], where two plants can leave a seed on the same plot. A second cure is a condition so strict that all matches together can't do harm.

## fold
kind: concept
needs: concept:ways-between-plots winter:concept:window
up: 49195027

**A fold makes two far places one: for heat, for light, for the eye and for your feet.** One `Fold` edge is behind all of it:
- the rules treat it as an `Open` edge ([[rules/seasons.grg#gather]] makes it, Spread and Shine use it);
- the renderer shows it as a window at each end ([[src/game.rs#fold-windows]]);
- the game moves you, and the camera after you, by the distance between the ends ([[src/game.rs#travel]], [[src/game.rs#view]]).

Both ends face the same way, so going through is only a shift ([[src/look.rs#fold]]). See it in [[demo:through-a-fold]].

## mirror
kind: concept
needs: concept:closed-water winter:concept:window
up: d24b37ca

**Winter's sea, which reflects the island as it will be in half a year.** Three things that share a surface:
- **water**: the amount in `::mirror`, and the height that comes of it ([[rules/seasons.grg#level]], [[src/world.rs#sea]]);
- **a picture**: a window into a second scene, upside down ([[src/game.rs#mirror-window]]);
- **a floor**, for as long as you keep moving ([[src/game.rs#sinking]]).

It's different from a real mirror in one way that tells you what it is: you aren't in it.

## repeatable-future
kind: concept rationale
needs: winter:concept:snapshot winter:concept:random
up: a4a6bad7

**If all that a world depends on is in its graph, a copy that is run ahead shows exactly what will happen.** Not a guess and not a separate, simpler model: the same rules, sooner.

It holds here because
- the graph has everything in it: the year, the sky, even the state of the random numbers ([[src/world.rs#new]]);
- rules read nothing from outside, no clock and no input;
- lists of elements, which decide the order of matches, are copied too ([[winter:concept:match-order]]).

You are what it doesn't know. When you change something, the forecast is thrown away and begins again ([[src/flow.rs#live]]). `the_forecast_comes_true` tests it with `==` ([[src/flow.rs#tests]]).

[[winter:concept:background-job]] is the engine's own help for work on a copy. seasons keeps threads of its own instead, since its forecast never finishes.

## two-clocks
kind: concept
needs: winter:concept:fixed-step winter:concept:blend
up: 4702b3bd

**Your body moves 120 times a second, the world 10 times.** 901 plots can't be worked out 120 times a second, and needn't be.

What moves with the world must not jerk along at ten steps a second. So the game keeps where things were and where they are, and `progress` from 0 to 1 says how far it is from one to the other ([[src/game.rs#flow]]). It's done for plants ([[src/look.rs#risen]]), for the mirror, and for you if they carry you ([[src/game.rs#carried]]). Ground isn't blended: it moves so little that you don't see it.

The world's tick runs on another thread while the last one is shown ([[src/flow.rs#file]]).

## look-not-graph
kind: concept
needs: winter:concept:host-graph
up: 61b9419a

**The game never looks at the graph. It gets a `Look`: everything there is to see and touch, worked out once after each tick.** ([[src/look.rs#look-struct]])

- The graph stays on its own thread, and no lock is needed.
- Present and forecast are drawn by the same code.
- Changing how something looks can't change how it behaves.

The price is a delay. You see the last tick, and what you do shows one or two ticks later ([[src/game.rs#act]]).

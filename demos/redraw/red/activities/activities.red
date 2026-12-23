Activities for redraw, roughly in the order of [[path:how-redraw-works]]. They follow PRIMM: *predict* before reading or running, *run* to check, *investigate* what's surprising, *modify* working code, then *make* something new.

## predict-model
kind: activity predict
about: [[rules/redraw.gm#plot]]
up: d431032f

Before reading the notes on the model: a wall stands on a plot of ground. In the graph, is "this plot has a wall" an **attribute** of the plot (like `medium`) or an **edge**? Write down your guess and one reason, then look at [[rules/redraw.gm#things]].

### answer
An **edge**: `Wall -On-> Plot`. A `Wall` is a node of its own, and a plot knows what stands on it only through an incoming `On` edge.

The reason matters more than the answer. As an edge, "what stands here" is something rules can *match* (`t -o:On-> p`) and *rewire* ([[rules/redraw.grg#take]] deletes `o` and adds a `Carries` edge). The wall itself moves, keeping its identity. With an attribute like `thing:int`, taking a word would mean copying a number around.

## predict-cast
kind: activity predict
about: [[rules/redraw.grg#cast]]
demo: [[demo:stepper]]
up: 9ac213b5

You stand on **ASCII** ground (medium 1) and cast. Using only `p.medium = (p.medium + 1) % 3 + 1`, what medium is your plot now? What if you cast on the same plot once more?

Write both answers down, then check in the stepper: click a green (ASCII) plot, and click it again.

### answer
(1 + 1) % 3 + 1 = **3, pencil**. Then (3 + 1) % 3 + 1 = **2, pixels**.

ASCII → pencil → pixels → ASCII. Casting twice gives the *third* medium, the one that is neither where you started nor what one cast gives. Each region's obstacle is built so that only that third medium gets you past ([[src/world.rs#premade]]). That's why the tests cast twice ([[src/world.rs#tests]]).

## predict-wave
kind: activity predict
about: [[rules/redraw.grg#tick]]
demo: [[demo:stepper]]
up: 5c763c20

In the stepper, cast on a plot in the middle of a large patch of one medium. **Before pressing Tick**, predict:
1. after one Tick, which plots have changed medium?
2. after three Ticks?
3. after many Ticks, how far from the cast plot does the change reach?

Then press Tick one at a time and watch. Hover plots to see `wet` and `soon`.

### hints
Spread needs `a.wet > 0`. After `Cast`, only one plot has `wet > 0`. And look at what `Dry` does to that plot in the same Tick.

### answer
1. Its six neighbours, if they are in the same medium as the cast plot was. The wave moves **one ring per Tick**, because `[Spread]` finds all matches before changing anything ([[winter:concept:all-bracket]]).
2. Three rings.
3. **8 steps.** `Cast` sets `wet = 8`, each ring gets one less, and the ring reached with `soon = 0` changes medium but never spreads. Ground of another medium stops it earlier ([[concept:media-cycle]]).

If you predicted the whole patch changes on the first Tick, that's the most common surprise here. Something like it would happen if the rule wrote `wet` at once *and* searched again after each rewrite, as `Spread*` does ([[concept:double-buffer]]).

## investigate-overlap
kind: activity investigate
about: [[rules/redraw.grg#spread]]
demo: [[demo:stepper]]
up: 64f620e5

In the stepper: cast once, press Tick once, then press **Matches of Spread**. Every arrow is one match, from `a` (wet) to `b` (to be redrawn).

1. Find a plot that is the `b` of **two** matches. Why does this happen on a hex grid?
2. `[Spread]` will rewrite that plot twice in one pass. Does the order matter here? Can you construct a situation where it would?

### answer
1. A plot in the next ring usually touches two plots of the current ring. Each pair is a separate match of `a <-:Beside-> b`.
2. Here, no: both matches write `b.medium = a.medium` with the same medium, and `soon = a.wet - 1` with the same `wet`, since the whole ring has one `wet`. It would matter where **two waves of different age meet**. Cast on a plot, press Tick once, then cast on another plot of the old medium two steps away. Now some plots have one neighbour with `wet` 8 and one with 7. Such a plot gets `soon` 7 or 6, whichever rewrite runs last, and "last" depends on match order ([[winter:concept:match-order]]). The *medium* is never in doubt, a common wrong guess: only one medium beats `b`'s, so all its matches bring the same one. GrGen's docs warn about exactly this: all-bracketing is unsafe when matches share elements.

## explain-soon
kind: activity explain
about: [[rules/redraw.grg#dry]]
up: b4e3ebd3

Explain in two or three sentences, in your own words, **why redraw needs `soon` at all**, given that `[Spread]` already finds all its matches before applying any. Then ask the tutor to check your explanation.

Hint for testing your explanation: imagine Spread wrote `b.wet = a.wet - 1` directly, and Dry were `wet = wet - 1`. Trace one Tick for the cast plot and one neighbour.

### answer
`[Spread]` stops a plot reached this pass from spreading in the *same* pass. But something must also end the front: a plot on the front must go dry *next* tick, while a plot reached now must become wet. With one number, Dry can't tell these apart. Both are simply "wet". With `wet = wet - 1` instead, every plot would stay wet for several ticks and spread again and again, making a thick, blurry wave rather than a one-ring front. `soon` says "what you will be next tick", so Dry can apply it to everything at once: this is [[concept:double-buffer]].

## predict-floor
kind: activity predict
about: [[src/world.rs#cell-floor]]
up: 6757559b

Fill in the floor height (above the plot's own height) for each case, using only [[src/world.rs#cell-floor]]:

| | ASCII | pixels | pencil |
|---|---|---|---|
| wall | ? | ? | ? |
| water | ? | ? | ? |
| tree | ? | ? | ? |

Then: which cell in this table is the garden's puzzle, and which is the lake's?

### answer
| | ASCII | pixels | pencil |
|---|---|---|---|
| wall | 0 | 5.2 | 5.2 |
| water | -1.6 (drowns) | -1.6 (drowns) | -0.15 |
| tree | 0 | 0 | 0 |

The garden is walled and starts in pencil: **wall in ASCII** is 0, so you walk through. The lake starts in pixels: **water in pencil** is -0.15, so you walk across. Trees never block feet (only the camera, in [[src/game.rs#view]]). That's a possible law to add: see [[activity:make-erase]].

## trace-new
kind: activity trace
about: [[src/world.rs#beside-edges]]
up: 29b903fe

Trace the `Beside` edges that [[src/world.rs#beside-edges]] adds from the cell at row 0, column 0, and from the cell at row 1, column 0. Give the `(r, c)` of each neighbour.

Then check by drawing the six hexagons around `(1, 0)` using `middle(r, c)`, and confirm that no pair of neighbours is joined twice.

### answer
From `(0, 0)`: `below = 0 + 0 = 0`, so `(0, 1)`, `(1, -1)`, `(1, 0)`.

From `(1, 0)`: `below = 0 + 1 = 1`, so `(1, 1)`, `(2, 0)`, `(2, 1)`.

`middle(1, 0)` is x = 1 (odd rows are shifted right by 1), so its neighbours in row 0 are at x = 0 and x = 2: columns 0 and 1. Those two cells add the edges to `(1, 0)` themselves, as their "below" neighbours. Each pair is joined once, in one direction.

## predict-split
kind: activity predict
about: [[src/world.rs#split]]
up: 859c66e4

You hold the lens, see the preview, and then cast for real without moving. Will the real result always be **exactly** what the lens showed? Think about what could differ between the copy and the real world, and about what `split` does *not* copy.

### answer
While stars are missing, yes, as long as no rule tick comes between. The copy has the same graph (including its random-number state) and the same rules, so the same steps give the same result ([[src/game.rs#lens]]).

What isn't copied is the **engine**: `split` makes a fresh one, and an engine keeps its plans for searching for a while. A new engine may plan differently from an old one and so find matches in another order ([[winter:concept:search-plan]]). In redraw the numbers of plots and edges that plans are made from never change, so this isn't expected to happen. Where the last search stopped is no difference either: that is kept in the graph, and copied.

What does differ comes at the end of the game. Once every star is found the real world is also at war, and the lens leaves that out: it runs only `Tick` ([[src/game.rs#lens]]). And of course if a rule tick happens between preview and cast, the world has moved on. `changes` in [[src/game.rs#change]] exists to notice that.

## predict-jump
kind: activity predict
about: [[src/game.rs#walk]]
up: 473e1f4a

The ASCII region's star sits on a "high table" 4.4 above the ground ([[src/world.rs#premade]]). A normal jump peaks at 1.0 and a pixel jump at 4.9. A step up is allowed if it's less than 0.5.

Without reading the test, predict: from ground at height 0.4, can you reach the table in pencil? In pixels? Then read `the_table_can_be_climbed_only_in_pixels` in [[src/game.rs#tests]].

### answer
The table is 4.0 above ground at 0.4. A pencil jump (1.0) is far short. A pixel jump (4.9) clears it, and once your feet are higher than the table top, you can move over it. So only pixels work, which is why the test first casts twice (ASCII → pencil → pixels) and then jumps repeatedly while walking.

## parsons-take
kind: activity parsons
about: [[rules/redraw.grg#take]]
up: 51f75d42

Put these lines in order to make the `Take` rule: you can take the word of a thing standing on ASCII ground, if you aren't already carrying one. One line doesn't belong.

### lines
```
rule Take(w:You, t:Thing) {
    t -o:On-> p:Plot;
    if { p.medium == 1; }
    negative { w -:Carries-> :Thing; }
    modify { delete(o); w -:Carries-> t; }
}
    modify { delete(t); w -:Carries-> t; }  //! distractor
```

### answer
The distractor deletes the **node** `t` and then tries to attach it. Taking a word moves the thing (delete its `On` edge, add a `Carries` edge). It doesn't destroy it. The `negative` block can go before or after the `if`: both are conditions on the match.

## modify-reach
kind: activity modify
about: [[rules/redraw.grg#dry]]
demo: [[demo:stepper]]
sandbox: yes
up: 1e7766fe

**Make a redraw spread exactly 4 steps instead of 8.**

You work in a sandbox, a copy of redraw made for this activity, so the real game isn't changed. Find the one number that decides the reach, change it, and open the stepper from the sandbox to see the effect. Then press **Check**.

Afterwards, look at [[src/game.rs#lens]]: it runs 9 Ticks for its preview. Is that still right? Is it still *needed*?

### hints
Which rule gives a plot its first `wet`? Follow how `wet` decreases ring by ring in [[rules/redraw.grg#spread]].

### check
```
node red/activities/checks/reach.js 4
```

### answer
In `Cast`, `p.wet = 8` becomes `p.wet = 4`. Nothing in Rust needs to change for the rules to work. The lens's 9 Ticks are now more than needed (5 would do), and would still be enough for any reach up to 8. Duplicating a rule's constant like this is a small coupling between rules and Rust worth noticing: a longer reach would need the lens changed too.

## modify-any
kind: activity modify investigate
about: [[rules/redraw.grg#spread]]
demo: [[demo:stepper]]
sandbox: yes
up: 64f620e5

**Make the wave redraw every plot it reaches, whatever its medium.** Delete the "beats" condition from Spread in your sandbox.

Before running it, predict: the plots just behind the front are dry again (`wet == 0`). Will the wave now spread *backwards* as well? Will it ever stop? Then open the stepper from the sandbox, cast, and Tick slowly.

### check
```
tutor
```

### answer
Yes, it spreads backwards: behind the front, plots are dry and now match as `b`. They're rewritten with the same medium, so nothing *looks* different, but they become wet again. After five Ticks rings 1, 3 and 5 are wet, after six rings 0, 2, 4 and 6. It still stops after 8 Ticks, because `wet` falls by one at every step. The original condition did two jobs at once: confine the wave to one medium *and* keep it moving outwards. Rules often work like this, with one condition doing more than its text suggests.

## make-erase
kind: activity make
about: [[concept:media-laws]]
sandbox: yes
up: b27f4f5b

**Add a law: in pencil, you can rub out a thing.** Standing in front of a tree, wall or water on pencil ground, pressing a new "erase" button deletes it from the world.

Plan before you write. Which part is a *rule*, and which parts are *Rust*? You'll likely touch [[rules/redraw.grg#file]], [[src/game.rs#act]] and [[src/game.rs#bindings]]. Write the rule first and check it in the stepper: type `apply Erase n<plot>` into its command box (hover a plot to see its number).

When it works, ask the tutor to review it. In particular: should erasing be allowed on stars?

### check
```
cargo build --quiet
```

### hints
Look at [[rules/redraw.grg#take]] for the shape of a rule that takes you and a thing, and finds the plot under the thing. Deleting a node also deletes its edges. Does [[src/world.rs#read]] cope with a plot that suddenly has nothing on it?

### answer
One possible rule. It takes the *plot* and finds the thing on it, because type exclusion (`Thing\Star`, "any thing but a star") is allowed on pattern elements but not on parameters:

```
rule Erase(p:Plot) {
    t:Thing\Star -:On-> p;
    if { p.medium == 3; }
    modify { delete(t); }
}
```

In Rust, add `.action("erase", &[key(KeyCode::KeyX), pad(PadButton::East)])` to the bindings. In `act`, take the plot in front of you, as `Put` does, and call `self.change("Erase", &[plot.into()])`. `read` copes, since it simply finds no `On` edge. Deleting is safe here because plots are never deleted, only things, so the invariant in [[src/world.rs#world-struct]] holds. Because the rule refuses stars, you don't need a Rust-side filter like the one Take relies on ([[rules/redraw.grg#take]]).

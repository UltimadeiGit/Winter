A path through Selvedge, from playing it to adding a pattern. Each step says where to look, and what to do there before going on.

## how-selvedge-works
kind: path
concepts: yarn-conserved loose-end winding reach joined two-copies pattern-number

**How Selvedge works, and how to change it.** About two and a half hours, over twelve steps. By the end you'll be able to:
- read rules that take a structure apart and put it together, with `negative`, `optional` and `exec`;
- say what belongs in a graph and what in Rust, and keep the two in step;
- follow one press of a button from the gamepad to a rule and back to the screen;
- change a rule, mend a real bug, and add a pattern, each checked by playing the real game.

You should be at home in some programming language. No Rust, graph rewriting or knitting is assumed. If Winter is new to you, the demo called redraw is a gentler start, and [[winter:concept:host-graph]] and [[winter:concept:rule]] say what a game does with a graph and what a rule is.

Keep one question in mind all the way: ***how can the game be sure that not one stitch is lost?*** Collect the reasons as you go. Step 9 asks for them.

## step-play
kind: step
visit: [[README.md]]
demo: [[demo:first-bridge]]
ask: activity:predict-first-colour

**1. Play it, or watch it.** Predict the colour first. Then run `cargo run --release -p selvedge` and get over the first gap, or start the demo and look through its five pictures. Watch the number in the corner: where does it go, and does it come back?

## step-model
kind: step
visit: [[rules/selvedge.gm]]

**2. What knitting is made of.** 32 lines. On paper, draw a cloth of two rows of three stitches with every edge it has: `Then`, `Hangs`, `In`, `Above`, `Of`, `Tip` and `Last`. You'll use the drawing in the next steps. Notice what the graph *doesn't* say: where anything is.

## step-pull
kind: step
visit: [[rules/selvedge.grg#pull]]
ask: activity:predict-hanging
up: d3a871ac

**3. Taking a stitch.** Do `Pull` on your drawing, twice, with a pencil and a rubber. Then predict what happens when something hangs from the end. If `negative` or `exec` is new to you, read [[winter:concept:negative]] and [[winter:concept:exec]].

*The question:* what happened to the node `s`?

## step-knit
kind: step
visit: [[rules/selvedge.grg#knit]]
ask: activity:parsons-knit
up: 986a2db1

**4. Giving it back.** Put the shuffled rule together. Then compare it line by line with `Pull`: which edge of yours did it *not* restore, and which rule does that?

## step-reach
kind: step
visit: [[rules/selvedge.grg#cast-on]]
ask: activity:trace-reach
demo: [[demo:lace-and-flowers]]
up: e4049269

**5. How far it holds.** Trace the four chains with [[rules/selvedge.grg#next-row]] beside you. Then run the demo, once with lace and once with plain, and read [[rules/selvedge.grg#bloom]]. All of the game's puzzles are made from this one number ([[src/land.rs#sheets]]).

## step-copies
kind: step
visit: [[src/world.rs]]
ask: activity:explain-two-copies
up: 1e1ca04e

**6. The other copy.** Read [[src/world.rs#pull]] and [[src/world.rs#knit]], and see how each does everything twice. Then explain why, in your own words. Look also at [[src/world.rs#add]]: 33,798 stitches get into the graph *without* a rule.

## step-press
kind: step
visit: [[src/game.rs#pull]]
up: 5282c8e2

**7. From a button to a rule.** Follow holding Q, from [[src/game.rs#bindings]] through [[src/game.rs#tick]], [[src/game.rs#pull]] and [[src/world.rs#pull]] to the rule. Then work out with [[concept:owed-stitches]]: at 120 ticks a second and 28 stitches a second, on which tick does the second stitch come, if the first comes on tick 1? (`owed` starts at 1. At a steady 28 it's tick 5. The rate rises as you hold, by 110 a second each second, and that brings it to tick 4.)

## step-change
kind: step
visit: [[activity:modify-reach]]

**8. Your first change.** One number, checked by the real game. Say beforehand how many files you'll touch, and which test will fail.

## step-end
kind: step
visit: [[src/game.rs#knit-whole]]
demo: [[demo:last-pull]]
ask: activity:investigate-hom
up: 47e69660

**9. The last pull.** Run the demo, then read [[src/game.rs#begin-the-end]] for the order it goes in and [[src/land.rs#blanket]] for how the picture is made to fit. Then look into the line in `Splice` that seems to do nothing.

*The question, now:* write down why no stitch can be lost. You should have at least three reasons: one from the rules, one from a test, and one from a `debug_assert`. Compare [[concept:yarn-conserved]].

## step-wool
kind: step
visit: [[src/wool.wgsl]]
ask: activity:predict-glow

**10. What makes it wool.** So far all is about yarn, and nothing about how it looks. Read the file's overview and [[concept:tone-and-dye]], then predict what a smaller glow does. If you don't care for shaders, skip this one. Nothing later needs it.

## step-bug
kind: step
visit: [[src/game.rs#work]]
up: cee1d483

**11. Mend something.** Do [[activity:modify-rejoin]] **before** you read the note on `finish_row`, for that gives it away. It's a common kind of bug, two records of one thing that disagree for a moment, and you've seen in step 6 how the rest of the game guards against it.

## step-make
kind: step
visit: [[activity:make-garter]]
up: a25678f6

**12. Make a pattern.** Two languages, six files, and a compiler that notices little of it. Make your list of places first, then compare it with [[concept:pattern-number]]. When it works, take a picture of it.

From here, [[winter:crates/winter-graph/src/engine.rs#apply]] shows what happens inside each `apply`, and [[winter:concept:finish-shader]] tells of other games' looks.

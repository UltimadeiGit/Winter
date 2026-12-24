A path through bylaw, from watching a law change to adding a thing that laws can be about.

## how-bylaw-works
kind: path
concepts: law-as-rule laws-in-the-graph one-change-a-step proof

**How a game lets its player rewrite the laws of nature.** About two and a half hours over thirteen steps. At the end you can:
- say how four pictures become a rule that the engine compiles while the game runs;
- say why no player can hang or flood the world, whatever they write;
- show the consequences of a change before it's made, by running the real rules on a copy;
- change how laws spread, with a test to prove it;
- add a new kind of thing, and know every place that must hear of it.

You should be used to programming. No Rust, GrGen or WGSL is assumed, but if graphs and rules are quite new to you, redraw is a gentler start.

Keep one question in mind: ***where is a law?*** On the block, in the graph, in a file, in the engine? Each step moves the answer on.

## step-play
kind: step
visit: [[README.md]]
demo: [[demo:thinning]]
ask: activity:predict-turned

**1. Change a law.** Do the prediction, then watch the demo, or play the first minute yourself with `cargo run --release -p bylaw`. Look at the strip above the pictures. You'll soon know what it says. *Where is the law? On the block, it seems.*

## step-model
kind: step
visit: [[rules/bylaw.gm#picture]]
up: d1536bd7

**2. What a law is made of.** Read the 31 lines of the model with their notes. Then draw the river's law as nodes and edges: a block, four pictures, four edges with their places. How would you turn it round without touching a picture? *So the law is in the graph.*

## step-fixed-rules
kind: step
visit: [[rules/bylaw.grg#file]]

**3. What you can do.** Read `Turn`, `Swap`, `Lift` and `Put`. Check your answer from step 2 against `Turn`. Then search this file for the rule that makes trees grow. It isn't there, and that is the point of the next step.

## step-write
kind: step
visit: [[src/law.rs#write]]
ask: activity:trace-write
up: be900fce

**4. Laws as text.** Read [[concept:law-as-rule]], then write down by hand what the game writes for the law about you. Why are there two rules about YOU? *The law is a piece of text.*

## step-rule
kind: step
visit: [[src/law.rs#rule]]
ask: activity:parsons-law
up: 47b88bd6

**5. One law, line by line.** Put the shuffled rule together first and read the note after. Each line of the rule keeps a promise that the game makes. Which promise goes with which line?

## step-compile
kind: step
visit: [[src/world.rs#enact]]
up: e12ec608

**6. From text to law.** Read `enact` with [[src/world.rs#compile]], and [[src/world.rs#new]] for how it all begins. When the program is thrown away and a new one made, what happens to the trees? *The law is in the engine too, and somebody has to keep the two in step.*

## step-reach
kind: step
visit: [[rules/bylaw.grg#spread]]
ask: activity:trace-reach
up: 13ffe540

**7. Laws spread.** Work out when a law gets to you, and how far it really reaches. The answer to the third question comes up again in step 12.

## step-ends
kind: step
visit: [[src/world.rs#step]]
ask: activity:explain-ends
up: ef3b0422

**8. Why it can't hang.** The most important idea here: players write rules that are applied "until they don't fit", and still every step ends. Explain it in your own words, then read [[concept:one-change-a-step]] and compare. If you have half a minute, run the test: `cargo test --release -p bylaw -- --nocapture flood`.

## step-proof
kind: step
visit: [[src/game.rs#panel]]
ask: activity:predict-proof
up: 92453203

**9. Seeing it first.** Three worlds at once: the real one, the draft and the proof. Predict how true a proof is, then read [[src/game.rs#proof-loop]]. What would go wrong if it began again after 15 quiet steps, whatever the laws' reach?

## step-burn
kind: step
visit: [[src/world.rs#laws]]
ask: activity:predict-burn
demo: [[demo:wrong-order]]
up: 145f859e

**10. Laws together.** Each law is one line, and what they do together is written nowhere. Predict what comes of two of them once the river is gone, then watch the demo. If you like puzzles, do [[activity:investigate-way-out]] now.

## step-print
kind: step
visit: [[src/print.wgsl#gouge]]
demo: [[demo:whole-game]]
up: a6113264

**11. How it is printed.** A walk round the back. Read [[concept:cuts]] and [[concept:printing]], then `gouge` and [[src/print.wgsl#materials]]. In the pictures of the demo, find a cut that follows a tree's crown, a colour that has slipped from its outline, and a gap left round something black in front of something black. Which lines of the shader make each?

## step-modify
kind: step
visit: [[activity:modify-local]]

**12. Change it.** Make laws local, in a sandbox with a check. The obvious change fails, by 1.0. Run the game's own tests afterwards as well and look at which one breaks.

## step-make
kind: step
visit: [[activity:make-thing]]

**13. Make something.** Add an eighth thing to the world. You'll touch five files, and a compiler that watches over only half of them ([[concept:kept-twice]]). Notice which file you *don't* have to change. By now you can answer the question from the beginning: *where is a law?*

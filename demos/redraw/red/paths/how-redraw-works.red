A path through redraw, from playing it to changing it. Each step names where to look, and what to do there before moving on.

## how-redraw-works
kind: path
concepts: graph-is-truth media-cycle double-buffer media-laws

**How redraw works, and how to change it.** About two hours over twelve steps. You'll learn:
- how a Winter game keeps its world in a graph, and changes it only with rules;
- how to read and write GrGen rules: patterns, conditions, negative patterns, sequences;
- how a game built on Winter is shaped: the `Game` trait, fixed ticks, drawing each frame;
- how to check a change to a rule, by prediction, in the stepper, and with a test.

You should already be comfortable programming, perhaps in a game engine like Unity. No Rust or GrGen is assumed. When you meet Rust you don't know, ask the tutor: it knows where you are on this path.

Steps marked *predict* ask you to commit to an answer before you look. It feels slower. It's the part that makes things stick.

## step-play
kind: step
visit: [[README.md]]
demo: [[demo:lake-script]]

**1. Play it.** Read the README's table of laws. Then either run `cargo run --release -p redraw` and find one star, or open the demo *Crossing the lake* to watch a scripted run.

Keep one question in mind for the whole path: *where in the code does each law in that table live?* You'll have the answer by step 8.

## step-model
kind: step
visit: [[rules/redraw.gm#file]]
ask: activity:predict-model

**2. What the world is made of.** Do the prediction, then read the model and its notes. Note what is *not* in the graph: your position. Why might that be?

## step-graph-concept
kind: step
visit: [[winter:concept:host-graph]]

**3. Graphs and rules in Winter.** A short read on how a game holds a graph and changes it with rules, and on the ideas you'll see named everywhere: [[winter:concept:pattern]], [[winter:concept:rule]], [[winter:concept:isomorphic]].

## step-build
kind: step
visit: [[src/world.rs#new]]
ask: activity:trace-new
up: da1e31ca

**4. Building the world.** Read how `World::new` lays out the hex grid and fills in the graph, then trace the edges for two cells. Look for the six subgoals in the note. Most games built on Winter have the same six.

## step-cast
kind: step
visit: [[rules/redraw.grg#cast]]
ask: activity:predict-cast
demo: [[demo:stepper]]
up: c104045d

**5. The first rule.** Predict what `Cast` does to a plot's medium, then open the stepper and click plots to check. This is where [[concept:media-cycle]] comes from.

## step-wave
kind: step
visit: [[rules/redraw.grg#tick]]
ask: activity:predict-wave
demo: [[demo:stepper]]
up: 5c763c20

**6. The wave.** The heart of the rules. Predict the wave, step it in the stepper, and read `Tick`, `Spread` and `Dry`. Then do [[activity:investigate-overlap]] and [[activity:explain-soon]]. Explaining it in your own words is the point: ask the tutor to check yours.

## step-read
kind: step
visit: [[src/world.rs#read]]
ask: activity:predict-floor
up: eca8957d

**7. From graph to game.** How the world is copied out of the graph after each rule, and what the game does with it. Read [[concept:graph-is-truth]], then predict the floor heights.

## step-loop
kind: step
visit: [[src/game.rs#file]]
ask: activity:predict-jump

**8. The game loop.** `tick` at 120 Hz, the rule tick at about 11 Hz, `walk`, `act`, `view`. By now you can answer step 1's question. Check yourself against [[concept:media-laws]].

## step-words
kind: step
visit: [[rules/redraw.grg#take]]
ask: activity:parsons-take
up: 51f75d42

**9. Words.** A rule with a negative pattern, and rewiring edges rather than changing attributes. Put the shuffled rule back together, then read the pitfall in the note: which part of the law is enforced in Rust?

## step-lens
kind: step
visit: [[src/game.rs#lens]]
ask: activity:predict-split
up: 81b7633d

**10. Seeing ahead.** The lens forecasts a redraw by running the rules on a copy. Read it with [[src/world.rs#split]] and [[winter:concept:snapshot]], then [[src/game.rs#lens-window]] for how it's shown.

## step-modify
kind: step
visit: [[activity:modify-reach]]

**11. Change it.** Your first change, in a sandbox with an automatic check. Then try [[activity:modify-any]], and before you run it, predict what breaks.

## step-make
kind: step
visit: [[activity:make-erase]]
up: 4dd76f43

**12. Make something.** Add a law of your own, deciding what belongs in a rule and what in Rust. Then ask the tutor to review it. From here, [[winter:crates/winter-render/src/ink.wgsl#media]] is a good next place: how the three media are actually drawn.

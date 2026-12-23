A path through Because, from playing it to changing it. It gives away how the pages are solved.

## how-because-works
kind: path
concepts: event-node thread pulled-thread how-far

**How Because works, and how to change it.** Twelve steps, with one question all the way through:

> *Who decides that one thing happened **because** of another?*

You'll learn
- how to read rules in which every event is a node, and time is a number;
- how an engine that records its own rules can explain what happened;
- how "what if this hadn't happened?" can be answered by running everything again;
- how a scene is drawn so that it can go backwards.

You should be able to program, but needn't know Rust or graph rules. Winter's own ideas have notes too, and the steps link to them. Where a step says *predict*, commit to an answer before you look.

## step-play
kind: step
visit: [[README.md]]

**1. Play it.** `cargo run --release -p because`, all four pages. Try wrong threads too: they are most of the game.

Then answer for page one: who decided that the vase fell *because* the cat leapt? Was it written down somewhere? Keep your answer. You'll check it in step 6.

## step-things
kind: step
visit: [[rules/because.gm#file]]
up: bcc9c88a

**2. What there is.** Things, ties between them, and events. Read [[rules/because.gm#ties]] and [[rules/because.gm#event]], and beside them page one as data in [[src/cases.rs#page-one]].

If graphs with classes are new to you, read [[winter:concept:host-graph]] and [[winter:concept:node-class]] first. The idea to take along is [[concept:event-node]].

## step-first-rule
kind: step
visit: [[rules/because.grg#ring]]
ask: activity:parsons-topple
up: ccb15e4b

**3. One rule.** `Ring` has the shape of nearly every other. Find its four parts, then read [[rules/because.grg#topple]] and put that rule together from its lines.

A part of the answer is here already: the rule says what it *needs*. It doesn't say "because".

## step-beat
kind: step
visit: [[rules/because.grg#beat]]
ask: activity:predict-forgotten-negative
up: feb1fdde

**4. One beat.** How all the rules are tried, again and again, and what ends that. Read [[concept:beat]] for why a cause has to be older than what it leads to.

## step-page-one
kind: step
visit: [[rules/because.grg#falls]]
ask: activity:predict-lamp
up: 53865926

**5. The whole of page one.** Predict what happens without the lamp's going out, then read the ladder of four ways to die. Now do [[activity:trace-wire]] with a pencil. If you can do that one, you can read all the rules of this game.

## step-threads
kind: step
visit: [[src/story.rs#history]]
ask: activity:explain-absence
up: 682b9612

**6. Where the threads come from.** Now check your answer from step 1. *Nobody wrote it down.* A thread is what a rule matched, read from the engine's record ([[winter:concept:recorded-causes]]).

Then the other side: what can such a thread never show? Explain it in your own words.

## step-what-if
kind: step
visit: [[src/story.rs#tell]]
ask: activity:predict-rope
up: 51d18159

**7. What if?** The other half of the game: `never`, and running it all again ([[concept:pulled-thread]]). Page two shows best why taking something away so often doesn't help. Look for [[concept:backup-cause|the second causes]] in its rules.

After that, read [[src/story.rs#tests]] and run the test it tells you about. It prints every story in the game.

## step-pull
kind: step
visit: [[src/game.rs#pull]]
ask: activity:trace-shots
up: d714dd27

**8. From two stories to a comic.** You pull a thread. The new story is there at once, and the picture takes six seconds to catch up. Work out what will be shown, and in which order.

[[demo:the-piano]] shows where comparing by name alone gives something odd.

## step-draw
kind: step
visit: [[src/sets.rs#vase]]
demo: [[demo:cut-the-lamp]]
up: 6b70b8ce

**9. Drawing what can be undone.** Read [[concept:how-far]], then the vase, from standing to shards. Why does nobody have to write how a vase mends itself?

If the look interests you more than the story, turn off here to [[src/look.wgsl#file]] and come back later.

## step-you
kind: step
visit: [[src/cases.rs#pages]]
ask: activity:investigate-last-page
demo: [[demo:the-last-page]]
up: ee1dfa11

**10. The last page.** What you did on the other pages becomes events with threads of their own. Take away the villain, and find out why that doesn't help.

## step-modify
kind: step
visit: [[activity:modify-patience]]
demo: [[demo:the-knife]]

**11. Change a rule.** One number, in a sandbox, with a check. Predict it first. The obvious guess is off by one, and the reason is in step 4.

## step-make
kind: step
visit: [[activity:make-small-thing]]
up: 231f4b7f

**12. Make a small thing happen.** Add an event of your own to a page. When it has its number and its thread, aim at it, and ask the question again: who decided that this happened *because* of that?

You wrote a rule that needs something. The rest followed. A good place to go next is [[winter:crates/winter-graph/src/engine.rs#history]], where the engine does the writing down.

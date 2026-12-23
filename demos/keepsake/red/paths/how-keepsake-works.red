A path through Keepsake, from watching it to changing it. Each step names where to look, and what to do there before moving on.

## how-keepsake-works
kind: path
concepts: shelf glass-number self-held-world across-worlds print-parts-ways drawn-again

**How a world can be inside itself, and how to change what happens there.** About two hours over twelve steps. By the end you can:
- draw the two kinds of graph that Keepsake is made of, and say why nothing in them is endless;
- read a rule that works on two graphs at once, and write one that works on one;
- explain how a hand comes out of the sky without any code that draws it there;
- change a rule and prove with a script and a test what your change did;
- add a new law to the world, half rule and half Rust.

You should be comfortable programming, perhaps in an engine like Unity. No Rust or GrGen is assumed. When you meet something you don't know, ask the tutor: it knows where you are on this path. If you want to solve the puzzles yourself, play first (`cargo run --release -p keepsake`, five minutes), since the path gives them away.

Keep one question in mind throughout: ***whose* hand is that in the sky, and where in the code does it come from?**

## step-watch
kind: step
visit: [[README.md]]
demo: [[demo:a-rock-out-of-the-globe]]
ask: activity:predict-one-rock

**1. Watch one rock.** Read the first half of the README, answer the prediction, then run the demo. Write down your guess for the path's question, too. It's fine if it's wrong.

## step-shelf
kind: step
visit: [[rules/keepsake.gm#shelf]]
ask: activity:explain-glass
up: 67902649

**2. Two kinds of graph.** Thirty-five lines describe everything there is. Read them with their notes, then [[concept:shelf]] and [[concept:glass-number]]. If graphs in Winter are new to you, begin with [[winter:concept:host-graph]]. Then draw the boxes and arrows, and explain them.

## step-build
kind: step
visit: [[src/world.rs#new]]
up: 48e2edb3

**3. A world is put into itself.** Find the two places in `World::new` that make the circle: one line that uses `place` twice, and the number a globe gets. Then think it through: what would the game be like if there were two worlds from the start, with you in the one of glass 1 and the globe on your table showing glass 0?

(What you did in the globe would never happen to you. No hand would come out of your sky, and there'd be no way out.)

## step-simple-rules
kind: step
visit: [[rules/keepsake.grg#lift]]
up: 66cbbc38

**4. Rules in one world.** `Pick`, `Lift` and `Put` are ordinary rules, so this is a good place to learn to read them: a pattern, what must be absent, and what changes. [[winter:concept:rule]] and [[winter:concept:negative]] help. Find out from the notes which law of lifting is *not* in the rule. Where is it?

## step-across
kind: step
visit: [[rules/keepsake.grg#take-out]]
ask: activity:parsons-take-out
up: 684efe61

**5. Rules across two worlds.** The heart of the game. Read `PutIn` first, then [[concept:across-worlds]], and put `TakeOut` back together. Notice that no line asks whether the two worlds are one.

## step-levels
kind: step
visit: [[src/world.rs#can-be-lifted]]
ask: activity:trace-levels
up: 3ba451f1

**6. Nine times, and no further.** Follow a rock and a pencil in and out of the globe. Read [[concept:power-of-nine]] afterwards, for why a size is a whole number here.

## step-api
kind: step
visit: [[src/world.rs#apply]]
ask: activity:predict-empty-hands
up: 0be9abc4

**7. From Rust to rules and back.** How the game calls a rule, what the answer is worth, and how all worlds are read back after each ([[src/world.rs#read]]). The prediction catches most people.

## step-press
kind: step
visit: [[rules/keepsake.grg#print]]
ask: activity:predict-print
demo: [[demo:the-press]]
up: b0ad1cc5

**8. The press.** One `copy`, and the first world is inside its own print. Predict, then watch. For the colours, do [[activity:predict-print-colours]] as well, and follow a colour through [[concept:four-inks]] if you like shaders.

## step-time
kind: step
visit: [[rules/keepsake.grg#turn]]
ask: activity:predict-feet
up: 130993bf

**9. Time.** Ten times a second, in all worlds. Read `Turn`, `Rise`, `Tread` and `Open` in this order, and say why the order matters.

## step-hand
kind: step
visit: [[src/game.rs#view]]
demo: [[demo:lift-yourself]]
up: 0fbbbe24

**10. The hand in the sky.** Now you can answer the question. Read [[src/draw.rs#into-globe]], [[src/game.rs#hand]] and [[src/draw.rs#world]], then look at the second picture of the demo and find the *same* arm in it more than once. Explain to the tutor, in a few sentences, why it's there. Check yourself against [[concept:drawn-again]].

Then see how the ending needs no more than one edge: [[rules/keepsake.grg#lift-yourself]].

## step-modify
kind: step
visit: [[activity:modify-gates-shut]]

**11. Change a rule.** One small rule and a word where it's called, in a sandbox, with an automatic check. Then find out what your change has done to the game as a whole. That second part is the lesson.

## step-make
kind: step
visit: [[activity:make-stamp]]
up: 2d77354c

**12. Make something.** A law of your own, with a rule and the Rust that calls it, reviewed by the tutor.

From here, two good directions: how things fall and fly while the graph has long moved on ([[concept:shown-and-true]], [[src/game.rs#settle]]), or how a whole look is made in 116 lines ([[src/riso.wgsl]]).

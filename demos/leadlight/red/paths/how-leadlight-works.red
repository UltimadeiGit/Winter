A path through Leadlight, from playing it to changing it. Each step names where to look, and what to do there before moving on.

## how-leadlight-works
kind: path
concepts: window-graph crack-line spark-wave place-patch

**How Leadlight works, and how to change it.** Twelve steps. You'll learn:
- how a shape can be kept as a graph, with no other copy;
- how rules cut it, join it and send things through it;
- how Rust and rules share the work, and where they have to agree;
- how to draw something that changes all the time by remaking very little.

You should be comfortable programming. No Rust or GrGen is assumed.

**One question goes with you all the way: you press E, and the glass cracks. What has to change, and who has to be told?** Write down your guess now. Most people's list is longer than the true one.

## step-play
kind: step
visit: [[README.md#colours]]
demo: [[demo:first-light]]
up: f27eaf75

**1. Play it.** Run `cargo run --release -p leadlight` and light the whale, the weed and the coral. Or watch the first 200 ticks in the demo *first-light*.

Crack a mixed pane at least once, and notice three things: the line runs on into other panes, the halves have different colours, and for a moment you can cross.

## step-model
kind: step
visit: [[rules/leadlight.gm#file]]

**2. What a window is made of.** Read the model with its notes, then [[concept:window-graph]]. If graphs and rules are new to you, read [[winter:concept:host-graph]] and [[winter:concept:rule]] first.

On paper, draw two chips side by side as a graph: 6 spots, 7 sides, 2 chips. How many `Rim` edges has the side between them, and how many have the others? How does a chip find its neighbour?

(Two, and one. Over the side that both have a `Rim` edge from.)

## step-build
kind: step
visit: [[src/world.rs#new]]
up: 74d0b9dc

**3. Where the first graph comes from.** Read [[concept:voronoi-pairs]] and [[src/picture.rs#picture]], then the seven parts of `World::new`.

Look for this: what would go wrong if two neighbouring cells each kept their own corners? ([[src/picture.rs#joined]])

## step-clock
kind: step
visit: [[rules/leadlight.grg#tick]]
up: 967f2094

**4. The clock.** Everything that goes on by itself is in this one list. Learn the difference between `[R]` and `R*` here, as every later step needs it ([[winter:concept:all-bracket]]).

Then find the rule tick in Rust ([[src/game.rs#tick]]). Your crack is *not* in the list. Who starts it?

## step-crack
kind: step
visit: [[rules/leadlight.grg#crack]]
ask: activity:predict-crack
up: a82ba6f9

**5. One cut.** The heart of the game. Do the prediction, then follow the six parts of `Crack` with a pencil, on the two chips you drew in step 2.

Back to the question. A crack through one chip shares a side with the chip next door. What is that neighbour told? (Nothing. `Share` gives it the second half of the side, and that's all.)

## step-run
kind: step
visit: [[rules/leadlight.grg#run]]
ask: activity:trace-run
up: ad0797bc

**6. The crack runs on.** Read `Strike`, `Land` and `Run`, and trace one tip. No list of neighbours is needed: the next pane is found from the spot where the last cut ended.

## step-colours
kind: step
visit: [[rules/leadlight.grg#melt]]
ask: activity:parsons-melt
up: 80f29e04

**7. Colours, and joining again.** Read [[concept:colour-bits]] and do [[activity:trace-mixed]]. Then put `Melt` back in order. Compare it with `Crack`: which of the two makes nodes, and which deletes them?

## step-light
kind: step
visit: [[rules/leadlight.grg#catch]]
ask: activity:explain-sparks
up: 424cda61

**8. Light.** Read [[rules/leadlight.grg#bring]], then the four rules that spread, and explain why there are sparks. The wave cuts glass behind it with the same `Crack` as yours ([[rules/leadlight.grg#adorn]]).

Night spreads in another way, and has a surprise in it: [[activity:predict-leak]].

## step-fly
kind: step
visit: [[src/game.rs#across]]
ask: activity:predict-gap
up: ded70e62

**9. What Rust does.** Read [[src/game.rs#fly]] and [[src/game.rs#act]]. Flying asks the graph for the walls near you in every tick. So the crack you made is in your way, or lets you by, without anyone having told the flying code.

Then look at a place where Rust *does* remember something between ticks, and what it has to ask because of that: [[src/game.rs#stale-ahead]].

## step-draw
kind: step
visit: [[src/glaze.rs#update]]
ask: activity:predict-remade
up: 831f76ef

**10. Drawing it.** The one part that keeps something of its own: a mesh. It isn't told of changes either. It asks the graph what is different from last time ([[concept:place-patch]]).

You can now answer the question in full. What changes: a few nodes and edges. Who is told: nobody. Compare that with your guess.

For how it gets its look, read [[src/finish.wgsl#file]] and [[concept:light-on-screen]].

## step-modify
kind: step
visit: [[activity:modify-hot]]

**11. Change it.** Keep a crack hot for longer, in a sandbox with an automatic check. It's one number, but not in one place.

## step-make
kind: step
visit: [[activity:make-solder]]

**12. Make something.** Add an ability: solder a hot crack shut. Decide what is a rule and what is Rust, and then ask the tutor to review it.

From here, watch [[demo:whole-game]] to the end and find the rule behind each thing you see. Then read how the engine finds matches so quickly: [[winter:concept:search-plan]].

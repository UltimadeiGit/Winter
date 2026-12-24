A path through horizon, from watching it to changing it. Each step names where to look, and what to do there before moving on.

## how-horizon-works
kind: path
concepts: due-clock fitted-path bend-map undo-patches coming-apart

**How horizon bends a land, takes it apart and puts it back.** About two and a half hours over twelve steps. You'll learn:
- how a mesh can be a graph, so that rules can move, tear and delete parts of it;
- how to move thousands of points while working out only a few hundred at a time;
- how to run a world on another thread, ahead of the picture, and still be repeatable;
- how to run time backwards without computing anything;
- how to change a rule whose numbers other code depends on, and prove that all still works.

You should be comfortable programming. No Rust or GrGen is assumed, and no more mathematics than reading a formula and putting in numbers. If you've never seen a GrGen rule, the engine's notes on [[winter:concept:rule]] and [[winter:concept:pattern]] are a good ten minutes first. When something in Rust stops you, ask the tutor.

Keep one question in mind throughout: *every one of 6,874 points moves for nine seconds, so who works out where they are?* You'll have half of the answer by step 5 and the rest by step 9.

## step-watch
kind: step
visit: [[README.md]]
demo: [[demo:the-whole-story]]

**1. Watch it.** Run the demo and look at its ten pictures, or play it with `cargo run --release -p horizon`. Press E and keep walking. Note the numbers in the window's title.

## step-bend-map
kind: step
visit: [[concept:bend-map]]
ask: activity:trace-overhead

**2. One formula for the whole land.** Put a point of the rim into it by hand, and find out something that the README gets slightly wrong.

## step-model
kind: step
visit: [[rules/horizon.gm]]

**3. What the world is made of.** Graphs inside a graph, and points that know three places each. Read [[winter:concept:mesh-as-graph]] with it, then [[concept:rest-and-now]]. Before you go on, say why a point needs `rx` as well as `x`.

## step-pass
kind: step
visit: [[rules/horizon.grg#pass]]
ask: activity:predict-idle
up: 434a43cb

**4. One tick.** Predict how much is worked out in it, then run the test that prints it. Read `Pass` and [[concept:due-clock]]. Then ask yourself why the rules that make paths come after those that tear.

## step-stir
kind: step
visit: [[rules/horizon.grg#stir]]
ask: activity:trace-stir
up: d93a93a2

**5. Appointments.** Work out four of them. You'll see how the clock works, and where its size shows.

You can now answer half of the question: nobody works out where a point is until its path ends. Who does in between? See [[winter:concept:path-in-time]].

## step-bend
kind: step
visit: [[rules/horizon.grg#bend]]
ask: activity:explain-middle
up: e7195b3b

**6. How long can a path be?** The heart of the bend. Read [[concept:fitted-path]] and the rule, then explain its test in your own words.

## step-lift
kind: step
visit: [[rules/horizon.grg#heave]]
ask: activity:predict-heave
demo: [[demo:raising-ground]]
up: a1f5650a

**7. Your own hill.** A small change, from the click to the picture. Predict what overlapping matches do. Then do [[activity:investigate-dig]]: what happens to a click while the land bends?

## step-apart
kind: step
visit: [[concept:coming-apart]]
ask: activity:parsons-spread

**8. Coming apart.** Follow the five stages in the concept to their rules, and put `Spread` together from its lines. If you like puzzles, [[activity:trace-break]] has one with a surprise in it.

## step-ahead
kind: step
visit: [[src/game.rs#go-on]]
up: 380d38e2

**9. From the world to the picture.** Read [[concept:world-ahead]], then follow one tick: ordered in `go_on`, worked out in [[src/world.rs#advance]], turned into a patch by a [[winter:concept:skin]], put in the picture by [[src/game.rs#show]]. Draw the two threads and the two channels between them.

That is the other half of the answer: the GPU places every point, for every frame, from a path it was given up to about a second before.

## step-back
kind: step
visit: [[src/game.rs#go-back]]
ask: activity:explain-undo
up: 0d2cd24b

**10. Time runs backwards.** Explain why the picture and the graph go back in different ways. Then read [[concept:undo-patches]].

## step-modify
kind: step
visit: [[activity:modify-bend]]

**11. Change it.** A longer bend, in a sandbox, with a check. The number that seems obvious is one of three. If you get stuck, [[concept:numbers-twice]] is the map.

## step-make
kind: step
visit: [[activity:make-level]]
up: 08abb49f

**12. Make something.** A tool that levels ground, with a rule of your own. From here, [[src/walk.rs#walk]] is a good next read, on how you can walk over all this at all, and so is [[winter:crates/winter-mesh/src/skin.rs#update]], on how so little is redrawn.

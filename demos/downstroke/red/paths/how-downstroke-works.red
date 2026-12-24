A path through Downstroke, from painting a bridge to adding a bird. Each step names where to look and what to do there before you go on.

## how-downstroke-works
kind: path
concepts: stroke-as-seed ways check-again one-coin seven-birds

**How Downstroke works, and how to change it.** Twelve steps. You'll learn:
- how a drawn line becomes something that grows, by a *graph grammar*;
- how plants, water and birds come to depend on each other without any code that says so;
- how to read GrGen rules with `negative`, `exec` and `random()`, and where they surprise you;
- how the same rules can show you the future while you paint;
- how to change a rule and check that it did what you meant.

You should be comfortable programming, perhaps in an engine like Unity. No Rust or GrGen is assumed. If you're new to Winter, read [[winter:concept:host-graph]] and [[winter:concept:rule]] first.

One question goes all the way through: **you paint a line, and a bridge appears. Where in the code is the bridge?**

Where a step has a prediction, write your answer down before you look.

## step-play
kind: step
visit: [[README.md]]
demo: [[demo:drinking-bridge]]

**1. Paint a bridge.** Read the README's list of strokes. Then play, with `cargo run --release -p downstroke`, or run the demo and go through its six pictures.

Look at picture 2. A bridge is already there, faintly, before the bamboo is planted. Keep the question in mind: where in the code is the bridge? Guess now.

## step-model
kind: step
visit: [[rules/downstroke.gm#place]]
up: 102d9aa3

**2. What the world is made of.** Read the model's notes on `Place`, `Stroke` and `Bamboo`. Then read [[concept:ways]].

Look for a class called `Bridge`. There is none. The nearest thing is an edge: `Way`.

## step-gesture
kind: step
visit: [[src/gesture.rs#kind]]
up: f07f8b40

**3. From a line to a seed.** How is a line told to be bamboo or a river? Then read [[concept:stroke-as-seed]]: planting makes *one* culm.

Before you go on: you draw a straight line that climbs at 35 degrees. What do you get? The note has the answer.

## step-grow
kind: step
visit: [[rules/downstroke.grg#lengthen]]
ask: activity:predict-culms
up: 8c9ce331

**4. It grows.** Predict the first five ticks. Then read `Lengthen`, and [[rules/downstroke.grg#tick]] for the order in which all rules run.

## step-land
kind: step
visit: [[rules/downstroke.grg#land]]
ask: activity:predict-gap
up: 38668f75

**5. It becomes a bridge.** Predict which gaps bamboo can cross. Then read `Land`, `Hold` and [[rules/downstroke.grg#onward]].

Here is the first half of the answer. The "bridge" is some `Way` edges that a rule adds once a tip comes near a place.

## step-water
kind: step
visit: [[rules/downstroke.grg#run]]
ask: activity:trace-river
up: 1e03cc90

**6. Water finds its way.** Trace a river, step by step. It's the best practice in reading rules that there is here: six short ones, and the first that fits is taken.

## step-drink
kind: step
visit: [[rules/downstroke.grg#drink]]
ask: activity:parsons-feed
up: 8ba7dad0

**7. Bamboo drinks.** Put `Feed` together, then read [[concept:check-again]]. You'll need it in every rule you write yourself.

The second half of the answer: no rule says that a river helps you over a gap. It follows from `Drink`, `Lengthen` and `Land`, and none of them knows of the others.

## step-ahead
kind: step
visit: [[rules/downstroke.grg#look]]
ask: activity:explain-forget
up: 5f7244ac

**8. Knowing the way.** How does the traveller know which fork to take, and the game which hint to write? Explain why `Forget` is needed, and let the tutor check it. Then read [[src/game.rs#walk]].

## step-foresight
kind: step
visit: [[src/world.rs#look-ahead]]
demo: [[demo:drinking-bridge]]
up: 7f46429a

**9. Seeing it before it's there.** Back to picture 2. Read [[concept:foresight]] and [[concept:picture-copy]], then [[src/game.rs#foresee]].

Ask yourself: why must the forecast run the *whole* `Tick` and not just the bamboo's rules? (Because the river, the ground and everything else decide what the bamboo does.)

## step-chance
kind: step
visit: [[rules/downstroke.grg#dress]]
ask: activity:predict-tufts
demo: [[demo:moonlit-lake]]
up: 9f97f110

**10. One toss for all.** Predict how much grass there is. Then look at the demo's third picture, where all leaves open at once, and read [[concept:one-coin]]. Put the grass right in [[activity:modify-tufts]].

## step-birds
kind: step
visit: [[rules/downstroke.grg#other-birds]]
ask: activity:count-birds
up: 5142d6a8

**11. Seven birds.** Count who comes. Then let a third goose come: [[activity:modify-geese]]. The number two isn't written anywhere as a number.

A look at how it's all painted fits in here, if you like: [[concept:layers-of-ink]], [[src/draw.rs#layers]] and [[src/finish.wgsl]].

## step-make
kind: step
visit: [[src/draw.rs#birds]]
ask: activity:make-heron
up: 020640af

**12. Add a bird.** Make a heron that comes to still water. It takes a rule, a place in `Tick`, a look at a rule that already exists, and a few lines of drawing.

Then answer the question from step 1 in two or three sentences, and ask the tutor to check it. A good answer names a rule, an edge class, and what is *not* there.

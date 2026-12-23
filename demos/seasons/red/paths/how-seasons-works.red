A path through seasons, following one lamp from your hand to the mirror. Each step names where to look, and what to do there before moving on.

## how-seasons-works
kind: path
concepts: season-by-place ways-between-plots closed-water check-again repeatable-future

**How the island works, and how to change it.** About two and a half hours over thirteen steps. You'll learn:
- how a world can run by itself on rules that only know their neighbours;
- to read a tick of 41 rules, and see why their order matters;
- how a copy of the world can show the future, exactly;
- what goes wrong when many matches change the same thing, and how to cure it;
- to add a law of your own, in a rule and in Rust.

It helps to have done redraw's path first, or to know what a rule and a pattern are ([[winter:concept:rule]], [[winter:concept:pattern]]). No Rust is assumed. Ask the tutor when you meet something you don't know.

Keep one question in mind all the way: *if you pick up one lamp and put it down somewhere else, what changes, and how does it come about?*

## step-see
kind: step
visit: [[README.md#file]]
demo: [[demo:a-year-from-one-spot]]

**1. See a year.** Read the README's table, then play the demo. Better still, play the game (`cargo run --release -p seasons`), hold T, and carry a lamp somewhere. Write down two things you think that lamp changed.

## step-model
kind: step
visit: [[rules/seasons.gm#seams]]
up: 42eecbeb

**2. What the island is made of.** Read the model from top to bottom. Stay with the table of `Seam` and `Open` until you can say, without looking, what a rift stops and a fold lets through ([[concept:ways-between-plots]]).

## step-year
kind: step
visit: [[rules/seasons.grg#season-fn]]
ask: activity:trace-season
up: 251ba0ef

**3. The year.** Work out the season at two places. Then read [[concept:season-by-place]] and look for the word "winter" in the rules: always as an amount to reckon with, never as a question. For spring there is one exception. Can you find it?

## step-light
kind: step
visit: [[rules/seasons.grg#shine]]
ask: activity:trace-lamp-light
up: 88257d9d

**4. What a lamp gives.** The first part of the answer to the question: light. Trace how much, then read [[rules/seasons.grg#warm]] for the second part: heat. Work out for yourself why a lamp in spring opens no fold.

## step-tick
kind: step
visit: [[rules/seasons.grg#tick]]
ask: activity:predict-length
up: 830bdc19

**5. One tick.** Read the list, and name a pair of rules that couldn't change places. Then predict what a shorter year does ([[concept:rates-per-tick]]).

## step-water
kind: step
visit: [[rules/seasons.grg#weather]]
ask: activity:predict-water
up: 44e3e6fd

**6. Where the water goes.** Predict, run, and add up. Then find what a lamp does in winter ([[rules/seasons.grg#melt]]). Run `cargo test --release -p seasons a_lamp -- --nocapture` to see it decide between life and death.

## step-cracks
kind: step
visit: [[rules/seasons.grg#crack]]
up: 24bb42dc

**7. The ground comes apart.** The hardest rule in the file. Draw a seam, its two plots and their neighbours, and mark which seams are relaxed and which aren't. Then read [[rules/seasons.grg#tear]]: it needs exactly those that aren't. The fourth picture of [[demo:a-year-from-one-spot]] shows it happening.

## step-folds
kind: step
visit: [[rules/seasons.grg#gather]]
ask: activity:explain-check-again
demo: [[demo:through-a-fold]]
up: 19e21439

**8. Two places become one.** Explain why the rule looks twice. Then follow the fold into Rust: [[src/look.rs#fold]], [[src/game.rs#travel]], [[src/game.rs#fold-windows]]. One edge, four effects ([[concept:fold]]).

## step-plants
kind: step
visit: [[rules/seasons.grg#lift-off]]
ask: activity:parsons-lift-off
up: 914c5f13

**9. Plants.** Follow one from seed to seed: [[rules/seasons.grg#wake]], [[rules/seasons.grg#sprout]], [[rules/seasons.grg#fork]], [[rules/seasons.grg#float]], [[rules/seasons.grg#wither]]. How it's drawn is in [[src/look.rs#tree]].

## step-threads
kind: step
visit: [[src/flow.rs#file]]
ask: activity:predict-still

**10. Now and in half a year.** Predict what standing still on the mirror does. Then read `live` and `look_ahead`, and what makes the forecast exact ([[concept:repeatable-future]]). When you put your lamp down, what happens to the forecast, and what do you see until it's done?

## step-body
kind: step
visit: [[src/game.rs#flow]]
up: 217551de

**11. You.** Two clocks in one function ([[concept:two-clocks]]). Then follow the press of a button: [[src/game.rs#act]], [[src/flow.rs#live]], [[rules/seasons.grg#take-and-put]], and back by way of [[src/look.rs#new]].

You can answer the question now. The lamp's light and heat move at once. That decides who has sap, where folds open and what dries, with cracks and seeds to follow. In winter it decides who is watered. And the mirror shows all of it, a few seconds after you let go. Compare it with what you wrote down in step 1.

## step-modify
kind: step
visit: [[activity:modify-seed]]

**12. Cure two faults.** Both are real ones. Start with the seed, which is one line. Then do [[activity:modify-fork]], which is [[concept:check-again]] from the other side.

## step-make
kind: step
visit: [[activity:make-stitch]]
up: b042f873

**13. Mend the ground.** A law of your own, with a button. When it works, the engine is a good next place: how matches are found, and in which order ([[winter:crates/winter-graph/src/engine.rs#matches]]).

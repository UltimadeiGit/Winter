Ideas particular to bylaw. General ideas about graphs and rules are in the engine's notes: [[winter:red/concepts.red#host-graph]].

## law-as-rule
kind: concept rationale
needs: concept:rule
up: ae23073b

**A law is four pictures to the player and a GrGen rule to the engine, and a function turns the one into the other while the game runs.** Take *fire beside tree becomes fire beside fire*:

1. the pictures say `[Fire, Tree, Fire, Fire]`;
2. [[src/law.rs#write]] writes `rule Law2 … a:Fire <-:Beside-> b:Tree; … modify { d:Fire<b>; … }`;
3. [[src/world.rs#compile]] puts that behind the fixed rules and compiles all of it, in about a millisecond;
4. [[src/world.rs#step]] applies `Obey2`, once a step.

The obvious other way is a single hand-written rule that reads the pictures and compares: "if the plot is what the first picture shows, …". That would be an interpreter for laws, written in rules. Here the engine already is an interpreter for rules, so the game only has to write one down. A law is then nothing special: the engine plans it, matches it and records it like any rule.

It's a pattern to remember wherever players or data define behaviour: *generate the engine's own language, and compile it*. It is only safe if every text that can come out is harmless, which [[concept:one-change-a-step]] sees to.

## laws-in-the-graph
kind: concept rationale
needs: concept:host-graph concept:law-as-rule
up: c5bb0c1f

**The laws are part of the world they govern.** Blocks are nodes, the pictures on them are nodes, and the same graph holds the trees and fires that the laws are about ([[rules/bylaw.gm#picture]]).

What that buys:
- one snapshot holds a world *with* its laws, so undoing and proofs need nothing extra ([[src/world.rs#split]]);
- a law has a place, and so can be carried, put to sleep and spread from there ([[concept:reach]]);
- changing a law is itself an ordinary rule ([[rules/bylaw.grg#swap]]).

There's one seam. The *compiled* rules aren't in the graph. After the pictures change, somebody must compile them again, and that is [[src/world.rs#enact]]. In a proof or a moment to undo to, the program travels along beside the graph.

## one-change-a-step
kind: concept rationale
needs: concept:sequence concept:law-as-rule
up: 22d44efd

**A plot that a law has changed is left alone until the next step.** Each plot has a `turn`, the number of the step it last changed in. A law matches only plots with `turn < now`, and sets `turn = now` on what it changes ([[src/law.rs#rule]]).

It does three jobs:
- **Every step ends.** `Law0*` repeats until nothing fits. Each time uses up at least one of the 731 plots, so it stops after 731 at the most, whatever the law says. Without it, "water, nothing → nothing, water" would go back and forth for ever inside one step.
- **Things spread at a steady pace.** A tree that has just grown can't seed the next one, so a wood grows one ring a step and doesn't fill the picture at once.
- **Laws take turns.** What block 0's law changed is out of reach for the other four until the next step.

It guards against running for ever, but not against growing. The second half of the promise in [[README.md]], no *flood*, comes from laws only being able to retype. All 2,401 are tried in [[src/world.rs#flood-test]].

redraw gets its steady pace another way, by finding all matches before changing any ([[winter:concept:all-bracket]]). That wouldn't do here: two matches may want the same plot, and then both would be carried out.

## reach
kind: concept
needs: concept:laws-in-the-graph
up: 83d5578a

**A law holds in a circle about its block, and the circle grows by 2.6 a step.** News of a law travels: set a block down and the change rolls outwards from it, faster than you can walk.

- It starts again from 0 when a block is set down or its law is changed ([[rules/bylaw.grg#put]], [[rules/bylaw.grg#turn]], [[rules/bylaw.grg#swap]]).
- It grows in [[rules/bylaw.grg#spread]], up to 200, which is everywhere.
- It's tested in every law, for the first of the two plots ([[src/law.rs#rule]]).
- A carried block has no circle at all: its law sleeps.

Example: a block 20 away has its law changed. After 7 steps the reach is 18.2 and nothing has happened to you. After 8 it is 20.8.

The laws would work without any of this. It appears to be there for the player (inferred): one sees a change *coming from* the block that was changed.

## protected-ground
kind: concept rationale
needs: concept:negative
up: 47b88bd6

**No law changes the plot on which you or a block stand.** For each plot a law would change, the rule has `negative { :Body -:At-> …; }` ([[src/law.rs#rule]]).

It keeps the game playable whatever laws are written. You can't be turned to stone or have a tree grow through you, and there is always ground under a block, so whoever gets within reach of it can lift it. It doesn't promise that you *can* get there: trees or stones may still grow up all round it.

The plot isn't invisible to laws, though. It's still `Nothing`, and it can be the *unchanged* half of a match. "Nothing, stone → nothing, nothing" eats the stone beside the very plot you stand on. And it can stand for you: [[concept:likeness]].

In a full wood you see it as the small clearing that you start in.

## likeness
kind: concept
needs: concept:protected-ground concept:law-as-rule
up: cb10ca70

**YOU on a picture means two things: you, and anyone who looks like you.**

- On the *before* side it fits you, on whatever plot you stand, and also every plot of the class `Someone`. Those are found by different rules, `Law3By0` or `Law3By1` for you and `Law3` for the others ([[src/law.rs#write]]).
- On the *after* side it makes a `Someone`: a figure with a black hat that stands still ([[src/draw.rs#person]]).

So "you, stone → you, nothing" clears the stones round you as you walk, since you're matched where you are at every step. Turn the wall's first law round (stone, nothing → you, you) and the wall becomes a crowd: 62 likenesses out of 31 firings, tried from the start of the game.

A likeness blocks your way like a tree does. You yourself are never changed by a law with you in it. For that side the change is simply left out.

## pictures-kept
kind: concept
needs: concept:laws-in-the-graph
up: 602b52f1

**Pictures are never made or lost, only traded.** There are 20 of them, and [[rules/bylaw.grg#swap]] is the only rule that moves one to another block. This is what makes a puzzle of it. If you could draw what you liked, the first law would be "frame, frame → nothing, nothing", and that would be the end.

So ask of each obstacle: *which picture do I need, and where is there one that I can spare?* The fire's law has no NOTHING, so the fire can't be put out with it alone. The river's law has two.

Trades need two blocks within 6.5 of each other, or one of them in your hands ([[src/game.rs#blocks-near]]).

## proof
kind: concept rationale
needs: concept:snapshot concept:laws-in-the-graph
up: 7410d443

**A proof shows what a law would do by doing it, to a copy.** As a printer pulls a proof before the whole run, the game copies the world, changes the law in the copy, and runs *the real rules* on it ([[src/game.rs#proof-loop]]). There's no separate code to foretell anything, so nothing to get out of step with the truth.

That works because a step depends on nothing but the world: no chance, no clock, no input. Two copies of the same draft stay alike for as long as you run them (tried for 70 steps).

It is redraw's lens again, but looped, and with two copies instead of one: the draft stays at *now* and the proof runs ahead ([[src/game.rs#panel]]).

## kept-twice
kind: concept
needs: concept:law-as-rule
up: 01938408

**Some facts are written in two places that can't see each other.** Rust, rules and shader each have their own copy, joined only by a number or a name. When something is wrong for no reason, look here first:

| Fact | Places | If they disagree |
|---|---|---|
| order of the kinds | `Kind`, `KINDS` ([[src/law.rs#kinds]]), [[rules/bylaw.gm#kinds]] | laws are read back wrongly, silently |
| class names | [[src/law.rs#names]], [[rules/bylaw.gm#kinds]] | panic at the start |
| rule names, `Law…` and `Obey…` | [[src/law.rs#write]], [[src/world.rs#step]] | a law is never obeyed or never seen to be, silently |
| what things are made of | [[src/shapes.rs#made-of]], [[src/print.wgsl#numbers]] | printed wrongly or as bare paper, silently |
| meaning of `tune` | [[src/draw.rs#draw]], [[src/print.wgsl#ray]] | a garbled picture |
| rows of the map | [[src/world.rs#map]], [[src/game.rs#story]] | wrong hints, silently |
| keys | [[src/game.rs#bindings]], `HELP`, the README, the captions | wrong help |

The compiler catches none of these. What it does catch is a `match` on `Kind` without an arm for a new one.

## cuts
kind: concept
needs: concept:finish-shader
up: 8fcfef5d

**In a woodcut you don't draw the dark, you cut away the light.** The block starts black. Each cut with a gouge leaves a pale stroke, narrow at both ends. So shading is made of the width and direction of cuts, and there is no grey.

The shader works the same way. For each pixel it asks "was this cut away?" ([[src/print.wgsl#gouge]]), and light only makes the cuts wider. Two things make it look like the work of a hand:
- cuts **follow the form** of what they're on, down a crown or across a slope, because they are laid out in the world and not on the screen ([[src/print.wgsl#follow]]);
- the tool has **one size**: far things don't get finer cuts, but fewer.

## printing
kind: concept
needs: concept:cuts
up: 4fbb8b82

**The picture is made like a print from three blocks: black, red and blue.** The renderer doesn't make a picture but a set of maps: for each pixel which *thing* is there, what it is made of, how far off it is and which way it faces. The finish then does what printers do ([[src/print.wgsl]]):
- **outlines** where the number of the thing changes ([[src/print.wgsl#lines]]), so giving two meshes one number makes them one thing ([[src/draw.rs#object-numbers]]);
- **colour plates** looked up a few pixels to the side, so they never quite line up ([[src/print.wgsl#plate]]);
- **paper and ink** with grain, wear and a rough edge ([[src/print.wgsl#sheet-at]]).

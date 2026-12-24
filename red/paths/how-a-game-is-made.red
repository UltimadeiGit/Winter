A path from an empty folder to a small game of your own, by way of every part of Winter that a game touches. For how rules work inside, there is [[path:how-rules-run]].

## how-a-game-is-made
kind: path
concepts: game-loop scripted-play blend finish-shader

**How a game is made with Winter.** About three hours over twelve steps. At the end you'll be able to:
- say which parts of a game Winter calls, when, and how often;
- play and test a game by script, with no window and nobody at the keys;
- put things on the screen and give the whole picture a look of its own;
- choose among Winter's ways to move a character, bend a mesh or draw in 2D;
- build a tiny game whose world is a graph, and prove that it can be finished.

You should be able to program. No Rust, WGSL or graph rewriting is assumed, though you'll read a little of each: ask the tutor whenever the language gets in the way. You need Rust, Node and a graphics card. You never need to open a window, though you may.

One question goes with you the whole way: **what in this program *is* the game, and what is only a way to play it or to see it?** By step 11 you should be able to draw the line through the code.

## step-start
kind: step
visit: [[docs/making-a-game.md]]

**1. Something that runs.** Make a small game outside this repository, from its root ([[activity:make-tiny-game]] is where it will end):

```text
node red/activities/checks/start-game.js FOLDER
cd FOLDER
cargo run -- run play.script out
```

The first build takes a while. Look at `out/start.png` and `out/end.png`, then skim the visit for what else there is. The script taps "right" four times, yet the game says `on square 3, -1`. Find out why in `rules/board.grg`.

## step-trait
kind: step
visit: [[crates/winter-app/src/run.rs#game-trait]]
up: 633a5fb6

**2. What Winter asks of you.** Read the note, then your `src/main.rs` from `impl Game for Board` on. Three methods: which one runs 120 times a second, which once for each frame, and which once? Note what `view` does *not* do: it never touches the graph's contents.

## step-ticks
kind: step
visit: [[crates/winter-app/src/time.rs#fixed-step]]
ask: activity:trace-blend
up: 2190d5bd

**3. Time in even steps.** Work through six frames by hand and check them in your game. Then read [[concept:blend]] and find the line of `view` that uses it. What would you see if it used `self.pawn[1]`?

## step-input
kind: step
visit: [[crates/winter-app/src/input.rs#bindings]]
up: 107f9b00

**4. Input by name.** Predict what happens in each case, then try it with `play.script`:
- `"up"` is misspelt in `bindings()`;
- `"up"` is misspelt in `STEPS` instead.

The first stops before the first tick: `script line 5: names something that is not bound`. The second compiles, starts, and panics: `nothing is bound to 'upp'`. Names as strings are how Winter joins its parts, and this is what they cost. Put it right again.

## step-script
kind: step
visit: [[crates/winter-app/src/script.rs#file]]
ask: activity:predict-last-shot

**5. Playing without a person.** Do the prediction, then read [[concept:scripted-play]] and the test `the_board_has_an_edge` in your game. It plays twenty ticks in no time and needs no GPU. Why not?

## step-graph
kind: step
visit: [[concept:host-graph]]
up: c9334863

**6. The world is a graph.** Your board has one node, `You`, and two rules. Try them with no Rust at all, from this repository's root:

```text
cargo run -p winter-cli -- graph FOLDER/rules/board.grg Begin Begin
```

It says `2 nodes`: a rule does what it says, and nothing says there may be only one of you. Now try `Begin Step`, and read [[crates/winter-cli/src/main.rs#graph]] for why it's refused. Then follow `"Step"` from `tick` into the rules. Who decides that the board has an edge?

## step-scene
kind: step
visit: [[crates/winter-render/src/scene.rs#instance]]
up: a62c636b

**7. Things on the screen.** The board and the pawn are the same cube, with object numbers 1 and 2. Lines are drawn where the number changes. Give the pawn number 1 too: which lines will go? Run it and see.

None go. A line is also drawn where a surface turns a corner or the depth jumps, and all the pawn's edges are of that kind. Two cubes side by side, flush, would lose the line between them. Read [[crates/winter-render/src/ink.wgsl#shade]] for all the reasons to draw a line. Then try number 0, which stops the program with `object IDs are 1 to 2^24 - 1`.

## step-look
kind: step
visit: [[concept:finish-shader]]
up: 2f059282

**8. Where the look is made.** Read the concept, then [[crates/winter-render/src/renderer.rs#file]] for the three passes. Open `src/look.wgsl` in your game beside [[crates/winter-render/src/ink.wgsl#finish]]. Which names in it does your file not define? Those are what the engine lends you.

## step-poster
kind: step
visit: [[activity:modify-poster]]

**9. Change the look.** Three colours, checked by a program. It takes about fifteen lines of WGSL. The game doesn't change by a single line, which is part of the answer to the question you carry.

## step-choices
kind: step
visit: [[docs/making-a-game.md]]
up: 203d9d09

**10. What else there is.** Pick the *one* that your own game would need most, and do its activity:
- a character who walks, jumps or climbs: [[concept:walker]], [[activity:predict-climb]];
- a surface that bends or tears: [[concept:mesh-as-graph]], [[activity:predict-normals]], [[activity:trace-path]];
- see-through paint: [[concept:wash]], [[activity:predict-wash]];
- 2D with lamps and shadows: [[concept:flat-picture]], then [[crates/winter-render/src/flat.rs#file]] and what a lamp does at the edge of the screen, in [[crates/winter-render/src/flat.rs#flat-lamp]].

Come back for the others when you need them.

## step-line
kind: step
visit: [[crates/winter-app/src/run.rs#frame]]
up: 48d199ff

**11. Draw the line.** Read how a frame goes in a window and compare it with [[crates/winter-app/src/run.rs#run-script]]. Now answer the question from the start, in three sentences, and ask the tutor to check it.

A good answer names the graph, the rules and `tick` as the game. Windows, scripts, devices, the clock, `view` and the shaders can all be changed or left out, and the same input still leads to the same end.

## step-make
kind: step
visit: [[activity:make-tiny-game]]

**12. Make one.** A rule of your own, an end, and a script that reaches it. When the check passes, hold it against *Before calling it done* in [[docs/making-a-game.md]]. From here, a whole small game to read is [[redraw:src/game.rs#file]], which has a path of its own.

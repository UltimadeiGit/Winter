Notes on Leadlight's README: where to begin.

## file
at: file
kind: overview
concepts: window-graph colour-bits tiers
hash: 49ab332d18ad

Leadlight is the game to study for two things: a **shape kept as a graph and cut up by rules**, and a **mesh that follows the graph by remaking only what changed**. The window starts with 766 pieces of glass and ends the recorded game with 2,021, and at no point does Rust hold a second copy of where they are.

**To learn it, follow the path [[path:how-leadlight-works]].** It goes from playing, by way of one crack, to adding an ability of your own, in twelve steps.

If you'd rather explore:
- what a window is made of: [[rules/leadlight.gm#file]];
- what can happen to it: [[rules/leadlight.grg#file]];
- how it is designed and built: [[src/picture.rs#file]], then [[src/world.rs#file]];
- flying and acting: [[src/game.rs#file]];
- drawing it: [[src/glaze.rs#file]], then [[src/finish.wgsl#file]].

To see it without playing: [[demo:first-light]] and [[demo:whole-game]].

## colours
at: 25-31
sym: Red and yellow make orange
kind: purpose
concepts: colour-bits night
hash: 8f3a1def733c
up: 26af5fff

The whole puzzle in seven lines. Each sentence is one rule:

| README | rule |
|---|---|
| "make orange ... green ... violet", "All three ... do not mix" | [[rules/leadlight.grg#melt]], through [[rules/leadlight.grg#mixed]] |
| "A crack takes a mixture apart" | [[rules/leadlight.grg#unmix]] |
| "while it is still hot" | [[rules/leadlight.grg#cool]]: 1.2 seconds |
| "night seeps out of it" | [[rules/leadlight.grg#seep]] |
| "Fly into that to burn it off" | `Free`, in [[rules/leadlight.grg#free]] |
| "You cannot lose" | [[rules/leadlight.grg#renew]], and the test in [[src/game.rs#spoil-test]] |

"Fly into that" is only half of it. Touching murk burns it off if you are the colour its shape waits for, and then the whole shape is lit ([[src/game.rs#fly]]). In any other colour you press the melt button.

## engine-claims
at: 33-47
sym: ## What the engine does in it
kind: overview
concepts: window-graph place-patch light-on-screen
hash: d47f80c1ad6e
up: 36b95426

What each claim comes to in code:
- "no other copy": [[concept:window-graph]]. The pieces of glass in the design ([[src/picture.rs#picture]]) are thrown away once [[src/world.rs#new]] has built the graph from them. Only the list of figures is kept, with their names, wishes and first outlines.
- "the next pane is only an edge away": [[rules/leadlight.grg#run]].
- "patches just those sides": [[src/glaze.rs#update]]. When nothing changes, it remakes 0 of 2,038 sides.
- "One mesh is both window and light": two instances of the same two meshes, in [[src/game.rs#draw]].

"Cuts nearly every pane in the window again" is [[rules/leadlight.grg#crown]] and [[rules/leadlight.grg#fade]]. In the recorded game it takes the window from 1,212 pieces to 2,021 in 3 seconds.

## recording
at: 49-59
sym: ## Trying it without playing
kind: usage pitfall
concepts: winter:scripted-play
hash: e9777d7a5450
up: a8def841

`play.script` is output, not source: the test `record` writes it ([[src/game.rs#record]]). Change a rule, a colour or the cutting of the glass and the old script is likely to fly into lead, so `the_window_can_be_finished` fails until you record again.

Recording it from the code as it is now gives the same file, apart from line endings (tried).

**Pitfall:** to add pictures of your own, don't put a `shot` on the tick of a `tap melt`. The game stops with an error there: [[src/game.rs#stale-ahead]].

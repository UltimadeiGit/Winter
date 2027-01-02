Notes on crease's main: the command line.

## file
at: file
kind: overview
concepts: scripted-play game-loop
hash: 9c34a8f70ea3
up: a244b3c8

Starts the game in a window, or plays a script, or writes one. The game is [[src/game.rs#crease-struct]]; the player that writes scripts is [[src/play.rs]].

For learning, `run` is the useful one: it opens no window, plays a script exactly the same way every time, and leaves pictures. The demos use it ([[demo:first-page]]).

Nothing here knows about pages or rules.

## run
at: 54-81
sym: fn run() ->
kind: usage
hash: 4b8f6dd910c8

Options can stand anywhere. One that doesn't exist is an error. What doesn't begin with `--` is a word of the command.
- `--page N`: from 1. `0` gives page 1, and too large a number the last.
- `--whole N`: straight to the last folds, at step N, where 0 is the four pages coming together. Cut off at 4.
- `--frames N`: see [[#timed]].

The first two work with `run` too, which saves playing up to the place you want to look at. A script's ticks count from there.

Both shaders are built in here with `include_str!` ([[winter:concept:finish-shader]]).

## commands
at: 85-114
sym: let words: Vec
kind: usage
hash: b676a0727d10
up: 8fba1a85

Nothing: play. `run SCRIPT FOLDER`: play a script and save its pictures. `script FILE`: let [[src/play.rs#play]] play the whole game and write down what it pressed. Anything else, a misspelling too, prints the help, and the program ends as if all were well.

Both commands print [[src/game.rs#describe]] at the end.

## timed
at: 117-176
sym: /// Plays a game for some frames
kind: runtime pitfall
hash: 5b5fc5b26a2b
up: 6b2acd39

A `Game` round the game: it passes on what every game must have and holds a stopwatch. That is all it takes, since a game is just a value with three methods, and a few more that are optional ([[winter:crates/winter-app/src/run.rs#game-trait]]).

It prints two rows: the time from frame to frame, and how much of that the game took by itself. The first 40 are left out.

**Pitfall:** with 60 frames or fewer it measures and says nothing. The engine prints figures of its own as well ([[winter:crates/winter-app/src/run.rs#describe]]).

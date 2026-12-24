Notes on main.rs: starting bylaw, in a window or from a script.

## file
at: file
kind: overview
concepts: game-loop scripted-play
hash: bcddcb48fa6f
up: fe94febf

Reads the arguments, makes the game ([[src/game.rs#new]]) and hands it to Winter, which owns the loop from there ([[winter:concept:game-loop]]). There are two ways in, a window or a script: [[#modes]].

## help
at: 16-34
sym: const HELP
kind: usage pitfall
hash: e62b9703623b
up: 7acdc599

Printed at the start, and for any arguments that make no sense: `bylaw help` works only because `help` isn't a command. The keys are written here, in [[README.md]], in the captions of [[src/game.rs#text]] and, for real, in [[src/game.rs#bindings]]. Change one and you must change four.

## modes
at: 43-81
sym: fn run()
kind: usage runtime
concepts: scripted-play fixed-step
hash: 8cd1c3df3417
up: 923dc966

- `bylaw` opens a window ([[winter:crates/winter-app/src/run.rs#run-window]]).
- `bylaw run SCRIPT FOLDER` plays a file of input without one and saves the pictures it asks for ([[winter:crates/winter-app/src/run.rs#run-script]]). It ends by printing [[src/game.rs#describe]]: where you are, whether you are free, and all five laws. For checking a change that line is often enough, and without `shot`s no GPU is needed.

[[demo:thinning]] and the other demos use the second.

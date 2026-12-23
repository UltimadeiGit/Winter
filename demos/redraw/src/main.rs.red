Notes on main.rs: starting the game, in a window or from a script.

## file
at: file
kind: overview
concepts: game-loop
hash: 465f4ac13811
up: 54305c1f

The entry point. It reads arguments, builds a [[winter:crates/winter-app/src/run.rs#config|Config]], makes the game ([[src/game.rs#new]]), and hands it to Winter. Winter owns the loop from then on: there is no `while running` in the game's own code ([[winter:concept:game-loop]]).

## help
at: 16-34
sym: const HELP
kind: usage
hash: 13c0622ecba7
up: c1f5400b

The controls, printed at start. The right-hand column is the same bindings as [[src/game.rs#bindings]]. If you change one, change both.

## args
at: 43-62
sym: fn run()
kind: runtime
hash: c6b3c812c4be

A hand-written argument loop. `value` is a closure that takes the next argument or returns an error naming the flag. `?` passes that error up to `main`, which prints it. `--at X,Z,DEG` parses three floats and turns the last into radians.

## modes
at: 63-100
sym: let config = Config
kind: usage
concepts: fixed-step
hash: 53648878cdbb
up: c82a06bd

Two ways to run the same game:
- `redraw`: open a window with live input ([[winter:crates/winter-app/src/run.rs#run-window]]).
- `redraw run SCRIPT FOLDER`: play a script of input with no window, as fast as possible, saving any screenshots it asks for ([[winter:crates/winter-app/src/run.rs#run-script]]).

Because the game runs on fixed ticks, both give the same results for the same input. The tests in [[src/game.rs#tests]] rely on that, and so does [[demo:lake-script]]. The war after the last star is an exception: it differs from run to run ([[rules/redraw.grg#war]]).

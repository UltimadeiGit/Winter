Notes on main.rs: starting the game.

## file
at: file
kind: overview
concepts: winter:game-loop winter:scripted-play
hash: 17e6bc9d3135

Two ways in: a window, or `run SCRIPT FOLDER` with no window at all. Both use the same `Leadlight` ([[src/game.rs#file]]), so what a script plays is the real game.

The look of the game is chosen in [[#config]]. Everything else here is reading arguments ([[#run]]).

## help
at: 18-38
sym: const HELP
kind: invariant
hash: 7cc52efe22a4
up: 1ddfe6c8

The keys are written in three places: here, in the README's table and in [[src/game.rs#bindings]], which is the one that counts. No test compares them.

## config
at: 47-58
sym: pub fn config
kind: usage
concepts: winter:finish-shader
hash: 98275cf57720
up: 1de70bf0

`finish` hands the renderer the game's own last step of drawing ([[src/finish.wgsl#file]]). `include_str!` puts the text into the program when it is built, so a change to the shader needs a new build. **The rules are different**: they are read when the game starts, from the path in [[src/world.rs#rules-path]].

It's a function and not a constant because the speed test needs it too ([[src/game.rs#speed-test]]).

## run
at: 60-92
sym: fn run()
kind: usage
concepts: winter:scripted-play
hash: 60a679b3b802
up: 05f8c9fc

`run` plays a script and saves its pictures ([[winter:crates/winter-app/src/run.rs#run-script]]), then prints one line from `describe`: where you are, your colour, what is still dark. That line is enough to check a rule from outside, and the checks of [[activity:modify-hot]] and [[activity:make-solder]] read your colour from it.

`--frames N` still opens a window, for N frames. An option it doesn't know is an error. Any other word it does not understand prints the help and counts as success.

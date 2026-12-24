Notes on main.rs: the command line, and the two ways to run horizon.

## file
at: file
kind: overview
concepts: game-loop scripted-play
hash: 611e32f341bf

Reads the arguments, then plays the game in a window or from a script. All of the game is in [[src/game.rs]].

The four modules, from the inside out: `world` holds the graph and applies rules ([[src/world.rs]]), `flow` puts it on a thread ([[src/flow.rs]]), `walk` is about surfaces of triangles and knows nothing of graphs ([[src/walk.rs]]), and `game` joins them.

## arguments
at: 46-57
sym: fn run() -> Result
kind: usage
hash: 7813d3c0933a
up: 2e5118c8

Everything that doesn't begin with `--` is a word, and the words choose the mode.

A flag that doesn't exist is an error, except `--help`. Words it doesn't know print the help. `--frames` is accepted with `run` but does nothing there: a script says for itself when it ends ([[winter:crates/winter-app/src/script.rs#parse]]).

## config
at: 61-70
sym: let config = Config
kind: rationale
concepts: fixed-step
hash: d744d2d7cab9
up: 68cbe810

The game keeps Winter's usual 120 ticks a second. The world's rules run 30 times a second on their own count ([[src/game.rs#go-on]]).

`fog_distance` is 420, further than the flat land is wide (340), so that far mountains are still seen (inferred).

## modes
at: 72-98
sym: match words[..] {
kind: usage runtime
concepts: scripted-play
hash: 098d32cc96de
up: abaf5082

`run SCRIPT FOLDER` plays without a window and saves the pictures the script asks for ([[winter:crates/winter-app/src/run.rs#run-script]]). At the end it prints [[src/game.rs#describe]], one line that says how things stand. That line is often all you need to see whether a change worked.

`--awake` wakes the hole before the first tick, in both modes.

The script is read before the world is made, so a mistake in it is reported at once. Two demos are played this way: [[demo:the-whole-story]] and [[demo:raising-ground]].

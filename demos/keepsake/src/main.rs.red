Notes on main.rs: arguments, settings, and the two ways to run.

## file
at: file
kind: overview
concepts: game-loop scripted-play
hash: 9256bf1c033c
up: 99b79ae1

Reads the arguments, makes a [[src/game.rs#keepsake-struct|Keepsake]] and hands it to one of the engine's two loops: a window ([[winter:crates/winter-app/src/run.rs#run-window]]) or a script. All else is in the other three modules: `world` (the graphs), `game` (you), and `draw` with `shapes` (the picture).

## arguments
at: 44-55
sym: fn run() -> Result<(), Failure>
kind: usage pitfall
hash: 8f93916ba3ea
up: 5c1d7cae

Options may stand anywhere: `--chapter 3 run a.script out` and `run a.script out --chapter 3` are the same. The demos use that ([[demo:the-press]]).

- `--chapter 9` isn't an error but chapter 5: the number is clamped. What each chapter skips is in [[src/game.rs#skip-to]].
- `--frames N` works only with a window. It closes after N frames.
- An option it doesn't know counts as a word, and any words but `run SCRIPT FOLDER` print the help. So a misspelt `--chaptr 3` shows the help, with exit code 0.

## config
at: 56-65
sym: let config = Config
kind: purpose rationale
concepts: finish-shader four-inks
hash: 07c8102b1020
up: bd4f10cf

`finish` is what makes Keepsake look like a print: the engine puts [[src/riso.wgsl]] in place of its own ink. `include_str!` takes the text in when the game is *compiled*, so a change to the shader needs a rebuild. The rules are read when it starts ([[src/world.rs#rules-path]]).

1600 × 900 is also the size of a script's pictures. The 900 occurs twice more, in [[src/game.rs#view]] and in [[src/riso.wgsl#unit]].

## run-a-script
at: 76-84
sym: ["run", script, folder] =>
kind: usage
concepts: scripted-play
hash: 3a7f0c2904e3
up: d86a3ff9

Names in the script are checked against the bindings before the first tick, so a misspelt action fails at once. The path of the script is as seen from where you *run* the command, not from this folder.

It ends by printing [[src/game.rs#describe]], which is how a check can tell what happened without looking at pictures.

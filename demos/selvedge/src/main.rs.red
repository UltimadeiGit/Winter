Notes on main.rs: starting the game, or playing it from a script.

## file
at: file
kind: overview usage
concepts: scripted-play
hash: 6626bfea833c
up: 9002f812

A thin program: read the arguments, make a `Selvedge`, and hand it to the engine, in a window ([[winter:crates/winter-app/src/run.rs#run-window]]) or with a script and no window ([[winter:crates/winter-app/src/run.rs#run-script]]). The game is in [[src/game.rs]].

The modules, from what is simulated to what is seen: `land` (what there is), `world` (the graph), `game` (play), `look` and `label` (drawing).

## arguments
at: 48-68
sym: let mut words = Vec::new();
kind: usage
hash: 8d705254f50b
up: d8a7be95

`--at X` is the quickest way to try something. It starts you at x = X with what a player would have by then: the patterns learnt west of it, and the yarn of every tree and knoll more than 4 m behind ([[src/game.rs#new]]). Useful places: 12 (first gap), 34 (cliff), 45 (flowers), 69 (last gap). You always start at z = 0.4, and nothing checks that there's land there: `--at 72` puts you over the sea.

`--end` starts beside the last loose end and **plays by itself**: with `alone` set, pull and knit count as held ([[src/game.rs#end]]). It works with scripts too, which is how [[demo:last-pull]] is made.

An option it doesn't know is an error. `--help` isn't, and nor is any other word: those fall through to the last arm, which prints the help and exits with success.

## finish
at: 71-80
sym: let config = Config {
kind: usage
concepts: finish-shader
hash: bff76365da05
up: d1a9f3e0

The one engine setting that makes this game look like none of the others: `finish` hands over [[src/wool.wgsl]] to take the place of the ink outlines. It's built into the program with `include_str!`, so a change to the shader needs a rebuild, unlike a change to the rules ([[src/world.rs#new]]).

## run
at: 89-98
sym: ["run", script, folder]
kind: usage
concepts: scripted-play
hash: 6562c1beb35a
up: 2d6c7f06

Plays a script and prints one line at the end: where you are, how much yarn, and each thing you knitted as `(pattern, rows, joined)` ([[src/game.rs#describe]]). That line is as useful as the pictures. The automatic checks of this project's activities read nothing else.

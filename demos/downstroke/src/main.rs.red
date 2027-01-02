Notes on main.rs: starting the game, in a window or from a script.

## file
at: file
kind: overview
concepts: game-loop scripted-play
hash: 16307436aad5
up: de4945b2

The entry point. It reads the arguments, makes the game ([[src/game.rs#new]]) and hands it to Winter in one of three ways ([[#modes]]). [[#look]] is all it tells the engine about how the picture is made.

## help
at: 24-44
sym: const HELP
kind: usage
hash: ec3fd105bb92
up: 16662480

The controls are written in four places: here, in the README, in [[src/game.rs#bindings]] and in the advice on the paper ([[src/game.rs#advice]]). Only the bindings do anything.

## timed
at: 46-92
sym: /// Plays the game, and says
kind: purpose usage
hash: aaabf6dc06e8
up: 445b05c6

A game wrapped round the game, for `--frames N`. It passes on and measures every tick and view, then prints when it's dropped, after the window has closed. Two numbers: how even the frames were, and how much of that was the game's own work.

It's a good example of how small the `Game` trait is ([[winter:crates/winter-app/src/run.rs#game-trait]]). What is optional in that trait, such as a changing title, isn't passed on, as this game has none of it. The first 60 frames are left out, and with 60 or fewer it says nothing.

## look
at: 101-111
sym: pub fn look
kind: usage
concepts: finish-shader
hash: fba2705ab3fc
up: 2f30ae03

`finish` replaces the engine's ink with the game's own shader ([[src/finish.wgsl]]). `include_str!` reads it when the game is *built*, so a change to the shader needs a build, while a change to the rules needs only a restart ([[src/world.rs#laws]]).

## modes
at: 129-189
sym: let config = Config
kind: usage
concepts: scripted-play foresight
hash: 37ee70d1f4f9
up: bd0154e0

- `downstroke`: play in a window.
- `downstroke run SCRIPT FOLDER`: no window. Plays a script, saves its pictures and prints one line ([[src/game.rs#describe]]).
- `downstroke after SCRIPT`: plays the script first, without its pictures, then opens a window where it ended. Good for working on the end of the game: `downstroke after demos/downstroke/play.script`.

`game.patient` is set while a script runs. It makes the game wait for its background work, so that a script's pictures don't depend on how fast the computer is ([[src/game.rs#foresee]]). They can still differ in a few pixels, for another reason: [[src/game.rs#tied-groups]].

`--at` puts the traveller further along, but paints nothing: with `--at 88` there are no birds and no bridges.

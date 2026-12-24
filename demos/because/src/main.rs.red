Notes on the program's beginning: the command line, the window or a script.

## file
at: file
kind: overview
hash: e5e4e3ad784d

Picks between playing in a window and playing a script without one. Both use the same game, the same [[#config]] and the same button names, so what a script shows is what a player would see.

Start reading here only for the options. The game begins in [[src/game.rs]].

## config
at: 45-55
sym: pub fn config() -> Config {
kind: usage
concepts: finish-shader
hash: fc539f2260de
up: 6bdf4b3c

The look goes to the engine as text: `look.wgsl` is put into the program when it's built and handed over as the renderer's finish ([[src/look.wgsl]]). A change to the shader therefore needs a rebuild, and a mistake in it shows only when the game starts.

1600 by 900 is also the size of the comic page ([[src/sheet.rs#at]]), but the two needn't agree. In a window of another shape the page keeps its 16:9.

## run
at: 57-92
sym: fn run() -> Result<(), Failure> {
kind: usage runtime
concepts: scripted-play
hash: a04e0c26403f
up: 69b13dfe

`because run SCRIPT FOLDER` plays a list of inputs and saves pictures, with no window. At the end it prints one line from [[src/game.rs#describe]], the quickest way to see where a script really got to.

- `--page` counts from 1 and is forgiving: 0 is page one and 9 is the last page. Pages you skip count as solved, with their cards left ([[src/game.rs#new]]).
- `start` is a closure so that the help is printed before the rules are read, and even if they are broken.
- An option it doesn't know is an error. Any other words print the help and count as success. A misspelt `because rnu …` ends with exit code 0.

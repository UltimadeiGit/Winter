Notes on crease's README: where to begin.

## file
at: file
kind: overview
concepts: scraps-and-places fold-as-rewrite
hash: c7eccb065048
up: 693d4e84

Crease is a small whole game about folding paper: 152 lines of rules and about 4,800 of Rust and WGSL, most of them for the look of the paper. It is worth studying for one idea above all: **a fold is a graph rewrite, and everything else follows from it by rules** ([[concept:fold-as-rewrite]]).

**To learn it, follow the path [[path:how-crease-works]].** It goes from a scripted game to a page of your own.

If you would rather explore:
- what paper is made of: [[rules/crease.gm]], and what it can do: [[rules/crease.grg]];
- how Rust and the graph meet, and the search behind the hint: [[src/world.rs]];
- the four puzzles as data: [[src/pages.rs]];
- playing, folding and drawing: [[src/game.rs]];
- bending paper: [[src/sheet.rs]], and the crane at the end: [[src/crane.rs]];
- the look: [[src/surface.wgsl]] and [[src/finish.wgsl]].

To see it without playing, open [[demo:first-page]].

Two of the README's sentences are easy to pass over. "A side cannot land on you" is checked before every fold ([[src/world.rs#outcome]]), and decides where you have to stand on most pages. "You stay where you are, and the rest of the world turns over" is the only way to the back ([[concept:turned-over]]).

`crease help` isn't a command of its own. Any word that isn't `run` or `script` prints the help and ends without an error ([[src/main.rs#commands]]).

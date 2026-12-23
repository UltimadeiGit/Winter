Notes on the small game that activities begin from.

## file
at: file
kind: overview
concepts: game-loop scripted-play
hash: a34286e3c9e2
up: 4da6a9ee

A pawn on a board of seven by seven squares: everything a Winter game must have, and nothing else. `start-game.js` copies it, with its rules, look and script, into a folder outside this repository, for [[activity:modify-poster]] and [[activity:make-tiny-game]].

Worth finding in it:
- the graph is the truth: `square` asks it each time, and no field of `Board` says where the pawn stands. `pawn` is only where it's *shown*, which lags behind;
- `tick` doesn't check for the edge. It applies `Step` and doesn't mind if nothing matched, since the rule says what's allowed ([[concept:rule]]);
- `bindings()` is a function of its own, because the script is parsed before there is a game;
- `view` makes the instances anew each time, which is the usual way ([[crates/winter-render/src/scene.rs#instance]]).

It isn't built with the workspace, so a change to the engine that breaks it shows only when somebody makes a copy.

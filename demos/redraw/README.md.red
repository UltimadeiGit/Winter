Notes on redraw's README: where to begin.

## file
at: file
kind: overview
concepts: graph-is-truth media-cycle
hash: ca89fefa5dd0

redraw is the smallest complete Winter game, and a good first one to study. Its whole behaviour is 52 lines of rules ([[rules/redraw.grg]]) plus about 1,000 lines of Rust for building, walking and drawing.

**To learn it, follow the path [[path:how-redraw-works]].** It takes you from playing, through the graph and the rules, to changing the game yourself, in about twelve short steps.

If you'd rather explore, good entry points are:
- the model, to see what the world is made of: [[rules/redraw.gm]];
- the rules, to see what can happen: [[rules/redraw.grg]];
- how Rust and the graph meet: [[src/world.rs]];
- the game loop, movement and drawing: [[src/game.rs]].

The table of laws in the README is explained, with where each law lives in code, in [[concept:media-laws]].

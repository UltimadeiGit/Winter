Notes on bylaw's README: where to begin.

## file
at: file
kind: overview
concepts: law-as-rule laws-in-the-graph proof
hash: f1e26de099de

bylaw is a small puzzle about rewriting rules. The world is a graph, the laws of nature are graph rewriting rules, and the player edits those rules while they run.

**To learn it, follow the path [[path:how-bylaw-works]].** It goes from watching a law change to adding a new kind of thing, in thirteen steps.

If you'd rather explore, read in this order:
- [[rules/bylaw.gm]]: what the world is made of, laws included;
- [[rules/bylaw.grg]]: what the player can do. The laws of nature are **not** in this file;
- [[src/law.rs]]: where they are, as a function that writes GrGen text;
- [[src/world.rs]]: compiling that text and running one step of the world;
- [[src/game.rs]]: walking, editing a law, the proof, undo;
- [[src/draw.rs]], [[src/shapes.rs]] and [[src/print.wgsl]]: the woodcut.

To see it without playing: [[demo:thinning]], [[demo:wrong-order]] and [[demo:whole-game]].

## choosing
at: 11-20
sym: | | Keyboard and mouse
kind: usage pitfall
hash: 44de8cd70213
up: 3e7dc237

The table leaves out how you choose *which* picture to take once a law is open. The movement keys or stick do it: left and right move by one picture, up and down by two. The arrow keys and the D-pad do it too, but only left and right ([[src/game.rs#edit]]). The choice wraps round through all the pictures of both laws. The help text in [[src/main.rs#help]] leaves it out too.

## engine-claims
at: 29-41
sym: ## What the engine does here
kind: overview
concepts: law-as-rule laws-in-the-graph proof one-change-a-step protected-ground recorded-causes
hash: 223813e10b49
up: 93448c41

Each bullet, and where it lives in the code:

| README | Code |
|---|---|
| the laws are GrGen rules, written as text | [[src/law.rs#write]], [[src/world.rs#compile]] |
| the laws are in the graph that they change | [[rules/bylaw.gm#picture]], [[src/world.rs#law]] |
| a proof is a snapshot let loose | [[src/world.rs#split]], [[src/game.rs#proof-loop]] |
| no law can hang or flood the world | [[src/law.rs#rule]], tested in [[src/world.rs#flood-test]] |
| laws never change the plot a body stands on | the `negative` in [[src/law.rs#rule]] |
| `engine.record` tells which law was obeyed | [[src/world.rs#step]], [[src/draw.rs#blocks]] |

2,401 is 7⁴: seven kinds of picture in four places. "Less than a millisecond" for compiling is for a quiet computer. Measured in a release build while other builds were running, the median was 0.97 ms.

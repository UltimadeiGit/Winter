# Horizon

A land of hills under a small black dot. Wake it, and the ground rises on every side
and closes overhead, until you can walk all the way round. Then the hole starts to
feed. `cargo run --release -p horizon` plays it, and `horizon help` lists the controls.

- **Everything is a graph.** The land is a graph of 6,874 points and 13,621 faces, kept
  inside the graph of the world. So are the trees, rocks and houses: each kind shares
  one graph until something is torn loose, and then that one gets its own copy.
- **Little is recomputed.** While the whole world is bending, about 200 points out of
  6,874 need attention in any thirtieth of a second. The rest are already on a path
  that the GPU follows by itself. Once it has bent, none do.
- **Raise and dig the ground** to see a local change: about 20 points and 40 normals.
  The window's title gives the numbers for whatever happened last.
- **Nothing is lost.** When you fall in, time runs backwards. That is every change
  undone in turn, with no rule applied.

`rules/horizon.grg` is all of the world's behaviour, and also loads in GrGen. The maths
is in [docs/meshes.md](../../docs/meshes.md).

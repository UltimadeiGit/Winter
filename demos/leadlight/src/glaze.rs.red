Notes on glaze.rs: from graph to mesh, remaking only what changed.

## file
at: file
kind: overview subgoals
concepts: place-patch winter:changes-since
hash: e125775ebfba
up: 35a25e98

Keeps two meshes, glass and lead, in step with the graph. The unit of work is the **side**: each has a fixed place in both meshes, with room for its two triangles of glass and its strip of lead.

1. Real colours for the seven hues ([[#hues]], [[#color]]).
2. A place for each side ([[#places]]).
3. [[#update]]: ask what changed, work out which sides that touches, and make those again.
4. [[#make]] and [[#strip]]: one side's glass and lead.
5. [[#patch]]: the changed parts, in runs, for the graphics card.

[[src/game.rs#view]] calls `update` once a frame. The engine's `Skin` does the same job for ordinary meshes ([[winter:concept:skin]]). This one is made for a window, where what gets drawn depends on a chip's *neighbours* and on what sits on its pane.

## sizes
at: 18-22
sym: /// What one side takes up
kind: invariant
concepts: place-patch
hash: 407fc49adc6e

Every side takes the same room, whether it needs it or not: 6 corners of glass (a triangle for each of two chips), and 25 points and 66 indices of lead. A weld uses none of its lead, and an outer side half of its glass.

So a side's place is found by multiplying, and a side that changes never moves another. The numbers must fit what [[#strip]] makes: 9 points for the strip and 8 for each blob; 24 indices and 21 for each blob.

## hues
at: 24-75
sym: /// Linear RGB of each colour
kind: usage pitfall
concepts: colour-bits
hash: 74b32657c663
up: d243ea6c

First index the hue in bits, second one of five tints. The numbers are linear light, not what a colour picker shows. [[src/finish.wgsl#glass]] makes them deeper or brighter for each pixel.

Also used for your own colour ([[src/game.rs#draw]]) and for falling glass. An index over 6 would panic there. Only [[#color]] clamps.

## finished
at: 77-145
sym: /// Finished shapes have colours
kind: usage pitfall
hash: 00169765cd8d
up: 69c273d0

What a figure looks like once it's lit, whatever hue brought it: the coral is not plain red but five corals. Petals and the heart aren't in the list, so they show the colour you brought.

**Pitfall:** it goes by *name*. Rename a shape in [[src/picture.rs#shapes]] and it falls back to its plain hue, with no error.

## color
at: 147-176
sym: /// The colour of a pane, and how much
kind: runtime
concepts: pane-life night
hash: 0fd8f70cf1f7
up: e6bb7367

A colour and a light. The light goes into the alpha of the vertices, which for the renderer is not transparency but how much shows without a lamp ([[winter:crates/winter-render/src/mesh.rs#vertex]]).

In order: a pane with a spark on it is nearly white, whatever else it is. Then by kind, from `Shut` at 0.05 to `Gap` at 1.

`Dark` and `Murk` have less than 0.05, and it makes no difference: the renderer never goes below 0.05 for a surface in shadow ([[winter:crates/winter-render/src/scene.wgsl#surface]]), and all of this glass is in shadow, as the game's light comes from behind it (read, not measured). What makes them dark is their colour.

`wants > 6` is there for `ANY`, which has no colour to show.

## places
at: 178-205
sym: /// Which place in the meshes
kind: purpose invariant
concepts: place-patch
hash: 79bbc47462a7

From a side's place in the graph to its place in the meshes. `give` finds or makes one, and `take` gives it back when the side is gone. A returned place is used again before a new one is made, so the meshes grow only when there are more sides than ever before.

In this game nothing is ever given back, as no rule deletes a `Side`: melting only turns lead into a `Weld`. The code is there for a rule that would.

## glaze-struct
at: 207-230
sym: pub struct Glaze
kind: purpose invariant
concepts: winter:snapshot place-patch
hash: 12bb39cce4e7
up: edc17635

`seen` is the graph as it was at the last `update`, kept as a snapshot. It starts as an *empty* graph of the same model. So the first update finds that everything has changed and makes the whole window, with no code of its own for that.

`remade` is there to look at: [[src/game.rs#describe]] prints it.

## update
at: 232-296
sym: /// Catches up with the graph
kind: runtime subgoals pitfall
concepts: place-patch winter:changes-since
ask: activity:predict-remade
hash: 55d5e857636d

1. Ask for the places of all nodes and edges that differ from `seen`.
2. For each **node**: a side is made again. A chip means all its sides, and a pane all sides of all its chips. If a place no longer holds a side, its room in the mesh is given back.
3. For each **edge**, look in the old graph *and* the new: a spark that went out exists only in the old one.
4. Blank what is gone, make what is touched ([[#make]]), and remember the graph as it is now.

2,038 sides the first time, 0 in a frame where nothing happens, 5 in each rule tick while a short crack cools. Sound rules for what depends on what are the whole trick: **if [[#make]] starts to look at something new, `update` has to know that a change of it touches the side.** If it doesn't, old glass stays on the screen until something else changes there.

### deeper
`Of`, `By`, `Within` and `At` edges are not looked at. The colour of a pane does depend on its shape, through `By` and `Of`. But a rule that changes `By` also changes the class of the pane, which is seen.

## edges-both
at: 257-278
sym: for &place in &changed.edges
kind: runtime
concepts: winter:changes-since
hash: ff27ba9aa568
up: 9ef773a3

`now` says which of the two graphs is being asked. For `In` edges (called `within` in Rust) only the new one matters: the chip that moved is found from its new edge, and it's the same chip.

Ids from the old graph aren't used in the new one directly. They go by way of `place()` and `node_at`, as the node may be gone or another may stand there ([[winter:crates/winter-graph/src/graph.rs#ids]]).

## make
at: 298-350
sym: fn blank(&mut self
kind: runtime subgoals
concepts: place-patch lead-life
hash: 8ff42aa241e0
up: 5317f2a0

One side, from the graph as it is:
1. clear its room. Indices of 0 give triangles with no area, which don't show;
2. for each chip beside it, a triangle from the chip's middle to the two ends. All sides of a chip together fill it, which is why it must be convex;
3. lead, as wide and as hot as its class says.

`fine` makes lead thinner beside small glass, so the figures don't turn black as they're cut up.

The numbers 36 and 14 are the heat and the drip that the rules start with ([[rules/leadlight.grg#cut-chip]], [[rules/leadlight.grg#loosen]]). A bar starts at 80, and `heat.min(1.0)` lets it glow in full until it's down to 36. The same happens if you make cracks stay hot for longer.

## normal-channel
at: 322-326
sym: // The finish reads two numbers
kind: rationale invariant
concepts: winter:finish-shader
hash: 2ebef20fbe88
up: a1dd4e85

Flat glass has no use for a normal, so it carries two random numbers to the shader instead: `n.x / n.z` is the chip's and `n.y / n.z` the pane's. [[src/finish.wgsl#glass-at]] takes them out again with the same division, which undoes `normalize`.

The pane's number turns the streaks in the glass. All chips of a pane share it, so when two panes melt together their streaks turn the same way.

## strip
at: 352-408
sym: /// Lead with a round top
kind: runtime
hash: fa61d76affec
up: 5a9853be

Three rows of three points make a strip that is high in the middle, and a blob at each end covers the joint where several sides meet. The widths come from [[src/picture.rs#hash]] of the *spot*, so all lead that meets at a spot is thicker or thinner there by the same share.

Heat goes in squared, so the glow falls quickly at first and lingers in dark red.

The last loop turns each triangle to face the front, by trying: work out which way it faces, and swap two corners if it's wrong.

## patch
at: 417-439
sym: /// The parts of a mesh
kind: runtime
concepts: place-patch
hash: 6de369dce3f7
up: a9dadce6

Collects the changed places into runs, and copies each run. Places less than 4 apart go into one run, with the unchanged ones between them: a few extra bytes are cheaper than another separate write (inferred).

If no place changed there are no runs, and [[src/game.rs#view]] sends nothing. How a patch reaches the graphics card: [[winter:crates/winter-render/src/scene.rs#patch-mesh]].

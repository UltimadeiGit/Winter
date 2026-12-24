Notes on meshes: vertices, shapes, and vertices that move by themselves.

## file
at: file
kind: overview
concepts: path-in-time
hash: cb5cd038645e

Triangles, on the CPU's side. Three things live here:
1. the data: [[#vertex]], [[#motion]] and [[#mesh-struct]], laid out as the GPU reads them;
2. changes to parts of a mesh: [[#apply]];
3. simple shapes to build with: [[#shapes]], and [[#face]] for anything flat.

There is no loader for model files. Everything in the demos is built in code.

## vertex
at: 8-26
sym: #[repr(C)]
kind: usage pitfall
concepts: wash
hash: 2ed87eee0ae8
up: 59c6ddc1

`color` is four bytes: linear RGB, and an alpha that is **not transparency**. In a solid instance it says how much of the colour shows without light, a glow for each vertex. In a [[concept:wash]] it says how much is covered.

**Pitfall:** `Vertex::new` sets alpha to 0, which suits solid things. So any of the ready-made shapes, drawn as a wash, can't be seen (tried with `Mesh::cube()`). Set `v.color[3]` first.

A normal of zero is allowed and means "take the flat triangle's own". That gives the look of folded paper, and saves working normals out for a mesh that bends ([[crates/winter-render/src/scene.wgsl#fs-main]]).

The layout is repeated in [[crates/winter-render/src/renderer.rs#vertex-buffers]]. Add a field and you must change it there and in the shader.

## motion
at: 28-49
sym: /// Where a vertex goes from its place
kind: usage invariant
concepts: path-in-time
hash: fc13194c5ddc

One vertex's whole path. The start isn't in it: that's the vertex's own `position`. `leaves` and `arrives` are velocities in units per second, not per path, and `start` is in the time of `Scene::time`.

`across` and `along` have nothing to do with moving. They are there because these four rows of four numbers had two to spare (inferred from the layout), and they say where on its surface a vertex is, for a game's own `Settings::surface`. A still mesh needs a `motion` list too if it wants to use them, with all durations 0, as in the test `a_game_can_bring_its_own_surfaces`.

## motion-at
at: 51-69
sym: impl Motion {
kind: runtime invariant pitfall
concepts: path-in-time
ask: activity:trace-path
hash: c4eea2bdee8c
up: f2895787

The cubic itself, and what happens outside it. **`fn place` in [[crates/winter-render/src/scene.wgsl#place]] is the same formula and must stay so.** The GPU draws with that one, and [[concept:skin|skins]] work out normals with this one.

**Pitfall: a point does not wait at its goal.** After the end it stays on the same cubic for another half of its time, and then goes straight on with the speed it arrived with. For a path that starts and ends at rest, the cubic turns round after its end. At one and a half times its length the point is **back where it began**, and there it stays:

| Time, in lengths of the path | −0.5 | 0 | 0.25 | 0.5 | 1 | 1.5 | 3 |
|---|---|---|---|---|---|---|---|
| Place, going from 0 to 1 | 1 | 0 | 0.156 | 0.5 | 1 | 0 | 0 |

The same happens before the start, so a path can't be given out much ahead of time either. The leeway seems meant for a new path that comes a frame or two late, when carrying on along the curve looks better than stopping.

So something must replace each path when it ends. [[leadlight:src/game.rs]] swaps the falling glass for a still mesh at the moment it lands. Horizon's rules give every point its next path on the tick it's due.

## mesh-struct
at: 71-81
sym: /// Triangles wind counter-clockwise
kind: usage invariant
hash: d379020258a7
up: 4bbc4ca9

Triangles go round counter-clockwise seen from outside, and are drawn only from there unless the mesh is `two_sided`. A hole in a shape usually means that a triangle goes the wrong way.

`motion` is either empty or exactly as long as `vertices`. A mesh goes from one to the other only by being sent whole.

To change one after it has been given to a scene, see [[crates/winter-render/src/scene.rs#patch-mesh]].

## apply
at: 83-123
sym: /// Changes to parts of a mesh
kind: runtime
concepts: skin
hash: e193599c2d4a
up: 35c895a5

Writes each run and keeps what was there, which makes the patch that undoes it. Undoing puts the values back but not the size: a mesh that has grown stays that long. Its new triangles are then `[0, 0, 0]` and draw nothing.

Runs in one patch are done in order. If two overlap, undoing in the same order would leave the first one's traces. A `Skin` never makes such runs ([[crates/winter-mesh/src/skin.rs#runs]]); keep to that in patches of your own.

Vertices that come from growing are zeros until a run fills them in.

## shapes
at: 125-205
sym: /// One ring of a lathed shape
kind: usage
hash: 868cdf200786

Sizes to remember, as they differ:

| Shape | Size | Stands on the origin? |
|---|---|---|
| `cube` | 1 on each side | no, centred |
| `sphere` | radius 1, so 2 across | no, centred |
| `cylinder` | radius 1, height 1 | yes |
| `capsule` | as given, caps included | yes |
| `heightfield` | 1 × 1, from −0.5 to 0.5 | it lies at its own heights |

Round ones are made on a lathe: an outline is turned about the y axis. The cylinder is three of them, since its rim needs two normals in one place to have a sharp edge.

`heightfield` works its normals out from the function just outside the grid as well, so two pieces of land side by side match at the seam if the same function made them.

They come with vertex alpha 0, so not ready to be a wash ([[#vertex]]).

## stitch
at: 232-256
sym: /// Joins a grid of
kind: rationale
hash: 697cd2c4e9cf

Joins rows of vertices into triangles for all the round shapes and the heightfield. Instead of thinking out which way each should go round, it asks the vertices' normals and turns the triangle if it disagrees. Triangles of no size, as at a pole, are left out.

[[#face]] trusts you instead.

## face
at: 258-273
sym: /// Adds a flat face
kind: usage
hash: 27860e85083b

The tool for shapes of your own. Corners go counter-clockwise seen from outside, and all share one normal, so every edge is sharp. It's cut into a fan from the first corner, which is right for any *convex* outline and wrong for an L.

The last byte of `color` is the glow ([[#vertex]]).

## append
at: 275-280
sym: pub fn append
kind: usage
hash: f0915a2a7945

Joins two meshes into one, to be drawn in one go with one matrix and one `object` number.

`motion` comes along. If only one of the two has any, the other's vertices get motions that stay put, since the list has to be empty or complete ([[#mesh-struct]]). `two_sided` is for a whole mesh, so if either has it, the result does.

[[#motion]] says what a mesh that moves needs.

## tests
at: 316-356
sym: #[cfg(test)]
kind: usage
hash: db204ac39190
up: 35674c34

`faces_agree_with_their_normals` checks every triangle of every shape. Add a new shape to its list and you'll know at once if it's inside out.

Which way is out matters to the renderer and to [[crates/winter-physics/src/world.rs#shape]].

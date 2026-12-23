Notes on winter-mesh: from triangles to a graph.

## file
at: file
kind: overview
concepts: mesh-as-graph skin
hash: be626ead4e38

Lets rules build and change meshes. Two calls make a round trip: [[#add-mesh]] turns triangles into nodes and edges, and a `Skin` turns them back and then keeps up with changes ([[crates/winter-mesh/src/skin.rs]]). The classes are in [[crates/winter-mesh/src/mesh.gm]], and the maths is in [[docs/meshes.md]].

A game that never lets rules touch a shape doesn't need this crate. `Mesh` in winter-render does by itself ([[crates/winter-render/src/mesh.rs]]). Only [[horizon:src/world.rs]] uses it so far.

## add-mesh
at: 14-44
sym: /// Adds a mesh to a graph
kind: usage pitfall
concepts: mesh-as-graph
hash: 64f6370d8077
up: 43a28ec4

`point` is the class for the points: `Point`, `Mover` or one of your own that extends them, such as horizon's `Ground`. The nodes are given back in the order of the vertices and triangles, so `points[i]` is vertex `i`. Keep the list if you need to find them again; nothing in the graph records that number.

**Pitfall: vertices become points one for one.** `Mesh::cube()` has 24 vertices, not 8, since each side has its own for the sake of its normals. As a graph it is six separate squares that only look joined, and a rule that spreads from point to neighbour never leaves its side. The same goes for the seam of a sphere. `Mesh::heightfield` shares its vertices and stays in one piece.

The model must include `mesh.gm`, or this panics with "the model includes mesh.gm". Normals aren't copied, since a `Skin` works them out from the faces.

Attributes are written by slot, not by name, since there may be half a million of them ([[crates/winter-mesh/src/skin.rs#names]]).

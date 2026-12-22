# Meshes as graphs

How `winter-mesh` works, and the maths behind doing as little as possible. The
demo is `demos/horizon`.

## The model
`crates/winter-mesh/src/mesh.gm` has all of it: a `Face` has three `Corner` edges,
numbered 0, 1 and 2, to `Point` nodes. Everything else about a mesh follows from
that. The faces around a point are its incoming corners, and the face across an
edge is the other one that shares both points.

A world is a graph whose things each hold a mesh as a **subgraph**: an attribute of
type `graph`, which is GrGen's own. Two things can hold the same one, which costs
nothing, and `copy` gives one of them its own when it has to change. Copies share
memory until written to. `in x.shape { … }` applies rules inside.

## From a change to the picture
1. **Which elements changed.** A snapshot shares pages of 256 items with the graph
   it came from, so `changes_since` compares pointers and looks only inside pages
   that differ.
2. **What depends on them.** The normal at a point is the sum over its faces

   N = Σ (b − a) × (c − a)

   Each term is a face's normal times twice its area, so large faces count for
   more. A term depends only on that face's corners. Moving one point
   therefore alters its own normal and those of its direct neighbours, and no
   others: 7 on a regular grid, whatever the size of the mesh.
3. **What to send.** `Skin` gives each point a vertex and each face a triangle, and
   keeps them there. Changes are sent as runs, and the rest of the buffer is left alone.

| Mesh | Whole | Moving one point |
|---|---|---|
| 2,601 points | 3.6 ms | 0.008 ms |
| 40,401 points | 66 ms | 0.037 ms |
| 491,401 points | 876 ms | 0.38 ms |

(`cargo test --release -p winter-mesh -- --ignored --nocapture`.) The last column
should not grow at all. It does because step 1 still walks the list of pages.
Splitting land into several subgraphs avoids that, as untouched ones are skipped
with one comparison. A tree of pages would remove it altogether.

## Moving without recomputing
A point under way holds both ends of its path and the velocity at each. The GPU
fills in the cubic between them (a Hermite curve), with s from 0 to 1 over a time h:

p(s) = p₀(2s³ − 3s² + 1) + p₁(3s² − 2s³) + h v₀(s³ − 2s² + s) + h v₁(s³ − s²)

So a point needs attention only when its path ends, and one at rest never does.

**How long can a path be?** The error of such a curve is at most

E ≤ h⁴ / 384 · max |x⁗|

It is largest near the middle, where the curve is at (p₀ + p₁)/2 + h(v₀ − v₁)/8. Comparing
that with the true place gives the error E for this h. As it grows with h⁴, the
longest path within a tolerance ε is about

h′ = 0.9 · h · (ε / E)^¼

A path that is out of tolerance is tried again, shorter. In the demo ε is 2 cm.
A point crosses the whole bend in about ten paths, not one step per frame.

**Whose turn is it?** Each mesh has a `Clock` of 32 `Tick` nodes that come round
again, and a point has a `Due` edge to the tick its path ends on. Rules start from
the current tick, so finding what is due costs nothing for what is not.

## Bending the world
Flat ground is wrapped around the hole by a *special conformal transformation*:
invert in a sphere, move along by b, and invert again. With *up* a unit vector:

x′ = (x + b|x|² up) / D,  D = 1 + 2b(x·up) + b²|x|²

- **It is flat at b = 0**, and the point below the hole never moves.
- **The plane becomes a sphere** of radius 1/(2b), touching it at that point. Infinity
  goes to the top, at 1/b. With b = 1/80 the ball has a radius of 40 m, and the hole is
  its centre.
- **It keeps angles.** Distances all shrink by D at any one place. A tree stays
  tree-shaped, so its instance needs one turn and one scale.
- **Its velocity is known exactly**, so the curves above can use it:

  dx′/db = (up|x|² − x′ · (2(x·up) + 2b|x|²)) / D, times db/dt

b grows from 0 with an ease in and out, starting later the further away. The land is
laid out so that points are even *on the ball*, so distant ones are up to 5½ times as
far apart, and distant mountains that much larger.

## Coming apart
- A point that lets go frees its neighbours a third of a second later. That is one
  rule, and it is how the break spreads.
- Falling uses leapfrog, which conserves orbits well, with steps in proportion to
  r^1.5 as orbital periods are (Kepler). Pull is μ/r², plus a sideways part in place
  of the dragging of space around a spinning hole. Near the hole, drag winds
  orbits inwards.
- A face that is stretched past 3 m gets points of its own in place of shared ones.
- Things on the land share one graph for each kind. Each gets a copy when its ground goes.

Every patch can say what would undo it, and a curve can be followed backwards. So time
runs in reverse with **nothing recomputed**: the patches are applied last to first.

## Walking on it
You are a face and three weights that add up to 1, so moving ground carries you. A step
that reaches an edge continues in the next face with the same angle to the edge, as if
the two were unfolded flat. That is the straightest line on a surface of triangles.

## Bending light
Light that passes a mass M at a distance d turns by 4GM/(c²d). For a thin lens that
gives θ_source = θ − θ_E²/θ, where θ_E is the ring that something directly behind is
spread into. The last pass looks up each pixel there. It only knows what is on
screen, so near the picture's edge the bend is eased off.

## Worth looking over
- **Neighbours on the move.** If two neighbours are moving and one changes course, only
  its normal is redone at once. The other's is right again at its next path. This is
  a shading error for a fraction of a second.
- **Tolerance.** ε is a fixed distance. Dividing it by the distance to the camera would
  save more, at the price of depending on who is looking.
- **Seams.** Land split into several subgraphs needs both sides of a seam to agree. Paths
  that depend only on a point's own position do so already; normals would need a copy of
  the row beyond.
- **Splitting.** Faces tear but are never divided, so close-up detail is limited to what
  was there. Splitting the longest edge, chosen in the same way from both sides, would
  keep the mesh free of cracks.

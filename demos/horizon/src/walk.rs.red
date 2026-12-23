Notes on walk.rs: standing and walking on triangles that move.

## file
at: file
kind: overview
concepts: face-and-weights
hash: 27a66b2b612e
up: 0f7e583b

You are a face and three weights ([[#place]]). Everything else follows: where you are ([[#corners]]), how the ground has turned under you ([[#bent]]), how to take a step ([[#walk]]) and what you point at ([[#hit]]).

It knows the land only as two meshes, one as it was at first (`rest`) and one as it is (`now`), and never sees the graph. Winter's own [[winter:crates/winter-physics/src/walk.rs#walk]] also walks over surfaces, but feels its way with short rays, so they needn't be joined up. This one follows the mesh from face to neighbouring face, so it can't lose the surface however sharply that bends. It needs one that is joined.

It relies on faces keeping their number for ever ([[#whole-and-gone]]).

## place
at: 13-32
sym: /// The land as it was at first
kind: purpose invariant
concepts: face-and-weights
hash: 6914c5cac694

`near` is how much of each corner you are: (1, 0, 0) is on the first corner, a third each in the middle, and a 0 means that you are on the edge opposite. The weights add up to 1 and none is below 0. [[#share]] keeps it so.

`beyond` says which face lies across each edge, or `None` at the rim. It is worked out once, from the land at rest. When faces come apart it is out of date, and `is_whole` has to be asked.

`Bent::grown` is less than 1 when a face has *shrunk*, as nearly all do.

## new
at: 34-49
sym: impl Ground
kind: runtime invariant
hash: e6de1f7931f6

Puts every edge in a table under its two ends, in the order the face goes round. A neighbour goes along the same edge the other way, so looking up the reverse finds it.

This needs all faces to wind the same way, and points to be shared. In a mesh where each face has its own vertices no face would have neighbours, and every step would end at the first edge ([[#walk]]).

## corners
at: 51-74
sym: pub fn corners(&self
kind: runtime pitfall
concepts: path-in-time
hash: 3517e2dd5028
up: d5457b4f

Where the corners are at a time: the same cubic that the GPU draws, worked out in Rust ([[winter:crates/winter-render/src/mesh.rs#motion-at]]). You stand on the ground you see only because the two agree.

**Pitfall:** it indexes `motion` without asking. A mesh from a skin always has a motion for each vertex, but a plain `Mesh` has none and this panics. That's why the test fills it in by hand ([[#test]]).

`flat` asks the same of the land at rest. That gives your place on the map, which is what bumping into things uses ([[src/game.rs#walk]]).

## whole-and-gone
at: 58-65
sym: pub fn is_whole(&self
kind: invariant
concepts: coming-apart
hash: 26213e5034ec
up: 6bfeb581

- **Whole**: the face still has the vertices it began with. When [[rules/horizon.grg#break]] gives it corners of its own, they have other numbers.
- **Gone**: two corners are the same vertex. The skin writes 0, 0, 0 for a deleted face ([[winter:crates/winter-mesh/src/skin.rs#update]]).

Both work only as long as triangle `f` is face `f`. A skin gives a free place to the next face that is made, so a rule that *makes* faces would break this file. None does.

## bent
at: 76-89
sym: pub fn bent(&self
kind: purpose runtime
concepts: bend-map
hash: e0dd82377467
up: f7931956

How a face has turned and grown since the beginning. A frame of three directions is built from its first edge and its normal, now and then, and `new × old⁻¹` is the turn between. For a frame the inverse is just the transpose.

Growth is the root of the ratio of areas, so a length. It is kept between 0.02 and 2, so that a tree on a face that is being stretched to a thread doesn't grow with it (inferred).

You and the things on the land are turned by this ([[src/game.rs#draw]]).

## walk
at: 91-132
sym: pub fn walk(&self
kind: runtime subgoals
concepts: face-and-weights
hash: 6a8f8c562e99

Takes a step along the surface, crossing as many faces as it needs:
1. **What does the step do to the weights?** ([[#share]])
2. **Does one of them reach 0** before the step is over? If not, add it, and done.
3. **Go as far as that edge**, opposite the corner that was left.
4. **Is there a way across?** At the rim, or where either face is torn, you stop here.
5. **Unfold the next face**: split what is left of the step into a part along the edge and a part across it. Along stays as it is. Across now points *into the next face*.
6. **Carry on** there with the rest.

The angle to the edge is the same on both sides, as if the two faces lay flat. That makes a straight line on a bent surface.

64 is a limit against going round for ever at a corner. A step is 8 m/s ÷ 120, about 7 cm, and faces are more than a metre wide, so one or two rounds are usual.

## hit
at: 134-155
sym: /// The place on the ground that a ray meets first.
kind: usage
hash: 0bde997df120
up: 9986f41d

The usual test of a ray against a triangle (Möller and Trumbore's), for every face, keeping the nearest. The two numbers it finds on the way, `x` and `y`, *are* the weights of the second and third corner, so the result is a `Place` with no further work.

It looks at all 13,621 faces, moving ones included. That is fine for a click ([[src/game.rs#heave]]) and would be a lot for every frame. Faces are hit from either side.

## share
at: 157-175
sym: fn mix(corners
kind: runtime
concepts: face-and-weights
hash: eb7b6d7a0105

`share` turns a step in space into changes of the three weights. They add up to 0, so the sum stays 1. The part of the step that points out of the face is lost: only what lies in the face counts.

`tidy` puts right the little that rounding gets wrong. Without it you'd drift off the face over thousands of steps.

## test
at: 177-197
sym: #[cfg(test)]
kind: usage
concepts: face-and-weights
hash: fbfb5d7840f4

On flat ground, a walk over many faces must end where the same step would end in open space, and a walk off the edge must stop there. It checks the unfolding ([[#walk]]) where the right answer is known without any geometry.

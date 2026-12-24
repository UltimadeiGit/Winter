Notes on the collision world: shapes, and questions about them.

## file
at: file
kind: overview
concepts: walker
hash: 5d6aa457810e
up: 711dec8d

A `World` is a list of colliders and a tree of the boxes around them. The tree lets a question skip all that is nowhere near. Everything else in this crate is asked through [[#ray]], [[#closest]] and `near`.

It isn't connected with the `Scene` in any way. A thing that is both seen and solid is added to both, and a thing that moves is moved in both. The CLI's test room shows one way of keeping the two in step ([[crates/winter-cli/src/test_room.rs#put]]).

`object_bounds` gives the box round everything with one object number, by looking through the whole list.

Nothing can be removed from a `World`. To take something away, move it far off with [[#set-pose]], or build the world anew.

## shape
at: 14-26
sym: /// A collider's shape, centred
kind: usage invariant
hash: be902cc71005
up: e4872eb9

`Cuboid` takes **full** side lengths, unlike parry and Unity's `extents`, which take half. It is centred on its own middle, so a floor whose top is at 0 and which is 1 thick stands at y = −0.5.

`Mesh` is a hollow surface, not a solid. Its triangles face one way (counter-clockwise from outside), and that is what tells inside from outside ([[#collider-ray]]). `Mesh` from winter-render winds the same way ([[crates/winter-render/src/mesh.rs#mesh-struct]]).

## collider-ray
at: 38-68
sym: impl Collider {
kind: rationale runtime
hash: 412a718f7275
up: 58c51646

A ray counts only the **outsides** of things, so one that starts inside passes out unhindered. Two cases:
- **Boxes and balls** have no holes. If the ray starts inside there's nothing more to meet, so the answer is none.
- **Meshes** can have hollows, so each hit is checked against the way its triangle faces. If it was hit from behind, the ray goes on from 0.1 mm further. parry can't be asked for this directly, since for meshes it turns the normal towards the ray.

[[crates/winter-physics/src/walk.rs#look-ahead]] depends on it: its feelers often start a little inside something.

## surface-point
at: 70-81
sym: /// A place on a collider's surface.
kind: usage
hash: 2c65f22b9d46
up: 4da6a9ee

The one answer to every question in this crate: where, facing which way, and what it belongs to. `object` and `surface` are the game's own numbers, handed back as they were given. `object` groups colliders that are one thing to the player, such as a flight of stairs made of six boxes. `surface` says what it's made of. The engine gives neither a meaning. Only `object_bounds` looks at `object`, to compare it.

`Instance` in winter-render has fields of the same names ([[crates/winter-render/src/scene.rs#instance]]). They can be given the same values, and the test room does that, but nothing makes them agree. In a scene with media, `Instance::surface` holds a medium and a word instead.

## add
at: 90-120
sym: /// Panics if a mesh has no triangles
kind: usage pitfall
hash: 2d6900e5265d

Scale isn't possible: only a position and a rotation. For a scaled thing, scale the points first.

`FIX_INTERNAL_EDGES` matters more than it looks. A flat floor made of triangles has edges inside it, and a capsule sliding over one can be told that it hit the *edge*, with a normal that points sideways. The body then stumbles on flat ground. The flag makes parry correct such normals.

Give a mesh collider few triangles, not the ones you draw.

[[#shape]] says which way a mesh's triangles have to go round.

## set-pose
at: 122-127
sym: pub fn set_pose
kind: usage pitfall
hash: a320f1093b5c
up: c0b53cf7

Moves a collider at once. Nothing in its way is pushed, and nobody standing on it is carried. The next [[crates/winter-physics/src/slide.rs#slide]] pushes a body out if it's now inside ([[crates/winter-physics/src/slide.rs#push-out]]), which is enough for a slow door or a lift, and not for a fast one.

## ray
at: 129-144
sym: /// The first surface met when travelling
kind: usage pitfall
hash: 32c1c1c86b3f

`direction` must have length 1. It isn't checked: `reach` is measured in lengths of `direction`, so one of length 2 looks twice as far as you asked.

The closure gives the tree the best distance so far, so that boxes further away are never opened.

What counts as a hit is decided in [[#collider-ray]].

## closest
at: 146-161
sym: /// The nearest surface to a point outside
kind: usage pitfall
hash: cddc376145fe
up: 2edd1a0c

The nearest surface within reach. The CLI's character uses it to find something to dive into ([[crates/winter-cli/src/sandbox.rs#walk]]).

**Pitfall:** the point must be outside everything, as the comment says, and nothing warns you if it isn't. Asked from 0.2 below the top of a 1-thick floor, it gave back that very point with a normal pointing *down*, which is not the floor's top. From 0.4 below it gave `None`. Which of the two you get is a matter of rounding.

On an edge or corner the ray that fetches the face's normal can just miss. Then the direction back to you is used, so the normal there may belong to neither face.

## tests
at: 194-286
sym: /// A box made of triangles.
kind: usage
hash: fa759cb31f4c

`box_mesh` makes the same box out of triangles, because boxes and meshes go through different code in [[#collider-ray]]. Tests of anything new should try both, as `rays_pass_out_of_what_they_start_in` and the walking tests do.

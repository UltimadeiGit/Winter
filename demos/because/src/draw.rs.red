Notes on the drawing box: a dozen shapes, people made of joints, and the numbers that outlines are drawn from.

## file
at: file
kind: overview
concepts: pale-not-colour
hash: cf628ec130d8

What [[src/sets.rs]] builds its scenes from. No model files: everything is made of 12 small shapes, and letters.

1. **Shapes**, made once: [[#turned]], [[#shapes-new]].
2. **People**, as poses: [[#pose]], [[#pose-to]], [[#clothes]].
3. **`Draw`**, which fills a list with instances: [[#draw-struct]], [[#put]], [[#flat]], and helpers such as [[#between]] and [[#wall]].
4. **Whole figures**: [[#limb]], [[#person]], [[#animal]].

Know two things before you use it: call `next()` for a line around something ([[#draw-struct]]), and a shape is either *lit* (`put`) or *flat* (`flat`).

## colours
at: 10-15
sym: const FLAT: u8 = 1;
kind: invariant pitfall
concepts: pale-not-colour
hash: 9ab2bc8e5f3e
up: 045d6fca

Surface numbers and colours that are written **twice**: here, and in [[src/look.wgsl#surfaces]]. Nothing joins the two. With a different `PAPER` in one of them, the boxes with lettering would no longer match the paper of the picture.

The colours are linear and not what a colour picker shows: `RED`'s 0.78 is a strong red, and `INK`'s 0.010 very nearly black.

## turned
at: 37-65
sym: fn turned(profile: &[(f32, f32)]
kind: usage
hash: bcb299b69155
up: e2b66704

Makes a solid by turning a line about the Y axis, as on a lathe. The profile is a list of (radius, height). `[(1.0, 0.0), (0.0, 1.0)]` is a cone.

At a radius of 0 four corners would become three, so those faces are made as triangles. The odd `.map(|c| c * u8::from(c > 0))` in one of them changes nothing: 255 times 1.

At the end alpha is set to 0. In a mesh, alpha isn't transparency but a *glow*: how much shows without any light ([[winter:crates/winter-render/src/mesh.rs#vertex]]). At 255 these shapes would never be in shadow. The letters are left at 255, and glow.

## shapes-new
at: 67-125
sym: pub fn new(scene: &mut Scene) -> Self {
kind: runtime
hash: a7ebe05fd923
up: 0ff032a5

Adds each shape to the scene once and keeps its number. `pane` is seen from the front only and `card` from both sides. That is what makes the cut-away view work: walls are panes, and from outside, where the whole page is seen from, the near ones aren't there ([[#wall]]).

This must run before the scene is copied for the panels ([[src/game.rs#new]]).

## pose
at: 128-152
sym: pub struct Pose {
kind: purpose
hash: 44f62e73e17c

A person is six points: hip, neck, two hands and two feet. Elbows, knees and head are worked out ([[#limb]], [[#person]]). There is no skeleton and no skinning.

Forwards is -Z, and hand 0 is at negative X.

## poses
at: 154-249
sym: pub const STAND: Pose = pose(
kind: usage
hash: ea31a47c8a3c
up: 3c7c2fdd

Twelve poses, in metres above the ground they stand on. Unlabelled numbers, in the order hip, neck, hand, hand, foot, foot. To try one, change it and look at a page with `because run` ([[src/main.rs#run]]).

## pose-to
at: 251-261
sym: pub fn to(self, other: Self, t: f32) -> Self {
kind: usage
concepts: how-far
hash: f12d9fbf407e
up: d04319df

The whole of the animation: mix two poses, point by point. Chains read like a story: `SIT.to(STAND, …).to(WALK, …)`, each with its own stretch of the event ([[src/sets.rs#helpers]]).

Points move in straight lines, so a hand can pass through a body on its way. The limbs keep their length all the same, since the joint gives way.

## clothes
at: 263-292
sym: pub enum Hat {
kind: usage
concepts: pale-not-colour
hash: 7beb9f24a691

"How pale" and not a colour: 0 is ink and 1 is paper. Two people can be told apart by outline, hat and black or white, and that is all there is to work with. `DETECTIVE` is the player.

## placed
at: 294-297
sym: pub fn placed(at: Vec3, yaw: f32) -> Mat4 {
kind: pitfall
hash: 4af3094861f6
up: 4f5ed2ae

Its comment promises "how far it leans". It doesn't lean: there is only a place and a turn. Leans are multiplied on by whoever wants one, as for the cat in [[src/sets.rs#cat]].

## draw-struct
at: 299-325
sym: /// Lines are drawn between things that differ in this.
kind: invariant usage
concepts: media-rendering
hash: 9162e9b08caf
up: 68c0cc9a

`object` is the number that outlines are made from. The finish draws a line wherever two neighbouring pixels have different ones ([[src/look.wgsl#outline]]). So:
- `d.next().cube(…)` starts a new thing with a line around it;
- `d.cube(…)` without `next()` melts into the one before.

**The commonest slip here is a missing `next()`**: the shape is there, but black on black you can't see it.

Numbers go up all through a picture. The page's own things start past 4,000 ([[src/game.rs#draw-sheet]]). 0 is the background and is never used.

`ambient` is light where no light falls. `origin` moves everything drawn, which is how three pages fit into one scene ([[src/game.rs#pictures]]).

## put
at: 327-334
sym: fn put(&mut self, mesh: MeshId
kind: invariant
concepts: pale-not-colour
hash: 87f2fd7d7be1
up: 58c03a6b

Everything *in* a scene goes through here, with the colour `(pale, 1, 0)`. That's not a yellow or a green. After lighting, green is the light, and red divided by green is `pale` again ([[src/look.wgsl#value-at]]).

If you gave something here a "real" colour, it would come out as some grey or other.

## flat
at: 336-345
sym: pub fn flat(&mut self, mesh: MeshId
kind: usage
hash: 8ca9d28b0086
up: 3e1cafd3

Everything *on* a page: threads, letters, boxes, rain, speed lines. It keeps its colour, casts no shadow, and gets no outline ([[src/look.wgsl#outline]]).

## between
at: 361-366
sym: fn between(a: Vec3, b: Vec3, r: f32) -> Mat4 {
kind: usage
hash: ac8c4d17fe0d

Stretches a shape from one point to another. All rods, cones, bells and streaks are placed by it, and so all of those shapes stand from y = 0 to y = 1. The `max(1e-4)` keeps a rod of no length from being squashed to nothing, which would spoil its normals.

## wall
at: 426-449
sym: pub fn wall(&mut self, corner: Vec3
kind: usage pitfall
hash: 1b4355de57d8

A wall is given by a corner and two edges, and **the order of the edges decides which side it's seen from**: the front is where `along × up` points. A wall that is missing from inside a room has its edges the wrong way round, or starts at the wrong corner.

`wall_with` leaves a hole by putting four walls around it. The hole is given in metres *along the wall*, from its corner, and not in the room's X and Z.

## sign
at: 451-465
sym: pub fn sign(&mut self, text: &str
kind: usage
hash: b935ca75a37d

Letters in the scene, one instance each (two with a back). With a back they also hop up and down a little, as in a comic's sound words. Without, they stand straight, as on the hotel.

## limb
at: 467-476
sym: fn limb(&mut self, at: Mat4
kind: runtime
hash: eb87c270061e

Where an elbow or knee goes. Two parts of equal length must reach from `a` to `b`. Half the distance is known and so is each part's length, so Pythagoras gives how far the joint stands off (`spare`), and `bend` says to which side.

If hand and shoulder are further apart than `long`, `spare` is 0 and the arm is simply stretched.

## person
at: 478-616
sym: pub fn person(&mut self, at: Mat4
kind: runtime rationale
hash: 1c9248327210

Legs, coat, arms, head, tie, hat. Each of these gets its own number for an outline, while the two halves of an arm share one.

**"Whoever matters is seen, light or no light"**: people get an ambient light of 0.72 where the room has about 0.1. That is over the 0.3 at which the finish calls it full light, so a person is never in shadow. The old value is put back at the end.

## animal
at: 618-675
sym: pub fn animal(&mut self, at: Mat4
kind: usage
hash: e9bae99f57cb

The cat and the dog are one body with a different nose, ears and spots. The cat is black and stays in the dark, all but its eyes, which glow. `stretch` goes from lying to leaping, and moves back, legs and head together.

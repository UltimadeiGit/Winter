Notes on shapes.rs: every mesh in the game, made from a few numbers.

## file
at: file
kind: overview
concepts: printing
hash: 16711382e579

There are no model files. Each thing is an outline and a function that turns it into triangles, all made once at the start ([[#shapes-new]]):
- **round things** from a lathe: [[#turned]];
- **things with flat faces**: [[#stone]], [[#frame-post]];
- **flat pictures and letters**: [[#fill]], [[#icon]], [[#letters]].

The shapes can be plain because the look comes from [[src/print.wgsl]]. What it needs from a mesh is good normals. They say which way the cuts run and how light it is.

## made-of
at: 10-31
sym: /// What things are made of
kind: invariant pitfall
concepts: kept-twice finish-shader
hash: 556e34ca3995
up: bbb757ec

These numbers are written again at the top of [[src/print.wgsl#numbers]], and nothing checks that the two lists agree. A number on one side only gives a thing that prints as bare paper.

The gap from 13 to 40 has a meaning. **40 and above is flat**: printed in one ink without shading. The shader asks `kind >= INK` in several places. Likewise `kind >= FRAME`, so frame, cloth, hat, hill, skin and chip get lines along their inner edges (uncut wood is left out by name). A new material belongs in the right part of the list.

A surface is a `u8`, and shares a 32-bit number with the object's ([[winter:crates/winter-render/src/scene.rs#file]]).

## shapes-new
at: 59-169
sym: impl Shapes {
kind: usage
hash: 507d0abac9fe
up: 2cc758d1

Adds every mesh to the scene and keeps the ids. This happens once. The lists of pairs are outlines as (distance from the middle, height), read from the bottom up.

There are three crowns and three stones but only two flames, and [[src/draw.rs#plots]] picks among them. Which crown or stone it is comes from a number worked out from where the plot is, so it's always the same one. The two flames take turns as time goes by.

## turned
at: 171-213
sym: /// A shape as if from a lathe
kind: runtime
hash: e29238b05a4d

1. Draw a smooth curve *through* the given points, three pieces to each stretch. It is a Catmull-Rom spline: at each point it runs parallel to the line between that point's two neighbours.
2. Turn it round the upright axis.
3. Take the normal from the direction of the curve.

`rough` makes the radius swell and shrink by adding two sines of the angle and the height, so crowns aren't perfectly round. The normals leave this out, which is good enough at 0.12 or less.

## flame
at: 215-247
sym: /// Three tongues
kind: runtime
hash: cd94b42945f6
up: 2cc758d1

Three lathe shapes side by side, bent more the higher they are. The two flames differ only in `seed`, the phase of the bend, and [[src/draw.rs#plots]] goes back and forth between them.

## stone
at: 263-292
sym: /// A boulder with flat faces
kind: rationale
hash: 07381dcdbf99
up: e754f3ea

Built with `face`, so every facet has a normal of its own and doesn't blend into the next. The shader cuts a line where the normal turns sharply ([[src/print.wgsl#lines]]), and that is what makes a boulder look hewn. `luck` is a hash of the seed, so three seeds give the same three stones each time.

## frame-post
at: 294-316
sym: /// A piece of the picture's edge
kind: invariant
hash: 1424529f31c1
up: 2bff8cac

A hexagonal pillar 1.7 high. Its radius of 1.155 is 2/√3, exactly what makes pillars 2 apart touch along their sides. Together with a shared object number ([[src/draw.rs#object-numbers]]) that turns a row of plots into one border.

The teeth aren't in the mesh. The shader cuts them, and has the 1.7 written in it too ([[src/print.wgsl#materials]]).

## fill
at: 373-402
sym: /// Fills an outline without holes
kind: runtime usage
hash: ded8e39680d0

*Ear clipping*: find a corner that sticks outwards with no other point inside its triangle, cut it off as a triangle, and go on with what's left. An outline may go round either way, as it's reversed if its area is negative.

If no corner qualifies, as with an outline that crosses itself, it cuts off the first anyway. So a bad outline gives a wrong shape, but never a hang.

## icon
at: 404-574
sym: /// The picture of something
kind: usage
concepts: kept-twice
hash: b477b178ee21

Pictures for the blocks, in a square of side 1 about the origin. Each is a list of flat pieces, back to front, with what it's made of. The usual recipe is a black shape and then slivers of `PAPER` over it, which look like cuts though nothing is cut.

`Nothing` is an empty list: blank paper. A new kind needs an entry here ([[activity:make-thing]]).

## letters
at: 576-656
sym: /// Letters as the lines
kind: runtime usage
hash: 6c90c98a08f5
up: ec545d78

A whole alphabet in 49 lines. `"002640 1232"` is A: from (0,0) up to (2,6), down to (4,0), then, after a space, a bar from (1,2) to (3,2).

`carve` makes each stroke a quadrilateral, thicker when upright and a little narrower at one end, and works out how far on the next letter starts. To add a character, write its strokes down and raise the 49. What is missing here shows as a gap ([[src/draw.rs#write]]).

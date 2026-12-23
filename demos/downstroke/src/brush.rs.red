Notes on brush.rs: strokes of ink as triangles.

## file
at: file
kind: overview
concepts: layers-of-ink wash finish-shader
hash: b94a1bf405ea

Everything you see on the paper is made here: culms, birds, letters, the seal. A stroke becomes a strip of triangles, and **each vertex says how much ink there is, in its alpha**. The finish then turns ink into wet edges and paper grain ([[src/finish.wgsl#file]]).

- [[#ink-struct]]: a sheet that strokes are added to.
- [[#stroke]]: the big brush, with bristles.
- [[#lines]]: fine lines and pointed blades, for writing, leaves and needles.
- [[#areas]]: ink that hangs from a line, and round patches.
- [[#smooth]] and [[#noise]]: the maths under them.

There are no textures. [[src/draw.rs]] decides what to paint with these.

## colours
at: 7-16
sym: /// A point of a stroke
kind: purpose
concepts: layers-of-ink
hash: 8bf5f893ca1b

A `Dab` is where, *half* the width there, and how much ink.

`PAPER` is a colour like the others, and the trick behind much of the drawing: paint a shape in paper first and it hides what's behind, then paint it in ink. The scene has no other way to hide anything, since washes don't cover each other by depth ([[winter:concept:wash]]).

## ink-struct
at: 18-44
sym: #[derive(Default)]
kind: usage pitfall
concepts: wash
hash: e387e239d44d
up: 34ff24ec

`strength` thins all ink from now on. The faint picture of what a stroke would become is drawn at 0.30 by setting this once ([[src/game.rs#draw-hand]]).

`place` moves and scales what follows. Birds, the traveller and the seal are drawn round (0, 0) and put in place with it. It isn't a stack: whoever sets it has to put the old one back.

**Pitfall:** `Ink::default()` has a strength of 0 and a scale of 0, so everything is invisible. Use `Ink::new()`.

## sheet
at: 46-57
sym: /// Joins rows
kind: invariant
hash: de957d1de748

Joins the vertices that were *just* added into triangles, row by row, for [[#stroke]] and the others. Each caller must have added exactly `rows * across` of them, in order, with nothing in between.

## stroke
at: 59-96
sym: /// A stroke along a smooth line
kind: runtime subgoals
hash: 46afbb391cbe

1. Bend the line smoothly through the given points.
2. At each step along it lay a row of vertices across, 3 to 13 and one more at each edge.
3. Give each its ink: more towards the sides (`pool`), less where a bristle has run dry.

The outermost ones have no ink at all, so an edge fades over 14% of the half width and needs no smoothing.

`bristle` is noise that is stretched along the stroke, so it makes streaks. `parted` grows along the way: with `dry` at 0 the stroke stays full, and near 1 it breaks into hairs towards its end.

## lines
at: 98-136
sym: /// A small stroke without bristles
kind: usage
hash: f23712f61e8b

`fine` is for writing: four vertices across, and round ends. `blade` is a single swelling curve with 20 vertices, cheap enough for hundreds of leaves and needles. Its `bend` is a part of its length, and positive bends to the left of its direction.

## areas
at: 138-201
sym: /// Ink that hangs from a line
kind: usage
hash: 0593613aa5fe

`hang` is for mountains and ground: a strip below a line, with rows at given depths. `ends` lets it fade in and out at the sides. The line must run from small to large x.

`patch` is for round things. `rings` gives ink at several distances from the middle, `rough` makes the edge uneven. `blot` pools at its edge, and `cloud` fades.

In `hang`, paper isn't given the unevenness that ink gets. A mask with holes would let through what it's meant to hide.

## smooth
at: 208-231
sym: /// More points along a line
kind: runtime
hash: 816439510618

A Catmull-Rom curve: it goes *through* each given point, unlike a Bézier curve, and its direction there is taken from the neighbours. Width and ink go straight from point to point. At the ends the missing neighbour is the end itself.

## noise
at: 233-246
sym: pub fn smoothstep
kind: usage pitfall
hash: 645d2c6ff40d
up: 092e1a93

`noise` gives the same number for the same place, always, so unevenness doesn't flicker from frame to frame though many meshes are made anew each time. Things pass a `seed` made from their own place ([[src/draw.rs#shown]]), so two mountains differ.

It's for looks only. Chance that changes the *world* must come from `random()` in the rules ([[winter:concept:random]]).

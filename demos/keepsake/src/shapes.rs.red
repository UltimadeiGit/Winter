Notes on shapes.rs: the inks, the meshes, and the brush.

## file
at: file
kind: overview
concepts: four-inks drawn-again
hash: 11fba016cb24

The box of building blocks for [[src/draw.rs]]:
- **inks**, and how they change in a print ([[#inks]], [[#printed]]);
- **twelve meshes**, made once when the game starts ([[#shapes-struct]]). Everything you see is these, stretched and turned. There are no models or textures to load;
- **matrices** to stretch them with ([[#placing]]);
- the **brush**, which collects what's to be drawn and leaves out what's too small ([[#brush]]);
- **letters** made of blocks ([[#letters]]).

## inks
at: 8-17
sym: How much there is of pink
kind: usage
concepts: four-inks
hash: 38b07a3cd79f

A colour is a recipe of [pink, teal, yellow, blue], from 0 to 3 each. `GREEN` is `[0, 2, 3, 0]`: teal over yellow. There's no white, only `PAPER`, which is no ink at all. That's why snow "hides what it passes": it prints nothing where it is.

A value above 3 would spill into the next ink when it's packed ([[#add]]). Nothing checks for that.

## printed
at: 19-27
sym: pub fn printed
kind: purpose invariant
concepts: four-inks print-parts-ways
ask: activity:predict-print-colours
hash: 08c050e6be8a
up: 42832437

What a print looks like: the same recipes with the drums loaded in another order. Run 1 swaps pink and teal, so hats turn pink and coats teal, and green trees turn orange. Blue is never swapped, as outlines and shadows are printed in it.

After four runs it starts again, which is one less than the most worlds there can be ([[src/world.rs#can-print]]).

The sky does the same for itself in [[src/game.rs#sky]]. Keep the two alike.

## shapes-struct
at: 29-96
sym: pub struct Shapes
kind: purpose
hash: 4af79199f24e
up: 6e86b07e

`pea` is a ball with fewer faces, used in place of `ball` when it's small on the screen ([[#add]]). `disc` is a `rod` with more sides, for what's as wide as the world.

`base` is given in the units of the world *in* the globe: it's 14.6 from the middle to the rim, just more than `LAND` (14), and its foot is at -2.6. That's the `STAND` of [[src/draw.rs#into-globe]], which puts the foot on whatever the globe stands on.

## block
at: 98-148
sym: A unit cube on the origin
kind: rationale
hash: 44ef7c29ab77
up: 34e7aa88

A cube with its edges cut off, 26 faces in all: 6 sides, 12 edges, 8 corners. The slanted edges catch the light differently, so they show as a rim. It stands *on* the origin instead of around it, like `rod`, so "put it on the ground" needs no sum in [[src/draw.rs#fixed]].

`add` turns a face round if it looks inwards. That's simpler than getting the order of the corners right for 26 of them, and needed because meshes are seen from outside only.

When it's stretched, the cut edges are stretched as well. A long flat board gets long flat edges.

## lathe
at: 150-174
sym: Turns an outline
kind: usage
concepts: mesh-as-graph
hash: 3416a2c125d1

Give it an outline of (radius, height) from the **bottom up**. Downwards, all faces would look inwards and not be seen. Each piece of the outline has its own normals, so there's a crisp edge at every point you give.

A piece from a point to itself is skipped. `cone` begins with such a pair, which has no effect.

These are plain meshes, built once by hand. Keepsake doesn't use the engine's meshes in graphs ([[winter:concept:mesh-as-graph]]): nothing here changes shape.

## placing
at: 262-275
sym: pub fn put
kind: usage
hash: de30cd7918ef
up: b71247b9

`put` places and stretches, `even` does so by the same amount in all directions, and `between` takes an upright rod from one point to another. Limbs, levers and pencils are all `between`. Arms get no bones or joints: a sleeve is a rod from shoulder to mitten, however long ([[src/draw.rs#person]]).

## brush
at: 277-301
sym: Collects what is to be drawn
kind: purpose usage
concepts: drawn-again
hash: b04c0ecbc0c2
up: 2eca165e

A list of instances with a memory of which *object* it's drawing. It's made anew for each frame, from last frame's emptied list, so that no memory has to be asked for again.

Objects are numbered from 10. Number 9 (`PLAIN`) is for all that has no outline, and [[src/riso.wgsl#outline]] has the same 9.

## next
at: 303-306
sym: What is drawn next is another thing
kind: usage pitfall
hash: 281253bb43cf

**Where you call this decides where lines are drawn.** Shapes drawn without a `next()` between them are one object and melt together: the two balls of a sheep's wool, a shoulder and its sleeve. With a `next()` between them there's a line where they meet, as at a hat's brim.

Forget it after drawing something, and the thing drawn after that gets no line where the two overlap.

## is-seen
at: 308-310
sym: pub fn is_seen
kind: runtime
concepts: drawn-again
hash: abd16ddd5ba0
up: 16937f3d

Is something of this `size` at least `least` pixels large, seen from `eye`? Asked for every shape with 0.9 pixels, for a whole world with 2 ([[src/draw.rs#world]]), and with 16 to choose the simpler ball.

This is what makes worlds in worlds affordable. A world three globes down is 729 times smaller, so nearly all of it is left out here. `sharp` takes the picture to be 900 high ([[src/game.rs#view]]). In a larger window, things vanish while they're still a little more than a pixel.

## add
at: 321-343
sym: fn add(&mut self
kind: invariant
concepts: four-inks
hash: cf7c9de6df9a
up: 4a8ca01d

Every instance goes through here. `surface` is the recipe in eight bits, read again by [[src/riso.wgsl#recipe]]. The engine gives a `surface` no meaning of its own and leaves that to the game ([[winter:crates/winter-render/src/scene.rs#instance]]). That's why the colour can be smuggled through in it.

The largest of the matrix's three axes counts as the size, so a long thin rod is kept as long as its *length* can be seen.

## letters
at: 346-374
sym: Letters made of blocks
kind: usage pitfall
hash: 2d689a23a7de

Seven rows of five bits. `'K'` begins with 17, which is `10001`. Only the letters of KEEPSAKE and EXIT are here. **Any other is a gap**, not an error, so a new word needs its letters first.

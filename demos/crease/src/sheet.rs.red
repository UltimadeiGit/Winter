Notes on crease's sheet: the paper as a mesh, what is printed on it, and how it bends.

## file
at: file
kind: overview subgoals
concepts: moving-paper three-positions
hash: 67333d1480b9

Paper you can see. The rules know triangles that lie somewhere; this file makes them into a surface that swings and bends. In reading order:
1. **The page as points** ([[#paper]]): each knows where on the paper it belongs, and nothing about where that is now.
2. **Ink** ([[#ink]], [[#print]], [[#printed]]): pictures and footprints, cut to the same triangles.
3. **A swing** ([[#swing]], [[#swing-place]]): where a point is, part of the way through a fold.
4. **Together** ([[#place]]): from a point of the paper to a point in space.
5. **To the GPU** ([[#mesh]]): as paths, so that this needn't be done every frame.

A [[#sheet-struct|Sheet]] is made once for each page and only changes when something is printed on it. What changes as you fold is the function given to [[#mesh]].

## constants
at: 12-19
sym: /// The distance between layers
kind: invariant
concepts: layers
hash: d9442d629bba

`LAYER` is 0.04 of a square. The highest pile one can fold is on page 4: eight sheets, with levels up to 11 apart, as levels have gaps. That is less than half a square high (found by trying all situations).

`INK` is how far ink floats above its paper. With the highest `over` of 5 that makes 0.021. It must stay under `LAYER`, or ink would show through the sheet lying on top of it.

`PARTS`: each side of a triangle is divided in 4, so a triangle becomes 16 small ones. More would bend more smoothly and cost more everywhere.

## point
at: 21-30
sym: /// A point of the paper
kind: purpose
concepts: three-positions
hash: 2c4d00f1ccaa

`scrap` says which piece it moves with, `at` where on the page it is. A point on the edge between two scraps is there twice, once for each. That is how paper can come apart at a crease without being cut then.

`color` isn't always a colour: see [[#paper]].

## sheet-struct
at: 32-36
sym: pub struct Sheet
kind: purpose
hash: 9304bf8ad75a
up: d0e50a90

Points and triangles of one mesh. The page has three: front, back and ink ([[src/game.rs#print]]). Front and back are separate meshes because they are different surfaces for the shader ([[concept:surface-numbers]]).

## ink
at: 38-47
sym: /// Something printed on one side
kind: usage invariant
hash: 9099b1529fc3
up: ae656e73

A shape to print. It must be **convex** and **counter-clockwise seen through the front**, even if it's on the back. [[#clip]] gives nonsense for others, with no error.

`over` orders shapes that lie on each other: each step is half of `INK` higher. On a page at rest or folding, that works. In the big crane it's lost ([[src/crane.rs#ink-height]]).

## corners
at: 49-59
sym: /// The corners of a square
kind: runtime
hash: 6c7e134bff7c
up: 09785204

The three corners of a scrap: the middle of its square, then two corners of the square. `FIRST` picks them so that quarter 0 is up, 1 right, 2 down, 3 left, as in [[src/world.rs#constants]], and always counter-clockwise. The first corner is repeated at the end of the list, so that `first + 1` never runs out.

## paper
at: 79-131
sym: /// One side of the paper
kind: runtime invariant
concepts: surface-numbers
hash: 55ac22575bde
up: 672f96c1

One side of a page as triangles. **The vertex colour is data for the shader, and not a colour**:
- red: how much water is around the point ([[#wetness]]). A half is the shore;
- green: 255 at the rim of the paper or of a hole, 150 on a crease, else 0.

[[src/surface.wgsl#surface]] reads both. It turns green into worn, light edges from 0.55 up, and 150 of 255 is 0.59, so a crease is only just touched.

For the back, the triangles go round the other way, so that they face down.

## print
at: 133-155
sym: /// Prints on the paper
kind: runtime rationale
hash: aea9b857c7f1

Cuts a shape along every small triangle of the paper that it touches. Then each piece belongs to one scrap, and moves and bends exactly with the paper below it. A footprint across a crease simply becomes two pieces.

It costs triangles, but only once. It is also why nothing here needs textures: footprints are geometry.

## add
at: 157-174
sym: fn add(&mut self
kind: runtime
hash: 5f8da1c08a98

Puts one piece in, as a fan of triangles from its first point. That is right for convex pieces only, which [[#clip]] gives as long as it is given convex ones.

## mesh
at: 176-220
sym: /// The mesh as it moves
kind: runtime rationale
concepts: moving-paper path-in-time
hash: a6f59506813d
up: cc91ef0e

For each point: where is it now, where at the end of the path, and how fast at both? The speeds are found by asking for the place 0.004 s after the start and before the end. The GPU draws a smooth curve through that by itself ([[winter:concept:path-in-time]]).

Why speeds, and not just two places? Because the next path begins where this one ends. With the same speed on both sides, the joint can't be seen.

If `to` is not after `from`, the path has no length and the point stays put.

`across` and `along` carry the point's place on the **big** sheet (`corner + at`). They stay the same as the paper moves, and the shader prints its patterns by them, so the pattern sticks to the paper.

[[src/crane.rs#crane-mesh]] is the same thing for the crane, written a second time.

## wetness
at: 223-237
sym: /// How much of what is around
kind: runtime
hash: af44889df3ab
up: 2a6ea5b4

24 looks at the map, in two rings of 12 round the point. The result goes smoothly from 0 to 1 over about 0.7 of a square, so the shader can draw a round, clean shore where it passes a half, whatever the size on the screen. A square map gets round lakes for free.

It is only for looks. You can stand right up to the edge of the *square* ([[src/world.rs#route]]), and at the corners that isn't where the drawn shore is.

## clip
at: 239-261
sym: /// The part of a convex outline
kind: runtime
hash: 82e918d4d028
up: 5bf8b958

Cuts one shape by each side of another in turn and keeps what is inside (the Sutherland–Hodgman method). A point exactly on a side counts as inside.

[[src/crane.rs#cut]] does something similar, but keeps both halves.

## swing
at: 263-284
sym: /// Part of the page on its way
kind: invariant
concepts: fold-in-time turned-over
hash: 849c31de00c5
up: b9f0add9

One movement of paper round a crease. The angle is 0 when it lies as it did before folding, and half a turn when folded over. That is so for folding *and* unfolding: unfolding goes from half a turn to 0.

- `moves` says for each scrap if it's on the flap;
- `way` is 1 or -1: up, or down for a page seen from behind;
- `ride`: the flap is the stiff part, and the rest bends;
- `reach` is only there to spread the bend over the whole flap.

**The scraps' places must be those of the unfolded paper for the whole swing** ([[src/game.rs#unfold]], [[activity:explain-lies]]).

## swing-angle
at: 287-294
sym: pub fn angle(&self
kind: runtime
hash: c56eff9a4857

A curve that starts and ends with no speed *and* no acceleration (6s⁵ - 15s⁴ + 10s³). After the end it stays at `to`, so being asked late does no harm.

## swing-place
at: 296-331
sym: /// Where a point of the flat page
kind: runtime subgoals
concepts: fold-in-time
hash: bef145281879

In a slice at right angles to the crease, everything is 2D: "out from the crease" and "up".
1. How far out the point is, and how far above the hinge.
2. How much the paper bends now: most in the middle of the swing, none at its ends.
3. Go that far along an arc (or straight, if there's hardly any bend).
4. From there, go "above" along the paper's own up. That is what turns the pile over: what was above the hinge is below it after half a turn.
5. Back to 3D.

The free end lags up to 0.75 radians behind (`LAG`), as paper does when you pull it through air. Lengths along the paper are kept, as the arc is as long as the flat piece was.

At the end the whole is a plain mirror image, which a test checks ([[#tests]]). It has to be, because then the graph takes over.

Without riding, scraps that don't move get no bend at all, and only step 4 does anything, putting them back where they were.

## swing-turn
at: 333-342
sym: /// The turn that takes the flap
kind: usage
concepts: turned-over
hash: e88c50ce25b4
up: e8f868fb

The same turn as a stiff matrix, without bending, for things that must turn as one: the whole page, when you ride ([[src/game.rs#frame-turn]]). The flap you ride on doesn't bend, so the two fit exactly.

## place
at: 345-365
sym: /// Where a point of the paper is
kind: runtime
concepts: three-positions layers
hash: a337e7298f41
up: 9c6729ae

From a point of the paper to a point in space, and which way is out there. The one function through which everything on the page goes: paper, ink, you and the trees ([[src/game.rs#anchor]]).

**Note the sign.** On the desk y goes away from you, and in the world's space that is -z. So `(x, y)` becomes `(x, height, -y)`. Every place that goes between the two does this.

A scrap that is a hole gives the origin instead of failing.

## printed
at: 379-512
sym: /// All that is printed
kind: runtime subgoals
concepts: halves-and-wholes crane-from-a-square
hash: 7f2de1620922
up: 409a6dad

All ink of a new page:
1. on the back, the crane's creases, faintly. They are the ones that the end will fold;
2. the page's own creases, dashed, on both sides. They are made far too long, and what is off the page is cut away by [[#print]];
3. the seal, and a paler one on the other side, "shining through". On page 2 that is the clue to where the crane is;
4. the half pictures. `u` goes towards the rim and `v` across, so each picture is drawn once for all four directions.

The two halves of a key differ (`first`). Those of a bridge and a moth are the same, since each looks right joined to its own mirror image.

The colour of (1) is how [[src/game.rs#reprint]] knows it again.

## footprint
at: 514-524
sym: /// A foot in the paper
kind: runtime
hash: 1050aaaabfa9
up: 4cbcf0f7

Always 0.055 by 0.09, to the left or right of your path. `facing` is in the paper's own directions, and the scrap may be mirrored, so [[src/game.rs#walk]] turns it before calling this.

## tests
at: 526-575
sym: #[cfg(test)]
kind: usage
concepts: fold-in-time
hash: 859199954910

- A swing begins flat and ends as an exact mirror image, for both sides and both ways, and [[#swing-turn]] agrees at the end.
- Halfway, the flap is above the desk and not below it, riding or not.

Notes on crease's crane: the whole sheet folded into a crane.

## file
at: file
kind: overview subgoals
concepts: crane-from-a-square
hash: 702a929f64f8

The end of the game: the four pages you walked on, as one sheet, folded into a crane. **None of this uses the graph.** The crane's creases are fixed, so it is plain geometry:
1. **The plan**: six points and five triangles, for one part of the square ([[#paper-points]]).
2. **A pose**: where those six points are for a given stage ([[#pose-new]]).
3. **Every other point** is a mix of its triangle's three corners, plus some art ([[#pose-place]]).
4. **Cutting** the pages along the creases ([[#cut-add]], [[#cut]]).
5. **Paths** for the GPU ([[#crane-mesh]]).

The first two folds are true to paper: no triangle changes its size, which a test checks ([[#tests]]). The neck, head and wings after them are shaped by eye.

**A word to be careful with:** the comments say "one eighth of the paper", but the five triangles fill a *quarter*: the corner where a and b are both positive. The four pairs of `signs` make up the whole. (Checked: the quarter has the area ½ and the whole square, in these units, 2.)

## units
at: 14-19
sym: /// Half the diagonal
kind: usage
hash: b182878f44c2

Lengths are in half diagonals, so that the sheet's corners are at 1. `R` is where creases meet: the middle of the circle that fits inside a quarter, 0.293 from both of its straight sides. `T` is the slope of the lines from the corners to it, which [[#region]] and [[#cut]] use.

## paper-points
at: 21-38
sym: /// The centre, the neck's tip
kind: invariant
concepts: crane-from-a-square
hash: 0f696f2c87f6

The six points that matter, flat, and the triangles between them:

| | is | flat at (a, b) |
|---|---|---|
| `O` | the middle of the sheet, later the crane's back | 0, 0 |
| `A` | neck's (or tail's) tip | 1, 0 |
| `B` | a wing's tip | 0, 1 |
| `M` | middle of the sheet's edge | ½, ½ |
| `Q` | where creases meet | 0.293, 0.293 |
| `H` | the wing's hinge | 0, 0.293 |

**The order of `REGIONS` is used as meaning.** 0 and 1 are the neck, 2 and 3 the wing, 4 the body, and [[#pose-place]] and [[#region]] know that by number.

## neck-head
at: 40-43
sym: /// Where the neck is bent
kind: usage
hash: 9aefadad78ed

Two more creases: where, and at what angle. They are straight lines only on the *folded* neck, so [[#cut]] has to fold first to find where to cut.

## stage-struct
at: 45-57
sym: /// How far each fold has come
kind: usage
hash: 2a9ca6b3ae9d
up: 8febac5c

What there is to say about how far the folding has come. [[src/game.rs#stage]] makes one from the time. All zero is a flat sheet.

## plan-coordinates
at: 100-108
sym: /// From the four pages
kind: usage
concepts: three-positions
hash: f8e1bb23dfaa

The crane lies *diagonally* on the sheet: a goes from page 1's outer corner, the tail, to page 3's, the neck. b goes from page 2's to page 4's, the wings' tips. `from_plan` is the way back.

## plan
at: 110-125
sym: /// The creases, as lines
kind: purpose
hash: df945f77c970
up: 19976a47

The lines printed on the backs of the pages ([[src/sheet.rs#printed]]). They come from the same table that folds the sheet, so what was promised on page 1 is what gets folded.

## region
at: 136-145
sym: fn region
kind: invariant
hash: d6f6e7ae1084

Which of the five triangles a point is in. The lines are the same as in [[#cut]]. If one is changed and not the other, a piece will straddle two triangles and tear.

[[#cut-add]] asks about the *middle* of a piece, which is never on a line. [[#cut]] asks about corners too, to find where the neck and head bend, and corners do lie on lines. There it doesn't matter which side wins. The neck's two triangles agree about the line they share. On the diagonal, where the neck ends, `cut` gives -1 for the other side, and the neck's own answer is negative there as well (worked out for `O`, `Q` and `M`).

## pose-new
at: 148-183
sym: pub fn new(stage
kind: runtime subgoals
concepts: crane-from-a-square
hash: 1894784f469d

1. **Collapse**: the wings' quarters tilt down until they stand upright. The neck is folded in half at the same time, by an angle that follows from the wings'.
2. **Petal**: the sheet's edge (`M`) turns about the line from the neck's tip to `Q`. The wing's tip swings up about its hinge. How far? As far as the paper between it and `M` allows: that side is always √½ long. No formula for the angle, so 24 halvings find it.

So the tip is never *placed*, it is where the paper lets it be. That is what "exact" means in this file.

At the very end of the petal, the angle is set to exactly half a turn.

## pose-place
at: 185-246
sym: fn place(&self, point
kind: runtime subgoals
concepts: crane-from-a-square
hash: b7f00575e5b4

Where a point of the paper is:
1. The mix of its triangle's corners. As the corners move, it moves with them.
2. **The neck** (regions 0 and 1): made narrower, then mirrored in the neck's crease, and in the head's, but only on the side where `signs.x` is positive. The other end is the tail, and has no head.
3. **The wings** (2 and 3): turned down and bent along an arc.
4. A little room between layers (`puff`), and more for a body.
5. From the quarter to its real place, by `signs`, and then to the desk's directions and size.

From step 2 on, paper is stretched. With all the folds going on it isn't seen.

## ink-height
at: 248-258
sym: fn at(&self, point
kind: runtime pitfall
concepts: crane-from-a-square
hash: ffc67095a16a
up: 36d16585

Ink floats 0.02 above the paper. To find which way is up on a bent sheet, the point's two neighbours are placed too, and the up is at right angles to both.

**A fault you can see:** all ink gets the *same* 0.02. On a page, shapes printed on each other are at different heights by their `over` ([[src/sheet.rs#ink]]). Here that is lost, and they lie in one plane. The one drawn first wins, apart from specks. So in the last folds moths are purple blobs with specks of orange, seals are nearly all red, and the bridge has lost its planks. See the first picture of [[demo:last-folds]], and compare it with [[demo:first-page]].

Tried in a copy: keep the point's `lift` in [[#cut-add]], and use `0.014 + lift` here. The pictures on the flat sheet were then right.

## lowest
at: 260-272
sym: /// Where the middle of the paper
kind: runtime
hash: 3a28efc13a01
up: 99bf2e88

How far the lowest point is below the middle of the sheet, so that the crane can be set down on the desk. The comment above it is about something else: it says where the middle ends up.

Once the neck is bent up, its tip isn't the lowest any more, and a formula fitted by eye takes over (inferred from `-1.0 + 0.56 * bend`). [[src/game.rs#view]] uses the answer.

## cut-add
at: 276-340
sym: /// Adds a sheet
kind: runtime subgoals invariant
hash: 0b7227dd594f
up: 021b7a4b

Takes in one side of one page:
1. Each triangle goes to the plan's coordinates and is cut along every crease ([[#cut]]).
2. Each piece gets its region, its signs, and its corners' weights.
3. Colours and places on the paper are mixed for the new points.
4. For ink, how the weights change nearby, for [[#ink-height]].

Points are shared between uncut triangles in the same region, to save work later.

**It judges the whole sheet by its first point**: is this ink (is it lifted?), and is it the front? So a sheet must be all one or all the other. [[src/game.rs#join]] takes care of that by adding each side's ink by itself.

## crane-mesh
at: 342-378
sym: /// The mesh as it goes
kind: runtime rationale
concepts: moving-paper path-in-time
hash: bb370498851b
up: c14d035b

Like [[src/sheet.rs#mesh]], but with four *poses* worked out first and used for all points. Ink needs three places for each pose, so twelve in all for each of its points. That is why it's done on another thread ([[src/game.rs#ahead]]).

A normal of zero means "use the flat triangle's own" ([[winter:crates/winter-render/src/mesh.rs#vertex]]), which gives the sharp facets of folded paper.

## cut
at: 381-436
sym: /// Cuts a triangle along
kind: runtime subgoals
concepts: crane-from-a-square
hash: 72ca60d7454d

Cuts by one line after another and keeps both sides each time:
1. the two axes, the diagonals, and the three kinds of line that meet in `Q`. With `abs()` each does for all four quarters;
2. the neck's and the head's crease. These are straight only when the paper has been folded up to them, so it's asked "which side is this point on, *once folded*?"

After this, no triangle has a crease running through it, and moving its corners is enough.

A point within 0.00001 of a line counts as on it, so no slivers are made.

## small
at: 438-487
sym: /// A small finished crane
kind: runtime
hash: eb9dbf6514b0
up: 980435b0

The red cranes: the same folding, on a blank sheet of four squares. Two meshes, wings down and up, are swapped to make them flap ([[src/game.rs#draw-page]]). Only the big crane bends smoothly.

`motion` is cleared, as they don't change by themselves.

## tests
at: 489-529
sym: #[cfg(test)]
kind: usage
hash: 76d50591fa29

- Through the first two folds, looked at 21 times, no side of any of the five triangles changes its length by more than 0.002.
- At stage zero, each point of a page is exactly where its page lies.

Neither looks at the neck and wings, nor at the ink's height ([[#ink-height]]).

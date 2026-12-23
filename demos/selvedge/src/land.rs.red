Notes on land.rs: the world before anyone pulls at it.

## file
at: file
kind: overview
concepts: stitch-everything there-and-back
hash: 31b7789e98ae
up: c0d24e80

Everything there is at the start, as **sheets**: rows of places, each with a dye. Nothing here knows of the graph. [[src/world.rs#add]] turns each sheet into nodes and edges.

1. Colours, and the measures of the way: [[#dyes]], [[#landmarks]].
2. The patterns knitted into things: [[#motifs]], and noise that is always the same: [[#hash]].
3. How to cover a shape with stitches: [[#place]], then [[#drape]] and [[#island]] for flat things, [[#round]] for trees, knolls and hills, [[#sea-and-sky]].
4. The list of all of it, which is the level: [[#sheets]], and [[#flowers]].
5. The picture that it all becomes: [[#blanket]].

There is no level file. To move an island you change numbers in [[#sheets]], and what depends on them is listed there.

## dyes
at: 9-38
sym: // Dyes, by their place
kind: invariant
hash: a5c1c03a89f2

Seventeen dyes, by number. A stitch keeps its dye for good, so the last blanket has to make do with exactly these amounts ([[#blanket]]). 17 is written out in several places in [[src/game.rs]] (`[usize; 17]`), and the compiler catches the arrays but not the loops `0..17`.

`dye` turns sRGB hex into linear light, by a power of 2.2 rather than the exact curve. It's worked out again for every stitch drawn.

## landmarks
at: 40-60
sym: /// The height of the sea
kind: usage invariant
hash: 90e8e82d9462
up: 6abbe629

x runs east and is how far along you are. The land is at height 0 as far as x = 36, and at `HIGH`, 3.2 m, from there on.

`SWATCHES` is in the order you learn them **and** in the order of [[src/world.rs#pattern]], after plain. [[src/game.rs#find]] only ever looks for the next one, by index. So a new pattern's swatch goes at the end of the list and has to lie further east than the others, or nobody can learn those after it in the right order.

The three buttons stand off the path at z = -8.3, each on a small island with a gap of 2.9 m before it, just within reach of plain.

## motifs
at: 69-105
sym: // Fair Isle patterns
kind: usage
hash: 31862cd0a757

Little pictures, `#` for the pattern and `.` for the ground, repeating both ways. [[#island]] puts them round its sides, [[#round]]'s things carry them, and five of them come back in the last blanket ([[#band]]). `rem_euclid` and not `%` in `on`, as both numbers may be negative.

The first line is the top in `STARS` and the others, and it's `down` that counts rows. A caller that counts upwards turns it round itself, as [[#band]] does.

## hash
at: 107-125
sym: /// A scatter that is always
kind: rationale
concepts: random
hash: 2144cac70dd6

Chance without a generator: the same two numbers always give the same result. So the land is the same in every game, which the play-through depends on ([[play.script]]), and a thing can be scattered anywhere without passing a generator about. [[src/look.rs]] uses it for hairs and pompoms. The engine's own `random()` ([[winter:concept:random]]) isn't used by this game at all.

## place
at: 127-140
sym: /// The place on a surface
kind: purpose
hash: 7fdd555d48df

Turns a formula for a surface, (row, column) to a point, into a stitch that lies on it. It looks a fifth of a stitch to each side to find which way "along the row" and "to the next row" go, and "out" is at right angles to both. So a new shape needs only a formula, and no thought about normals.

`right` and `up` aren't forced to be at right angles, so on a twisted surface stitches lean, as real ones do.

**Which way is out** depends on the order of the two: rows and columns running the other way would show the back of the cloth. [[#round]] counts its columns backwards for that reason.

## drape
at: 142-183
sym: /// A line that comes up
kind: purpose
hash: b0fedf945519

A line up one side of a box, over the top, and down the other, with corners of radius 0.55. `at(s)` gives the point `s` metres along it. Because `s` is a true length, stitches are evenly spaced round the corners too.

## island
at: 185-259
sym: /// An island, as a blanket
kind: subgoals
concepts: stitch-everything
hash: cc24b3b0297d
up: d3a871ac

A blanket over a box:
1. one [[#drape]] west to east for the rows, one north to south for the columns. The back isn't covered, as nobody sees it (`hang: (0.0, deep)`);
2. gentle hills from noise, faded out within 1.6 m of the edges, so that edges are level where bridges join on;
3. a slight wave along the front;
4. a colour for each stitch: bands round the sides from the motif, and on top a stripe every 26 rows with specks and patches between.

The ends are narrower than the top ("or it would be there twice"), so rows differ in length. That is where some stitches come to carry up to four others ([[rules/selvedge.grg#pull]]).

Below 4 m wide it leaves out hills and waves: that's for the buttons' islands.

## round
at: 261-294
sym: /// Something knitted in the round
kind: usage pitfall
hash: 7238b0eef1aa
up: c0d24e80

A shape turned about its axis, from an outline: how wide and how high at each part `t` of the way up. Each row has as many stitches as fit round it, so rows get shorter towards the top, as when you knit a hat.

`loose` is decided here, by the kind: trees and knolls can be pulled, and hills can't.

The thread goes back and forth and not in a spiral, since [[src/world.rs#add]] treats every sheet alike.

## tree-and-knoll
at: 296-334
sym: /// How high the hat of a tree
kind: purpose
concepts: yarn-conserved winding
ask: activity:predict-first-colour
hash: 3602ed006438
up: 7761ec70

The yarn in play: a tree is 167 stitches and a knoll 236. With four trees and two knolls that makes **1,140**, all there is to spend before the end. `TRUNK` and `HAT` are public for the needle that holds a tree up ([[src/game.rs#draw-things]]).

A hat is pulled from its point to its brim. So the brim's colour comes to lie outermost in your ball, and is the first you knit with: [[activity:predict-first-colour]].

## hill
at: 336-357
sym: /// The far hills
kind: rationale
hash: da531fefdad7

Hills are of thicker wool, 0.62 m a stitch, about the size they'd need to have to look right that far back (inferred). They are made by [[#round]] like a knoll. Stitches facing away are left out altogether. So a hill's rows are arcs, not rings, and its thread jumps from one end of an arc to the next.

## sea-and-sky
at: 359-434
sym: /// The stitches of the sea and sky
kind: runtime
hash: ab901ea00d63
up: 31602313

Both are cut in 9 parts from west to east. The parts matter at the end: things are pulled up in order of their middles, so the sea and the sky go bit by bit from the west, along with the land ([[src/game.rs#begin-the-end]]).

The sky holds the time of day: from morning in the west, through `TIMES`, to a night with stars in the east. The light follows from where you stand ([[src/game.rs#view]]). `round() as i32` on both ends of each part makes neighbours meet without a gap or an overlap.

## sheets
at: 436-492
sym: pub fn sheets
kind: usage invariant
concepts: reach
hash: 04fcb56c272b
up: 10f4cb8e

The level. Six islands from x = 0 to 98, with these gaps:

| x | Gap | Meant for |
|---|---|---|
| 13 to 15.9 | 2.9 m | plain |
| 22.6 to 25.6 | 3.0 m | plain |
| 36 | up 3.2 m | rib |
| 46.6 to 53.8 | 7.2 m | lace and flowers |
| 70 to 82 | 12 m | cable |

Plain reaches 3.4 m and sags while it does. So 3 m is about as wide as a first gap can be.

**What depends on these numbers elsewhere:** the hints, which go by x ([[src/game.rs#hint]]), `SWATCHES`, `BUTTONS` and `END` ([[#landmarks]]), the flowers, and [[play.script]]. None of them would complain.

The order in the list is the order of cloths in Rust and of nodes in the graph. Where two loose ends are equally near, that decides ([[src/game.rs#loose-end]]).

## flowers
at: 494-505
sym: /// Where flowers wait
kind: invariant
concepts: reach
hash: 6b01bdea80ad
up: dfbcf99f

Nine rows of three, 0.78 m apart, from just beyond the edge at 46.6 to just before 53.8. That spacing has to be less than the 1.12 m that lace reaches by itself, or the lace would stop half way ([[rules/selvedge.grg#bloom]]).

## blanket
at: 507-566
sym: /// The picture that everything becomes
kind: subgoals invariant
concepts: yarn-conserved
hash: be9653c623d4
up: 993e4837

Designs the last picture so that it uses up **exactly** the yarn there is, dye by dye:
1. find a width from 236 to 290 that divides the total. For 33,798 that's 258, and 131 rows;
2. put one row of cream aside for the last;
3. add bands ([[#band]]) while any pair of dyes, one light and one dark, is enough for a whole band. Each takes the pair that would last longest, and never the same ground twice running;
4. make stripes of what's left, from dark to light;
5. finish with the row of cream.

I counted: the picture's dyes are the world's, stitch for stitch. It's designed when the game starts, from all stitches, wherever they are by then ([[src/game.rs#new]]).

If you change the land, the total changes. If no width divides it, 260 is used, and only as much cream is put aside as the last row can have: the blanket then ends part of the way along its top row, when the yarn runs out. That is read from the code, as it doesn't happen with today's land.

## band
at: 568-580
sym: fn band(motif
kind: usage
hash: 348e1ae233ec

One stripe of the blanket: a plain row, dots, ground, the motif from its bottom line up (as it will be knitted), ground, dots. A motif of 7 rows makes a band of 12.

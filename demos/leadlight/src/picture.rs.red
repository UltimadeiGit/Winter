Notes on picture.rs: designing the window.

## file
at: file
kind: overview subgoals
concepts: voronoi-pairs window-graph
hash: 97a86772fd38
up: a2e98809

Makes the design once, at the start: which pieces of glass there are, where, in what colour, and what they are part of. [[src/world.rs#new]] turns it into a graph. After that only the list of figures is kept ([[#shape]]), and the pieces of glass live in the graph alone.

From the outside in:
1. the outer edge ([[#arch]]) and the lines between the tiers ([[#lines]]);
2. the figures as outlines ([[#shapes]]);
3. a point for each chip to be ([[#middles]]), which is where the art is;
4. each point's cell, cut out of the whole window ([[#nearer]]);
5. corners made common to neighbours ([[#joined]]);
6. put together with colours and tiers ([[#picture]]).

There is no chance in it, only [[#hash]], so the window is the same in every game.

## constants
at: 11-30
sym: /// Half the width of the window
kind: invariant
concepts: colour-bits
hash: 1cd5f0be55fb
up: cab114a8

Metres, with y up from the floor of the church. The colours are bits: `ORANGE` is `RED | YELLOW` ([[concept:colour-bits]]). `ANY` is 8, beyond every colour, and [[rules/leadlight.grg#bring]] has the 8 written out.

[[src/game.rs#draw]] and the text index tables with these numbers, so `ANY` must never get there. That is why the message for "any colour" is a case of its own ([[src/game.rs#bring]]).

## shape
at: 32-56
sym: pub struct Shape
kind: usage
hash: efa7cfcc04d5
up: d7bc5bc8

`Shape` lives on in `World` for its name, tier and wish. `Cut` is a chip before it is a node, with its corners by *number*, which is what lets neighbours share them ([[src/world.rs#side-nodes]]).

An empty `outline` means that the shape is found by angle and distance instead: the petals.

## heart-shape
at: 58-59
sym: /// The number of the heart
kind: invariant
concepts: tiers
hash: 110d80fa670f
up: d5d6b430

The heart is shape 0. Three places depend on it, and only one uses this constant:
- [[src/game.rs#bring]], to know that the game is won;
- `h.number == 0` in [[rules/leadlight.grg#fade]];
- `.skip(1)` in [[#middles]], which leaves the heart's outline out.

## hash
at: 61-72
sym: /// A number from 0 to 1
kind: usage
concepts: winter:random
hash: 0e44bc128e8d

"Chance" that is always the same for the same place. Used for the design, for shades and for the uneven width of lead, so none of these flicker or change from game to game. For chance during play the rules have `random()`, from the graph.

`noise` is the smooth version: hashes at whole numbers, blended between.

## arch
at: 74-89
sym: /// The edge of the window
kind: runtime
hash: ca8ca8f67dd2

A pointed arch from two circles, with middles 4.5 to the *other* side of the centre line. `top` is the angle at which the right arc meets x = 0. It goes round counter-clockwise, and [[#nearer]] keeps that direction for every cell.

## lines
at: 91-109
sym: fn sea(x: f32)
kind: purpose
concepts: tiers
hash: a1f7882dc1e4

Where the tiers part: below `sea` is 1, below `hills` is 2, above is 3, and within 6.5 of the rose's middle is 4. A figure has its own tier, whatever is at its place ([[#picture]]).

## shapes
at: 136-303
sym: fn shapes()
kind: usage pitfall
concepts: tiers colour-bits
hash: 53d69100fa3b
up: a22b6806

The figures, as points round their own middle, moved into place by the `placed` table. `smooth` makes a curve through the points and `sharp` leaves them as they are.

**To add a figure**, add an outline and a line in `placed`. Keep the order: the heart first ([[#heart-shape]]) and the petals last ([[src/world.rs#petals]]). Then make sure that its colour can be reached: the glass around has to have the parts of it, or be able to be mixed.

The last column is the grain, a direction, or `ZERO` for rays from the middle. In a direction x must not be 0 ([[rules/leadlight.grg#adorn]]).

The moon wants `CLEAR`. It is the only shape that makes you let a pane fall.

## shape-at
at: 305-317
sym: /// The shape a place belongs to
kind: invariant
concepts: tiers
hash: e388bda40b33
up: d9cb77e8

First the heart, then the petals by angle, then every outline. It counts the petals from the end of the list, as [[src/world.rs#petals]] does. Petal k covers the angles from k/8 to (k + 1)/8 of a turn.

`.min(7)` is for an angle so close to a full turn that rounding would make it petal 8.

## hue
at: 319-346
sym: /// The colour that glass has
kind: rationale invariant
concepts: colour-bits
hash: afa471796486
up: 0d7848ca

The background is laid out as a puzzle, not by chance alone. In the sea there is yellow sand at the bottom, blue water, and violet round the coral, which wants red. **There is no red glass in the sea at all**: red has to come out of violet with a crack. So each figure of the first tier teaches one thing:

| | | |
|---|---|---|
| whale | blue | you are blue already |
| weed | green | melt blue and yellow |
| coral | red | crack violet |

(That it's meant to teach is a guess. The colours are as the table says.)

**Two places are written twice.** `vec2(0.6, 8.4)` is `START` in [[src/game.rs#constants]], and keeps you from starting in glass of another colour. `vec2(10.6, 5.4)` is the coral's place in [[#shapes]].

## middles
at: 348-416
sym: /// The middles of all chips
kind: runtime subgoals
concepts: voronoi-pairs
hash: 9be21a9826f3

One point for each chip. The order is one of importance, as later points only go where there's room:
1. the rose, in rings laid out by hand;
2. along every outline, a pair of points every 0.85 or so, one on each side;
3. the same along the sea, the hills and round the rose;
4. 26,000 tries at filling the rest, each kept only if nothing is nearer than 1.18.

`pair` adds both points or neither. One alone would push the border off the outline.

`flat` stretches y by 1.45 in the sea, when asking for room, so chips there come out wider than high.

## nearer
at: 418-434
sym: /// The part of a convex shape
kind: runtime
concepts: voronoi-pairs
hash: 7a52d580c2ad
up: 4fce174f

Cuts a cell by the line halfway to another point. Start with the whole window, do it for every point nearby, and what is left is everything nearer to this point than to any other. That is a Voronoi cell, and this way of finding it is short to write but slow: for each point, one cut for every other point within 7. It runs once, at the start.

A convex shape cut by a line stays convex, which the rules rely on ([[rules/leadlight.gm#chip]]).

## joined
at: 436-485
sym: /// Gives corners that nearly meet
kind: purpose invariant
concepts: window-graph
hash: a73566d43562

Each cell was cut by itself, so where three cells meet there are three corners a hair apart. Here they get one number and one place. Without this no two chips would share a side, and the window would be 766 islands.

Corners closer than 0.12 are one, and so is a whole chain of them with steps that short. Cells that lose all but two corners this way are dropped in [[#picture]].

The grid of quarter-metre squares only saves time: whatever is within 0.12 lies in the same or a neighbouring square.

## picture
at: 487-541
sym: pub fn picture()
kind: runtime subgoals
concepts: voronoi-pairs tiers
hash: 7f21a2f4e7bc
up: 89acf8a8

Puts it all together: cells, common corners, area, and for each chip its shape, tier and colour. Then each shape gets one **jewel**, the chip nearest its middle. It is drawn bright while the rest is dark, and shows what the shape waits for ([[src/glaze.rs#color]]).

Only points within 7 of each other are compared. That is safe because the filling in [[#middles]] leaves no gap nearly so large.

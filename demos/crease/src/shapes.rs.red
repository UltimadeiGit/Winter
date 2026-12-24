Notes on crease's shapes: small things of folded paper, and letters.

## file
at: file
kind: overview
concepts: mesh-as-graph
hash: c35b03e4a3d1
up: 980435b0

Everything that isn't the page itself, as meshes written out in code: a person, trees, a house, a bridge, a key, a moth's wing, a cage, signs, a pencil and letters. There are no model files in crease.

All are flat faces, light and dark by turns, so that they look folded. They aren't graphs, unlike the meshes in some other games ([[winter:concept:mesh-as-graph]]): they never change, so there would be nothing to gain.

Sizes are about 1, in squares of the page. [[src/game.rs#draw-page]] places and scales them. The big crane is made in [[src/crane.rs]].

## paper-tint
at: 8-17
sym: fn paper() -> Mesh
kind: usage pitfall
hash: 2cf68718cb6c
up: ae90499a

Two helpers used by every shape. `two_sided`, because paper is seen from both sides. Otherwise you'd look through a wing from below.

The fourth number of a colour isn't how solid it is, but how much it glows by itself ([[winter:crates/winter-render/src/mesh.rs#vertex]]). It is 0 everywhere here, and [[src/surface.wgsl#surface]] doesn't read it anyway.

## bridge
at: 170-213
sym: /// A bridge over two squares
kind: invariant
hash: a1e603acf366
up: 980435b0

Goes from -1 to 1 along x, two squares, with its middle at the origin. [[src/game.rs#draw-page]] puts that at the rim where the two halves meet, and points x along the way out of the first half. The arch is only for looks: you walk on the flat paper.

## arrow
at: 332-363
sym: /// An arrow as in folding
kind: runtime
hash: ed0ce1fb056a
up: ecfaa2b4

The one shape that depends on the play. It's made anew for each fold that is offered ([[src/game.rs#point]]). The curve is highest in the middle, as in the drawings of a book on origami.

## strokes
at: 421-462
sym: /// How each letter is drawn
kind: usage pitfall
hash: 87ea9707a564

A font as strings. Each pair of digits is a point on a grid, a space goes on to the next point, and `|` lifts the pen. `"00 26 40|12 32"` is an A: up, down, and the bar.

**Letters that aren't here draw nothing**, and leave a gap. There are only capitals, the digits 0 to 4 and six signs. A text with a 5, a question mark or a small letter comes out with holes in it, and nothing says so. The texts are in [[src/game.rs#file]], wherever `say` is called.

## words
at: 464-506
sym: /// Words as strokes
kind: runtime
hash: f670aa6f3207
up: ff1695ee

Every stroke is a thick line with an eight-sided dot at each point, so that corners are round. The width is given back too, for centring ([[src/game.rs#words]]).

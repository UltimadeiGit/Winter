Notes on land.rs: the shape of the ground, worked out from plots and seams.

## file
at: file
kind: overview subgoals
concepts: look-not-graph
hash: 9fc8cf604fc2

A `Land` turns the graph's plots into hexagons with corners, colours and depth. It's made anew for every tick of the world, and never changed. The game draws it, walks on it and asks it questions.

1. [[#new]]: what lies across each of a plot's six sides.
2. [[#corners]]: where the corners are, given that.
3. [[#finding]] and [[#height]]: which plot is here, and how high is it?
4. [[#mesh]]: triangles, for the picture and for collisions alike.

## constants
at: 14-17
sym: /// How far each side draws back
kind: invariant
hash: b5f7cb2560e0
up: 961d70fa

`HALF` is half of `SPACING` in [[src/world.rs#constants]]. A rift that is fully open (`gap` 1) draws each side back by 0.62, so a chasm is 1.24 wide. Your body is 0.6 across: you can fall in.

## cell
at: 19-44
sym: pub struct Cell {
kind: purpose
hash: 23d357c73ede
up: 0beb396f

A `Cell` is one plot as it looks now. `middle.y` is its height with the sinking taken off. `seasons` is kept so that sky, gravity and motes can ask about a place without the graph ([[src/look.rs#sky]]).

`by_plot` finds a cell from a node. `by_place` finds the cells around a position.

## mix
at: 46-59
sym: const COLORS: [Vec3; 4]
kind: usage
concepts: season-by-place
hash: 4ab392f33b3c
up: 800a9d74

Blends four values by how much there is of each season. The amounts are *squared* first, so the stronger season wins by more. At amounts of 0.9 and 0.4 the colours mix 84 to 16. The `1e-6` keeps the sum from being 0.

Used for everything whose colour depends on the season. Gravity has its own mixture, unsquared ([[src/game.rs#walk]]).

## new
at: 61-96
sym: pub fn new(graph: &Graph
kind: runtime
concepts: ways-between-plots attribute
hash: 68c5f16927a4

For each seam it asks which way it points (`to_angle`, rounded to a sixth of a turn) and files it on that side of the one plot, and on the opposite side (`side + 3`) of the other. This is the only place where a seam's direction in space is worked out. The graph just knows that two plots touch.

- `joined` falls from 1 to 0 as the gap reaches 0.2. It says how far the two heights should still be blended.
- `inset` is how far this side draws back.
- Sides at the shore stay `None`.

A fold isn't a seam, so it isn't here.

## corners
at: 98-134
sym: let cells: Vec<Cell> = plots
kind: runtime invariant
concepts: season-by-place
hash: d5eb0dd1bad2

Each corner belongs to three plots, and each works it out alone. The ground has no holes only if they get the same answer:
- **Sideways**: where two edge lines cross, both moved in by their inset. For a hexagon that is a formula with 0.75 in it.
- **Up and down**: the mean of this plot's height and the two across, each counted as far as it's still joined. Three whole plots share all three heights, so they agree.
- **Then [[#jitter]]**, from the undisturbed corner, which all three know.

Once a rift opens they *should* disagree, and that is the crack.

Wet ground is darker: its colour is multiplied by 0.90 when full of water, and by 1.12 when bone dry. So you can see where it will crack.

## finding
at: 136-166
sym: let mut by_place
kind: usage
hash: aabd790099df

Cells are kept in squares of 3 by 3 metres. `near` looks in nine squares around a place, and `nearest` picks the closest middle. That gives a plot even when the place is over a chasm or a little way out to sea, and `None` only when no plot is near. Whether there's ground under a point is for [[#height]] to say.

## height
at: 168-181
sym: /// How high the ground is
kind: runtime usage
hash: 4f48f5cc04e7

Looks for the triangle (middle and two corners) that the point is in, seen from above, and works out the height on it. `None` means a chasm or the open sea.

It's the same surface as in the mesh. So `height` and the solid ground agree.

## mesh
at: 183-212
sym: /// The ground as one mesh
kind: runtime
hash: 3e8c810b1178
up: 9ea6c292

For each of a cell's six sides: a triangle on top, a side and a dark lower part. Then one floor for the whole cell. Plots are separate columns, 3 to 8 metres deep, even where the ground is whole. The walls between them are hidden until a seam opens, and then they're the walls of the chasm. Nothing has to be added.

The same function makes the solid ground around you, from some of the cells ([[src/game.rs#make-solid]]).

## jitter
at: 227-233
sym: /// Moves corners about
kind: invariant
hash: f5077fa8f3da

Up to 0.35 in each direction, so the hexagons don't look like hexagons. It depends only on where the corner is.

**The rounding matters.** The three plots reach the same corner by different sums, which differ in the last digits. The noise takes a sine of its input times large numbers, and would turn that into three different answers and a hole in the ground. Rounding to an eighth first makes them equal. A corner whose sum lay right at the border between two eighths would still split. The test below finds none on this island.

## tests
at: 235-263
sym: #[cfg(test)]
kind: usage
hash: 28a060d86b6e

Walks round every inner plot at a distance of 1.05, just past its edges, and asks for the height at 12 points. A hole anywhere fails it. This is the test to run after touching [[#corners]] or [[#jitter]].

Notes on the comic page: a flat sheet that hangs in front of the camera.

## file
at: file
kind: overview
concepts: sheet
hash: 555714790480

Boxes, lettering, frame and panels, in pixels of a page 1600 wide and 900 high. (0, 0) is the top left, and y goes down. In truth they are small cards in the 3D scene, 16 cm from the eye.

Read [[#at]] first, since everything goes through it, then [[#caption]] and [[#panel]].

## constants
at: 9-12
sym: pub const WIDE: f32 = 1600.0;
kind: invariant
hash: bbab616ee398
up: bdc56690

`FAR` works only as long as nothing in a scene comes nearer to the camera than 16 cm. Blocks keep the player 22 cm away from things ([[src/game.rs#floor]]), but a thing without a block could cut through the page.

## stand
at: 14-20
sym: pub fn stand(camera: &Camera) -> Mat4 {
kind: usage
hash: 66ca83d2cbad
up: 43c54726

Where the camera is and how it is turned, as a matrix. The engine works out its own in much the same way. The two must agree, or the page would sit askew. It uses `camera.up`, so the page leans with a leaning shot ([[src/game.rs#camera]]).

## at
at: 48-57
sym: fn at(&mut self, x: f32, y: f32) -> Mat4 {
kind: runtime subgoals
concepts: sheet
hash: f043bee21165

From a pixel of the page to a place in the world. Read from the bottom up: move from the corner to the middle, turn, make a pixel as large as it must be at this distance, push it away from the eye, and go to where the camera is.

**Each call lies a little nearer than the one before** (0.16% of 16 cm), so what is drawn later is on top. Nearer things would look larger, so the scale shrinks with `near`, and the size on screen stays.

`pixel` comes from the camera's angle of view and the *height*. In a window that isn't 16:9, the page fills the height.

## shout
at: 77-98
sym: pub fn shout(&mut self
kind: runtime
hash: f0d1a5424519

Big words with an edge. The letters must lie before their edge, but the edge is drawn second, and [[#at]] would put it on top. So the arithmetic with `layer` (up one, down two, up one) gives both the same layer, and the edge is then moved back a hair (`NEG_Z * 0.01`).

## caption
at: 100-119
sym: pub fn caption(&mut self
kind: usage
hash: dec31de61797
up: 3e7324db

A white box as wide as its longest line. Two black cards behind it make the border and the shadow. It doesn't break lines: call `wrap` first, or a long line runs off the page.

All sizes come from `high`, the height of a capital. A line takes 1.62 times that. [[src/game.rs#walk-sheet]] repeats this sum to place a box by its lower edge.

## frame
at: 131-143
sym: pub fn frame(&mut self, inset: [f32; 4]) {
kind: runtime
hash: cbb73cb04f6e

Four large black cards and four white ones, slightly smaller, so that a 6 pixel line is left around the picture. They reach 900 pixels beyond the page, for windows of another shape ([[#at]]).

## panel
at: 145-174
sym: pub fn panel(&mut self, number: usize
kind: runtime
concepts: window
hash: cb1c0fff7daf
up: f689f103

A small picture that sees the scene from another place. The card says `window = number`, and the renderer fills it with the second scene, seen through the matrix that is returned here ([[winter:crates/winter-render/src/scene.rs#window]]).

A window has no camera of its own. It is the *same* camera looking at a scene that has been moved. So the matrix must put the scene where, seen from here, it looks just as the other camera would see it, only smaller and off to one side:
- `other` takes the world into the other camera's space;
- `squeeze` makes it smaller across but not in depth, and shears it towards the panel's place;
- `self.camera` puts that in front of our camera.

0.36 is the tangent of half the angle that the panel shows, about 40° from top to bottom. A smaller number zooms in.

At most three of these can be on a page ([[winter:concept:window]]).

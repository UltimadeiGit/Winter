Notes on the finish: how a lit 3D picture becomes ink on paper.

## file
at: file
kind: overview runtime
concepts: finish-shader media-rendering pale-not-colour
hash: 655ada865551
up: 8d1b0650

The last step of every picture. The engine has drawn the scene into several maps (colour, normal, depth, and which thing each pixel belongs to), and this decides, pixel by pixel, between ink and paper.

It has no beginning of its own: `id_at`, `color_at`, `random`, `params` and the maps come from the engine, which puts this text behind [[winter:crates/winter-render/src/ink.wgsl#file]] and calls `finish`.

In the order in which it runs: [[#finish]] calls [[#drawn]] for each sample, which asks [[#value-at]] how light it is, [[#dots]] for the dots, and [[#outline]] for a line.

It's built into the program, so a change needs a rebuild ([[src/main.rs#config]]).

## surfaces
at: 1-9
sym: // Colours are not colours here
kind: invariant pitfall
concepts: pale-not-colour
hash: f712402b17c4
up: a5b4f6d9

The other half of an agreement with [[src/draw.rs#colours]]:
- surface 0: lit, with the colour as (pale, light, 0);
- surface 1: flat, keeps its colour;
- surface 2: a window onto another picture.

`PAPER` and `INK` have to be the same numbers as in Rust. No compiler sees both files.

## value-at
at: 11-27
sym: fn value_at(p: vec2i) -> f32 {
kind: runtime invariant
concepts: pale-not-colour
hash: 0a53a58adbfb
up: 72accaf4

How much paper shows here, from 0 to 1.

- `c.r / c.g` undoes the light and leaves how pale the thing is.
- `c.g > 0.3`: is it in hard light? Then it counts as fully bright. Lamps stay under 0.3 because their colour is set low ([[src/game.rs#light]]), and then `c.a`, the plain amount of light, is used.
- A white thing goes from 0 to 1 with the light. A black thing only reaches 0.16, which is a few specks of paper.

Where there is no thing at all (`id == 0`) it is the background, one number for each page: `sky` in [[src/sets.rs#light]].

## dots
at: 29-37
sym: fn dots(at: vec2f, value: f32) -> f32 {
kind: runtime
hash: d77edbac24b3

Grey is made of dots, as in cheap printing. Two waves make a pattern of hills, and `value` is the height of the water: the less of it, the less ink is covered.

The grid is turned by 37° so that no row of dots runs along a wall. The spacing is the picture's height divided by 150, never under 3 pixels, so a small picture has fewer dots and not smaller ones. Dots stay where they are on the *page* while the scene moves behind them.

From 0.93 up it is all paper, or white would be full of pinholes.

## outline
at: 39-60
sym: fn outline(p: vec2i, reach: i32) -> f32 {
kind: runtime
concepts: media-rendering
hash: 107463c6b247
up: f458bacf

A line where one of three things changes between a pixel and its neighbours, left and right, above and below:
1. **which thing** it is (`id >> 8`, the number from [[src/draw.rs#draw-struct]]);
2. **which way it faces**: normals more than about 53° apart;
3. **how deep** it is: a jump, not a slope. Two neighbours minus twice the middle is 0 on any flat surface.

Beside something of surface 1 or 2 there is never a line. So threads and letters lie *over* the drawing. It returns at once for that, even if it has found a line already.

## drawn
at: 62-99
sym: fn drawn(p: vec2i, at: vec2f) -> vec3f {
kind: runtime subgoals
hash: d35153e9b38d

One sample of the picture:

1. **Surface 1** goes through as it is.
2. **Surface 2**, a panel: already drawn by this same shader, and a little blurred by being moved. Red stays, and the rest is pushed back to ink or paper.
3. **All else**: dots, by how light it is.
4. **A line**: black if there is light nearby, and otherwise *scratched out of the black*, in 0.72 paper. That is why a dark room is drawn in white lines.
5. **Rushing lines** from the edges, when something hits.

Lines get thicker close by: `reach` depends on the distance, 0.6 to 1.6 pixels.

## finish
at: 101-111
sym: fn finish(pixel: vec2i) -> vec3f {
kind: runtime
hash: b67ecfb9b11a
up: f2c6d5f6

What the engine calls for each pixel. It takes the mean of `n` by `n` samples, which smooths the edges of dots and lines.

`params.tune[0]` is sent by the game: the middle of the rush (x, y), its strength (z) and a seed (w), from [[src/game.rs#rush]].

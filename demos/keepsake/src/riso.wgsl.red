Notes on the finish: how a flat picture becomes a four-ink print.

## file
at: file
kind: overview subgoals
concepts: four-inks finish-shader
hash: 1ca5812cadb0

A finish in Winter's sense ([[winter:concept:finish-shader]]): the engine draws *what is where* into maps, and `finish` makes each pixel of the picture from them. It uses `id_map`, `depth_map`, `color_map` (only its `a`, the light) and `params`, all declared in the file that this text is put into ([[winter:crates/winter-render/src/ink.wgsl]]). So the file isn't a whole shader and no tool can check it alone.

Colours don't come from the engine at all. A thing's `surface` number says how much of each ink it gets ([[#recipe]]). From there:
1. how much of an ink there *should* be at a point: [[#amount]], with [[#outline]];
2. as dots: [[#dots]];
3. from where the plate slipped to: [[#shifted]];
4. all four over each other on paper: [[#finish]].

## tune-slots
at: 7-9
sym: How far the plates have slipped
kind: invariant pitfall
hash: e0dfd9ee22b2
up: 1a4775a2

What [[src/game.rs#view]] writes to `scene.tune` arrives here by number:
- `tune[0].x` is the slip, and `.y` is 1 / your size;
- `tune[1]` is the ink of the sky at the horizon, and `tune[2]` higher up.

The comment also promises "how much of the night there is". There's no night: `tune[0].z`, `tune[0].w` and all of `tune[3]` are always 0 and never read. They're free if you want one.

## unit
at: 11
sym: fn unit()
kind: usage
hash: 5f5ebe7e87fc

One pixel of a picture 900 high, in real pixels. All sizes in this file are multiplied by it, so a print looks the same in any window: 1.0 here at 900, 1.2 at 1080. `id_map` is larger than the picture by `supersample` (2), hence the division.

## recipe
at: 13-15
sym: fn recipe
kind: invariant
concepts: four-inks
hash: 2e9a9fbe4553
up: d64f0281

Unpacks what [[src/shapes.rs#add]] packed: two bits for each ink, in the order pink, teal, yellow, blue, from 0 to 3, here as 0 to 1. `id` is `object << 8 | surface`, so the lowest eight bits are the recipe. Four inks at two bits use them all: a fifth ink wouldn't fit.

## shifted
at: 17-23
sym: Where this pass of the paper put the plate
kind: runtime
hash: d46d435ad276

The error that makes it look printed. Each plate has a fixed offset of about two pixels (`ways`) and a small one that changes four times a second. Blue has no fixed offset. It draws the outlines and shadows, so it stays put and the colours are out of line around it.

`slip` makes both far larger. At 1.8, when the press comes down, pink is some 33 pixels off, and for a moment you see the separate plates (the second picture of [[demo:the-press]]). It fades within a second.

## dots
at: 25-36
sym: Dots on a grid that is turned
kind: runtime
hash: dcbbe830f56d

A halftone. `level` is a hill at each grid point, from 0 to 1. Ink lies where the hill is higher than a threshold set by `amount`, so more ink means larger dots, until they run together.

The angles are 75°, 15°, 0° and 45° for pink, teal, yellow and blue. Those are the usual ones of real printing for magenta, cyan, yellow and black. Grids at such angles to each other don't make visible moiré patterns. The dots are 5 to 6.2 pixels apart.

Below 0.03 there's nothing, and above 0.97 it's solid, without a hole in it.

## outline
at: 38-52
sym: fn outline(p: vec2i
kind: runtime
concepts: drawn-again
hash: 755d3987af0c
up: 285ec6e0

A line where one *object* ends and another begins, drawn only on the nearer of the two. It isn't an edge in colour or in depth, which is why [[src/shapes.rs#next]] matters so much: it decides what is one object.

`object > 9u` leaves out glass, snow and glints of light. The 9 is `PLAIN` in [[src/shapes.rs#brush]], written a second time.

## amount
at: 54-75
sym: How much of an ink there should be
kind: subgoals
concepts: four-inks
hash: 13dde78617fc

1. **Sky** (`id` 0) is a fade between two mixtures from `tune`.
2. **Pink, teal and yellow** are what the recipe says, less a quarter where the light is brightest, so paper shows through.
3. **Blue** is the most of three things: the recipe's own, the *shadow*, and the outline. So shadows are blue dots over the colour, and no other ink knows about light.

`fade` takes away up to 70% of all inks between 17 and 40 units away. That's what makes the world around yours, nine times as large, a pale giant. "Away" is divided by your size, so when you shrink, what's pale stays pale.

## finish
at: 77-116
sym: fn finish(pixel: vec2i)
kind: subgoals
concepts: four-inks
hash: b41ede4f383c

The entry point, whose name and type the engine asks for:
1. paper: a warm off-white with fibres;
2. for each ink, lightest first: find where this pixel is on its shifted plate, stop at the margin, and average the dots over the `n × n` samples;
3. make it uneven with grain, blotches and bands;
4. **multiply** it onto what's there.

Multiplying is how inks work: each takes light away. Pink over yellow is orange, teal over yellow is green. No colour is mixed anywhere in the Rust code either.

The order yellow, pink, teal, blue is the printer's, but makes no difference to the result: a product is the same in any order.

It costs 16 calls of `amount` a pixel (4 inks × 4 samples), and each blue one looks at four neighbours.

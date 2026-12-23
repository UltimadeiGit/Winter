Notes on print.wgsl: how a frame becomes a woodcut.

## file
at: file
kind: overview subgoals
concepts: finish-shader printing cuts
hash: 46b629773ed4

The *finish* of the game: WGSL that the renderer puts into its own last pass in place of ink lines ([[winter:concept:finish-shader]]). It isn't a whole shader. `params`, `id_map`, `normal_map`, `depth_map` and `color_map` are declared in the engine's file ([[winter:crates/winter-render/src/ink.wgsl#file]]).

By now the scene has been drawn into those maps, and this decides for each pixel whether the wood was cut away there (paper) or left standing (ink):
1. for each pixel, what the paper is like: [[#sheet-at]];
2. for each of its four samples, what is there: [[#spot]];
3. outlines, and a gap beyond them: [[#lines]];
4. shading by cuts, for the sky ([[#sky]]) and for each material ([[#follow]], [[#materials]]);
5. the coloured plates, laid under the black: [[#plates]].

Everything rests on one function, [[#gouge]].

## numbers
at: 5-29
sym: const GROUND = 1u;
kind: invariant
concepts: kept-twice
hash: 5bf1243b1fac
up: 7f536eb2

The same list as in [[src/shapes.rs#made-of]]. The order counts: `>= INK` is flat, `>= FRAME` gets inner lines.

Paper, black, red and blue are linear RGB. `sun` is where the sun is *drawn*. The light that casts shadows has its own direction in `Art::new` ([[src/draw.rs#file]]), "from where the sun is, only higher". They are two constants, in two files, and pointing opposite ways: one towards the sun, one away from it.

## noise
at: 31-43
sym: fn chance(x: f32
kind: usage
hash: f3e183441f8b

`chance` is a number from 0 to 1 for each whole-number square, by integer hashing. `hills` goes smoothly between them. Adding a constant to the place, as in `hills(at * 0.03 + 40.0)`, gives another, unrelated landscape.

Neither has time in it, so paper and shake stay where they are on the page while the world moves behind them.

## gouge
at: 45-61
sym: // How blurred the edge
kind: runtime usage
concepts: cuts
hash: 3775dc58ba08

One stroke pattern for everything. Think of rows of cuts: `u` runs along them and `v` across, one cut to each whole number of `v`. It returns 1 where wood was taken away (paper) and 0 where it stands (ink).

- `tone` is how wide the cuts are, and so how light it looks: 0 leaves almost everything black.
- `long` is how long a cut is, in the units of `u`.
- `taper`: narrow where the tool goes in, wide, then narrowing slowly as it comes out. From a tone of about 0.6 the cuts stop tapering and run together, as they do in a real clearing.
- `seed` keeps two materials from having the same cuts.

Rows start at different places (`chance(row, seed) * 19`) and differ in width (`luck`), so no pattern shows.

To shade anything you only choose `u` and `v`: that's [[#follow]] and [[#materials]].

`soft` is a variable for each sample (`var<private>`), which the sky changes for a single call and then puts back.

## spot
at: 63-74
sym: struct Spot {
kind: usage
hash: 0fc0e67a2d6d

What is at a sample: the number of the thing, what it's made of (the lowest 8 bits) and how far off it is. The depth map holds near ÷ distance, so `near / depth` gives the distance back.

## plate
at: 76-79
sym: // The coloured blocks never
kind: purpose
concepts: printing
hash: c5d2e8c78789

Looks up what is a few pixels *away*, (3, 2) at a height of 900, and calls it the colour here. So red and blue sit slightly beside their outlines, as when a second block isn't laid quite true.

When a law has been cut or undone, or you've started again, `press` is 1 for a moment and the plates start further off, at (12, −12), then slide into place.

## ray
at: 81-84
sym: fn ray(p: vec2f
kind: purpose
hash: 0010e80a92d0
up: 2f2cf655

The way from the eye through a sample, from the camera's vectors in `tune` ([[src/draw.rs#draw]]). Eye + ray × distance is the point in the world, as the ray is 1 long *forwards* and distance is counted forwards too. The finish isn't told the camera by the engine, which is why the game sends it.

## sheet-at
at: 99-132
sym: // What changes too slowly
kind: runtime rationale
hash: 7d486999968b
up: aaf538d8

Worked out once for each pixel and shared by its samples, to save time: the paper, the ink where it's worn thin, how far the knife shakes (`shaky`), and how far it is to the edge of the picture (`inside`, negative outside).

- **Proofs are blue** because of one `mix`: `tune[0].w` moves black ink to blue.
- The picture ends 96 (of 900) above the bottom. The captions are placed below that by [[src/draw.rs#sign]], and the two know nothing of each other.
- Sizes are in 900ths of the height, by `scale`, so that the print looks alike at any size of window.

## printed
at: 138-152
sym: fn printed(p: vec2i
kind: runtime
hash: 63f621a9893f

The first question about a sample is whether a letter or an open law is there: flat (`>= INK`) and nearer than 0.5. Those are printed even outside the picture, and shake less than half as much, so they can be read.

Everything else looks at `q`, the sample moved by the shaking hand. As outlines and shading use the same `q`, whole shapes wobble instead of only their lines.

## lines
at: 154-174
sym: // Lines are left standing
kind: runtime
concepts: printing
hash: f94ac4d71f75

Looks in eight directions. If the object number a line's width away is another, there is an outline here. Stones and everything from `FRAME` on, but for uncut wood, also get one where the normal turns by more than about 37° (a dot product under 0.8).

`halo` looks 2.9 times as far. If something *nearer* is there, this place is cut away. That leaves a pale rim round things in front, without which a black tree before a black wood would vanish.

Lines are thinner on things that are far off, down to 0.45, but never under 0.8 of a pixel.

## sky
at: 186-210
sym: if here.id == 0u {
kind: runtime
hash: 4ccfdd4a2fb0

No object means sky. All cuts lead away from the sun: `u` is the angle from it and `v` goes round it.

Rays spread out with distance, so at certain angles their number is doubled (76, 152, 304, 608) to keep them about as fine. Look for the breaks where it happens in the first picture of [[demo:thinning]].

## follow
at: 211-220
sym: } else {
kind: runtime
concepts: cuts
hash: ce0cf03c4883

Finds what the cuts on a surface should follow:
- `place`: the point in the world;
- `gap`: how far apart cuts are, in the world. Tools have one size, so on paper it should be about the same at any distance. It is ten pixels, rounded up to a power of two in the world, so between ten and twenty. As you walk the cuts stay put and then double all at once, instead of swimming;
- `steep` and `level`: straight down the slope of the surface, and across it;
- `turn`: which way it faces, once round from 0 to 1, for round things.

`round_cut` is then height along the cut and angle across it, which gives cuts running down a tree's crown.

## materials
at: 221-282
sym: switch here.kind {
kind: usage
concepts: cuts kept-twice
hash: f1f3a63dab70
up: cb1f00c2

One case for each material. All of them choose a `u`, a `v` and a `tone`, and mostly the tone follows the light.

To notice:
- **`1.0 - gouge(…)`** turns it round: thin black lines on a bare ground, for flames, water and hats. Those have a colour under them, which would hardly show through black.
- **Water and fire** round the time down (`floor(time * 5)` for water, `* 8` for fire), so they move in jerks like a series of prints.
- **The frame's teeth** are cut here by arithmetic and aren't in the mesh. The 1.7 is the height of [[src/shapes.rs#frame-post]].
- **`UNCUT`** is almost all black, until `free` rises and clears it away.
- **The default** is paper. `SKIN` and `CHIP` have no case and rely on that. So does, unwillingly, any material that you forget to add.

## plates
at: 284-298
sym: // The plates lie under
kind: runtime
concepts: printing
hash: 94c4f5e34526

Black is printed over colour: `under` is what shows where the wood was cut away, red or blue if the plate has it there, otherwise paper. The last line mixes it with the ink by `cut`.

The colour comes from [[#plate]], a few pixels off, and the black from here. That one difference is the whole effect of plates that don't line up.

## finish
at: 300-310
sym: fn finish(pixel: vec2i)
kind: runtime
hash: 265946dba665
up: 3f4b6be1

What the engine calls, once for each pixel. It averages the samples itself (2 × 2, by [[src/game.rs#settings]]'s defaults).

Pixels well outside the picture are paper and skip all of the work, except in the lowest eighth of the page, where the captions are.

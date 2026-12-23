Notes on media: drawing surfaces as ASCII, pixels or pencil.

## file
at: file
kind: overview
concepts: media-rendering
hash: 2586a4b30dcd
up: b7a4f295

Everything a game needs to draw in media: the `Medium` each surface is drawn in, and `Media`, the per-scene settings (words, colour, sky). The drawing itself happens in the shader, [[crates/winter-render/src/ink.wgsl#media]]. The rest of this file is a 5×7 font, packed into numbers for the GPU ([[#font]], [[#pack]]). The font is used by `Scene::text` too, in any scene.

## medium
at: 3-32
sym: /// How a surface is drawn
kind: usage invariant
concepts: media-rendering
hash: 3a9623c0f313
up: b7a4f295

A surface's medium and its word travel together in one byte, `Instance::surface`: `medium | word << 2`. The low two bits are the medium (0 plain, 1 ASCII, 2 pixels, 3 pencil), and the upper six bits pick one of up to 64 words from `Media::words`, which ASCII spells the surface with. Word 0 means "no word": letters are chosen by brightness instead.

The shader undoes this packing with `id & 3` ([[crates/winter-render/src/ink.wgsl#media]]). That's why there can only be four media, and why `with` asserts `word < 64`.

`Media::color` fades each medium from black-and-white (0) to full colour (1). redraw fades in a medium's colour when its star is found ([[redraw:src/game.rs#tick]]).

The medium numbers match redraw's `Plot.medium` on purpose ([[redraw:src/world.rs#media-numbers]]).

## media-struct
at: 23-32
sym: /// Draws a scene in media
kind: usage pitfall
concepts: media-rendering
hash: c7a72a88e088

`words[0]` can never be shown, since word 0 means "no word" ([[#medium]]). Put anything there; redraw leaves it empty. Words longer than 8 letters are cut off.

**Pitfall:** `sky` is 1, 2 or 3. A 0 looks as if it meant "plain", but the shader uses 0 for "this scene has no media", so the renderer makes it 1 and the sky comes out in ASCII. `Media::default()` has a 0 there.

Having `media` at all switches off the ink lines and any finish of the game's own.

## font
at: 37-100
sym: /// Rows of 5 bits from the top
kind: usage pitfall
hash: ce25adf3dccf
up: 8d91947d

Each letter is seven numbers, one for each row, whose five bits are its dots. `31` is a full row, `17` the two ends. To add a character, draw it on squared paper, add a line, and raise the count of 52. It must be between space and underscore in ASCII, codes 32 to 95.

**What isn't in the list is a blank**, and nobody is told. That goes for `'`, `"`, `&`, `;` and `<`. A letter outside ASCII, such as é, is two bytes and becomes two blanks. Small letters are shown as capitals.

It's worked out when the engine is compiled (`const`), so it costs nothing to run.

[[crates/winter-render/src/ink.wgsl#ascii]] reads the dots.

## pack
at: 102-122
sym: /// The font, then the words
kind: invariant
hash: 369261d1715c
up: e34c8947

The layout of one list of 556 numbers, known to both Rust and WGSL and **written in both by hand**:

| From | What | Each takes |
|---|---|---|
| 0 | 64 letters | 2 numbers: 7 rows of 8 bits |
| 128 | 64 words | 2 numbers: 8 letters of 8 bits |
| 256 | 3 lines of text | 100 numbers: one for each letter |

256 + 3 × 100 = 556. The shader has 128, 129, 256 and 100 as plain numbers ([[crates/winter-render/src/ink.wgsl#ascii]], [[crates/winter-render/src/ink.wgsl#write-over]]). Letters in words are stored as their number *plus one*, so that 0 can end a word. Letters in lines aren't.

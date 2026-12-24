Notes on the ink shader: outlines, drawing in media, and the last word on every pixel.

## file
at: file
kind: overview
concepts: media-rendering finish-shader
hash: 5a4466f50402
up: 78827273

The last pass of the renderer. The scene has already been drawn in flat tones into several maps: colour, normals, depth, and an `id_map` of `object << 8 | surface` ([[crates/winter-render/src/scene.wgsl]]). This shader turns those maps into the final picture. It has three ways to do that, chosen in [[#fs-main]]:
- **ink** ([[#finish]], [[#shade]]): lines where the object, surface, normal or depth changes abruptly. The normal case;
- **media** ([[#media]]): if the scene has [[crates/winter-render/src/media.rs#medium|media]], each part of the picture is redrawn in its surface's medium;
- **the game's own**: `Settings::finish` replaces [[#finish]] ([[concept:finish-shader]], [[docs/making-a-game.md]]).

Text goes over all three ([[#write-over]]).

If you write a finish, this file is your library. The most useful parts: `color_map`, `normal_map`, `id_map`, `depth_map`, `edge_at`, `shade`, `stroke`, `random`, `smooth_noise` and `params`.

## params
at: 4-32
sym: struct Params {
kind: invariant usage
hash: 8251c13bc4bf
up: 0c8faa88

Matches [[crates/winter-render/src/renderer.rs#ink-params]] byte for byte. For a finish:
- `params.tune[i].x` to `.w` are the sixteen numbers of `Scene::tune`;
- `params.time` is `Scene::time`, not the clock's, so scripts give the same picture;
- `params.supersample` is how many texels of the maps make one pixel, each way;
- distance is `params.near / depth`, and the sky's depth is 0.

## shade
at: 45-79
sym: fn shade(p: vec2i)
kind: runtime rationale
concepts: finish-shader
hash: b5677403d59d

The colour of one *sample* in ink. It looks at four neighbours, `line_radius` away, and draws a line if
- the id differs: another object, or another surface of the same object;
- the normals are more than about 53° apart (`dot < 0.6`): a crease;
- the depth has a step.

The last is the clever one. A floor seen at a low angle changes its distance a lot from pixel to pixel, so comparing depths would cover it in ink. But `near / distance` is *linear* across any flat surface. The sum of both neighbours less twice the middle is then 0, and is large only at real steps.

A line fades in the fog like the *nearest* thing it touches, so far hills get faint outlines.

**Pitfall:** where the id is 0, the colour is `background`, whatever is in the colour map. So a [[concept:wash]] with nothing but sky behind it can't be seen in ink (tried). A finish that reads `color_map` does show it.

## noise
at: 84-96
sym: fn random(p: vec2f)
kind: usage
concepts: finish-shader
hash: 9df0c600b39c

Chance for shaders: the same place always gives the same number from 0 to 1, so grain stays still unless you add time to it. `smooth_noise` blends between the numbers at whole coordinates, so multiply your coordinates to choose the size of its lumps: `* 0.03` makes them about 33 pixels wide.

## medium-of
at: 98-110
sym: fn id_at(p: vec2i)
kind: runtime
hash: 4c56d1cb21dc
up: 78827273

`id_at` and `color_at` never read outside the picture, so ask them for neighbours without checking. `lightness` is the square root of the luminance, which is closer to how bright a colour *looks*, so that ramps and strokes are spread evenly.

`medium_of` undoes [[crates/winter-render/src/media.rs#medium]].

## ascii
at: 112-147
sym: fn lit_dot(code: u32
kind: runtime
concepts: media-rendering
hash: f48467ec14be
up: e58208d7

One letter cell. A surface with a word spells it out over and over, the letter chosen by the cell's place *on the screen*. So words stay where they are while the surface moves under them. In rows below each other the word starts at another letter, except for words of 1, 2, 4 or 8 letters, which line up, since 1024 can be divided by those.

A surface with no word gets a character by brightness, from `.` to `@`. The numbers in `ramp` are ASCII codes less 32. The first, a space, is never used on a surface.

128, 129 and the `− 1` are the packing in [[crates/winter-render/src/media.rs#pack]].

## pixel
at: 149-179
sym: fn bayer(p: vec2i)
kind: runtime
concepts: media-rendering
hash: 110a1b0a0c05

One block. With `Media`'s colour at 0 it has four greens, like an old handheld console; at 1 it has the surface's own colour, each part of it rounded to a fifth. `bayer` is a fixed pattern of 4 × 4 thresholds that mixes two neighbouring tones into a chequered one between.

The dark outline compares *objects* only (`>> 8`), and only with the blocks to the left and above, so it's one block wide and not two.

## edge-at
at: 181-200
sym: fn edge_at(p: vec2i
kind: usage
concepts: finish-shader
hash: b6221c690e3c

The line finder of [[#shade]] for use elsewhere: 1 at an outline, 0.7 at a crease, 0 otherwise. You choose the reach, in samples. It's pickier about creases (about 41°). Shifting `p` a little by noise is all that the pencil does to make a line look drawn by hand.

## pencil
at: 202-243
sym: fn stroke(p: vec2f
kind: runtime
concepts: finish-shader
hash: c18bfe07ab43

`stroke` gives parallel strokes at an angle, wavering and of uneven pressure. `pencil` lays up to three over each other: one below a lightness of 0.92, a second across it below 0.55, a third below 0.3. The angle comes from the way the surface faces, in steps, so each side of a thing is hatched its own way.

Two shaken outlines, the second fainter, change five times a second (`floor(params.time * 5.0)`). If the game leaves `Scene::time` at 0, the drawing stands still.

## write-over
at: 245-259
sym: // Lines of text along the bottom
kind: usage
hash: ea2f3407c665
up: f3b6e610

`Scene::text`, up to 3 lines of 100 letters. A dot is one pixel for each 450 of the picture's height, in whole numbers, and a letter is 6 × 9 of those. So text is *relatively* larger at a height of 900 than at 899, and in a small screenshot long lines may run off the right edge.

It's worked out from the output pixel, after everything else, so neither ink nor supersampling touches it. A finish can't change it either.

The letters are in [[crates/winter-render/src/media.rs#font]].

## media
at: 261-285
sym: fn media(at: vec2i)
kind: runtime subgoals
concepts: media-rendering
hash: c1ee5334e2b2
up: 78827273

How one output pixel is drawn in media. Three checks, coarsest first:
1. **ASCII**: the screen is cut into letter cells of 6×9 dots. If the surface under the cell's *middle* is ASCII, the whole cell becomes one letter, from the surface's word or from brightness ([[crates/winter-render/src/media.rs#medium]]).
2. **Pixels**: otherwise, the screen is cut into 3×3-dot blocks. If the surface under the block's middle is pixels, the block becomes one flat, dithered colour.
3. **Pencil** (or plain): otherwise, each supersample is drawn in pencil strokes, or in its flat colour if the surface has no medium, and they're averaged. A plain sky is the background's colour, as the colour map is black there.

`medium_of(id)` is `id & 3`, undoing `Medium::with`. The sky has id 0 and takes `params.sky`, the medium the game chose for it. That number has 4 added (`MEDIA` in the renderer), which `& 3` takes off again.

Because each check looks only at the *middle* of its cell, the borders between media are stepped, not smooth. ASCII regions end on letter boundaries and pixel regions on block boundaries. That's the characteristic look of redraw's borders.

## behind-hole
at: 294-319
sym: // Light passing a black hole
kind: runtime
hash: c2aca1c003ae
up: f751036f

A black hole without any ray tracing: each pixel near it shows what's at another place in the *same picture*, by the lens formula in the comment. Inside its radius it's black, with a thin bright ring round it.

It only knows what is already on the screen. So near the picture's edge the bending is squeezed, and when the hole itself leaves the screen the effect fades out. Things nearer than the hole aren't bent.

A game sets it with [[crates/winter-render/src/scene.rs#hole]].

## finish
at: 321-333
sym: // FINISH
kind: usage
concepts: finish-shader
ask: activity:modify-poster
hash: 880e84d59ced

What a game replaces, and the smallest example of how: `pixel` is a pixel of the *output*, and the maps have `supersample` times as many each way. So go through `n × n` samples and take the mean. If you read only one, `textureLoad(color_map, pixel * n, 0)`, it works, with jagged edges.

Return linear colour; the texture format turns it into sRGB. Forget the `* n` and you see the top left quarter of the picture, twice as large.

## fs-main
at: 335-340
sym: @fragment
kind: runtime
concepts: finish-shader
hash: 78e9be0cfa9d

Media wins over a finish: with `Scene::media` set, `finish` is never called.

Notes on wool.wgsl: the finish, which turns flat colours into wool in window light.

## file
at: file
kind: overview subgoals
concepts: finish-shader tone-and-dye
hash: edf377681e22

The engine draws the scene into maps: colour, normal, id and depth. Then it asks `finish(pixel)` what each pixel should be. This file is that function and its helpers. It's pasted into the engine's own shader in place of the ink outlines ([[winter:crates/winter-render/src/ink.wgsl]]), so it can use what's defined there without a word: the maps, `params`, `random` and `smooth_noise`.

For each pixel, from the outside in:
1. [[#finish]]: how blurred is it here? Take samples to suit, average, and darken the corners.
2. [[#hairy]]: for a sharp sample, look a little to one side, for loose fibres.
3. [[#wool]]: colour one sample. What dye is it, how much light, what is it made of, how far away?
4. [[#place]] and [[#garden]]: helpers that find where a sample is in the world, and what is outside the window.

It draws no lines, casts no shadows and has no textures. All it has is what a pixel's maps say, and noise.

## tune
at: 3-7
sym: // tune[0]: the eye
kind: invariant pitfall
concepts: finish-shader
hash: b7c138bf6fd1
up: 4ed29a22

Sixteen numbers from the game, four at a time, packed by [[src/game.rs#view]]. They have no names on either side: this comment is the only contract. The finish needs the eye and direction because it isn't told where a pixel is in the world, and works that out ([[#place]]).

`tune[3].z`, the distance of the haze, does double duty. Above 200 it also means "this is the end" ([[#garden]]). The game passes 75 in play and 400 at the end. A foggier or clearer day past that limit would also make the window's shadow five times as large.

## constants
at: 9-13
sym: const NOTHING = 0u;
kind: invariant
hash: 5108aa41e3b9
up: 9c7657ca

The second copy of the list in [[src/look.rs#surfaces]]. There is no 1, for wool: `wool` tests for the others and what remains is wool. `surface != HARD` and `>= HARD` in this file rely on the order: label and wool below it, hard, glass and wood from it on. `NOTHING` isn't used, as the code writes `0u`.

## place
at: 31-43
sym: fn distance_at
kind: runtime
hash: 66f795471d00

From a pixel back to a point in the world. The depth map holds `near / distance`, so one division gives the distance. The direction is built from the camera's own axes and the tangent of half its angle of view.

`distance` here is measured straight ahead and not along the ray. `way` is made so that its part straight ahead is 1, and the two fit. The camera is never tilted sideways, so world up is enough to find its side.

## garden
at: 45-78
sym: // At the end the whole sill
kind: runtime
hash: 0e54fe020618
up: 63c1df51

What is behind the glass, and the light that comes through it.
- `garden` paints sky, leaves and round spots of sun, from noise, by where on the pane a point is. No picture is loaded.
- `panes` says how much light gets past the bars. It lays the window's pattern across the world at right angles to the light, so every surface gets a share that fits its place. It moves very slowly with the time, and **that is why patches of light drift over the land**. The real bars in [[src/look.rs#window]] have nothing to do with it.

`window_size` makes the pattern five times as large for the end, when all of the sill is in view.

## wool
at: 80-143
sym: fn wool(p: vec2i)
kind: subgoals runtime
concepts: tone-and-dye
ask: activity:predict-glow
hash: 9783638b141f

Colours one sample:
1. nothing there: the brown room behind;
2. **get the dye back** ([[concept:tone-and-dye]]): the colour comes multiplied by 0.36 or 1, and the alpha, which holds the light, tells which;
3. glass and labels return early, untouched by light;
4. light: this sample and four around it, averaged, so that hard shadow edges go soft. The nearer it is, the wider it looks;
5. sun through the panes, light from the air above, and warm light from the floor below. `late` turns it all from morning gold to evening blue;
6. what it's made of: wood has planks, grain and a gleam, wool has fibres and a halo where it turns away from you, and hard things a small bright spot;
7. haze with distance.

The label's distance is given as 0, which [[#finish]] takes for "always sharp".

## hairy
at: 145-157
sym: // Loose hairs: what is seen
kind: rationale
hash: b9e6d62deda1

The cheapest fuzz there is: instead of drawing fibres, take the colour of a pixel up to 1.6 cm to one side, chosen by fine noise. Inside a stitch it only adds grain. At an outline it makes bits of wool stick out over what's behind.

The noise goes by the place in the world and not on the screen, so the fuzz stays on the wool as the camera moves. It leaves out sky, labels, and hard things.

## blur-of
at: 159-163
sym: fn blur_of
kind: runtime
hash: 726af82ddd55
up: 4ed29a22

How far out of focus something is, as in a lens: by the difference of 1/distance from that of what's sharp. So what is near blurs fast and the far distance hardly changes. In play the sheep is what's sharp ([[src/game.rs#view]]). It makes the land look small and close, like something on a table (that is what it does; that it was meant so is inferred). It is limited to 9 pixels in a picture 900 high.

## finish
at: 165-203
sym: fn finish(pixel: vec2i)
kind: subgoals runtime
concepts: finish-shader
hash: 1374d12cdd36

The function that the engine calls.
1. Sharp here (blur under a pixel): average the `n × n` samples of the pixel, each through [[#hairy]].
2. Blurred: 14 samples on a spiral over the blur's disc. Two weights keep it clean. What is sharp and in front doesn't leak out into the blur behind it, and bright points count for more, so that spots of sun become round discs.
3. Labels return as they are.
4. Darken the corners, and roll bright colours off gently.

`pixel` is in pixels of the finished picture, and the maps are `n` (2) times as large each way. That is the reason for each `* n`.

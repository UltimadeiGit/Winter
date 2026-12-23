Notes on finish.wgsl: how the window gets its look.

## file
at: file
kind: overview subgoals
concepts: light-on-screen winter:finish-shader
hash: 0a153dbccc55
up: 4755ae19

Replaces the renderer's own last step ([[winter:crates/winter-render/src/ink.wgsl#finish]]). By now the scene has been drawn into maps: flat colour, normal, depth and object number for each pixel. This makes the picture from them.

One idea carries it: the picture of the window is on the screen already, so **light is looked up there** ([[concept:light-on-screen]]).

`finish` runs once for each pixel:
1. glow from the glass around ([[#bloom]]);
2. stone, if it is stone ([[#stone-kinds]], [[#floor]]);
3. glass, lead and the bird, for each sample in the pixel ([[#samples]]);
4. beams through the dust ([[#beams]]);
5. a halo round you, darker edges, and film-like tones ([[#tones]]).

A frame of 1600 × 900 took between 4 and 5 ms where this was measured, with the test in [[src/game.rs#speed-test]].

## kinds
at: 7-15
sym: const GLASS = 1u;
kind: invariant pitfall
hash: 2d92fc09c4fe
up: 4c962a20

What a pixel shows, as the low 8 bits of its object number. **The same nine numbers are in `mod surface`** in [[src/game.rs#surface]]. Nothing checks that they agree.

## sun
at: 17-18
sym: // The way sunlight travels
kind: invariant
concepts: light-on-screen
hash: e308f09b4dba
up: 0d7848ca

Written a second time in [[src/game.rs#constants]]. Rust uses it to lay the coloured light on the floor, and this file to find where a beam came from. If they differ, the beams no longer end in the pool of light.

## look
at: 20-45
sym: // Worked out once for each pixel
kind: usage invariant
concepts: light-on-screen
hash: 6620c6649174
up: 35a25e98

The camera again, from `params.tune`, as a finish isn't given the engine's own. `ray` goes from a pixel to a direction and `onto` from a place in the world to a pixel. They have to be each other's opposite, and both must match the camera in [[src/game.rs#view]].

What is in `tune`:

| | xyz | w |
|---|---|---|
| 0 | the eye | tangent of half the field of view |
| 1 | the way it looks | `day`: how much of the window is lit, 0 to 1 |
| 2 | x, y: you. z: the sun's x | the sun's y |
| 3 | your colour | how far the ending is, 0 to 1 |

## through
at: 49-55
sym: // What the window lets through
kind: runtime pitfall
concepts: light-on-screen
hash: 56cb9553605c
up: 0d7848ca

The colour on the screen at a pixel, taken as light. It works because stone is drawn black ([[src/game.rs#constants]]), so only glass gives any.

**Pitfall:** it knows only what is on the screen. A part of the window outside the picture sends no light. And whatever is in front of the window counts as glass in its own colour, the bird for one.

## sky
at: 57-66
sym: // The sky outside
kind: runtime
hash: 3566c11be9b4
up: 35a25e98

Brightness behind each place of the window: slow clouds, moving branches in the lower part, and a sun that climbs from height 6 to 27 as you light the window (`tune[2].zw`, from [[src/game.rs#view]]). It is why finished glass is never quite still.

## glass-at
at: 74-100
sym: // Bubbles caught in the glass
kind: runtime
concepts: light-on-screen
hash: 6223cabc80ce
up: 1bb5da0d

How bright this bit of glass is, with streaks, ripples and bubbles. `seed` and `own` come out of the normal, where [[src/glaze.rs#normal-channel]] put them: the pane's number turns the streaks, the chip's shifts the pattern.

The third number it gives is how near it is to you. [[#glass]] uses it to light up the glass around the bird.

## glass
at: 102-110
sym: fn glass(p: vec2i, here: vec3f)
kind: runtime
hash: 616962f22185

Splits the colour into how bright (`top`) and which (`pure`), and raises `pure` to a power. Where glass is thick the power is higher, so the weaker parts of the colour go first and it looks deeper instead of darker.

## lead
at: 112-121
sym: fn lead(p: vec2i, bloom
kind: runtime
concepts: lead-life
hash: bdf3f4573f0a
up: 5961fb57

Nearly black, with a shine, some glow from the glass beside it, and heat. The heat is in the flat colour: cold lead is 0.012 ([[src/glaze.rs#strip]]), and whatever is above 0.02 counts as hot.

## stone-kinds
at: 123-144
sym: // Light that has come through
kind: runtime
concepts: light-on-screen
hash: c9598c762bfd

`sunlit` goes back along the sun from a place in the room to where its light came through the window, looks at six pixels around there, and takes the average. Columns are lit this way. Walls are lit by glow alone, and the floor by another way ([[#floor]]).

`stone` draws the blocks and their joints. Every second row is moved by half a block.

## bloom
at: 155-179
sym: // Glow from the glass around
kind: runtime
hash: 0c693ca4f022

44 looks around the pixel, in a spiral turned by a random angle. `bloom` is the glow from near by and `wide` from up to 210 pixels away (at 1080 high). The 20 looks after that count how much *lead* is near, for the dark edge that paint and dirt leave on real glass.

The random turn trades bands for fine grain. It changes with time, so it doesn't stand still on the picture.

## floor
at: 200-223
sym: } else {
kind: runtime rationale
concepts: light-on-screen
hash: 5b21ebff437f
up: ac7429c3

The pool of light isn't worked out here. It is the window's own mesh, laid on the floor by [[src/game.rs#draw]] as a surface of kind `POOL`, and this blurs it, more the further it is from the wall. As it's the same mesh, a crack shows on the floor in the same frame.

`mirror` is the reflection of the window in the polished floor, again looked up on the screen.

## samples
at: 226-249
sym: // Glass is much the same
kind: runtime rationale
hash: 1debfb4b2808

A pixel is 2 × 2 samples. Edges need all four, but the costly part of glass is done for the first glass sample only, and used for the rest. Stone was done once, above.

Kind 0 is where nothing was drawn at all.

## beams
at: 251-267
sym: // Beams: dust in front
kind: runtime
concepts: light-on-screen
hash: fe7a7d5b71f3

Walks 32 steps along the view, and at each asks which light would hit a speck of dust there, through the same look at the screen as [[#stone-kinds]]. Steps are closer together near the window.

It gets stronger with `day` and most of all at the end, so the beams are part of your reward.

## tones
at: 269-280
sym: // A halo around you
kind: runtime
hash: ced8cc3a8289

`scale` turns pixels into metres at the window, so the halo is as large in the wide view as near by.

The last step makes very bright light a little paler, as film does. Doing it to each of red, green and blue alone would turn bright red orange. Doing it to the brightest and scaling the others keeps the hue. This mixes the two, 45 to 55.

Notes on the surface shader: where things are, and how much light they get.

## file
at: file
kind: overview subgoals
concepts: media-rendering finish-shader wash
hash: 81b80b5a606f

Draws every instance into the maps that [[crates/winter-render/src/ink.wgsl]] makes the picture from. For each vertex: where is it now ([[#place]]), and where on the screen ([[#seen]])? For each pixel: how much light ([[#lit]], [[#lamplight]]), how does that look ([[#surface]]), and what is seen through it if it's a window ([[#seen-through]])?

A game can replace one function, [[#surface]]. No normal map, no texture and no material can be found here: a surface has a colour, and that's all.

Washes have their own pair of small shaders ([[#wash]]), and shadows a vertex shader with nothing after it.

## globals
at: 1-17
sym: struct Globals {
kind: invariant
hash: f253b166a654
up: 117cc22f

The other half of `struct Globals` in [[crates/winter-render/src/renderer.rs#globals]]. Order and size have to match, and the 3 and the 8 are `MAX_WINDOWS` and `MAX_LAMPS` written once more. If you raise one in Rust, raise it here, and in the loop of [[#lamplight]] too. A fourth window also needs a texture, a binding and a `case`.

Your own `surface` may read all of it, `globals.time` above all. It can't read `Scene::tune`, which only the ink pass gets.

## input
at: 27-45
sym: struct Input {
kind: invariant
hash: 832a00d9ca1a
up: 97d103a9

One vertex, one instance and one motion. The locations are given out in [[crates/winter-render/src/renderer.rs#vertex-buffers]]. The fourth numbers are used for other things: `to.w` is the start, `leaves.w` the duration, `arrives.w` and `end_normal.w` are `across` and `along` ([[crates/winter-render/src/mesh.rs#motion]]).

## place
at: 47-64
sym: // The same as Motion::at in mesh.rs.
kind: invariant runtime
concepts: path-in-time
ask: activity:trace-path
hash: 55149c941137
up: 81a9f305

The cubic of [[crates/winter-render/src/mesh.rs#motion-at]], for the GPU. The comment is the only thing that keeps the two together, so change both or neither.

A duration of 0 means that the vertex stays. All still meshes go this way, reading zeros.

The normal takes a simpler road: a straight blend from the first to the last, held at both ends. It doesn't follow the bends in between, so a surface that swings a lot during one path is lit a little wrongly halfway.

## seen
at: 87-97
sym: fn seen(in: Input)
kind: rationale
hash: 6dc747155273

Under a scale that differs by axis, normals can't go through the same matrix as points: squash a ball flat, and its normals would lean the wrong way. The usual cure is the inverse transpose. The cofactor matrix used here points the same way and needs three cross products and no inverse. It isn't of length 1, which [[#fs-main]] sees to.

The alpha of the colour becomes the greater of the instance's and the vertex's glow.

## lit
at: 99-105
sym: fn lit(world: vec3f
kind: runtime
hash: 7744d89c61b4
up: 5cb08933

Is this point in the sun: 1 or 0, never between, as soft edges would spoil the flat tones. The point is first moved 3 cm along its normal. Otherwise a surface would shade itself in stripes, because each dot of the shadow map covers more than a point. The price is that something thinner than about 3 cm may not shade what it lies on.

Outside the map everything is lit. If shadows end at a line in the distance, that's the edge of `Scene::shadows` ([[crates/winter-render/src/scene.rs#scene-struct]]).

## lamplight
at: 107-120
sym: fn lamplight(world: vec3f
kind: usage pitfall
hash: d249f1cb664f

The brightest lamp counts and they aren't added up, so two lamps side by side don't make a hotter spot between them. Light falls off in a straight line to nothing at the lamp's reach.

**Lamps cast no shadows** and shine through walls. All lamps of a scene share one colour, `Scene::lamp_color`.

`MAX_LAMPS` is the 8 in the loop ([[#globals]]).

## seen-through
at: 122-138
sym: // What a window shows here.
kind: rationale
concepts: window
hash: 9139ac1a5f31
up: 1eb8eac1

The view through the window was drawn as big as the screen, from the matching place ([[crates/winter-render/src/renderer.rs#views]]). So a window looks its picture up at *its own pixel*. There are no texture coordinates, and the window's mesh may have any shape: a round lens is just a round mesh.

Ripples shift the place where it's looked up, less so further away. Near the edge of the screen they can reach past the picture, and then the edge pixel is repeated.

## surface-input
at: 140-151
sym: // A point of a surface, before it is lit.
kind: usage
concepts: finish-shader
hash: d36ed14a4e52
up: cd25e456

What your own `surface` is given. `s.color` is instance × vertex, linear; `s.id >> 8` is the object and `s.id & 255` the surface; `s.pixel` counts supersamples. `s.mark` is 0 on any mesh without motions, and on every skin ([[crates/winter-mesh/src/skin.rs#read]]).

## surface
at: 153-166
sym: // SURFACE
kind: usage runtime
concepts: finish-shader
hash: b2bf3f9d5803
up: 251f8361

The look of the engine in six statements. Light is made into three flat tones: full (1.0) when the surface faces the sun within about 45°, half (0.36) to about 84°, and shadow (0.05) beyond, or where something stands in the way. Lamps have two tones of their own, 0.3 and 0.85, times their colour, and the brighter of sun and lamp wins, colour by colour.

What a replacement must return: the colour, linear, and in alpha **how much light there is before it was made flat**, from 0 to 1. A finish such as a halftone reads that from the colour map. If you've no use for it, return 1.

The two comment lines around it are where the text is cut ([[crates/winter-render/src/renderer.rs#with-own]]). [[crease:src/main.rs]] brings its own, for paper.

## wash
at: 171-184
sym: // For washes, whose vertices say
kind: runtime
concepts: wash
ask: activity:predict-wash
hash: 4e11d071894a
up: ff0fcab6

Cover = vertex alpha × strength, and no light at all: a wash looks the same in sun and shadow, though what's under it doesn't. The graphics card does the blending ([[crates/winter-render/src/renderer.rs#surface-pipelines]]).

A game's own `surface` isn't used for washes, and the windows' planes still cut them.

## fs-main
at: 186-200
sym: @fragment
kind: runtime
concepts: window
hash: 2e912bd7c3e8

- **A missing normal** (length 0) is replaced by the triangle's own, worked out from how the place changes from one pixel to the next. In a mirror image that comes out the wrong way round, and `to_light.w` puts it right.
- **The back of a face** has its normal turned round, so a sheet is lit properly from both sides.
- **`dpdx` and `dpdy`** compare neighbouring pixels, so they stand before the `discard`, while all of them are surely there. (Inferred, and perhaps only caution: WGSL says that a discarded pixel goes on as a helper for its neighbours.)
- **A window** mixes its view over the lit colour, by how strongly it shows. Seen from inside another view it stays plain (`windows_open`).

Notes on flat pictures: sprites, lamps, and what is over them.

## file
at: file
kind: overview subgoals
concepts: flat-picture
hash: 85beb3735ade

A second renderer, for 2D. None of the demos is drawn with it. The first quarter of the file is what a game fills in: `Flat`, with its [[#picture|pictures]], [[#sprite|sprites]], [[#flat-lamp|lamps]] and [[#over|things on top]]. The rest is about the GPU.

A frame, in [[#passes]]:
1. paint all sprites into a small picture, along with which way each pixel faces and what casts shadows;
2. work out for every pixel how far the nearest caster is;
3. light the small picture;
4. enlarge it to the screen;
5. draw what lies over everything, at full sharpness.

All five are shaders in [[crates/winter-render/src/flat.wgsl]]. Nothing is shared with the 3D side except the `Gpu` and the output, so `Settings`, `text`, `tune` and a finish do nothing here.

## limits
at: 12-26
sym: /// The most lamps that can light
kind: invariant
hash: f8c53d224a7e

`MAX_FLAT_LAMPS` is written again in the shader as `array<Lamp, 32>`. Lamps after the 32nd are left out silently, so put the important ones first (tried: number 33 gives no light).

`MARGIN` is one pixel more on each side, no more than is needed for [[#whole-pixels]]. More is added, in steps of 64 (`MORE`) up to 256 (`FAR`), while a lamp off the screen needs it: see [[#flat-lamp]].

## picture
at: 34-55
sym: /// An 8-bit image, from the top left.
kind: usage
concepts: flat-picture
hash: 08168b263b21

Four bytes a pixel, sRGB, first row at the *top*. `part` in a sprite counts the same way, though the world's y goes up.

With no `normals`, the picture gets level ones on the sheet (`LEVEL`). They can't be left as zeros: in a normal map 128 means level, and 0 means *facing down and left*.

`Picture::white()` with a tint or an `Over::color` does for any plain rectangle.

## sprite
at: 60-115
sym: /// Part of a picture, somewhere in the world.
kind: usage pitfall
concepts: flat-picture
hash: 147e990d0978

Four corners in world units, so a sprite can be turned, squashed or leaned at will. `Flat::sprite` makes one at its natural size.

- **`tint` is added, not multiplied**, unlike in most engines. `Vec3::ZERO` changes nothing, `splat(1.0)` is a white flash, and `splat(-1.0)` makes a black silhouette. To dim something use light, or `alpha`.
- `edges` gives a rim of light on the side towards a lamp, and darkens the rest to three quarters, even when there's no lamp near.
- `bumps` lights it by its normals.
- `shadow` makes it cast one. With `alpha` 0 it does so unseen, which is how a wall can have a shadow of another shape than its picture.

The order in the list is the order of painting. Nothing sorts them for you.

`corners` go bottom left, bottom right, top left, top right: a Z, not a circle.

## over
at: 117-159
sym: /// Part of a picture that lies over
kind: usage
concepts: flat-picture
hash: d4183f50fabe

Hearts, letters, menus. It isn't lit, isn't in the small picture, and doesn't move with the camera. The place is `anchor` (−1 to 1 over the screen) plus `corners` in units of which `over_height` fit the screen's height. So something anchored at (−1, 1) stays in the top left corner on any shape of screen.

- `color` is *multiplied* here, unlike a sprite's `tint`. `Over::new` takes the sprite's picture, part and corners, and drops its tint and alpha.
- `smooth: false` keeps art pixels square; `true` is for pictures that are shown smaller than they are.
- `mask` shows it only where another picture is solid, for a bar that empties inside a frame of odd shape.

## vignette
at: 161-173
sym: /// A colour that comes in
kind: usage
hash: 920f6f57c2ec
up: 4ca112ee

`begins` and `ends` are distances from the middle in heights of the screen. A wide screen's corners are about 1 away, its top and bottom 0.5. `seed` moves the grain: change it now and then for a flicker, leave it for a still picture.

It's drawn in [[crates/winter-render/src/flat.wgsl#enlarge]].

## flat-lamp
at: 175-185
sym: #[derive(Clone, Copy, Debug)]
kind: usage rationale
concepts: flat-picture
hash: b6e3e2ef2f32
up: 9085a43e

Light falls off as the square of what is left of the range, so at half of `range` a quarter remains. `radius: Some(0.0)` gives hard shadows, a larger one softer, and **`None` gives none**: the light goes through walls. Lamps without shadows are far cheaper ([[crates/winter-render/src/flat.wgsl#reaches]]).

**Walls off the screen cast shadows too.** Shadows are worked out from the small picture, so it's painted wider while a lamp past its edge lights what is seen: `beyond` finds how far off the furthest such lamp is, as whatever is in the way lies between it and the screen. Only the part that may be seen is then lit. With all lamps on the screen, or none that casts shadows, it costs nothing. In a crowded scene (400 walls, 8 lamps, 480 × 270) a frame took 0.50 ms, 0.69 with lamps 120 pixels off and 0.96 with 250. Past 256 pixels a wall isn't looked for, so a lamp whose `range` is longer than that can still shine through one far off the screen.

## flat-struct
at: 187-232
sym: #[derive(Clone, Debug)]
kind: usage pitfall
hash: 8e91bbc8e497
up: b4bbc6fe

`height` and `pixels_per_unit` say how fine the picture is: at 270 and 100 the screen is 2.7 units high. Colours aren't shown quite as painted:
- **strong colours are toned down**, and faint ones made a little stronger, even in plain full light ([[crates/winter-render/src/flat.wgsl#light]]);
- the default `contrast` of 0.1 makes dark things darker (128 becomes 121), and must stay below 1.

`zoom` enlarges the finished small picture and shows less of it. Values under 1 count as 1, as there's nothing painted further out (tried with 0.5). To see more, raise `height`.

`ambient` is white by default, so without lamps everything can be seen. For a dark cave set it near zero.

## pictures
at: 234-256
sym: impl Flat {
kind: usage pitfall
concepts: flat-picture
hash: 5094d31af36b

Pictures are added once and kept from frame to frame, as meshes are in a scene. Each is behind an `Arc`, and the renderer tells by the pointer whether it's still the same.

**Pitfall:** adding or replacing *one* sends *all* of them again ([[#sheet]]). Do it when a level loads, not every frame.

## raw
at: 258-310
sym: struct RawLamp {
kind: invariant
hash: 4a1a4329e1ca
up: 377ea572

The structs of [[crates/winter-render/src/flat.wgsl#view]] in Rust. As everywhere in this crate, only care keeps them the same. A `vec3f` is followed by one number each time because WGSL would leave a gap there otherwise.

## new
at: 386-596
sym: impl FlatRenderer {
kind: runtime
hash: e904be312265
up: 9bb33855

Seven pipelines from one shader file. Unlike in [[crates/winter-render/src/renderer.rs#ink-pipeline]], every layout is written out by hand, because it matters which textures may be *filtered*: `SEED` has 32-bit floats, which many cards can't smooth.

Sprites are painted into three pictures at once. Colour and normal are blended by alpha. Casters keep the *greatest* value, so nothing painted later can rub out a shadow.

The steps of the flood never change, so they are written once, here.

## update
at: 598-670
sym: pub fn update(&mut self
kind: runtime
hash: 6ab6f4fec478
up: 66aebb4a

Every sprite is sent again each frame, which for a few thousand is nothing. The three switches of a sprite go into one number, bits 1, 2 and 4, which are `EDGES`, `BUMPS` and `CASTS` in [[crates/winter-render/src/flat.wgsl#sprites]].

## whole-pixels
at: 672-697
sym: pub fn draw(&mut self
kind: rationale invariant
hash: 753e987a72d0
up: 4ca112ee

If the view moved by a third of a pixel, each sprite's edge would fall on other pixels than before, and still things would shimmer. So the small picture is always painted at a *whole* number of pixels, and what is left over (`rest`) shifts it as it's enlarged. The margin of one pixel is there for that shift, and what [[#flat-lamp]] adds is whole pixels, so it changes nothing here. A test checks that one pixel stays exactly as large and bright (`still_things_stay_sharp_as_the_view_moves`).

A *sprite* that moves by part of a pixel does still snap from pixel to pixel, as in the old games.

The shift is undone in [[crates/winter-render/src/flat.wgsl#enlarge]].

## passes
at: 700-778
sym: let mut encoder = gpu.device
kind: runtime subgoals
hash: e69989e2cbc0

The order of [[#file]]. The flood is the odd one: about nine full-screen passes for a small picture, each reading what the last one wrote, so two textures take turns (`last`, `next`). It's skipped if no lamp casts shadows. Then `field` holds old values, and that's harmless because nobody reads it.

The pictures are larger than what is shown when walls stand just outside: `beyond` says by how much, so that those throw their shadows in. Only the part that may be seen is lit (`seen`).

## sheet
at: 803-883
sym: impl Sheet {
kind: runtime
hash: efdfb6990133

All pictures on one texture, so that all sprites can be drawn in one call whatever they show. That is what lets the list's order be the order of painting. They're put in rows, the tallest first: simple, and it wastes little when sizes are alike.

It's at least 1024 wide and as high as it needs to be. Graphics cards have a limit, often 8192 or 16384, and nothing here checks it.

There's no gap between neighbours. The shader takes care never to read past a part's edge.

What sends it all again is in [[#pictures]].

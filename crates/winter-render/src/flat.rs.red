Notes on flat pictures: sprites, lamps, and what is over them.

## file
at: file
kind: overview subgoals
concepts: flat-picture
hash: c056790f7a25
up: 11b43e2b

A second renderer, for 2D. None of the demos is drawn with it. The first quarter of the file is what a game fills in: `Flat`, with its [[#picture|pictures]], [[#sprite|sprites]], [[#flat-lamp|lamps]], [[#over|things on top]] and [[#effects|shaders of its own]]. The rest is about the GPU.

A frame, in [[#passes]]:
1. paint all sprites into a small picture, along with which way each pixel faces and what casts shadows, with the game's lit effects in their places among them;
2. work out for every pixel how far the nearest caster is;
3. light the small picture;
4. add what glows, sprites and effects, to the lit picture;
5. enlarge it to the screen;
6. draw what lies over everything, at full sharpness.

Step 6 is also all of an *overlay* on a 3D scene: `update_over` and `draw_overlay` run it alone ([[#update-over]], [[crates/winter-render/src/scene.rs#overlay]]).

The renderer's own shaders are in [[crates/winter-render/src/flat.wgsl]]; a game's come in through [[#effects]]. Nothing is shared with the 3D side except the `Gpu` and the output, so `Settings`, `text`, `tune` and a finish do nothing here: an effect is the flat renderer's way to a shader of your own.

## limits
at: 12-26
sym: /// The most lamps that can light
kind: invariant
hash: f8c53d224a7e

`MAX_FLAT_LAMPS` is written again in the shader as `array<Lamp, 32>`. Lamps after the 32nd are left out silently, so put the important ones first (tried: number 33 gives no light).

`MARGIN` is one pixel more on each side, no more than is needed for [[#whole-pixels]]. More is added, in steps of 64 (`MORE`) up to 256 (`FAR`), while a lamp off the screen needs it: see [[#flat-lamp]].

## picture
at: 37-58
sym: /// An 8-bit image, from the top left.
kind: usage
concepts: flat-picture
hash: 08168b263b21

Four bytes a pixel, sRGB, first row at the *top*. `part` in a sprite counts the same way, though the world's y goes up.

With no `normals`, the picture gets level ones on the sheet (`LEVEL`). They can't be left as zeros: in a normal map 128 means level, and 0 means *facing down and left*.

`Picture::white()` with a tint or an `Over::color` does for any plain rectangle.

## sprite
at: 63-118
sym: /// Part of a picture, somewhere in the world.
kind: usage pitfall
concepts: flat-picture
hash: a9be92cc40b4
up: 082593a8

Four corners in world units, so a sprite can be turned, squashed or leaned at will. `Flat::sprite` makes one at its natural size.

- **`tint` is added, not multiplied**, unlike in most engines. `Vec3::ZERO` changes nothing, `splat(1.0)` is a white flash, and `splat(-1.0)` makes a black silhouette. To dim something use light, or `alpha`.
- **`shade` is multiplied**, before `tint` is added. `Vec3::ONE` changes nothing. It is the way to recolour pixel art: black outlines stay black, where any `tint` above 0 turns them grey (tried, when a game wanted a kind of enemy a little yellower than another).
- `edges` gives a rim of light on the side towards a lamp, and darkens the rest to three quarters, even when there's no lamp near.
- `bumps` lights it by its normals.
- `shadow` makes it cast one. With `alpha` 0 it does so unseen, which is how a wall can have a shadow of another shape than its picture.

The order in the list is the order of painting. Nothing sorts them for you.

`corners` go bottom left, bottom right, top left, top right: a Z, not a circle.

`glow` takes a sprite out of the painting and adds it after lighting ([[#passes]]): lamps don't touch it, darkness doesn't hide it, and it adds to what is behind it instead of covering it. Glowing sprites keep their order among themselves, but all of them come after every lit one.

`unlit` is the other way out of the light: the sprite is painted among the others and covers what is behind it, but the light pass leaves its pixels in their own colours, with only the view's contrast ([[crates/winter-render/src/flat.wgsl#light]]). Reach for it when a small thing must read the same in any room, such as a pickup; `glow` would lose its dark outline, since it only adds. Whatever is painted over it later is lit again, because it writes its own mark.

## over
at: 132-174
sym: /// Part of a picture that lies over
kind: usage
concepts: flat-picture
hash: 2e7eee066463
up: 11b43e2b

Hearts, letters, menus. It isn't lit, isn't in the small picture, and doesn't move with the camera. The place is `anchor` (−1 to 1 over the screen) plus `corners` in units of which `over_height` fit the screen's height. So something anchored at (−1, 1) stays in the top left corner on any shape of screen.

- `color` is *multiplied* here, unlike a sprite's `tint`. `Over::new` takes the sprite's picture, part and corners, and drops its tint and alpha.
- `smooth: false` keeps art pixels square; `true` is for pictures that are shown smaller than they are.
- `mask` shows it only where another picture is solid, for a bar that empties inside a frame of odd shape.
- `Over::line` makes a stroke: the corners of a quad `width` wide round the segment, with the picture's part stretched from `start` to `end`. Of a 1 × 1 white picture that's a plain line, and a rectangle is simply `Over::new` of a sprite of it. There is no smoothing at the edges of a quad, so thin slanted lines have steps, about as much as the 3D side's without supersampling (seen in the test's picture, not measured).

The same `Over`s go over a 3D scene through `Scene::overlay` ([[crates/winter-render/src/scene.rs#overlay]]).

## vignette
at: 191-203
sym: /// A colour that comes in
kind: usage
hash: 920f6f57c2ec
up: 4ca112ee

`begins` and `ends` are distances from the middle in heights of the screen. A wide screen's corners are about 1 away, its top and bottom 0.5. `seed` moves the grain: change it now and then for a flicker, leave it for a still picture.

It's drawn in [[crates/winter-render/src/flat.wgsl#enlarge]].

## flat-lamp
at: 205-215
sym: #[derive(Clone, Copy, Debug)]
kind: usage rationale
concepts: flat-picture
hash: b6e3e2ef2f32
up: 9085a43e

Light falls off as the square of what is left of the range, so at half of `range` a quarter remains. `radius: Some(0.0)` gives hard shadows, a larger one softer, and **`None` gives none**: the light goes through walls. Lamps without shadows are far cheaper ([[crates/winter-render/src/flat.wgsl#reaches]]).

**Walls off the screen cast shadows too.** Shadows are worked out from the small picture, so it's painted wider while a lamp past its edge lights what is seen: `beyond` finds how far off the furthest such lamp is, as whatever is in the way lies between it and the screen. Only the part that may be seen is then lit. With all lamps on the screen, or none that casts shadows, it costs nothing. In a crowded scene (400 walls, 8 lamps, 480 × 270) a frame took 0.50 ms, 0.69 with lamps 120 pixels off and 0.96 with 250. Past 256 pixels a wall isn't looked for, so a lamp whose `range` is longer than that can still shine through one far off the screen.

## flat-struct
at: 270-315
sym: #[derive(Clone, Debug)]
kind: usage pitfall
hash: 0ec05363f5b6
up: 082593a8

`height` and `pixels_per_unit` say how fine the picture is: at 270 and 100 the screen is 2.7 units high. Colours aren't shown quite as painted:
- **strong colours are toned down**, and faint ones made a little stronger, even in plain full light ([[crates/winter-render/src/flat.wgsl#light]]), except on an `unlit` sprite;
- the default `contrast` of 0.1 makes dark things darker (128 becomes 121), and must stay below 1.

`zoom` enlarges the finished small picture and shows less of it. Values under 1 count as 1, as there's nothing painted further out (tried with 0.5). To see more, raise `height`.

`ambient` is white by default, so without lamps everything can be seen. For a dark cave set it near zero.

`effects` is filled in each frame, like `sprites`; the shaders and grids it names are kept from frame to frame, like pictures ([[#effects]]).

## pictures
at: 324-346
sym: impl Flat {
kind: usage pitfall
concepts: flat-picture
hash: ec46d68b9f43

Pictures are added once and kept from frame to frame, as meshes are in a scene. Each is behind an `Arc`, and the renderer tells by the pointer whether it's still the same.

**Pitfall:** adding or replacing *one* sends *all* of them again ([[#sheet]]). Do it when a level loads, not every frame. For something that changes every frame, use a [[#effects|grid]]: replacing one sends only its own cells.

## raw
at: 374-426
sym: struct RawLamp {
kind: invariant
hash: 8aec8648f6f2
up: 0e7951bb

The structs of [[crates/winter-render/src/flat_view.wgsl#view]] in Rust. As everywhere in this crate, only care keeps them the same. A `vec3f` is followed by one number each time because WGSL would leave a gap there otherwise. `RawSprite` is read by `vs_sprite` as instance attributes in the order of its fields (locations 0 to 5 in [[crates/winter-render/src/flat.wgsl#sprites]]), so a new field goes in all three places: the struct, `vertex_attr_array` in [[#new]], and the shader.

## new
at: 538-748
sym: impl FlatRenderer {
kind: runtime
hash: 9d444631e727
up: 9bb33855

Eight pipelines from one shader file, and two more for each of the game's shaders as they first appear ([[#effect-pipelines]]). Unlike in [[crates/winter-render/src/renderer.rs#ink-pipeline]], every layout is written out by hand, because it matters which textures may be *filtered*: `SEED` has 32-bit floats, which many cards can't smooth.

Sprites are painted into three pictures at once. Colour and normal are blended by alpha. Casters keep the *greatest* value, so nothing painted later can rub out a shadow.

The steps of the flood never change, so they are written once, here.

## update
at: 795-867
sym: pub fn update(&mut self
kind: runtime
hash: 39c874e718a0
up: f4ee6c5b

Pictures and `Over`s are brought up to date first, by [[#update-over]]. Every sprite is sent again each frame, which for a few thousand is nothing. Lit sprites go first in the buffer and glowing ones after, so each pass draws one range of it. `shade` travels as a fifth vector of four, the last of which is unused. The four switches of a sprite go into one number, bits 1, 2, 4 and 8, which are `EDGES`, `BUMPS`, `CASTS` and `UNLIT` in [[crates/winter-render/src/flat.wgsl#sprites]].

## whole-pixels
at: 960-985
sym: pub fn draw(&mut self
kind: rationale invariant
hash: 753e987a72d0
up: 4ca112ee

If the view moved by a third of a pixel, each sprite's edge would fall on other pixels than before, and still things would shimmer. So the small picture is always painted at a *whole* number of pixels, and what is left over (`rest`) shifts it as it's enlarged. The margin of one pixel is there for that shift, and what [[#flat-lamp]] adds is whole pixels, so it changes nothing here. A test checks that one pixel stays exactly as large and bright (`still_things_stay_sharp_as_the_view_moves`).

A *sprite* that moves by part of a pixel does still snap from pixel to pixel, as in the old games.

The shift is undone in [[crates/winter-render/src/flat.wgsl#enlarge]].

## passes
at: 988-1066
sym: let mut encoder = gpu.device
kind: runtime subgoals
hash: 3fa1854d6787

The order of [[#file]]. The flood is the odd one: about nine full-screen passes for a small picture, each reading what the last one wrote, so two textures take turns (`last`, `next`). It's skipped if no lamp casts shadows. Then `field` holds old values, and that's harmless because nobody reads it.

The sprites' pass and the glowing pass both go through `draw_among`, which breaks the instanced draw of sprites at each effect's place ([[#draw-among]]).

The pictures are larger than what is shown when walls stand just outside: `beyond` says by how much, so that those throw their shadows in. Only the part that may be seen is lit (`seen`).

## sheet
at: 1179-1259
sym: impl Sheet {
kind: runtime
hash: f141d81b73e0

All pictures on one texture, so that all sprites can be drawn in one call whatever they show. That is what lets the list's order be the order of painting. They're put in rows, the tallest first: simple, and it wastes little when sizes are alike.

It's at least 1024 wide, or as wide as the widest picture, and as high as it needs to be. Graphics cards have a limit, often 8192, 16384 or 32768, which [[#arrange]] keeps to as long as everything can fit.

There's no gap between neighbours. The shader takes care never to read past a part's edge.

What sends it all again is in [[#pictures]].

## arrange
sym: fn arrange(
kind: rationale pitfall

Before this (until 1 January 2027) the sheet only grew downwards. With enough pictures a game then stopped at the start, with a validation error of wgpu, on any card that takes no texture as high as that. Limits differ between cards, so it can run where the pictures are made and not elsewhere (inferred).

It only gets wider once it has to, and by doubling, so a small game keeps its small sheet and a large one is arranged a few times at most, which is numbers only.

**Pitfall:** if even the widest sheet is too high, it is returned as it is, and making the texture fails with that error. Then it takes a second sheet, which [[#sheet]] says why there is none of.

## effects
at: 217-268
sym: pub struct ShaderId(u32);
kind: usage pitfall rationale
concepts: flat-picture
hash: 7b528ebf4c24

A game's own look, for what sprites can't do well: water from a simulation, glowing rings, heat haze. It replaced drawing such things as thousands of tinted one-pixel sprites, and writing a picture every frame, which sends the whole sheet again ([[#pictures]]).

A **shader** is added once (`add_shader`) and compiled the first time an effect uses it. A **grid** is four bytes a cell, sampled smoothly, and replacing it sends only it (`set_grid`). Each frame the game lists its **effects**: which shader, which grid, the rectangle of the world it covers, eight numbers (the time, say), and `after`, how many sprites are drawn before it.

```rust
let water = flat.add_shader("fn effect(at: vec2f) -> vec4f { let d = grid_at(at).r; return vec4f(0.2, 0.4, 0.8, d); }");
let depth = flat.add_grid(Grid { width, height, cells });
let mut e = Effect::new(water, low, high, floor_sprites);
e.grid = Some(depth);
flat.effects.push(e);
```

- **A lit effect is painted among the sprites**, blended by its alpha, facing the viewer and casting no shadow, so lamps light it as they light the floor. **A glowing one** (`glow`) is added after lighting, like a glowing [[#sprite]].
- **A shader that doesn't compile panics** when it's first drawn, with wgpu's message. The names `effect_numbers`, `grid`, `grid_sampler`, `grid_at`, `grid_cell`, `grid_size` and `number`, and everything in [[crates/winter-render/src/flat_view.wgsl]], are taken.
- At most `MAX_EFFECTS` (64) a frame; the rest are left out, as lamps past the 32nd are ([[#limits]]).
- The effect covers only its rectangle, and every pixel of it runs the shader, so keep rectangles to what's needed.

## effect-pipelines
at: 1433-1521
sym: fn effect_pipelines(
kind: runtime invariant
hash: 769b91519f9f

A game's code is put between [[crates/winter-render/src/flat_view.wgsl]] and [[crates/winter-render/src/flat_effect.wgsl]], where the latter says `// GAME`, and made into two pipelines: one that paints into the three pictures of the sprites' pass, with the same blending as sprites, and one that adds into the lit picture. They must agree with the targets of [[#new]] and the glowing pass in [[#passes]], format for format, or wgpu refuses the pass.

The grids' bind groups each hold the one buffer of effect numbers, at a dynamic offset of 256 bytes per effect, so that buffer is made at its full size (`MAX_EFFECTS`) once and never replaced. Replacing it would mean making every grid's group again.

## draw-among
at: 1524-1550
sym: fn draw_among<
kind: runtime
hash: 82a60fb1ca77

Sprites are one instanced draw; effects need their own pipelines. So a pass draws the sprites up to each effect's place, the effect, and on. `before` counts only sprites of the same kind (lit or glowing) as the effect, worked out in `update_effects` from `after`, which counts all of them. With no effects it's the one draw it always was.

## update-over
at: 851-885
sym: /// Only what lies over everything
kind: runtime rationale
concepts: flat-picture
hash: 917d3d597afe
up: 68adab25

The part of [[#update]] that the last pass needs: the sheet of pictures and the `Over`s. It was split out so that an overlay on a 3D scene can use it without a single sprite, lamp or effect being looked at ([[crates/winter-render/src/renderer.rs#overlay]]). It also sets `over_height`, which is all of [[#update]]'s `Shown` that [[#draw-overlay]] reads.

An overlay's `FlatRenderer` still makes all its pipelines in [[#new]], which costs a little once, when the first scene with an overlay comes.

## draw-overlay
at: 1111-1149
sym: /// Draws only what lies over everything
kind: runtime invariant
concepts: flat-picture
hash: ef101d57deb1

`draw_over` is the one pass, shared by a flat scene's own frame ([[#passes]]) and an overlay. It loads what `output` holds and blends on top, so it must come after the picture under it has been submitted, or in the same encoder after it.

`draw_overlay` runs it alone with a command buffer of its own, after the 3D renderer has submitted its frame. `vs_over` reads nothing of the view but `half`, half the screen in `over_height` units ([[crates/winter-render/src/flat.wgsl]]), so that is all it sets; the rest of the view buffer stays zero and is never read. It does nothing when there are no `Over`s.

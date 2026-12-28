Notes on the renderer: from a scene to a picture.

## file
at: file
kind: overview subgoals
concepts: window media-rendering finish-shader
hash: afd7ca1e69a9

Draws a scene in three passes:
1. **Shadow**: the scene as the light sees it, depth only.
2. **Surfaces**: every instance, lit in flat tones, into four maps: colour, normal, id and depth ([[crates/winter-render/src/scene.wgsl]]).
3. **Ink**: one triangle over the whole picture, which reads the maps and makes the final colours ([[crates/winter-render/src/ink.wgsl]]).

Each window in the scene is another round of 2 and 3 into a texture, done before the main view that shows it.

Keeping four maps instead of one colour is the design decision that all else follows from. Lines, media and a game's own finish all need to know *what* is at a pixel.

The file has three parts. [[#new]] and the functions near the end make pipelines, once. [[#scene-update]] and [[#batch-update]] bring the GPU's copy of the scene up to date. [[#draw]] draws. To change how things *look*, you rarely need to touch any of it: see [[concept:finish-shader]].

A scene with `flat` set goes to [[crates/winter-render/src/flat.rs]] instead. Whichever was drawn, `Scene::overlay` is drawn over it last ([[#overlay]]).

## formats
at: 25-33
sym: const COLOR: Format
kind: invariant
hash: 7bf79f666411

`COLOR` is sRGB with 8 bits: reading and writing convert, so shaders always see linear light and dark tones keep their steps. Its alpha isn't converted, and holds the light before it was made flat.

`ID` is a whole number, 32 bits: `object << 8 | surface`. It can't be blended or smoothed, which is one reason why there's no transparency ([[concept:wash]]).

`GLOBALS_STRIDE` is 512 because offsets into a uniform buffer must be multiples of 256 and `Globals` needs more than that. The assertion below `Globals` stops the build if it outgrows 512.

## view
at: 37-46
sym: /// What to show: the finished picture
kind: usage
hash: 2e8271dfa9de
up: ee67d9bf

Shows one of the maps instead of the picture, for finding out why a line is missing: `winter shot --show objects` ([[crates/winter-cli/src/main.rs#shot]]). The numbers are repeated in `fn shade` ([[crates/winter-render/src/ink.wgsl#shade]]). It has no effect with media, or under a finish that doesn't call `shade`.

## settings
at: 48-81
sym: pub struct Settings
kind: usage
concepts: finish-shader
hash: 91e6aa638a71

What stays the same for a whole game. Things to know:
- `supersample: 2` means four samples for each pixel, and every map twice as wide and high. It's also what smooths the lines: the ink pass has no other anti-aliasing. 3 costs more than twice as much as 2.
- `line_width` is measured at a height of 1080 and grows with the picture, so a small screenshot has the same look as a big screen.
- `fog_distance`: at that distance a thing has faded to 37% of its strength, and at twice that to 2%.
- `finish` and `surface` are `&'static str`, meant for `include_str!("look.wgsl")`. They must live as long as the program, so they can't be put together during play.

**Pitfall:** a mistake in your WGSL isn't found until the first frame is drawn, and then the message is no help. Tried with a variable called `from`, which is a reserved word: `Shader 'ink' parsing error. Concrete error is available via get_compilation_info`, with no line. Change a little at a time, or join the source by hand ([[#with-own]]) and give it to a WGSL checker such as naga.

## globals
at: 83-98
sym: #[repr(C)]
kind: invariant
hash: 515f6de82ea4
up: 1e41bb9d

Must match `struct Globals` in [[crates/winter-render/src/scene.wgsl#globals]] byte for byte. WGSL puts a `vec4` only at multiples of 16 bytes, and `#[repr(C)]` knows nothing of that. That's why everything here is in fours, or in pairs that add up to four. Put two fields in another order and nothing fails: the numbers are simply other ones.

`to_light[3]` is 1, or −1 if the view is a mirror image. `windows_open` is 0 while drawing what a window shows, which is how windows within windows stay plain.

## ink-params
at: 100-121
sym: struct InkParams
kind: invariant
hash: c23b06b5f4a2
up: 7d9a6df2

The same agreement with `struct Params` in [[crates/winter-render/src/ink.wgsl#params]]. To hand a finish something new, try `Scene::tune` first: it's there so that games don't have to change this.

## raw-instance
at: 123-132
sym: struct RawInstance
kind: invariant
hash: eabdae9858dd

An instance as the vertex shader reads it. Object and surface are joined into one number here, by [[#to-raw]]. Its layout is written out once more in [[#vertex-buffers]].

## batch
at: 134-154
sym: /// A mesh on the GPU, and its copies
kind: rationale
hash: da3d09c27153

A mesh and *which part of the instance list* is its. All copies of a mesh are drawn with one call, so a thousand trees cost hardly more calls than one. Instances that cast shadows come first in each part, so the shadow pass takes the first `casting` of them and stops ([[#scene-update]]).

Every pipeline exists twice, for ordinary views and for mirror images, whose triangles go round the other way.

## new
at: 241-417
sym: impl Renderer {
kind: runtime
hash: 76264e9bf299

Long, but there's only one idea in it: telling wgpu beforehand what each shader will be given. Which group holds what:

| Group | Holds | Changes |
|---|---|---|
| 0 | `Globals` | for each view |
| 1 | the shadow map | for each scene |
| 2 | the pictures of the three windows | for each view |

They are written out by hand for surfaces and shadows. The ink pass lets wgpu work its layout out from the shader (`layout: None` in [[#ink-pipeline]]).

It makes the engine's own look first, and a game's own shaders replace it when the first frame is drawn, since `settings` are only set after this returns.

## update
at: 420-442
sym: /// Takes in changes to the scene.
kind: runtime
concepts: flat-picture
hash: 106d372e32cb

Call it whenever the scene may have changed; it's cheap if it hasn't. The overlay is brought up to date first, for flat and 3D scenes alike, and is dropped, like a flat renderer, when a scene comes without one ([[#overlay]]). A flat scene has a renderer of its own, made when it's first needed and *thrown away* as soon as a scene comes that isn't flat. So don't switch between the two every few frames.

## time-frames
at: 466-486
sym: /// Times frames one by one
kind: usage
hash: 24dead264ad4
up: c90d6112

For `winter bench` ([[crates/winter-cli/src/main.rs#bench]]). The first frame isn't counted, as it also makes textures.

## draw
at: 488-531
sym: pub(crate) fn draw(
kind: runtime subgoals
concepts: finish-shader window
hash: 8b8d49b24d0e
up: 6504136b

The first part of a frame gets everything ready:
1. **New looks**: if `finish` or `surface` isn't what the pipelines were made for, make them again. That takes long enough to miss a frame or more, so change `tune` during play, not these.
2. **Projection**: with no far limit, and depth *reversed*: 1 is near, 0 infinitely far. See [[#surface-pipelines]].
3. **Textures** of the right size, for the main view and each window. After a resize all of them are made anew.

Then come [[#views]], the shadows ([[#shadow-pass]]) and the passes ([[#passes]]). All that is `draw_world`; `draw` itself only chooses between it and the flat renderer, and then adds the overlay ([[#overlay]]).

The projection is `Camera::view_projection`, the same that games use to pin labels to the world ([[crates/winter-render/src/scene.rs#project]]).

## views
at: 545-628
sym: // The main view first, then the windows.
kind: runtime
concepts: window
hash: 7d7b6f28b690
up: 0df008b1

One list for the main view and the windows, so that the rest treats them alike. A window's view is the same camera with `through` put in between: `projection × camera × through`. That's the trick of it. No second camera has to be worked out, and the point that a window's surface shows at a pixel is at *the same pixel* in the window's picture ([[crates/winter-render/src/scene.wgsl#seen-through]]).

A window with `beyond` set falls back on this scene if there's no scene beyond.

`line_radius` is at least 1, so lines never vanish in small pictures. `outlines: false` makes it 0: every pixel is then compared with itself and none differs. A game with a finish of its own may set that and still draw lines by `edge_at`, which is told its own reach.

`MEDIA` is added to `sky` when there's media, so that 0 can tell the shader that there's none, and a plain sky is still possible ([[crates/winter-render/src/media.rs#media-struct]]).

## shadow-pass
at: 639-651
sym: let mut encoder = gpu.device
kind: runtime
hash: bb54ae946364

One shadow map for each *scene*, not each view, since shadows fall the same way wherever you look from. So portals and mirrors into the same scene get theirs for nothing, and only a scene beyond costs another.

How large an area the map covers is decided in [[#shadow-fit]].

## passes
at: 652-707
sym: // Windows before the view that shows them.
kind: runtime
concepts: window
hash: ee0dae4f7ff7
up: f689f103

Goes through the views backwards, so the main one, which shows the others, comes last. Each view gets all three window textures bound, with a 1 × 1 blank wherever there's nothing to show, because a shader's bindings can't be left empty.

A window's picture goes through the ink pass, or the game's finish, by itself. Then it's a colour on a surface in the main view, and goes through again. See the pitfall in [[crates/winter-render/src/scene.rs#window]].

## scene-update
at: 749-800
sym: fn update(&mut self, gpu: &Gpu, scene: &Scene)
kind: runtime subgoals
concepts: wash
hash: 6a3c2aae661a

1. **Meshes**: each brings itself up to date ([[#batch-update]]).
2. **A buffer of zeros** as long as the longest mesh without motion. The vertex shader always reads a `Motion`, and zeros mean "stays put", so still meshes can share one.
3. **Washes apart from the rest.** Solid instances are sorted by mesh, and within one mesh those that cast shadows come first. **Washes keep the order of the scene's list**, as that decides what lies over what. Only neighbours with the same mesh are drawn together, so mixing two meshes in turn costs a call for each wash.
4. **All instances are sent every frame**, even if none has moved. The buffer is made twice as large as needed when it has to grow.

Sorting solids by mesh is safe because depth decides which is in front. It does mean that the order of the list has no effect on them.

## shadow-fit
at: 801-822
sym: let to_light = -scene.light.normalize();
kind: rationale
hash: d3ce1425789e
up: f48b4a42

The shadow map is a square of 4096 dots that must cover a ball. Fitting it afresh each frame would shift the dots over the ground, and shadow edges would crawl. So it's fitted with a tenth to spare, and only again when something leaves that ball, the light turns, or the ball is more than twice as large as it need be. The last is for when something far away has gone. A sun that moves refits it every frame.

**With `Scene::shadows` set it never shrinks**, until the light next turns. A game that asks for a wide area and later for a small one keeps the wide one. Keepsake does that: when you reach into a globe it asks for 2.6 instead of 18, and fitting just that takes away the large shadows round it (tried). One that doesn't change is fitted once, as long as the light stands still ([[crates/winter-render/src/scene.rs#scene-struct]]).

## draw-scene
at: 829-863
sym: /// Without pipelines, only what casts shadows.
kind: runtime
hash: 24d62e2b2056

Used for both the shadow pass and the surfaces: given no pipelines, it draws only what casts shadows, and no washes. The two passes share the vertex data and so agree on where moving vertices are.

[[#scene-update]] put the instances in the order that this relies on.

## batch-new
at: 865-898
sym: impl Batch {
kind: runtime
hash: 8b6c42c7694b

Sends a whole mesh. One that has been patched before gets half as much room again, since it'll probably grow. One that hasn't gets just what it needs.

`bounds` are of the vertices' own positions. Where they *go* isn't counted, so a mesh that moves far should come with `Scene::shadows` set.

See [[#shadow-fit]].

## batch-update
at: 900-946
sym: /// Brings the copy on the GPU up to date
kind: runtime
concepts: skin
hash: b0e1e4c2876a
up: 1cde21b1

If the version is the same there's nothing to do. Otherwise it looks for the patch that starts from the version it has, and plays that and all later ones ([[crates/winter-render/src/scene.rs#stored]]). If there's none, or no room, the whole mesh is sent.

It costs what changed, not what there is: that's the third step in [[docs/meshes.md]]. Bounds only ever grow under patches. They're exact again after the next full send.

## vertex-buffers
at: 958-979
sym: const VERTEX_BUFFERS
kind: invariant
hash: 0cd9c8d5d85c
up: 3c1e6cf9

Which bytes go to which `@location` of the shader: a vertex (0, 1, 8), an instance (2 to 7, 9, 10) and a motion (11 to 14). The numbers aren't in order because glow and window were added later (inferred). They must match `struct Input` in [[crates/winter-render/src/scene.wgsl#input]], and the order and size of fields in `Vertex`, `RawInstance` and `Motion`.

wgpu checks that every location is there and of the right type. It can't check that the *right* field is behind it.

## with-own
at: 981-1003
sym: /// The shader for surfaces
kind: runtime invariant
concepts: finish-shader
hash: 1df8ff251ee3

How a game's shader gets into the engine's: plain cutting and pasting of text. What stands between `// SURFACE` and `// END OF SURFACE`, or `// FINISH` and `// END OF FINISH`, is replaced.

**So those comments are code.** Rewording one, or writing `// FINISH` earlier in the file, breaks every game with a look of its own. If a mark is missing it panics with "the shader marks it".

Your text may hold helper functions and constants besides the one function. Names must not clash with those in the file it goes into. Many short ones are taken, such as `shade`, `stroke`, `random`, `pixel` and `media`.

## surface-pipelines
at: 1005-1087
sym: /// How surfaces are drawn, then the same
kind: rationale
concepts: wash
hash: 52b3f97f5e61

Two things are unusual:
- **Depth is reversed**: near is 1, far is 0, and the *greater* wins. Floating-point numbers are finest near 0, which is just where distance squeezes everything together. So the horizon doesn't flicker, and there's no need for a far limit.
- **Washes** draw to the same maps with writing switched off for normal, id and depth. Their colour is blended over what's there, and the alpha is left alone, since that's the light which finishes read. They pass the depth test when *equal*, so paint can lie exactly on paper.

## ink-pipeline
at: 1089-1125
sym: /// The pass that makes the final picture
kind: runtime
hash: 2ced49867f52

Made twice, as a window's picture is always `COLOR` while a screen may want another format.

The layout is worked out from the shader (`layout: None`), and that leaves out any binding which nothing reads, while [[#targets]] always supplies all six. A finish that ignores the maps works all the same, because `fs_main` also calls `media`, and that reads every one of them. Take the call to `media` out of `fs_main` and such games would fail at their first frame (by reading, not tried).

## to-raw
at: 1135-1149
sym: impl From<&Instance> for RawInstance
kind: invariant
hash: 06a51b8e2e57
up: 4dd76f43

Where `object << 8 | surface` is put together. [[crates/winter-render/src/ink.wgsl#media]] takes it apart again. A wash's strength travels in the place of the glow.

## targets
at: 1160-1209
sym: impl Targets {
kind: runtime
hash: ace20c117fa2

The four maps at `supersample` times the picture's size, and what the ink pass reads them through. At 1600 × 900 and 2 samples that is 5.76 million samples of 20 bytes, about 115 MB, and as much again for each window. That's why there's a limit on windows.

[[#formats]] says what each holds.

## overlay
at: 488-503
sym: pub(crate) fn draw(
kind: runtime rationale
concepts: flat-picture
hash: a48a298fcb4e
up: 1710568f

The order of a frame: the world (or a flat picture), then the overlay, each submitted by itself. The overlay is a second `FlatRenderer` that only ever runs its last pass ([[crates/winter-render/src/flat.rs#draw-overlay]]), drawn straight onto `output` at the screen's size, after the ink and `text`. So supersampling, ink and a finish never touch it, and it covers what `text` put there.

One more submit a frame was preferred to handing the 3D renderer's encoder over, which would have meant the flat renderer taking encoders in every pass. Tried by reading, not measured: one command buffer more is far below anything that shows in `winter bench`.

The overlay's pipelines are made for `output`'s format, as the 3D ink pipeline's are, so it works on a window and in `capture` alike.

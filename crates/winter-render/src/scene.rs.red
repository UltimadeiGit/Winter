Notes on the scene: what a game hands the renderer each frame.

## file
at: file
kind: overview
concepts: media-rendering window wash
hash: ee1c145051db
up: 6538b90e

A `Scene` is everything to draw: meshes (added once), instances of them (usually rebuilt each frame), light, fog, lamps, windows, media, up to three lines of text, and an overlay of sharp pictures on top ([[#overlay]]). A game returns one from `view` ([[crates/winter-app/src/run.rs#game-trait]]).

Nothing here touches the GPU, so a scene can be made, copied and tested on any machine. [[crates/winter-render/src/renderer.rs#scene-update]] finds out what is new in it.

There are no nodes with parents, no materials and no names. A character made of six parts is six instances, whose matrices the game multiplies itself.

## instance
at: 21-60
sym: /// A mesh placed in the world.
kind: usage invariant pitfall
concepts: wash media-rendering
hash: 43864795f379
up: b0ed1445

One mesh, somewhere. What isn't plain:
- **`object` decides where lines go.** Ink is drawn where it changes, where `surface` changes, and where the shape itself has an edge ([[crates/winter-render/src/ink.wgsl#shade]]). Give all parts of one thing the same number, and different things different ones. It has 24 bits and **must not be 0**, which stands for the sky. A debug build panics on 0; a release build shows the background there.
- **`surface`** is a byte for the game. A finish can read it, and in a scene with media it holds the medium and the word ([[crates/winter-render/src/media.rs#medium]]).
- **`glow`** lifts a surface out of the shadow: 1 shows the full colour in the dark. It doesn't light anything round it. That's what a `Lamp` is for.
- **`window`** shows a view through the surface ([[#window]]).
- **`wash`** makes it see-through paint ([[concept:wash]]). It takes the place of `glow`, which a wash has no use for.

`..Instance::new(mesh, transform, object)` fills in the rest.

**Don't mirror with a negative scale.** It turns the triangles round, so you see the inside of the far side (tried with a ball: 63 where it should be 255). A `two_sided` mesh isn't cut away like that, and neither is a wash: [[downstroke:src/game.rs]] turns all of its ink round this way. For a real mirror use a [[#window]].

## window
at: 66-80
sym: /// A view of somewhere else
kind: usage runtime
concepts: window
hash: 724aca8ca2bf

A window is a surface that shows something other than itself: a mirror (`through` is a reflection), a portal (`through` moves the view elsewhere), or, with `beyond: true`, **another scene entirely**, from `Scene::beyond`. Instances opt in with `window: Some(i)`, which shows window `i` on their surface.

`through` takes what is seen **to where it appears**. A portal here with its other end there has `through` = move by *here − there*.

`clip` drops whatever is behind the window's plane, so a mirror doesn't show what's behind the wall it hangs on. It's a plane in the *seen* world, before `through`. All zeros clips nothing. There are at most three windows per scene, and windows seen through windows are drawn plain, which bounds the cost: each one costs about as much as drawing the scene again.

redraw's lens is a `beyond` window with `through = IDENTITY`: the same view, of a different world ([[redraw:src/game.rs#lens-window]]). [[seasons:src/game.rs]] has portals and a mirror.

**Pitfall:** what is seen through a window has already been finished, and the main picture is then finished again on top. With ink you don't notice. A finish that darkens the picture by half darkens what's in a window by three quarters (tried).

## hole
at: 88-94
sym: /// Bends the view of what is behind it
kind: usage
concepts: finish-shader
hash: f14bcd83dce9
up: 15ff7920

A black hole, done in the last pass by looking each pixel up somewhere else ([[crates/winter-render/src/ink.wgsl#behind-hole]]). A scene has at most one. It does nothing in scenes with media, nor under a finish of your own unless that calls `behind_hole`.

## stored
at: 96-114
sym: /// A mesh, and how it came to be
kind: rationale invariant
concepts: skin
hash: fcaf570a5f43
up: 580decb0

How the renderer can tell what has changed without comparing meshes. Each version of any mesh gets a number that's never used again, and each patch remembers which version it was made for. A renderer that has version 7 looks for the patch that began at 7 and plays all from there ([[crates/winter-render/src/renderer.rs#batch-update]]). If it isn't among the last 64, or the whole mesh was replaced, everything is sent anew.

So one scene can be drawn by two renderers, or not at all for a while, and it still comes out right.

## scene-struct
at: 116-150
sym: #[derive(Clone, Debug)]
kind: usage pitfall
concepts: finish-shader flat-picture
hash: 64f429edb5db
up: 889bab65

Fields that surprise people:
- `background` is the sky *and* the colour of the fog. How far one sees is set in `Settings::fog_distance` ([[crates/winter-render/src/renderer.rs#settings]]).
- `light` is the way the light *travels*, so it points down. It needn't have length 1.
- `time` drives ripples, pencil, twinkling, and all moving vertices ([[concept:path-in-time]]). **It stays at 0 unless the game sets it.** Then nothing moves, and no error says why.
- `text` is capitals, digits and a little punctuation, in the engine's own letters. An apostrophe is among those that are missing, and shows as a space ([[crates/winter-render/src/media.rs#font]]).
- `text_box` with a last number of 0 leaves the box out.
- `tune` is sixteen numbers that only your own finish reads.
- `shadows` says which part of the world gets a shadow map. Left out, it's the ball round *everything*, which one distant mountain can stretch until shadows near you are blocks. Set it in any large scene ([[crates/winter-render/src/renderer.rs#shadow-fit]]).
- `flat` replaces all the rest, text included ([[concept:flat-picture]]). `overlay` does not: it goes over whatever was drawn ([[#overlay]]).

More than 8 lamps or 3 windows are left out without a word: the first ones in the list count.

## beyond
at: 141-142
sym: /// Another scene, for windows to look into.
kind: usage pitfall
concepts: window
hash: d849ee73392c

The usual way to fill it is a copy of the scene, taken once all meshes are in it: `scene.beyond = Some(Box::new(scene.clone()))`. The `MeshId`s then mean the same in both, and in memory the meshes are shared. On the GPU they aren't: each scene has buffers of its own.

**Pitfall:** the copy doesn't follow. `add_mesh`, `set_mesh` and `patch_mesh` on one leave the other as it was, and so do changes to its light or time. Set those on both ([[redraw:src/game.rs#lens-window]] does).

## add-and-set
at: 196-209
sym: impl Scene {
kind: usage pitfall
hash: 081ad4a61c15

Meshes can be added and replaced but never removed, and a `MeshId` is just a place in the list. A game that makes a new shape now and then, such as a written word, should keep a few ids and use `set_mesh` on them in turn. `add_mesh` every time would fill memory slowly.

A `MeshId` from one scene means something else, or nothing, in another.

To change only part of one, use [[#patch-mesh]].

## patch-mesh
at: 211-222
sym: /// Changes parts of a mesh
kind: usage
concepts: skin path-in-time
hash: 7982d29c1fcb

Changes the mesh here at once, and leaves the patch for the renderer to send. What comes back would undo it. [[horizon:src/game.rs]] keeps those, and runs time backwards by applying them last to first.

The first patch after a `clone` of the scene copies the whole mesh in memory, as the two can't share it any longer (`Arc::make_mut`).

## bounds
at: 224-249
sym: /// Centre and radius of a sphere
kind: runtime
hash: a0a115d5ab61
up: 1d84e356

For the shadow map, when the game hasn't said what it should cover. It takes the eight corners of each mesh's box through its matrix, which overstates a little. It counts *all* instances, those that cast no shadow and washes too, so a sky dome or a sea 800 m wide ruins it: set `Scene::shadows`.

[[crates/winter-render/src/renderer.rs#shadow-fit]] uses it.

## camera
at: 252-272
sym: #[derive(Clone, Copy, Debug)]
kind: usage
hash: 47e59bca7d3d
up: ff0fcab6

A place to look from and a place to look at. `fov` is in radians, from bottom to top, 50° unless set; a wider screen sees more at the sides. There is no far limit, so nothing in the distance is cut off ([[crates/winter-render/src/renderer.rs#surface-pipelines]]).

Looking straight along `up` gives no picture. For a view from above, set `up` to something level.

## overlay
at: 150-152
sym: /// Drawn over the finished picture, 3D or flat
kind: usage rationale pitfall
concepts: flat-picture
hash: 7040d2077dd8
up: 2b439b33

Labels, menus and counters over a 3D world, which `text` (three lines of capitals) can't do. It's a whole `Flat` only so that the pictures and `Over`s of the flat renderer can be used as they are; **only `pictures`, `over` and `over_height` are read**. Sprites, lamps, effects, the vignette and the rest are ignored, so nothing in it is lit or enlarged ([[crates/winter-render/src/flat.rs#update-over]]).

Why this and not a pass of its own: the flat renderer already draws `Over`s at the screen's sharpness over a finished picture, so the overlay is that one pass run after the 3D ink pass, by a second `FlatRenderer` ([[crates/winter-render/src/renderer.rs#overlay]]). A `flat` scene can have one too, drawn over its own `over` list.

Set it, or leave it, for good: like `flat`, taking it away throws away its renderer, and its pictures are sent to the GPU again when it comes back. For a label that is sometimes hidden, leave it out of `over`.

To pin something to a place in the world, see [[#project]].

## project
at: 274-286
sym: /// Takes the world to the screen
kind: usage rationale pitfall
concepts: flat-picture
hash: 462745d03fda
up: 49bf1c01

`view_projection` is the matrix the renderer itself draws with ([[crates/winter-render/src/renderer.rs#draw]]), so nothing the game works out from it can disagree with the picture. It needs the screen's shape, which a game doesn't know in a window that can be resized.

`project` needs no shape. It measures in halves of the screen's *height* from the middle, which are also the units of an `Over`'s corners once multiplied by `over_height / 2`. Height fixes the scale of a perspective view and width only shows more at the sides, so the answer is the same for any window: `x = ndc.x × aspect`, which cancels the aspect in the projection. That's why it works out the view with an aspect of 1. On a 16:9 screen x runs from −1.78 to 1.78.

```rust
if let Some(seen) = camera.project(head + Vec3::Y * 0.5) {
    let at = seen * overlay.over_height * 0.5;
    overlay.over.push(Over::new(Sprite::new(tag, part, at, size, 0.0), Vec2::ZERO));
}
```

**Pitfalls:** it is `None` only *behind* the camera (nearer than `near`), not when off the screen at the side. And nothing is hidden: a label shows through the wall in front of what it names. The test `an_overlay_lies_over_the_world_where_the_camera_projects_it` puts a label on a cube and finds it within 1.5 pixels of the cube's middle ([[crates/winter-render/tests/pictures.rs#file]]).

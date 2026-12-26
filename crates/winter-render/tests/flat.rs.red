Notes on the tests of flat pictures.

## file
at: file
kind: overview usage
concepts: flat-picture
hash: c3963692b9fc
up: 50e7c6bc

Draws tiny pictures and looks at single pixels. They're also the shortest examples of how a `Flat` is put together. One unit is one pixel of the picture and four of the screen, so `at(&image, x, y)` can speak in world coordinates.

`contrast` and `glare` are put to 0 first, and only black, white and grey are used. Otherwise nothing would come out as it went in ([[crates/winter-render/src/flat.wgsl#light]]). Do the same in tests of your own. The last three show a game's own shaders: an effect in its place among the sprites, one reading a grid that is then replaced, and what glows in the dark ([[crates/winter-render/src/flat.rs#effects]]).

`walls_keep_light_from_what_is_behind_them` expects a wall near a lamp to take only *some* of its light, which is meant ([[crates/winter-render/src/flat.wgsl#reaches]]).

They need a GPU, and fail without one rather than being skipped.

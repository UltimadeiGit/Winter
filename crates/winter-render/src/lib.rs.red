Notes on winter-render's public face.

## file
at: file
kind: overview
concepts: media-rendering flat-picture finish-shader
hash: 980cb98ad87e

The renderer. A game fills in a `Scene` and never talks to the GPU. There are two renderers behind one door: one for 3D scenes, and one for flat pictures that takes over whenever `Scene::flat` is set ([[concept:flat-picture]]). In reading order:
1. [[crates/winter-render/src/scene.rs]] and [[crates/winter-render/src/mesh.rs]]: what a game fills in. Enough to make a game.
2. [[crates/winter-render/src/renderer.rs]]: how that becomes a picture, with its two shaders, [[crates/winter-render/src/scene.wgsl]] (surfaces in light) and [[crates/winter-render/src/ink.wgsl]] (the finished picture).
3. [[crates/winter-render/src/media.rs]]: drawing in ASCII, pixels and pencil, and the letters.
4. [[crates/winter-render/src/flat.rs]] and [[crates/winter-render/src/flat.wgsl]]: flat pictures.
5. [[crates/winter-render/src/gpu.rs]]: opening the GPU, windows, and saving images.

Colours are linear RGB everywhere, unless a comment says otherwise. Lengths are metres, y is up, and the axes are right-handed: a camera with no turn looks along −z.

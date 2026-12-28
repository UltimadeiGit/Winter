# Making a game with Winter

A game is a crate in `demos/` that depends on `winter`. The workspace picks it up by
itself. It also needs a `red.toml` for its notes (see `AGENTS.md`). Start by reading one that
is close to what you want:

| Demo | Good example of |
|---|---|
| `redraw` | the smallest whole game; rules on a grid; media; a lens onto a copied graph |
| `horizon` | meshes as graphs, graphs in graphs, a world on its own thread, running backwards |
| `seasons` | physics, mirrors, portals, lamps, background work, tuning files read while playing |

## The pieces
- **`winter::graph`**: the state of the world and the rules that change it, in GrGen's
  language. See [graph-engine.md](graph-engine.md) and
  [graph-language-coverage.md](graph-language-coverage.md). A snapshot is
  `graph.snapshot()` and costs very little. `engine.record(true)` keeps which rule made what.
  `graph.in_background(…)` runs slow work on another thread.
- **`winter::mesh`**: meshes made of points and faces in a graph. See [meshes.md](meshes.md).
- **`winter::render`**: `Scene` holds meshes, instances of them, light, lamps, windows
  and media. Read `scene.rs` and `mesh.rs` in `crates/winter-render/src`. The look is flat
  tones, ink lines where `object`, `surface` or normals change, and optional `Media`.
- **`winter::app`**: the `Game` trait, input for keyboard, mouse, mouse wheel and gamepad, and
  scripts. The wheel is a motion: `MotionSource::Wheel(scale)` gives `scale` per notch, y when
  rolled away from you and x to the right, and a script plays it like any motion
  (`motion zoom 0 1`).
- **`winter::physics`**: shapes to walk on and slide along.
- **`winter::audio`**: clip/bus playback plus graph-grammar mixing, live DSP effects,
  sample-locked vertical stems, and bar-quantized horizontal music transitions. See
  [audio.md](audio.md) and `demos/cadence`.

`Scene::text` is up to three lines along the bottom of the screen.

## Labels and UI over a 3D scene
`Scene::overlay` takes a `Flat` of which only the pictures and `over` list are used. They are
drawn last, over the finished picture (3D or flat, text included), as sharp as the screen and
unlit. Each `Over` is part of a picture placed at `anchor` (−1 to 1 across the screen) plus
`corners` in units of which `over_height` fit the screen's height. Text is an `Over` for each
letter, from a picture of letters of the game's own. `Over::line` stretches part of a picture
between two places, so of `Picture::white()` it is a plain line; a rectangle is
`Over::new(Sprite::new(white, [0, 0, 1, 1], middle, size, 0.0), anchor)`.

To pin a label to a place in the world, `Camera::project(place)` says where it is seen: from
the middle of the screen, in halves of the screen's height, so the same on any shape of
window. Scale that by `over_height / 2` and use it as the place of an `Over` anchored at
`Vec2::ZERO`. It is `None` behind the camera. Nothing hides a label, not even a wall in front
of what it names. `Camera::view_projection(aspect)` is the whole matrix the renderer uses.

## A look of its own
`Settings::finish` takes WGSL with a function `finish(pixel: vec2i) -> vec3f`, which makes
each pixel of the finished picture. It is put into `crates/winter-render/src/ink.wgsl` in
place of the ink, so it can use what is there: `color_map` (flat tones, and in `a` the
light before it was flattened), `normal_map`, `id_map` (`object << 8 | surface`, 0 for the sky),
`depth_map` (near / distance), `shade`, `edge_at`, `stroke`, `smooth_noise` and
`params.time`. Those maps are `params.supersample` times the size of the picture.
`Settings::surface` does the same for `scene.wgsl`, before anything is flattened: a function
`surface(s: Surface) -> vec4f` gives a point its colour in the light, and the light. It can use
`globals.to_light`, `shadow_map`, `lamplight` and `s.mark`, which is where on its mesh the
point is (`Motion::across` and `along`), so that a pattern stays put as the mesh moves.
`Scene::tune` reaches the finish as `params.tune`, for anything that changes during play.

`Instance::wash` makes something see-through paint. Washes are drawn after everything solid,
in the order they are listed, and a vertex's alpha says how much it covers. They change only
`color_map`, so what is behind them keeps its lines.

### Flat pictures
None of that reaches a flat picture (`Scene::flat`), which has its own renderer. There, a look of
your own comes from **effects**: `Flat::add_shader` takes WGSL with `fn effect(at: vec2f) -> vec4f`,
the colour and alpha at a place in the world, and each frame `Flat::effects` says where to draw it:
which shader, a rectangle of the world, eight numbers (`number(i)`), and `after`, how many sprites
come before it. A `Grid` of four bytes a cell, added with `Flat::add_grid`, is read smoothly with
`grid_at(at)` or exactly with `grid_cell`, and `Flat::set_grid` sends only that grid again, so it can
change every frame; replacing a picture sends all of them. An effect is lit with the sprites, or
with `glow` added after the light, as a `Sprite` with `glow` is, so that it shines in the dark. The
flat renderer has no clock of its own: pass the time as a number.

## Playing without a person
`run_script` plays a script and saves pictures, so anything can be checked without a
window. `crates/winter-app/src/script.rs` explains the format. There are 120 ticks a second.

## Before calling it done
- `cargo run -p winter-lint -- demos/NAME/rules/*` has nothing to say.
  `editors/vscode` shows the same while editing.
- Everything can be done with a gamepad: test `bindings().beyond_gamepads()` is empty.
- A test plays the game to its end through a script.
- `cargo fmt`, `cargo clippy` and `cargo test` are clean, and it runs at 60 frames a second.
- `help` and `README.md` say what it is and how to play.

## Traps
- Ticks and frames do not line up. Whatever moves, the camera too, must be shown between
  its last two ticks (`view`'s `blend`), or it judders however high the frame rate is.
  `--frames N` says how even the frames were.
- Rules that GrGen accepts are the standard. In an `eval` before `---`, it refuses `if`,
  loops, procedures and global variables.
- In WGSL, `from` is a reserved word.
- Instances need an `object` of at least 1. Those that share one have no line between them.
- Meshes are seen from outside only, unless `two_sided`.

Concepts of playing and showing a Winter game: scripts, movement, meshes and looks. The ideas behind graphs and rules are in [[red/concepts.red#host-graph]].

## blend
kind: concept
needs: concept:fixed-step
up: 7cce1876

**`blend` says how far the picture is between the last two ticks, and everything that moves must be drawn there.** A game ticks 120 times a second and a screen may show 60, 75 or 144 frames. The two never line up, so at the moment of a frame the newest tick is anything from 0 to 8.3 ms old. `view(blend)` gets that age as a number from 0 to 1 ([[crates/winter-app/src/time.rs#fixed-step]]).

The usual way is to keep two of every moving value, `[last tick, this tick]`, and draw `a.lerp(b, blend)`:
- at 0 the thing is drawn where it was one tick ago, and at 1 where it is now;
- so the picture runs up to one tick behind the game, which nobody can see;
- it never guesses ahead, so nothing is drawn inside a wall and then pulled back.

Unity's `Rigidbody.interpolation = Interpolate` does the same. Here you do it yourself, **and for the camera too**. A camera left at its last tick makes a still world judder, which looks like a slow frame rate but isn't one. That frame times are even matters as much ([[crates/winter-app/src/time.rs#pacer]]).

Scripts always ask for `view(1.0)`, so a missing blend never shows in a scripted picture. Examples: [[redraw:src/game.rs#redraw-struct]], [[crates/winter-cli/src/sandbox.rs#view]].

## scripted-play
kind: concept
needs: concept:game-loop concept:fixed-step
up: 82bb795c

**Any Winter game can be played by a text file, with no window and no person**, and gives the same result every time. A script says at which tick each input happens ([[crates/winter-app/src/script.rs#file]]):

```text
0    axis move 0 1     # walk forwards until told otherwise
100  tap jump
120  shot jump.png     # save a picture after tick 120
400  end
```

Three things make this work, and a game has to keep to all of them:
- input is asked for **by name** ([[crates/winter-app/src/input.rs#bindings]]), so a script can stand in for any device;
- time only moves in ticks ([[concept:fixed-step]]), so a slow computer plays the same game;
- chance comes from the graph's own generator ([[concept:random]]), and never from the clock.

It is how games here are tested: the rule of the house in [[docs/making-a-game.md]] is that a test plays each game to its end by a script, with [[crates/winter-app/src/run.rs#run-script]]. It is also how pictures for a README are made, and how an agent with no hands or eyes can check its work.

What breaks it: reading `Instant::now()` in `tick`, waiting for a thread without waiting for a *fixed* tick, or changing state in `view`, which a script calls only for pictures.

## walker
kind: concept
needs: concept:fixed-step
up: d1bafd8a

**A walker is whatever moves a character's body about.** Winter has no character controller to switch on. `winter::physics` answers questions about solid shapes, and the game does the walking. It offers two ways to go:

| | [[crates/winter-physics/src/slide.rs#slide]] | [[crates/winter-physics/src/walk.rs#walk]] |
|---|---|---|
| What moves | an upright capsule, by its feet | a point on a surface |
| Up is | always world Y | the surface's normal |
| Meeting a wall | slides along it | turns and climbs it |
| Speed, gravity, jumping | yours to work out | there are none |
| Used by | [[seasons:src/game.rs]], the CLI's sandbox | only the CLI's sandbox |

A walking tick with `slide` always has the same shape: ease the speed towards what the stick asks, add gravity, slide by speed × seconds, then take out of the speed whatever points into a surface that was touched. A contact whose normal points up means you stand on something ([[crates/winter-cli/src/sandbox.rs#walk]]).

Most demos need less and write their own. In redraw a plot has one floor height and there are no shapes at all ([[redraw:src/game.rs#walk]]). Reach for `winter::physics` when the world is made of arbitrary solids.

## mesh-as-graph
kind: concept
needs: concept:host-graph concept:subgraph
up: a7bfa2eb

**A mesh can be a graph: a node for each point, a node for each face, and three edges from every face to its corners.** That is the whole model ([[crates/winter-mesh/src/mesh.gm#file]]), and everything else follows from it. The faces round a point are its incoming `Corner` edges. Two faces are neighbours if they share two points.

Why do that to triangles? Because then *rules* can change a shape: "a point that lets go frees its neighbours", "a face stretched past 3 m gets points of its own". In [[horizon:rules/horizon.grg]] land bends and tears like that. A vertex buffer would need code that searches for neighbours by hand.

The GPU can't draw a graph, so the way round is:
1. `add_mesh` turns triangles into nodes and edges ([[crates/winter-mesh/src/lib.rs#add-mesh]]);
2. rules change some of them;
3. a [[concept:skin]] turns the graph back into triangles, redoing only what changed;
4. the result is a `Patch`, which the scene passes on to the GPU ([[crates/winter-render/src/scene.rs#patch-mesh]]).

Each thing's mesh is usually a graph of its own, held in an attribute ([[concept:subgraph]]), so that untouched things cost one comparison. Most demos don't do any of this: they build a `Mesh` in Rust. It pays only when rules must reach inside the shape. The maths is in [[docs/meshes.md]].

## skin
kind: concept
needs: concept:mesh-as-graph concept:changes-since
up: d7a81fb4

**A `Skin` keeps a triangle mesh in step with a graph of points and faces.** It remembers the graph as it last saw it, asks what is different now ([[concept:changes-since]]), and works out only that ([[crates/winter-mesh/src/skin.rs#update]]).

The clever part is knowing what *depends* on a change. A point's normal is a sum over its faces, and a face's part of the sum depends on its three corners. So moving one point alters its own normal and those of its direct neighbours, and no others: 7 on a regular grid, however large the mesh is ([[activity:predict-normals]]).

Points keep their vertex and faces their triangle for as long as they live. When one is deleted, its place goes to the next that comes, so the buffers don't shift along ([[crates/winter-mesh/src/skin.rs#places]]).

The name has nothing to do with skeletal animation.

## path-in-time
kind: concept
up: bea3a441

**A moving point is given a whole path at once, and the GPU works out where it is on it.** Sending every point's place every frame is what makes large moving meshes slow. A `Motion` instead holds both ends of a path, the velocity at each end, when it starts and how long it takes ([[crates/winter-render/src/mesh.rs#motion]]). Between them the vertex follows a cubic, a **Hermite curve**:

p(s) = p₀(2s³ − 3s² + 1) + p₁(3s² − 2s³) + h·v₀(s³ − 2s² + s) + h·v₁(s³ − s²)

with s running from 0 to 1 over h seconds. Nothing is sent, and no rule runs, until the path ends. Matching velocities where one path ends and the next begins hides the join.

**A path has to be replaced when it ends.** The vertex doesn't stop at its goal: it carries on along the same cubic, and after a path from rest to rest that leads back to the start ([[crates/winter-render/src/mesh.rs#motion-at]]).

Worked example: from 0 to 1, at rest at both ends. A quarter of the way through the time the point is at 0.15625, not 0.25, and halfway it is at 0.5 ([[activity:trace-path]]).

The formula is written twice, in Rust and in WGSL, and the two must agree ([[crates/winter-render/src/mesh.rs#motion-at]], [[crates/winter-render/src/scene.wgsl#place]]). Because it is a formula in time, it runs backwards as well as forwards, which is how [[horizon:src/game.rs]] rewinds. In a graph the same numbers live on a `Mover` node ([[crates/winter-mesh/src/mesh.gm#mover]]).

## flat-picture
kind: concept
up: 3672773b

**A scene can be a flat picture instead of a 3D world.** Put a `Flat` in `Scene::flat` and the renderer draws its sprites and lamps and nothing else: no meshes, no camera, no ink, no finish ([[crates/winter-render/src/flat.rs#file]]).

It draws in two sizes. Sprites are first painted at the size of their own pixels (270 high by default), lit there, and then enlarged to the screen. So light and shadow have the same grain as the art, and pixels stay square. What must be sharp, such as hearts and letters, goes in `Flat::over` and is drawn at the screen's size, unlit. That last pass can also be laid over a 3D scene, as `Scene::overlay` ([[crates/winter-render/src/scene.rs#overlay]]).

Lamps cast soft shadows. Each sprite can say that it casts one, all casters are turned into a **distance field** (for every pixel, how far the nearest edge is), and each pixel then walks towards each lamp in strides as long as that distance ([[crates/winter-render/src/flat.wgsl#reaches]]). The cost depends on pixels and lamps, not on how many things cast shadows. At most 32 lamps count.

y points up in the world, and sprites are drawn in the order of the list: there is no depth to sort them for you.

## finish-shader
kind: concept
up: 6a8eca8b

**A game changes its whole look by handing the renderer a piece of WGSL.** There are two places for one:

| `Settings` field | Replaces | Runs | Decides |
|---|---|---|---|
| `surface` | `fn surface` in [[crates/winter-render/src/scene.wgsl#surface]] | for each point of each surface | how a surface looks in its light |
| `finish` | `fn finish` in [[crates/winter-render/src/ink.wgsl#finish]] | for each pixel of the picture | how the finished picture is made from the maps |

The text between two marks in the engine's shader is cut out and yours is put there ([[crates/winter-render/src/renderer.rs#with-own]]). So your code can use everything else in that file: `shade`, `edge_at`, `stroke`, the maps. It must also not define a name that's already taken.

The renderer keeps apart what a picture is made of (flat colour, normal, object number, depth) until this last step. A finish can therefore draw a line where one *object* ends, which a filter over an ordinary picture can't know. [[keepsake:src/main.rs]] prints in riso ink this way, and [[bylaw:src/game.rs#settings]] makes its world a woodcut.

What a finish doesn't touch: scenes with media, flat pictures, and the lines of `Scene::text`. What it touches twice: whatever is seen through a window, once for the window's own picture and once for the main one ([[crates/winter-render/src/scene.rs#window]]).

`Settings` are fixed when the game starts. For what changes during play there is `Scene::tune`, sixteen numbers that reach the finish as `params.tune`. Try it: [[activity:modify-poster]].

## wash
kind: concept
up: b69bd7f0

**A wash is see-through paint: an instance laid thinly over whatever is behind it.** Set `Instance::wash` to a strength from 0 to 1 ([[crates/winter-render/src/scene.rs#instance]]). The rest of the renderer has no transparency at all, because each pixel has one object, one normal and one depth, and ink lines are found from those. A wash changes the colour and leaves the other three alone, so what's behind keeps its outlines.

- Washes are drawn after everything solid, **in the order of the instance list**, not by depth. Red over blue isn't blue over red.
- How much is covered at a vertex is its alpha × the strength. **Meshes made by the engine have alpha 0**, so a wash of `Mesh::cube()` is invisible until you set the alphas ([[crates/winter-render/src/mesh.rs#vertex]]).
- No light falls on a wash and it casts no shadow.
- With the engine's own ink, a wash with only sky behind it doesn't show, as the sky's colour is put in later ([[crates/winter-render/src/ink.wgsl#shade]]).

[[downstroke:src/game.rs]] paints all of its ink with them. Predict one: [[activity:predict-wash]].

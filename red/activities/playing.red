Activities on making and showing a game, roughly in the order of [[path:how-a-game-is-made]]. Several need a small game to try things in. Make one, outside this repository, with `node red/activities/checks/start-game.js FOLDER`: it's a pawn on a board in under 200 lines ([[red/activities/starter/main.rs]]), and nothing you do to it changes the engine. Commands that begin with `cargo run -p` or `cargo test -p` are for the root of this repository.

## trace-blend
kind: activity trace
about: [[crates/winter-app/src/time.rs#fixed-step]]
up: 2190d5bd

A screen shows 90 frames a second, 11.1 ms each. The game ticks 120 times a second, 8.33 ms each. Starting from nothing, fill in the table by hand:

| Frame | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| Ticks | ? | ? | ? | ? | ? | ? |
| `blend` | ? | ? | ? | ? | ? | ? |

Then: a thing moves 1 unit each tick. How far does it move between one frame and the next if you draw it where it was at the last tick? And if you use `blend`?

Check by putting this among the tests of your small game, and running `cargo test beats -- --nocapture`:

```rust
#[test]
fn beats() {
    let mut clock = winter::app::FixedStep::new(120);
    for frame in 1..=6 {
        let ticks = clock.advance(std::time::Duration::from_secs_f64(1.0 / 90.0));
        println!("{frame}: {ticks} ticks, blend {:.2}", clock.blend());
    }
}
```

### hints
Count in ticks, not in milliseconds: a frame is 120 / 90 = 1⅓ ticks.

### answer
| Frame | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| Ticks | 1 | 1 | 2 | 1 | 1 | 2 |
| `blend` | 0.33 | 0.67 | 0 | 0.33 | 0.67 | 0 |

Without `blend` it moves 1, 1, 2, 1, 1, 2 units: every third step is twice as long. That's the judder, at a perfectly steady 90 frames a second. With `blend` it is drawn at `last tick − 1 + blend`: 0.33, 1.67, 3, 4.33, and so on, which is 1⅓ each time.

The tempting answer is "one tick a frame, and now and then two, so it hardly matters". The eye is very good at seeing just that ([[concept:blend]]).

## predict-last-shot
kind: activity predict
about: [[crates/winter-app/src/script.rs#parse]]
up: 9bdce9fd

```text
0    axis move 0 1
40   shot late.png
40   end
```

Before running it: is there an error, a picture, or neither? How many ticks does the game play, and what does it print?

Put it in a file outside the repository and run `cargo run --release -p winter-cli -- run FILE --out FOLDER`. Then change `40 end` to `41 end`.

### answer
Neither. It prints `after 40 ticks: walking at …`, and the folder is empty. The first tick is number 0, so 40 ticks are numbers 0 to 39, and number 40 never comes. With `41 end` there is a picture.

Most people expect a picture, since `shot` stands before `end`. Lines on one tick do happen in the order written, but only if that tick is played ([[crates/winter-app/src/run.rs#run-script]]). The same goes for a `tap` on the last line. If a test of yours seems to ignore its last instruction, look here first.

## trace-path
kind: activity trace
about: [[crates/winter-render/src/mesh.rs#motion-at]]
up: e63847d6

A vertex goes from 0 to 1 in one second, at rest at both ends, so the place is 3s² − 2s³. Work out where it is after 0.25, 0.5 and 1 second. Then **guess** where it is after 1.5 seconds and after 2, if nobody gives it another path.

Check with a test in your small game, `cargo test path -- --nocapture`:

```rust
#[test]
fn path() {
    let motion = winter::render::Motion { to: [1.0, 0.0, 0.0], duration: 1.0, ..Default::default() };
    for time in [0.25, 0.5, 1.0, 1.5, 2.0] {
        println!("{time}: {}", motion.at(Vec3::ZERO, time).x);
    }
}
```

### hints
For the guess, read what `s` is clamped to in [[crates/winter-render/src/mesh.rs#motion-at]], and put that number in the formula.

### answer
| Seconds | 0.25 | 0.5 | 1 | 1.5 | 2 |
|---|---|---|---|---|---|
| Place | 0.15625 | 0.5 | 1 | **0** | **0** |

At 0.25: 3 × 0.0625 − 2 × 0.015625 = 0.15625, well short of a quarter, as it starts from rest.

After the end nearly everybody guesses 1, "it has arrived". But `s` may go on to 1.5, and there the formula gives 3 × 2.25 − 2 × 3.375 = 0: it has gone all the way back. After that it goes on with the velocity it arrives with, which is 0, so it stays there. So a path must be *replaced* when it ends ([[concept:path-in-time]], [[crates/winter-mesh/src/mesh.gm#mover]]).

## predict-normals
kind: activity predict
about: [[crates/winter-mesh/src/skin.rs#update]]
up: 4326c286

A mesh is a regular grid of 101 × 101 points, each square cut into two triangles by the same diagonal. A rule lifts **one** point in the middle. When the `Skin` catches up,
1. how many points does it read again?
2. how many normals does it work out?
3. how many triangles does it send to the GPU?
4. what would the three answers be if the rule had changed the point's *colour*?

Draw the point and the triangles round it before you answer. Check 1 to 3 with `cargo test -p winter-mesh moving_a_point`, whose numbers are in [[crates/winter-mesh/tests/skin.rs]].

### hints
A normal is a sum over the faces round a point. Whose faces changed their shape?

### answer
1. **One.** Only its own attributes differ.
2. **Seven**: its own, and those of the six points it shares an edge with. Six triangles meet at it (not eight: the diagonals all go one way), and their other corners are six points. Each of those has faces that have tilted.
3. **None.** A triangle says *which* three points it joins, and that hasn't changed.
4. One point, **no** normals, no triangles. Colour doesn't change how light falls ([[crates/winter-mesh/src/skin.rs#read]]).

"One, since only one point moved" is the natural answer to 2, and gives a mesh that is lit wrongly around every change. "All of them" is what a simple program does, and is why it's slow: 10,201 instead of 7.

## predict-wash
kind: activity predict
about: [[crates/winter-render/src/scene.wgsl#wash]]
up: 2d9c8f36

A white sheet, and sheets of see-through paint in the same place, each covering half (alpha 128, strength 1). The middle pixel is looked at. White paper alone gives 255.

1. The list is `[black wash, white paper]`. Is the paper still white?
2. `[white paper, black wash, black wash]`. Lighter than, the same as, or darker than one wash?
3. `[white paper, red wash, blue wash]`: redder or bluer? What if red and blue change places?
4. `[white paper, black wash]`, with the wash moved to just *behind* the paper?

Write your answers down. 1 to 3 are checked by `cargo test -p winter-render washes`; read the test after it has passed.

### answer
1. **No, it's grey (187).** Everything solid is drawn first, wherever it stands in the list. The tempting answer is that a wash listed first lies underneath.
2. **Darker: 136.** Each covers half of what is there, so a quarter of the light is left. (187 and 136 rather than 128 and 64, because pictures are stored as sRGB.)
3. **Bluer**: (187, 136, 224) in red, green and blue. The last one covers half of what the first left. Swapped, it is (224, 136, 187).
4. **It can't be seen: 255.** The order of the list decides among washes. Whether something solid is in front is still decided by depth.

So for paint on paper, list the strokes in the order they were made ([[concept:wash]]). For glass in a room, you would have to sort by distance yourself.

## predict-climb
kind: activity predict investigate
about: [[crates/winter-physics/src/walk.rs#walk]]
up: 278f02d8

`sandbox/climb.script` taps "submerge" at tick 30 and then holds the stick forwards for 220 ticks, towards a wall 4.2 high. Swimming speed is 8 m/s.

Predict how it ends, in the wall, on top or on the ground, for each of these:
1. with `--tuning sandbox/anywhere.toml`, where every surface is soft;
2. with the usual tuning, where only the snow is.

And for 1: *up the stick* means "away from the camera". What makes it mean "upwards" once the wall is reached?

```text
cargo run --release -p winter-cli -- run sandbox/climb.script --out FOLDER --tuning sandbox/anywhere.toml
cargo run --release -p winter-cli -- run sandbox/climb.script --out FOLDER
```

### hints
220 ticks at 8 m/s is about 14.7 m of surface. For 2, read what has to be near for a dive in [[crates/winter-cli/src/sandbox.rs#walk]].

### answer
1. **On top of the wall**: `submerged at [-7.040, 4.200, -4.250] in object 2, facing [0.00, 1.00, 0.00]`. "Facing" is the surface's normal, so it lies on something level again, 4.2 up.
2. **On the ground, stopped by the wall**: `walking at [-6.283, 0.005, -1.166], on the ground`. The nearest surface at tick 30 is the floor, which isn't soft, so the tap does nothing, and it's an ordinary walk from then on. Nothing tells you that the tap was wasted.

The stick is tipped over to lie in whatever surface the swimmer is on ([[crates/winter-cli/src/sandbox.rs#heading]]). The walk itself turns the direction at each fold ([[crates/winter-physics/src/walk.rs#turn]]) but the sandbox throws that away and asks the stick again every tick.

## modify-poster
kind: activity modify
about: [[crates/winter-render/src/ink.wgsl#finish]]
up: 29623524

**Turn the board into a poster of exactly three colours**: paper, one flat colour for whatever is dark, and ink for the lines.

You work in a small game of your own, outside this repository:

```text
node red/activities/checks/start-game.js FOLDER
cd FOLDER
cargo run -- run play.script out
```

Look at `out/end.png`, and change only `src/look.wgsl`. It begins as a copy of what the engine does. The check plays the script and counts the colours in its pictures. All of them have to use the same three.

### hints
- Where do the 115 colours of `end.png` come from? Most are on the edges of things: the mean of a line and what's beside it.
- So don't average colours. Average two *questions* over the samples, "is this a line?" and "how light is this?", and pick one of three colours at the end.
- `edge_at`, `color_at`, `id_at` and `lightness` are there for the taking ([[crates/winter-render/src/ink.wgsl#edge-at]]). The sky has id 0.
- If it stops with "Shader 'ink' parsing error", the message won't say where. Go back to what worked and change less. `from` is a reserved word.

### check
```
node red/activities/checks/poster.js FOLDER
```

### answer
One way:

```wgsl
fn finish(pixel: vec2i) -> vec3f {
    let n = params.supersample;
    var line = 0.0;
    var light = 0.0;
    for (var y = 0; y < n; y++) {
        for (var x = 0; x < n; x++) {
            let p = pixel * n + vec2i(x, y);
            line += edge_at(p, params.line_radius);
            light += select(lightness(color_at(p)), 1.0, id_at(p) == 0u);
        }
    }
    let samples = f32(n * n);
    if line / samples > 0.4 { return vec3f(0.02, 0.02, 0.05); }
    if light / samples < 0.6 { return vec3f(0.8, 0.15, 0.05); }
    return vec3f(0.9, 0.85, 0.7);
}
```

The lines have hard steps now, which is the price of three colours. What this shows is the point of the maps: the finish knows *what* is at a pixel, so it can draw the pawn's outline in ink even where pawn and shadow have the same colour ([[concept:finish-shader]]).

Go on from here: draw the dark parts as dots with `fract(vec2f(pixel) / 6.0)`, or as strokes with [[crates/winter-render/src/ink.wgsl#pencil|`stroke`]].

## make-tiny-game
kind: activity make
about: [[crates/winter-app/src/run.rs#game-trait]]
up: 16382a25

**Make the board into a game**: something to reach, collect, avoid or push, with an end.

Make a new one with `node red/activities/checks/start-game.js FOLDER`, or go on with your poster. What it has to have:
1. The state is in the graph, and at least one **new rule of yours** changes it.
2. `play.script` plays it to its end, with a picture near the beginning and one at the end.
3. When it's over, the last line printed after a script begins with `finished`. If nobody does anything, it must not.
4. A test plays it to its end, and everything can still be done with a gamepad.

Plan before you write. What are the nodes? Which rule ends it, or is the end something that Rust *sees* in the graph? What must `view` read from the graph?

Then ask the tutor to review it, above all where you drew the line between rules and Rust.

### hints
- Write the rule first, and try it without any Rust: `cargo run -p winter-cli -- check FILE`, and `graph FILE RULE...` for rules that take no arguments ([[crates/winter-cli/src/main.rs#graph]]).
- Rust finds classes, attributes and rules by *name*, when it runs. A misspelt one compiles.
- Every new thing needs an object number of its own, from 1 ([[crates/winter-render/src/scene.rs#instance]]).
- In a test, leave the `shot` lines out of the script, and it needs no GPU.

### check
```
node red/activities/checks/tiny-game.js FOLDER
```

### answer
The smallest that passes is a game of coins, about 25 lines more than the board:

```text
node class Coin { x:int; z:int; }

rule Take(you:You) {
    c:Coin;
    if { c.x == you.x && c.z == you.z; }
    modify { delete(c); }
}
```

`Begin` makes three coins as well. `tick` applies `Take` after the steps. `view` goes through `graph.nodes_of(coin)` and adds an instance for each. `describe` says `finished` when there are none left. No list of coins is kept in Rust, so there's nothing that could disagree with the graph.

The check can't tell whether it's *fun*, nor whether the state is really in the graph. Ask yourself: if you saved the graph and nothing else, could you go on playing?

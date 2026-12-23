Notes on game.rs: walking about in the world, acting on it, and drawing it.

## file
at: file
kind: overview subgoals
concepts: game-loop fixed-step
hash: 5e998b4ed88d
up: 633a5fb6

This file is the game as Winter's app layer sees it: `Redraw` implements the engine's [[winter:crates/winter-app/src/run.rs#game-trait|Game]] trait, so the engine calls `tick` at a fixed rate and `view` once per frame ([[winter:concept:fixed-step]]).

Coming from Unity: `tick` is `FixedUpdate` and `view` is `LateUpdate` plus rendering, but there are no GameObjects. `view` builds a fresh list of mesh instances each frame from `World`'s cells ([[#draw]]). Nothing persists in the scene between frames except the meshes.

What happens each tick ([[#tick]]):
1. read look input and turn the camera;
2. [[#walk]]: move, fall, jump, drown;
3. [[#act]]: cast, take or write words, collect stars, all via rules in [[rules/redraw.grg]];
4. every 0.09 s, run the `Tick` rule (and `Turn` at the end);
5. fade colour in for found stars, and keep the lens's preview up to date ([[#lens]]).

## constants
at: 15-20
sym: const GRAVITY
kind: purpose pitfall
hash: 480750b1e38c
up: 8f0ed91d

`TICK` is the period of the **rule** tick, about 11 a second, separate from the engine's 120 ticks a second ([[winter:crates/winter-app/src/run.rs#config]]). The wave in [[rules/redraw.grg#tick]] moves one ring per rule tick, so `TICK` sets how fast redraws spread.

`WORDS` is the game's word list for the ASCII medium. An index into it is what [[winter:crates/winter-render/src/media.rs#medium]] packs next to the medium ("word 2" is WALL). **Pitfall:** these indices are written as bare numbers in [[#draw]] (`m, 2` for a wall), so reordering this array silently relabels things.

## medium-fn
at: 94-101
sym: fn medium(number: u8)
kind: purpose
concepts: media-cycle
hash: 0af751b04d48

Converts a plot's medium number (from the graph) into the renderer's `Medium`. It's an explicit `match`, not a cast, so 0 and anything unexpected draw plainly instead of panicking.

## redraw-struct
at: 103-124
sym: pub struct Redraw
kind: purpose invariant
concepts: graph-is-truth
hash: 68863b24ddbb
up: 5a27d3df

Everything the game knows that *isn't* in the graph. The world's state lives in `world` ([[src/world.rs#world-struct]]). The rest is presentation and the player's body:
- `feet: [Vec3; 2]` holds last tick's position and this tick's. `view` blends between them, so motion is smooth at any frame rate ([[winter:concept:fixed-step]]).
- `redrawn[i]` is when cell `i` last changed medium, for the wave animation in [[#draw]].
- `ahead` is the lens's cached preview, with the cell and change count it was computed for ([[#lens]]).
- `changes` counts changes to the world. It's a version number, so the lens knows when its preview is stale.
- `dry` is the last safe place to stand, where drowning returns you ([[#walk]]).

## new
at: 126-153
sym: pub fn new(at: [f32; 3])
kind: usage pitfall
hash: 8d45085671bf

Makes the world, the meshes, and the starting state. `scene.beyond = Some(Box::new(scene.clone()))` gives the scene a second scene for the lens to show through a window, with the same meshes, made once here and filled in by [[#lens-window]].

The player's height starts at the floor under them, so `--at` can drop you anywhere without falling through.

## change
at: 155-169
sym: fn change
kind: purpose rationale
hash: 36453581e973
up: 5c763c20

Every rule the game applies goes through here, not straight to `world.apply`. It adds two things on top:
- which cells changed medium, recorded in `redrawn`, so [[#draw]] can animate the wave;
- `changes += 1` if anything changed, or if any rule other than `Tick` succeeded.

`Tick` is excluded from the second case because it always "succeeds" (its pattern is empty: [[rules/redraw.grg#tick]]). Counting it would mark the lens stale 11 times a second even when nothing moved.

## walk
at: 171-225
sym: fn walk
kind: runtime subgoals
concepts: media-laws
ask: activity:predict-jump
hash: 8fa79c8fc2b1
up: 9efcceba

Movement, in subgoals:
1. **Direction**: turn the move axis by the camera's yaw. Face where you're going.
2. **Horizontal move, one axis at a time**: a step is allowed if the floor there, and 0.3 further on, is less than 0.5 above your feet. Taking X and Z separately is what lets you slide along a wall instead of sticking to it.
3. **Jump or fall**: `v = √(2gh)` is the launch speed that peaks at height `h`. Here `h` is **4.9 on pixel ground and 1.0 elsewhere**, the third law of the media (the other two are in [[src/world.rs#cell-floor]]).
4. **Land**: if you're below the floor, rise towards it at 14 units a second. That's how you're lifted smoothly when ground is redrawn taller under you (water becoming drawn, say).
5. **Drown or remember**: drowning water returns you to `dry`, and dry ground you rest on becomes the new `dry`.

## act
at: 227-282
sym: fn act
kind: runtime usage
concepts: rule-parameters
hash: cb8460c48ddc
up: e1378427

Input becomes rules. Each action is a call to [[#change]] with a rule name and node arguments:
- **cast**: `Cast(plot under your feet)` ([[rules/redraw.grg#cast]]).
- **word**, if carrying: `Put(you, plot in front)`, otherwise `Take(you, nearest thing within 2.4)` ([[rules/redraw.grg#put]], [[rules/redraw.grg#take]]). Whether the rule matched decides the message.
- **stars**, every tick: if one is within 1.5 horizontally and vertically, `Collect` it.

Notice the division of labour. Rust decides *which* plot or thing you mean (geometry, which rules can't do). The rule decides *whether it is allowed* (the world's laws). There is one exception: Rust excludes stars from Take, which is a law rather than geometry ([[rules/redraw.grg#take]]).

## draw
at: 284-396
sym: fn draw
kind: runtime usage
concepts: media-rendering
hash: 02567c67e1b6
up: 87a70fef

Turns cells into mesh instances, every frame, from scratch. For each cell: a hex column of ground, plus whatever stands on it (wall, tree cones, spinning star with a light beam), then your body.

What makes the media work is one field: `surface: medium(m).with(word)` ([[winter:crates/winter-render/src/media.rs#medium]]). Every instance says which medium it's drawn in and which word labels it in ASCII. The renderer does the rest in its ink pass ([[winter:crates/winter-render/src/ink.wgsl#media]]). There's no per-medium mesh or material.

The `object` argument (the 3rd number) decides where ink outlines go: parts sharing an object number read as one object. Ground uses its height level, so terraces get outlines at their edges. Trees and stars use `1000 + i`, one object each.

`real` is false when drawing the lens's copy, which turns off the wave bounce (that copy has no redraw history).

You are drawn in the medium of the plot you stand on: "You are drawn as whatever you stand on is."

## tick
at: 403-444
sym: fn tick(&mut self
kind: runtime subgoals
concepts: fixed-step game-loop
hash: 41ff116db2d5

The engine calls this 120 times a second. Inside it runs a **second, slower clock**: `if self.seconds >= self.next`, the `Tick` rule runs and `next` is set `TICK` (0.09 s) from now. In whole engine ticks that is 11. Rules that make the world evolve run at a rate chosen for the game's feel, independent of input and physics.

`again` (R) replaces the whole game with a fresh one via `*self = new`. This is the simplest possible restart: everything, graph included, is rebuilt.

Colours fade towards found stars with `x += (goal - x) * min(dt * k, 1)`, an easing you'll see all over Winter games. It's frame-rate independent enough for small `dt`.

## lens
at: 430-443
sym: // Tries the rule out
kind: purpose rationale
concepts: snapshot
ask: activity:predict-split
hash: d7cc4654bf91
up: d23cb35d

While the lens is held, this answers "what would casting here do?" by actually doing it, on a copy: [[src/world.rs#split]], then `Cast` and nine `Tick`s, enough for the wave to finish. Since the rules are the only way the world changes, running them on a copy is an exact forecast, and there's no separate "preview" logic to keep in step. One thing is left out: once every star is found, the real world also gets `Turn`, and the copy only `Tick`. From then on the lens shows a world without the war.

It's only recomputed when `(cell, changes)` differs from last time. Standing still with nothing happening reuses the answer. This is why [[#change]] keeps `changes` as it does.

## view
at: 446-526
sym: fn view
kind: runtime subgoals
hash: a0aec6776c13

Called once per frame with `blend` between ticks. It returns the scene to draw and the camera.
1. **Camera**: a third-person camera, pulled back in 0.25 steps until something is in the way (a tree, or ground), so you never look through a wall.
2. **Draw the world** into the scene's instance list ([[#draw]]). The list is taken out of `self.scene` and put back, which avoids reallocating.
3. **Media**: the sky's medium is the medium under you, the word list comes from [[#constants]], and colour depends on found stars.
4. **Lens**: if it's open, draw the copy into the second scene and add a window onto it ([[#lens-window]]).
5. **Text** along the bottom ([[#text]]).

## lens-window
at: 481-516
sym: if self.lens > 0.02
kind: runtime usage
concepts: window
hash: e5cc129d40d4
up: f689f103

The lens is a **window** in the renderer's sense ([[winter:crates/winter-render/src/scene.rs#window]]): a surface that shows another scene. Here it shows `scene.beyond`, drawn from the copied world. `through: IDENTITY` means "look from the same place", so the lens shows *this* spot in the other world, like a magnifying glass into the future.

The disc with `window: Some(0)` is the glass and the ring without a window is the brass rim. Both are placed 2 units in front of the camera, facing it, and grow with `self.lens` as the button is held.

## text
at: 530-542
sym: fn text
kind: usage
hash: b12c8df0d3ec
up: efa25609

The three lines along the bottom: the law of the medium you stand in, the latest message, and stars found. Winter's renderer draws these in its own letters ([[winter:crates/winter-render/src/media.rs#medium]] packs them), in capitals only.

## finish
at: 544-567
sym: /// Skips to the end
kind: usage
hash: d478b76701b8
up: 5eb5ad1b

`finish` is `--finished` from [[src/main.rs#args]]: collect every star at once, to see the media war without playing. `describe` prints a one-line summary after a script runs, which is what the tests show when they fail.

## bindings
at: 570-606
sym: pub fn bindings
kind: usage
hash: fec6ce0c3ecd
up: 107f9b00

Names actions (`jump`, `cast`, `word`, `lens`, `again`) and axes (`move`, `look`) and binds each to keys, mouse and gamepad ([[winter:crates/winter-app/src/input.rs#bindings]]). Game code only ever asks about names (`tick.input.pressed("cast")`), so rebinding is done here alone. Scripts use the same names ([[winter:crates/winter-app/src/script.rs#file]]).

## tests
at: 608-662
sym: /// The way each
kind: usage pitfall
hash: 05023e7c995b
up: 05f8c9fc

Whole-game tests: start outside a region facing its star, play a script of input (`0 tap cast`, `axis move 0 1`, ...), and check the star was found. Each has a *negative* half (just walking fails) and a *positive* half (cast twice, then walk). So they prove that the puzzle needs the medium, not merely that it can be solved.

They run headless and fast with `cargo test -p redraw`, through [[winter:crates/winter-app/src/run.rs#run-script]].

**Pitfall:** the doc comment on line 608 ("The way each of the three regions lies from the middle") doesn't describe the `tests` module below it. It looks like a leftover from code that moved. Rust attaches it to `mod tests` anyway.

Notes on the stand-in character.

## file
at: file
kind: overview
concepts: walker game-loop
hash: b86e8ebb0443

A whole small game in 258 lines, without a graph: walk, jump, and dive into soft ground to swim along its surface, up walls too. It's there to try out the engine's collision and nothing else. The comment at the top says that it "is not a base for a real one", and it's right about the feel, but it is a good place to *read* how the parts fit: [[#tuning]], [[#walk]], [[#swim]], [[#tick]] and [[#view]].

Play it with `winter play`, or by script with `winter run sandbox/snow.script`.

## tuning
at: 21-34
sym: #[derive(Deserialize)]
kind: usage
concepts: walker
hash: a6eb7e10820e
up: d3bd9a61

What `sandbox/tuning.toml` must contain, name for name. Every field is required and no other is allowed (`deny_unknown_fields`), so a new one has to be added to `tuning.toml` *and* `anywhere.toml`, or the programs that read them stop at the start ([[crates/winter-app/src/live.rs#read-file]]).

`soft_surfaces` are values of `SurfacePoint::surface` ([[crates/winter-physics/src/world.rs#surface-point]]). The room has two: 1 is the snow, 0 all the rest.

## state
at: 36-58
sym: #[derive(Clone, Copy)]
kind: invariant
concepts: blend
hash: 5f8ae2d6dcf1

Walking and swimming have nothing in common, so each state carries only what it needs: a swimmer has no velocity and a walker no surface. There's no way to be "submerged with a leftover falling speed".

`centre` holds the last two places for drawing ([[concept:blend]]). It is the body's middle in one state and the point on the surface in the other, so the change between them slides over one tick instead of jumping.

## heading
at: 97-102
sym: /// Turns a stick direction into one
kind: rationale
hash: f5fec4fda5e5

Turns the stick by the camera, and then tips it over to lie in the surface, by the shortest turn from "up" to the normal. That one line makes "up the stick" mean *away* on a floor and *upwards* on a wall you're facing. On a ceiling the shortest turn is no longer unique, and there it can point any way.

[[#walk]] asks for it with up as the normal, and [[#swim]] with the surface's own.

## walk
at: 104-132
sym: fn walk(&self
kind: runtime subgoals
concepts: walker
hash: 7e7c8723c73d
up: 7e81f75b

The pattern for any body that uses [[crates/winter-physics/src/slide.rs#slide]]:
1. dive, if asked and the *nearest* surface within reach is soft. Something soft a little further away doesn't count;
2. ease the level speed towards what the stick wants. `1 − exp(−grip × seconds)` comes to the same at any tick rate, which `speed += (wanted − speed) × 0.1` wouldn't;
3. add gravity, always, also when standing;
4. jump, if standing at the *last* tick;
5. slide, and take the speed out of whatever was hit;
6. stand if something under the feet is flat enough (`normal.y > 0.7`, slopes up to about 45°).

[[seasons:src/game.rs]] has the same steps with more in between.

## swim
at: 134-150
sym: fn swim(&self
kind: runtime
concepts: walker
hash: 8847b6f974bb
up: 0f7e583b

[[crates/winter-physics/src/walk.rs#walk]] in use. The state is a `SurfacePoint` and nothing else, and `can_enter` lets it go only where it's soft. So a swimmer on the snow stops at its rim, and with `anywhere.toml` the whole room is open to it ([[activity:predict-climb]]).

Coming out, the feet are put clear of the surface whichever way it faces. From a wall the body's middle comes level with the point; from a ceiling, its head.

The direction isn't kept from one tick to the next, as it's worked out again from stick and normal.

## tick
at: 211-229
sym: fn tick(&mut self
kind: runtime
concepts: fixed-step
hash: 309ab4d231e2
up: ccfe5a1f

`look` is an amount and not a direction, so it's added without multiplying by the tick's length ([[crates/winter-app/src/input.rs#sources]]). The last line shifts the two places along: what was "now" becomes "before".

## view
at: 231-258
sym: fn view(&mut self
kind: runtime
concepts: blend
hash: 0d6786448de1

The smallest possible `view`: the scene was built once, and only one instance and the camera change. Body and camera both use the blended `at`, so neither judders against the other.

It finds the player's instance by its object number. That's fine for a dozen instances. The camera takes no notice of walls, so it goes through them.

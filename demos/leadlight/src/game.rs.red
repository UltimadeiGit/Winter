Notes on game.rs: flying, acting and drawing.

## file
at: file
kind: overview subgoals
concepts: window-graph winter:game-loop winter:fixed-step
hash: 2884a3e0f0d0
up: 633a5fb6

`Leadlight` is the game as Winter sees it ([[winter:crates/winter-app/src/run.rs#game-trait]]). The parts, in the order you'd want to read them:
1. **Each tick** ([[#tick]]): fly, act, and 30 times a second run the rules.
2. **Flying** ([[#fly]]): what keeps you out ([[#across]], [[#walls]]) and which chip you are in ([[#chip-at]]).
3. **Acting** ([[#act]]): melt, crack, fall. Each is one rule.
4. **Touching the dark** ([[#bring]]).
5. **Each frame** ([[#view]]): the changed glass, the instances ([[#draw]]), the text ([[#text]]).
6. **Tests**, with a player that finds its own way ([[#plan]]).

Rust does what needs a position, and rules what needs only the graph. The boundary is easy to see in [[#act]].

## constants
at: 18-30
sym: const SPEED: f32
kind: invariant pitfall
concepts: colour-bits light-on-screen
hash: 81170e96ec71
up: a5272b7b

Several of these must agree with something elsewhere:
- `START` with `vec2(0.6, 8.4)` in [[src/picture.rs#hue]];
- `SUN` with `SUN` in [[src/finish.wgsl#sun]];
- `STONE` is black because [[src/finish.wgsl#through]] takes any colour for light;
- `NAMES` is indexed by colour bits, so its order is that of [[rules/leadlight.gm#colour-comment]].

`TICK` is the time between two `Tick` rules, four of the engine's ticks. All the counts in the rules are in these.

## surface
at: 32-43
sym: /// The kinds of surface
kind: invariant
hash: 9c768f3e09fb
up: b5d6ed8a

The same numbers as in [[src/finish.wgsl#kinds]]. `POOL` and `SHADE` are glass and lead again, lying on the floor.

## pieces
at: 58-82
sym: /// Pieces of glass laid out
kind: usage
hash: 3e774e0629cd

Makes the bird. Each piece becomes two faces: glass, drawn in by 0.026, and lead, pushed out by 0.12 and lying a little behind. What sticks out is the lead edge.

You are "a piece of the window", but not one in the graph. Your body is a plain mesh, moved about by [[#draw]].

## shapes-new
at: 84-163
sym: impl Shapes {
kind: runtime
hash: fa0960306b2e

Every mesh, once. The glass and lead come in empty and are filled by a patch ([[#new]]). The wall is rings around the arch that widen towards the room, and then one flat ring out to the edges.

`falls` are five empty meshes, used in turn, so the sixth pane you let fall replaces the first on the floor.

## struct
at: 172-199
sym: pub struct Leadlight
kind: purpose invariant
concepts: winter:blend
hash: dd6cc31286a5

What the graph doesn't hold. Your place is `at`, for this tick and the last, so that [[#view]] can draw you in between.

`ahead` is worth knowing: the pane you are up against, found by [[#fly]] in every tick and used by [[#act]] and [[#text]]. It is an id, and the pane can be gone by the time a frame is drawn, so [[#text]] asks first ([[#stale-ahead]]).

`whole` is the time at which the heart was lit. While it's `None` the game is on.

## new
at: 201-244
sym: pub fn new() ->
kind: runtime
hash: 4b57ef2ae0fd
up: 46ea56f8

Builds the world and draws all of it once, through the same patches as every later change ([[src/glaze.rs#glaze-struct]]). `back: 1.0` starts the camera at the wide view, and [[#tick]] keeps it there for 1.6 seconds.

"Start again" calls this too, so a new game is new in every way. The text says "in other colours", but the window is the same each time. It's the rose that you may paint otherwise.

## across
at: 251-267
sym: /// The chip across a side
kind: purpose invariant
concepts: pane-life lead-life
hash: 43b5e5e3bfc7

**The law of where you can go.** By the pane beyond:

| pane | |
|---|---|
| `Shut`, `Dark`, `Murk` | never |
| `Lit` | always |
| `Loose`, `Gap` | if it's your colour, or clear, or the side is soft |

Soft is `Weld`, `Hot` and `Drip`: no lead, or lead that hasn't set. So for 1.2 seconds after a crack you can cross into *another* colour, and then you are that colour. That is the "step to the side you want" of the game.

It is Rust and no rule, as it is asked for every side nearby, 120 times a second.

## walls
at: 269-297
sym: /// Everything close by
kind: runtime
concepts: window-graph
hash: 1c90d670a3c5

Walks from chip to chip through whatever is open, as far as sides within 1.3 of you, and collects each side that isn't. There is no grid to keep up to date after a crack: the graph is what it searches, starting from your own chip.

Each wall comes with the pane behind it, for [[#fly]] to know what you touch. The edge of the window has none.

## chip-at
at: 299-318
sym: /// The chip at a place
kind: runtime
concepts: window-graph
hash: 7bfde6dbfa71

Which chip is a point in? Start in yours. If the point is beyond one of its sides, go across that side and ask again, up to 12 times. `None` if something closed is in between.

"Beyond a side" is two tests: point and middle are on different sides of the line, *and* the way from middle to point passes between its ends. The second is needed as a cut leaves chips with two sides in one straight line.

It starts at the graph's own `At` edge, so the graph and the position can't drift apart.

## fly
at: 320-384
sym: fn fly(&mut self
kind: runtime subgoals
concepts: winter:walker
hash: 00384a2659e1
up: d2d1d7f1

1. Ease the speed towards what the stick asks, and turn to face that way.
2. Find the walls around you ([[#walls]]).
3. Go where you want to, and get pushed out of every wall, eight times over. First with 0.09 of room, then with less, down to none, so narrow glass lets you squeeze through.
4. Find the chip you're now in. If it's another, `Enter` it ([[rules/leadlight.grg#enter]]).
5. If nothing works, stop, and drift to the middle of your chip.
6. Note what is **ahead**: the nearest wall in the direction you face.
7. Whatever dark or murky pane you touch, try to light ([[#bring]]).

7 needs no button. Being the right colour and touching is enough.

## touch
at: 371-383
sym: // The night gives way
kind: rationale
hash: f96b67731d05

`touched` is made into a list before any rule is applied. The first [[#bring]] can change the class of panes further on, so the kind is asked again for each inside the loop.

## bring
at: 386-428
sym: fn bring(&mut self
kind: runtime
concepts: tiers night
hash: 51918aa7b67c
up: c4973569

Tries [[rules/leadlight.grg#bring]] and turns the answer into words. If the rule refuses, Rust works out why: a petal beside it has that colour, or the shape wants another. It says nothing at murk, where you'd hear it all the time.

If it worked and the *next* tier is now open, this was the last shape of its tier. That is how it knows which message to give, without counting.

## act
at: 430-492
sym: fn act(&mut self
kind: runtime usage
concepts: winter:rule-parameters colour-bits
ask: activity:make-solder
hash: 23b8d4548804
up: 415974e7

One button at a time, in this order: melt, crack, fall. `mine` is whether you are in loose glass:

| button | in loose glass | in finished glass |
|---|---|---|
| melt, at loose glass | `Melt` | `Steep` |
| melt, at murk | `Free` | `Free` |
| crack | `Strike`, then `Dye` | refused |
| fall | `Drop` | refused |

`Strike` gets your exact place and the way you face, so *how you hold the bird* decides which side gets which colour ([[rules/leadlight.grg#unmix]]).

After a crack you stand right on the line. On that tick you're nearly always in the left half ([[rules/leadlight.grg#crack]] has the exception). On the next, [[#chip-at]] may find you in the right one, by a hair of rounding: when 360 directions were tried from one place, 93 of the 338 that began on the left changed over. So don't rely on either, and push the way you want to go.

**To add an ability**: a rule, a branch here, and a line in [[#bindings]]. [[activity:make-solder]] is just that.

## let-fall
at: 494-558
sym: /// Your pane drops out
kind: runtime
concepts: winter:path-in-time
hash: c19cc66bd7aa

The look of it is made *before* the rule is applied, as `Drop` takes the colour away.

Each piece gets one path from the window to the floor, and the graphics card does the falling ([[winter:concept:path-in-time]]). `lasts` is √(2h / 16), the time to fall from your height at 16 metres per second squared.

`landed` is the same mesh, lying still. [[#tick]] swaps it in when the time is up.

## text
at: 560-606
sym: fn text(&self)
kind: runtime
concepts: colour-bits
hash: f4ea7877225f
up: f43bbbde

Two lines: news or what is still to be done ([[#goal]]), and what you can do right here. The second is the game's only lesson. It names the button that fits, or says where you can go if there is none to press.

`hue | other != 7` is the test from [[rules/leadlight.grg#mixed]], in Rust.

It looks only at your colour and at what is ahead, not at the glass you are in. In finished glass it can still offer "CRACK IT", which [[#act]] then refuses.

## stale-ahead
at: 585-586
sym: // The pane ahead may have gone
kind: pitfall
concepts: winter:blend
hash: 124d2355ba3f
up: ed836e6b

`Melt` deletes the pane you were facing ([[rules/leadlight.grg#empty]]), and `self.ahead` still holds its id until [[#fly]] looks again in the next tick. A crack that runs on can delete it too, when all its chips go over to the pane that is cut from it. A frame can be drawn in between: at 120 frames a second or more, a frame has one tick or none.

So the text asks `has_node` before anything else. A pane that is gone counts as nothing ahead, for the one frame it takes. Without that, `pane_kind` panics with "is gone".

[[#act]] needs no such question, as it comes right after `fly` in the same tick. Anything else that uses `ahead` later than that does.

The test `a_picture_can_be_drawn_after_any_tick` plays the whole of `play.script` and draws after every tick. The other tests never draw, so they can't find a mistake of this kind.

## goal
at: 610-637
sym: /// What is still to be done
kind: runtime
concepts: tiers
hash: ae017a437397

Looks at the highest tier that is open, and lists its shapes that aren't done. The greeting shows only while nothing has been melted, cracked or dropped, and all three figures of the sea are dark.

## draw
at: 639-737
sym: fn draw(&mut self, at
kind: runtime
concepts: light-on-screen
hash: 06f3b248a3ed
up: 89acf8a8

A new list of instances for every frame. The window is two instances, however much glass is in it.

**`lying` is the trick for the light on the floor.** The same glass and lead are drawn a second time with a matrix that turns height into distance from the wall (1.33 metres for each metre up), moves it to the side as well (0.29 metres for each metre up), both along `SUN`, and flattens the rest. So the pool of light is right for every crack with no work at all.

`glow: 0.0` for the glass, and 1 for everything else: how much shows is then up to the alpha in each vertex ([[src/glaze.rs#color]]).

## tick
at: 751-808
sym: fn tick(&mut self, tick
kind: runtime subgoals
concepts: winter:fixed-step
hash: 76871ad759e6
up: 183b1954

120 times a second:
1. start again, if asked;
2. [[#fly]] and [[#act]], or once the window is whole, drift to the heart;
3. every fourth time, the rule `Tick` ([[rules/leadlight.grg#tick]]) and then `Dye`;
4. every 4 seconds, `Renew` for each of the three primaries ([[rules/leadlight.grg#renew]]);
5. drops, trail, camera and daylight, which are only for show.

`self.next += TICK`, and not `= seconds + TICK`, keeps the rules at 30 a second on average, whatever rounding does.

`day` follows the share of shapes that are done. The sun, the beams and the brightness of the church all hang on it.

## view
at: 810-859
sym: fn view(&mut self, blend
kind: runtime invariant
concepts: place-patch winter:blend
hash: f64b694119c0
up: 1bf0bad6

First the glass: [[src/glaze.rs#update]] finds what changed since the last frame. It doesn't matter how many ticks that was, or that a script draws none at all for a long time.

Then the camera, between a near place and a far one. `t` is `back` made smooth at both ends.

**`scene.tune` is a private agreement with the shader**: sixteen numbers with no names. The table is in [[src/finish.wgsl#look]].

`scene.light` comes from behind the window, so the front of everything is in shadow and only what glows shows a colour.

## describe
at: 862-879
sym: impl Leadlight {
kind: usage
hash: cbd67ecb5816

One line about how the game stands, for scripts, tests and checks. `remade` is how many sides the *last drawn frame* made. In a script without pictures that is still the 2,038 of the start.

## bindings
at: 881-924
sym: pub fn bindings()
kind: usage
concepts: winter:scripted-play
hash: 92d0455a7bc8
up: 107f9b00

The names that [[#act]], [[#fly]] and every script use ([[winter:crates/winter-app/src/input.rs#bindings]]). A new action needs a gamepad button as well: the test `everything_can_be_done_with_a_gamepad` asks for it.

## whole-test
at: 938-956
sym: fn everything_can_be_done_with_a_gamepad
kind: usage
hash: 4225a05cd21d

`the_window_can_be_finished` plays the recorded game and asks that every pane is lit. It fails after almost any change to the glass or the rules, and then the cure is to record again ([[#record]]). Only if that fails as well is the game broken.

## plan
at: 984-1058
sym: enum Step {
kind: runtime subgoals
concepts: colour-bits pane-life
hash: 300ed4460472

A player for the tests. It looks for the cheapest way to *any* shape that would take your colour (Dijkstra's algorithm), where a place is a chip **and a colour**. Flying costs 1, melting 4 or 5, a crack 9, falling 14.

It has to know the rules of the game a second time: what mixes, what a crack leaves, where you may go. If you change those in the rules, change them here, or it plans what can't be done.

`avoid` lists sides not to cross, for ways that have been tried in vain ([[#finish]]).

It gives only the first step. The rest is planned afresh once that is taken, as the glass will have changed.

## finish
at: 1061-1120
sym: /// Plays on by itself
kind: runtime
hash: 0cbcb1411f99

Carries out one step of the plan ([[#plan]]) at a time by writing two or three lines of script and playing them. So what it does is what a person could do with the same buttons, and the lines together make a script.

`still` is for corners. After 40 rounds without getting anywhere it flies in circles for a while.

`avoid` is for ways that lead nowhere though it keeps moving. Two routes that cost the same can have it turn round between them for ever, and a gap just over the 0.24 that [[#plan]] takes for wide enough can be too narrow after all. So if no new shape is lit for 15 seconds, the side it is after is left out until one is. Waiting less would change the script that [[#record]] writes, or might: with 15 it is the same as before. A larger limit than 0.24 was tried instead, and only made it get stuck elsewhere.

## record
at: 1141-1152
sym: /// Run this after changing
kind: usage
hash: 46820ac45ebd

Writes [[play.script]]. `#[ignore]` keeps it out of an ordinary test run, since it changes a file.

## spoil-test
at: 1154-1180
sym: fn nothing_you_do_can_spoil_the_window
kind: rationale
concepts: colour-bits
hash: 0ced749384a0
up: 60eac1a1

The promise "nothing you do can spoil the window", tested: 12 times over, make 1,200 short flights in random directions with random buttons, and then see whether the player can still finish. [[rules/leadlight.grg#renew]] and [[rules/leadlight.grg#late]] are what it leans on.

**The flights differ between systems.** They come from `hash`, which magnifies the last digits of a sine, and Windows and Linux round those differently. So a seed that fails on one can pass on the other.

**Open question:** with seeds 0 to 399 on Linux, 5 were not finished: 102, 280, 291, 351 and 385. With 4,000 seconds instead of 400, 280 was. Whether the other four are windows that really are spoiled, or only beyond this player ([[#finish]]), hasn't been found out.

## speed-test
at: 1182-1224
sym: /// cargo test --release -p leadlight speed
kind: usage
hash: 652b8b4583b8
up: 831f76ef

Prints times and proves nothing, as it says. Where it was tried: 4.3 to 4.9 ms to draw a frame, and at worst, during the last light, 4.7 ms for four ticks with their rules and 10.4 ms for `view`, where nearly all the work is [[src/glaze.rs#update]] (the rest only makes a list of instances).

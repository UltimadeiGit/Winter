Notes on input: actions, axes and motions, by name.

## file
at: file
kind: overview
concepts: scripted-play
hash: 4f7abac8868e
up: 39b24af0

Games never ask "is the E key down?". They ask "is `cast` pressed?" ([[#bindings]]). This file maps physical buttons, sticks and mice to those names each tick, and supports keyboard, mouse, mouse wheel and gamepads (including PlayStation controllers, in [[crates/winter-app/src/sony.rs]]).

There are two halves:
- **What a game sees**: `Bindings` (names to sources) and `Input` (what each name is doing this tick, [[#input-struct]]).
- **What the window's loop uses**: `Devices` ([[#devices]]), which gathers events between ticks, and [[#read]], which turns them into an `Input`.

A script fills in the same `Input` with no `Devices` at all ([[crates/winter-app/src/script.rs#play]]), through the methods in [[#set-held]]. Fingers on a touch screen are the exception: they have no names, and a game gets them as they are ([[#touch]]).

## sources
at: 18-39
sym: /// Something that can be held in a direction.
kind: rationale usage
concepts: fixed-step
hash: 728486c74ded
up: 1c4a21f2

Why sticks and mice are kept apart as `AxisSource` and `MotionSource`: a stick says *where it is* and a mouse says *how far it went*. Walking wants the first, turning a camera the second. So a stick can be either, but a mouse can only be a motion.

The number in a `MotionSource` differs with its kind. `Mouse(0.0025)` is an amount for each pixel moved, and must not be multiplied by the tick's length. `RightStick(2.5)` is an amount **per second** at full tilt, and [[#fill]] has multiplied it by the length already. The game just adds up what `motion("look")` gives.

`Wheel(scale)` is an amount per **notch**. A wheel that clicks gives whole notches; a touchpad gives pixels, which [[crates/winter-app/src/run.rs#pixels-per-notch]] turns into notches. Its y is positive when the wheel is rolled away from you (the usual "scroll up", which a game would take for zooming in) and its x to the right, so unlike the mouse nothing is turned round. The wheel is only ever a motion: it says how far it went, never where it is.

## bindings
at: 51-69
sym: impl Bindings {
kind: usage
concepts: game-loop
hash: c9dabded4862

Three kinds of named input:
- **action**: a button. Ask `held`, `pressed` (went down this tick) or `released`.
- **axis**: a direction held, at most length 1, such as WASD or a stick. Ask `axis(name)`.
- **motion**: an amount moved since the last tick, such as the mouse turning the camera. Ask `motion(name)`.

Each name can have several sources, so one action works from keyboard, mouse and gamepad. `beyond_gamepads()` lists actions a gamepad can't do. redraw has a test that this is empty ([[redraw:src/game.rs#bindings]]). Scripts use the same names ([[crates/winter-app/src/script.rs#file]]).

## beyond-gamepads
at: 71-83
sym: impl Bindings {
kind: usage rationale
hash: ef8e000b2359

The names that no gamepad source is bound to. A game tests that this is empty, or lists the ones it allows: a rule of the house from [[docs/making-a-game.md]], made checkable. It only knows that *something* on a pad is bound, not that the button is free: two actions on the same button pass. The mouse and the wheel are the motions that are not on a pad, so a zoom bound only to the wheel is listed (`the_wheel_turns_once_and_only_on_the_desk`).

## input-struct
at: 143-185
sym: /// The state of every action for one tick.
kind: usage pitfall
hash: 719be6188ec3

What every name is doing in this tick. `pressed` and `released` last one tick; `held` lasts as long as the button. A quick tap can begin and end between two ticks: then `pressed` and `released` are both true and `held` is false. So test `pressed` for a jump, never "held now and not last tick".

**Asking for a name that was never bound panics** (`nothing is bound to 'jmup'`). That's deliberate: names are plain strings, a wrong one can only be a typo, and quietly answering "not pressed" would hide it. The panic comes when that line of the game first *runs*, though, so a typo in a rarely used branch waits there. A script that uses every action finds them ([[concept:scripted-play]]).

## set-held
at: 195-227
sym: /// Clears what lasts a single tick
kind: invariant
concepts: scripted-play
hash: ad6b424f7511
up: 305acdbc

The only ways to change an `Input`, shared by devices, scripts and games that make one of their own out of something else ([[#touch]]), so that all follow the same rules:
- `next_tick` clears `pressed`, `released` and motions. It leaves axes alone, so whoever fills it in must set those each tick, or mean them to last. Scripts mean them to last.
- `set_held(name, held, tapped)` works out presses from what was held before. `tapped` is for a press that has already ended.
- `set_axis` cuts the length down to 1. That's why W and D together are no faster than W. Only what is longer by more than a millionth is cut: a vector that was cut already is often a hair too long, and dividing it once more changes its last digits. A script that says what was read from `Input` before would then play back something else (`an_axis_that_was_cut_down_stays_as_it_is`).

Each says whether the name exists, which is how a script's names are checked before it runs ([[crates/winter-app/src/script.rs#parse]]).

## desk
at: 243-252
sym: /// The number of the keyboard and mouse.
kind: invariant
hash: 6405012c4c3d
up: 76a668c4

Devices are known by number: 0 is the desk, and gamepad *n* in `known` is device *n* + 1. Numbers are never reused or moved, so that a player who pulls out a cable and puts it back is still the same player. The two kinds of gamepad share one row of numbers, in the order they were first seen.

The same numbers are used in scripts (`tap 1/jump`, [[crates/winter-app/src/script.rs#split]]) and are the index into `Tick::each` ([[crates/winter-app/src/run.rs#tick-struct]]).

## devices
at: 254-315
sym: /// The state of the actual devices.
kind: purpose invariant
hash: 215aa18fae44

What has happened on real devices since the last tick. It keeps two sets because one can't tell the whole story: `down` is what is held now, and `tapped` is everything that *went* down since the last tick, even if it's up again. At 120 ticks a second a fast click can fall between two ticks, and with `down` alone it would be lost (`a_tap_between_ticks_is_not_lost`).

`change` only adds to `tapped` if the button wasn't down already. Systems repeat a held key as if it were pressed again and again, and that check is what makes holding a key count as one press.

`release_all` empties `down`, for all devices, gamepads too, and lifts all fingers ([[#fingers]]). A pad button held while the window loses focus must be let go and pressed again.

`mouse` and `wheel` add up what has moved since the last tick, in pixels and notches. Both belong to the desk, device 0.

[[#read]] empties `tapped`, `mouse` and `wheel` once a tick has seen them.

## poll-pads
at: 327-367
sym: pub fn poll_pads
kind: runtime
hash: ad290609149d

Gamepads don't send events to the window, so they're asked once a frame. First the changes that [[crates/winter-app/src/sony.rs]] has sent from its thread, then gilrs, which covers Xbox and other pads.

gilrs may *also* list a Sony controller, and then every press would count twice, on two devices. So anything there with Sony's vendor number is ignored (`twice`). **The price:** if the HID side can't open a Sony pad, it doesn't work through gilrs either.

That holds only where there is a HID side. On Linux `sony` is `None`, and gilrs is the *only* one to offer these controllers, so they must not be ignored there ([[crates/winter-app/src/sony.rs#file]]).

Pads of both kinds are given a number here as soon as they're connected, even if nobody has touched them, so `Tick::each` has a place for them from the next tick. Sticks need that: they send no changes, and [[#stick]] asks only pads that have a number.

A pad that is unplugged has all its buttons taken out of `down`, or they would be held for ever.

## read
at: 374-390
sym: /// Fills in `input` for the next tick
kind: runtime
concepts: fixed-step
hash: e37160332bf1

Called once per tick, not per frame. It fills in the `Input` for all devices together, then one for each alone, and only then forgets taps, mouse movement and wheel notches. So if a frame has two ticks, the first gets all the mouse movement and the second none; the wheel is the same. If a frame has no ticks, taps and movement wait for the next that has.

## fill
at: 395-440
sym: /// What one device does, or all of them together.
kind: runtime
hash: c86e29b8078e
up: 39b24af0

The same code answers for one device and for all: `only` is a device number or `None`, and `devices` is the range it stands for. Sources of a name are combined according to what they are:
- **actions**: any source will do;
- **axes**: added, then cut to length 1, so W on the keyboard and a stick pushed back cancel out;
- **motions**: added.

The mouse's y is turned round because screens measure downwards, while up is positive everywhere else in Winter. The wheel's arrives the right way round already ([[#sources]]). Both count only for the desk and for all devices together, never for a gamepad alone.

Scripts don't come this way, but combine devices by the same rules ([[crates/winter-app/src/script.rs#play]]).

## stick
at: 443-466
sym: /// The most tilted stick of one gamepad
kind: rationale
hash: 473d2609bf60
up: 5b108c33

Of all gamepads, the most tilted stick wins; adding them up would let one pad's drift disturb another's aim.

A stick at rest is never exactly at 0, so the first 15% count as nothing. What's left is stretched to start from 0 again (`(length − 0.15) / 0.85`), so there's no jump in speed at the edge of the dead zone. The dead zone is round: it's the length that is measured, not x and y apart, which would make diagonals snap to straight lines.

Sticks of Sony pads arrive as they are, from [[crates/winter-app/src/sony.rs#read]], and get their dead zone here too.

## tests
at: 469-580
sym: #[cfg(test)]
kind: usage
hash: 17f5d2a5aedc

These build a `Devices` by hand with `pads: None, sony: None`, or a `Sony` whose sticks are made up, so they need no hardware. Each name is a promise other code relies on. `devices_can_be_told_apart` is the one to read for how numbers are given out: Sony pads 7 and 3 become devices 1 and 2, by order of arrival ([[#desk]]). `the_wheel_turns_once_and_only_on_the_desk` checks that notches are scaled, added up, seen by one tick only, and not by a gamepad's own `Input`.

## touch
sym: pub struct Touch {
kind: usage rationale
up: 5d83f52d

Fingers on a touch screen are handed to the game as they are, by `Input::touches`, and not as actions or sticks: which part of the screen does what is the game's to say, and differs from game to game. A game that wants fingers to do what a gamepad does makes an [[#input-struct]] of its own, and tells it by `set_held` and `set_axis` what is held, after a `next_tick` in each tick.

Places are measured from the middle in halves of the height, as `Camera::project` has them ([[crates/winter-render/src/scene.rs#camera]]). So a distance means the same to both sides, and on a screen of any shape. How wide the screen is isn't told.

Only the `input` of a tick has them, and none of `each`: a screen is nobody's device. Scripts can have them too ([[crates/winter-app/src/script.rs#parse]]).

**Pitfall:** a system gives a finger's number to the next one as soon as it is free, so within one tick two may have the same. The first then has `ended`.

## fingers
sym: pub(crate) struct Fingers(
kind: invariant
concepts: fixed-step

A finger stays in the list for the tick after it was lifted, so that one which landed and left between two ticks is seen once, with `began` and `ended`. It's the same promise as `pressed` makes for buttons ([[#set-held]]). `next_tick` then takes it out. Between two ticks there can be several frames or none, which doesn't matter: only a tick uses anything up.

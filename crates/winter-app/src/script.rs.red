Notes on scripts: input written down in advance.

## file
at: file
kind: overview usage
concepts: fixed-step scripted-play
hash: daf70d5c284a
up: b2b728b3

A script is a text file of input, one line per instruction, each starting with the tick it happens on (120 ticks a second, by default). `axis` holds until changed, `tap` presses and releases in one tick, `motion` moves for one tick, `shot` saves a picture, and `end` stops. A motion is written as the game will see it, already scaled, whatever it is bound to: the mouse, a stick or the wheel ([[crates/winter-app/src/input.rs#sources]]). `touch` lands or moves a finger and `lift` lifts it. The format is in the comment at the top of the file.

Because games run on fixed ticks ([[concept:fixed-step]]), the same script always plays the same game the same way. That makes scripts usable as tests ([[redraw:src/game.rs#tests]]) and as demos ([[redraw:demo:lake-script]]). Names are checked against the game's bindings when the script is parsed ([[crates/winter-app/src/input.rs#bindings]]).

A script goes through two steps: [[#parse]] once, then [[#play]] for every tick.

## parse
at: 43-89
sym: impl Script {
kind: usage pitfall
ask: activity:predict-last-shot
hash: b425205216a4
up: 1a5ee28b

Reads the whole script and stops at the first mistake, with its line number. Names are checked by trying each instruction out on a throwaway `Input`, so what counts as bound is decided in one place ([[crates/winter-app/src/input.rs#set-held]]).

`touch` and `lift` are fingers on a touch screen ([[crates/winter-app/src/input.rs#touch]]). They have numbers and no names, belong to no device, and nothing about them can be unbound.

Rules that aren't obvious:
- Lines must be in order of tick. Lines on the *same* tick are fine, and happen in the order written.
- `end` is required and must be last.
- **Nothing on the `end` tick happens.** `40 shot a.png` followed by `40 end` parses and saves no picture, without a word. End at least one tick later.
- An action can be given an axis's instruction only if both are bound under that name, so `axis jump 0 1` is refused as "not bound" even though `jump` exists.

## devices-count
at: 100-104
sym: /// How many devices it plays on.
kind: runtime
hash: d1fe9a7c7d9a
up: d6d8b8f6

One more than the largest device number any line names, so `Tick::each` is just long enough for the script. A game that looks at `each[1]` without checking will work in a script that says `1/…` somewhere and panic in one that doesn't.

With real devices `each` has at least the keyboard, and one more for each gamepad seen ([[crates/winter-app/src/run.rs#tick-struct]]).

## play
at: 106-124
sym: /// Updates the input for a tick.
kind: runtime
concepts: scripted-play
hash: 35118fb46d60
up: ad67bcb4

Clears what lasts one tick, then does the lines for this tick to **two** inputs: the device named, and the one for all devices together.

The one for all together is worked out from `each`, by the rules for real devices ([[crates/winter-app/src/input.rs#fill]]): an action is held as long as *any* device holds it, and an axis is what the desk says plus the most tilted of the gamepads. So after `0 press jump`, `1 press 1/jump`, `2 release 1/jump` it's still held, by device 0. With one device an axis is taken as it stands, since working it out again could change its last digit, and with it a recorded game.

Fingers go only into the one for all together, as with a real screen.

A second `press` in a row isn't a new press. A `tap` on something already held *is* one, and also lets it go: `held` is false from then on, until the next `press`, unless another device holds it.

## split
at: 157-174
sym: /// The number of the device
kind: usage
hash: 16f306ad3002
up: edea8475

`1/jump` is `jump` on device 1: the first gamepad ([[crates/winter-app/src/input.rs#desk]]). Without a number it is device 0, the keyboard and mouse, *whatever the action is bound to*. If what stands before the slash isn't a number, the whole word is taken as a name, and is then refused as not bound.

## tests
at: 184-253
sym: #[cfg(test)]
kind: usage
hash: 6113841a8fb0
up: e99bc218

`plays_back_in_order` is a table of what each instruction does to `pressed`, `held` and `released`, tick by tick. It's the clearest statement of `tap`: pressed and released, but not held, all in one tick. That is also how a real tap between two ticks arrives ([[crates/winter-app/src/input.rs#input-struct]]).

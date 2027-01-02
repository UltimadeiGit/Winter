Notes on winter-app's public face.

## file
at: file
kind: overview
concepts: game-loop fixed-step
hash: bb7fa53f74c1

Everything between a game and the outside world, apart from drawing. A game sees very little of it: it implements `Game`, names its inputs with `Bindings`, and hands itself to one of two runners. In reading order:
1. [[crates/winter-app/src/run.rs]]: the `Game` trait and the two loops, in a window and from a script. Start here.
2. [[crates/winter-app/src/input.rs]]: buttons, sticks and mice as named actions.
3. [[crates/winter-app/src/script.rs]]: the same names, played from a text file.
4. [[crates/winter-app/src/time.rs]]: how uneven frames become even ticks.
5. [[crates/winter-app/src/live.rs]]: numbers you can tune in a file while playing.
6. [[crates/winter-app/src/sony.rs]]: PlayStation gamepads, which Windows doesn't offer in the usual way.

`KeyCode`, `MouseButton` and `PadButton` are winit's and gilrs's own types, passed on so that a game needs neither crate. `PadButton` is `gilrs::Button` under another name, to keep it apart from this crate's `Button`, which can be a key, a mouse button or a pad button. `android`, on that system only, is what winit passes on from `android-activity` ([[crates/winter-app/src/run.rs#android]]).

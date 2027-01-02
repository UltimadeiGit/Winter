Notes on running a game: the loop, in a window or from a script.

## file
at: file
kind: overview
concepts: game-loop fixed-step scripted-play
hash: 9ff64d1504be

Winter owns the game loop. A game implements [[#game-trait]] and hands itself to [[#run-window]] or [[#run-script]], which call its methods at the right times. Coming from Unity, this is the part of the engine you never see there; here it's under 500 readable lines.

The two runners share the trait and nothing else. [[#run-script]] is a plain `for` loop and the quickest way to see what a tick is. The window's loop is the same thing with a clock, real devices and a screen round it: [[#frame]] is its heart, and [[#events]] turns the system's messages into input.

## tick-struct
at: 27-36
sym: pub struct Tick
kind: usage
concepts: fixed-step
hash: ca1d26b3a1ad
up: e99bc218

What a game gets each tick:
- `input`: every device taken together. Ask it about actions by name, as in `tick.input.pressed("jump")` ([[crates/winter-app/src/input.rs#input-struct]]).
- `each`: the same questions, one device at a time. `each[0]` is the keyboard and mouse, and gamepads follow in the order they were first seen. Only a game for several players needs it.
- `seconds`: the tick's length, always the same, 1/120 by default.
- `number`: ticks since the start.

`each` can grow while playing, when a gamepad is first noticed, and never shrinks. Don't take its length as the number of players.

## game-trait
at: 38-52
sym: pub trait Game
kind: usage purpose
concepts: game-loop fixed-step blend
hash: c69034eff91e
up: 107f9b00

Three methods make a game:
- `bindings()`: which inputs the game has, by name ([[crates/winter-app/src/input.rs#bindings]]). It's asked once, before the first tick, so bindings can't change during play.
- `tick(&Tick)`: move the game on by exactly one fixed step. Game logic goes here, and only here.
- `view(blend)`: say what to draw, once per frame. `blend` is 0 just after a tick and nears 1 just before the next. A game draws each thing that far between its *last two* places, so it shows what is up to one tick old ([[concept:blend]]). Frames and ticks aren't in step.

`title` is optional, for a window title that says something new now and then. So is `screen`, for a game with a setting for fullscreen ([[#fullscreen]]). Scripts ask for neither.

`view` takes `&mut self` so a game can reuse buffers, but it shouldn't change the game's *state*. If it does, scripts (which view only when taking pictures) and windows (which view every frame) would play differently.

**Pitfall:** the window also calls `view(1.0)` once *before the first tick*, to have a scene to set the renderer up with ([[#open]]). So a new game must be fit to be drawn straight away.

Example: [[redraw:src/game.rs#file]].

## config
at: 74-94
sym: pub struct Config
kind: usage
hash: 53d2ccfa6f1c

Title, size, render settings, and `ticks_per_second` (120 by default). `size` is the window's when played in one, and the pictures' in a script. `frames` closes the window after that many frames, for automated checks, and also prints how even they were ([[#describe]]). Games set the fields they care about and take the rest from `..Config::default()`.

On Android there is one more field, `android` ([[#android]]).

`render` is copied into the renderer once and a game never gets hold of the renderer, so its settings are fixed for the whole run. What must change during play goes through the `Scene` instead ([[concept:finish-shader]]).

**Pitfall:** changing `ticks_per_second` changes the meaning of every script, since scripts count in ticks, and of any constant in a game that counts ticks rather than seconds.

## run-script
at: 101-138
sym: /// Plays a script
kind: usage runtime
concepts: fixed-step scripted-play
ask: activity:predict-last-shot
hash: d0d9fe3a2d47
up: 305acdbc

Runs a game with input from a [[crates/winter-app/src/script.rs#file|script]] instead of a person, as fast as the computer can, and with no window. The GPU is only opened if the script asks for a picture. This is what makes whole-game tests practical ([[redraw:src/game.rs#tests]]), and they run on a machine with no GPU at all, as long as they take no pictures.

Each round plays the script's input for that tick, ticks the game, and then takes any pictures. So a `shot` on tick 40 shows the world *after* tick 40, input included. The loop is `0..script.end()`: nothing on the `end` tick itself happens ([[crates/winter-app/src/script.rs#parse]]).

`view(1.0)` is called only when taking a picture, so anything a game does in `view` doesn't happen between pictures. Keep game logic in `tick`.

Two things the caller must see to: `folder` has to exist, and the bindings the script was parsed with must be the game's own.

## run-window
at: 140-165
sym: /// Plays in a window
kind: usage
hash: 8460b3d553e2

Opens a window and plays until it's closed, with live keyboard, mouse and gamepad input. It ticks the game at a fixed rate however fast frames are drawn ([[concept:fixed-step]]). Click to capture the mouse; Escape releases it, and a second Escape closes the window.

On Android it needs `Config::android` ([[#android]]).

Errors inside the loop can't be returned from winit's callbacks. They are put in `failure`, the loop is told to stop, and the last line hands the error to the caller.

## describe
at: 202-240
sym: /// How long one frame took
kind: usage
concepts: blend
hash: 34b7f2d0a66e
up: aee7820f

What `--frames N` prints. It answers "does it judder?", which an average frame rate can't. Three things are measured for each frame, leaving out the first 30:
- `apart`: time since the frame before, by the clock. *Late* means more than half as long again as the middle one.
- `seen`: the same after [[crates/winter-app/src/time.rs#pacer]] has evened it out. This is what the game's motion follows, so its spread is what an eye would notice.
- `work`: time spent ticking, viewing and drawing on the CPU, without the wait for the screen. Compare it with the 16.7 ms there are at 60 frames a second.

`work` doesn't include the GPU's own time. `winter bench` measures that, for the test room only ([[crates/winter-cli/src/main.rs#bench]]).

## refresh
at: 242-246
sym: /// How long the window's screen shows each frame
kind: runtime pitfall
concepts: blend
hash: ac4829254727
up: 0c7f246e

What the [[crates/winter-app/src/time.rs#pacer]] needs to know. On Windows and X11 it is known as soon as the window is made. **On Wayland it isn't**: a window is on no screen until its first picture is shown, so asking in [[#open]] gives `None`. Asked only there, the pacer never did anything on Wayland, and nothing said so: `--frames` just printed the same numbers before and after evening out. So [[#frame]] asks again until there is an answer.

## fullscreen
sym: fn fullscreen(
kind: rationale runtime
concepts: game-loop

The game only says what it wants, each frame, and never holds the window. [[#frame]] passes on changes alone: if the system refuses, or somebody leaves fullscreen by other means, it isn't asked again every frame.

`Borderless` is a window as large as the screen, which is kept in front of the taskbar of Windows ([[crates/winter-app/src/front.rs#file]]). `Exclusive` sets the screen to a mode of its own, with the pixels it has now, so nothing is scaled, and at its highest rate. That can be another rate than before, so the pacer starts anew ([[#refresh]]). Wayland has no exclusive modes, and there it falls back to borderless. (That is from winit's documentation, and not tried.)

## open
at: 265-284
sym: fn open(&mut self
kind: runtime
concepts: game-loop
hash: 5bdb1506dd00
up: 0c7f246e

The window, the GPU and the renderer are made here, not in [[#run-window]], because winit only allows windows once its loop has started ([[#events]] calls this from `resumed`).

The screen's refresh rate ([[#refresh]]) is read once, from whichever monitor the window opens on, or as soon as the system can say. If the window is moved to a screen of another speed the [[crates/winter-app/src/time.rs#pacer]] has to find out by itself, which it does only within limits. (Read from the code, not tried.)

## capture-mouse
at: 286-301
sym: fn capture_mouse
kind: runtime
hash: ca28a04ffbf4

Tries to lock the pointer in place, and if the system won't, to confine it to the window. If neither works, `captured` stays false, and then the mouse never turns the camera and *every* click is taken as another try at capturing ([[#events]]), never as an action.

## frame
at: 303-350
sym: /// Returns whether a frame was shown.
kind: runtime subgoals rationale
concepts: fixed-step blend
hash: 552a81af6772
up: ef90398f

One frame of play:
1. **Wait for the screen** (`target.next`). It comes first so that the input read after it is as new as can be.
2. **Read gamepads.** Whatever a pad did during the wait counts for this frame. Keys and mouse come as events ([[#events]]), and only those that came *before* the wait are in, as said below.
3. **Find how long it's been**, evened out to what the screen shows ([[crates/winter-app/src/time.rs#pacer]]), and how many ticks that makes. If the screen's rate isn't known yet, it is asked for first ([[#refresh]]).
4. **Tick** that many times: at 60 frames a second usually two, at 144 sometimes none.
5. Pass on the title and [[#fullscreen|how much of the screen]] the game wants, if either has changed.
6. **View** once, with what is left over as `blend`, and draw.
7. Ask for the next frame.

If the window can't take a frame, being hidden or mid-resize, nothing ticks. The time isn't lost, as `last_frame` isn't moved on, but [[crates/winter-app/src/time.rs#fixed-step]] then allows only 8 ticks of it. **So a hidden window pauses the game.**

**Keys and the mouse gain nothing from waiting first.** winit hands out key and mouse events on this same thread, and can't while `frame` is waiting. So a key pressed during the wait is seen by the next frame. (Read from winit 0.30's code for Windows, not measured.)

A tick reads the devices afresh, so when two ticks fall in one frame, `pressed` is true in the first and not in the second.

## events
at: 367-445
sym: impl<G: Game> ApplicationHandler for App<G>
kind: runtime pitfall
hash: 144b39225c4b
up: 206f7536

What the system says, and what becomes of it:
- **A click** while the mouse is free captures it, and isn't also an action. The first click in a game never fires.
- **Escape** frees the mouse, or closes the window if it was free. It's passed on to the game as well, so binding Escape to something means that it does both.
- **Losing focus** lets go of everything held ([[crates/winter-app/src/input.rs#devices]]). Without that, a key let go while another window has focus would be stuck down. A borderless window also goes behind what has the focus now, and in front of the taskbar as it comes back ([[crates/winter-app/src/front.rs#file]]).
- **Keys** are `KeyCode`s, which name a *place* on the keyboard. `KeyW` is the key left of E on a French keyboard too, where it's marked Z. That suits WASD, but help text that says "press Q" may be wrong for some players.
- **Mouse movement** comes from `device_event`, not `CursorMoved`: raw movement still arrives when the pointer is locked in place.
- **The mouse wheel** comes from `WindowEvent::MouseWheel`, and counts whether or not the mouse is captured, since the system only sends it while the pointer is over the window anyway. winit's numbers are for *content*, which moves right and down when the wheel rolls left or away from you. So x is turned round and y kept, which gives "away from you" and "right" as positive, as [[crates/winter-app/src/input.rs#sources]] promises. Lines and pixels become notches here ([[#pixels-per-notch]]).
- **Fingers** are put into halves of the window's height here ([[crates/winter-app/src/input.rs#touch]]). One that the system takes over for a gesture of its own (`Cancelled`) counts as lifted.
- **The window goes away and comes back** on phones ([[#away]]).

A frame that wasn't shown doesn't count towards `frames_left`.

## pixels-per-notch
at: 24-25
sym: /// Touchpads say how far to scroll in pixels
kind: rationale pitfall
hash: 74f900453c28

winit gives a wheel that clicks as `LineDelta`, usually 1 a notch, and a touchpad or a smooth wheel as `PixelDelta`. Games bind one `MotionSource::Wheel` for both, so pixels are divided by 40 here to come out near a notch. 40 is a guess, not measured on any touchpad: systems scale pixel scrolling differently, and a game that feels too fast or slow on one should say so here, not in its own scale ([[#events]]).


## away
sym: fn suspended(
kind: runtime invariant
concepts: game-loop

Phones take the window away as soon as another program is in front, and give a new one later. winit calls `suspended` and then `resumed`, which computers call only once, at the start. **Nothing may draw to the window once `suspended` has returned**, so all of [[#open]]'s is dropped here: window, graphics card and renderer. They are made anew on the way back, which costs a moment and needs no other code.

Meanwhile there are no frames and so no ticks, and `last_frame` begins anew, so the game doesn't try to catch up. Sound has a thread of its own and would play on: `Game::away` tells the game, which can drop its [[crates/winter-audio/src/device.rs#play]] until it is told again.

## android
sym: pub android: Option<crate::android::AndroidApp>
kind: usage

On Android the system calls a function `android_main` in a library, in place of `main`, and hands it a value without which winit can't open a window. The game passes that on here. What its type offers besides, such as the files in the package and the program's own folder, is in `winter_app::android`, which is winit's own export. There is none of it on other systems.

winit wants to know which kind of activity the program has, by a Cargo feature. It is `NativeActivity`, which needs no Java at all.

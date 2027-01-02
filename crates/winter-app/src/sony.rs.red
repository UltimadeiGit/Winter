Notes on reading PlayStation controllers directly.

## file
at: file
kind: overview rationale
hash: b09a2fe0b3e6
up: b213d2bb

Windows offers Xbox pads to every program through XInput, but a DualSense or DualShock 4 only as a plain HID device: a stream of bytes with no agreed meaning. gilrs can't be relied on to see them there (sometimes it does, and then [[crates/winter-app/src/input.rs#poll-pads]] ignores them). So this file opens the device and reads the bytes itself.

Who does what:
1. [[#watch]], on a thread of its own, looks for new controllers every 2 seconds;
2. [[#follow]], on one thread for each controller, waits for its reports;
3. [[#read]] takes one report apart;
4. buttons are sent as *changes* through a channel, and sticks are left in a shared list as they are *now*. [[crates/winter-app/src/input.rs#poll-pads]] collects both.

The split fits what each needs. A press must never be lost, even if it's over before anybody looks, so presses queue up. Of a stick, only the latest place matters.

**On Linux and Android none of this runs**: `look` gives `None`, and hidapi isn't even built. Android lets no program read such devices, and gilrs knows nothing of Android either, so there are no gamepads at all there by now. On Linux the kernel's own drivers (`hid-playstation`, and `hid-sony` before it) make ordinary gamepads of these controllers, and gilrs's table has all four of `PADS` as Linux names their buttons. Reading them raw as well would count each press twice, and usually needs more rights than a player has. (From gilrs's source and its table. No real controller was tried on Linux.) [[#read]] is still built there, so that its test runs.

Threads are used because looking for devices and opening one can take long enough to miss a frame.

## buttons
at: 19-40
sym: pub const SONY: u16
kind: invariant
hash: a3bb19a89269

The order of `BUTTONS` is the order of the bits [[#read]] puts together: four face buttons, then shoulders and the rest as they come in the report, then the D-pad, made up from its own code. Change one and you must change the other. Names are by place, as gilrs has them: `South` is cross, `West` is square.

In gilrs's names `LeftTrigger` is the *shoulder* button (L1) and `LeftTrigger2` is the trigger (L2).

## watch
at: 99-138
sym: /// Looks for controllers
kind: runtime
hash: 3493796adb9f
up: edea8475

A controller is known by its path, which seems to stay the same for the same socket, so one that is plugged in again gets its old number back. (That it does so on real hardware wasn't tried for this note.)

Whether a controller is still being read is told by an `Arc<()>` that holds nothing: the reading thread owns it, this one keeps a `Weak` to it, and when the thread ends the count falls to 0. That saves a message for "I'm done", and can't be forgotten when a thread fails.

A DualSense shows up as several HID devices, its microphone among them. Only the one whose use is "gamepad" (page 1, usage 5) is opened, or one that doesn't say.

The number becomes a player's place in `Tick::each` by way of [[crates/winter-app/src/input.rs#desk]].

## follow
at: 141-172
sym: /// Passes on what one controller does
kind: runtime
hash: 97f4004c21e1
up: b213d2bb

Reports arrive a few hundred times a second, mostly with nothing new. `tell` compares each with the one before (`held ^ now`) and sends only what differs.

If the controller goes away, `read_timeout` fails and the loop ends. Then the sticks are put back to the middle and every held button is let go. Otherwise somebody whose battery ran out would walk on for ever.

If nobody listens any more, sending fails and the thread returns. The game is closing.

For gilrs's pads, [[crates/winter-app/src/input.rs#poll-pads]] does the same when one is unplugged.

## read
at: 175-195
sym: /// The sticks, and a bit for each of the buttons.
kind: runtime
hash: 4e2bc0e1b0c1
up: 88fe08f8

The same data sits in different places, depending on the controller and how it's connected. The first byte says which kind of report it is:

| First byte | Length | From | Sticks at | Buttons at |
|---|---|---|---|---|
| `0x01` | 64 or more | DualSense, cable | 1 | 8 |
| `0x01` | 10 or more | the others, or the short Bluetooth report | 1 | 5 |
| `0x31` | 12 or more | DualSense, Bluetooth | 2 | 9 |
| `0x11` | 10 or more | DualShock 4, Bluetooth | 3 | 7 |

(Which connection each belongs to is inferred from the layout; the test covers only the first row.)

The D-pad isn't four buttons but one number from 0 to 7, clockwise from up, and 8 for none. `dpad` lists which numbers mean "up is down", and so on, so a diagonal presses two. Sticks give 0 to 255 with y pointing down, so y is turned round here to match the rest of Winter ([[crates/winter-app/src/input.rs#stick]] then takes the dead zone off).

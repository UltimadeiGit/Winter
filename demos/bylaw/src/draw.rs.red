Notes on draw.rs: from the world to a list of things to print.

## file
at: file
kind: overview subgoals
concepts: printing game-loop
hash: c2ae31b25882
up: 7f536eb2

Makes a new list of mesh instances for every frame, out of a [[#look]]. Nothing in the scene persists but the meshes from [[src/shapes.rs]]. In the order they are drawn ([[#draw]]):
1. the ground, the uncut wood around it and the hills ([[#land]]);
2. what is on each plot ([[#plots]]);
3. the blocks ([[#blocks]]), you ([[#person]]) and flying chips ([[#chips]]);
4. letters and the open law, held in front of the eye ([[#sheet]], [[#sign]], [[#write]]).

No colour is set anywhere. An instance says what it is *made of*, a number from [[src/shapes.rs#made-of]], and [[src/print.wgsl]] decides how that is cut and inked.

## shown
at: 14-40
sym: /// What each plot was when last drawn
kind: purpose
hash: 585be93e9fe0
up: e82ab71d

Remembers what every plot was, and when it last became something else. Two things come of it: new things spring up ([[#plots]]), and [[src/game.rs#step]] learns where chips should fly.

The world and a proof have one each. A `Shown` made from a world says that nothing has changed for a long time, so opening a law or undoing sets nothing in motion.

## look
at: 50-78
sym: /// The laws being changed
kind: purpose
hash: 2b74c28d1ba0
up: 17a140d6

Everything there is to know for one frame, so that `Art` never sees the game itself. `world` may be the real one or a proof ([[src/game.rs#view]]).

`press`, `proof` and `free` are for the shader, which gets them through [[#draw]]: how hard the print has just come down (1 to 0), whether the ink is blue (0 or 1), and how far the ending is (0 to 1).

## object-numbers
at: 85-87
sym: /// The first of the numbers
kind: invariant
concepts: printing
hash: 7899b0602f9e
up: e754f3ea

A line is cut wherever the object number changes ([[src/print.wgsl#lines]]), so numbers decide what looks like one thing:

| Numbers | For |
|---|---|
| 1, 2, 5 | ground, uncut wood, you |
| **7, 8** | **all** water, **all** of the frame |
| 50 onwards | the open law and all letters |
| 100 to 125 | hills |
| 200 to 204, 300 to 499 | blocks and their pictures |
| 1000 to 1730 | the thing on each plot |
| 20,000 onwards | chips |

Every pool is number 7, and they overlap a little, so they print as one river without lines between them. Trees have a number each, and each gets its outline.

## sheet
at: 89-110
sym: /// Where flat things are put
kind: runtime pitfall
hash: 09d7874a92a1
up: b8c54602

Flat things lie either on a block in the world, or on an unseen pane right before the eye. The pane is only 0.30 away, and each layer is 0.002 nearer. Places and sizes are multiplied by that distance, so a nearer layer covers the one behind without looking larger.

On the pane, x and y are counted in half screen heights from the middle, so y runs from −1 to 1.

**Pitfall:** the shader knows a letter by its being *nearer than 0.5* ([[src/print.wgsl#printed]]), and only then prints it outside the picture's edge. If you move the pane, change that number too.

## draw
at: 121-145
sym: pub fn draw(&mut self
kind: runtime invariant
concepts: finish-shader kept-twice
hash: a6db026ffda5
up: 63f115dd

After the instances come sixteen numbers for the shader, four `vec4`s. Their meaning is fixed only here and by use in [[src/print.wgsl]]:

| `tune` | xyz | w |
|---|---|---|
| 0 | where the eye is | `proof` |
| 1 | the camera's right | `press` |
| 2 | its up | `free` |
| 3 | its forward | tan(half the field of view) |

With the vectors the shader can work out where in the world a pixel is ([[src/print.wgsl#ray]]), which it needs to make cuts lie *on* things rather than on the screen.

Shadows are kept to a circle of 42, so that they stay sharp. Its middle is 6 north of you, since there is more to see ahead. In the end it grows to 72, when the whole picture is seen.

## land
at: 147-181
sym: fn land(&self
kind: runtime
hash: 3b0829cd593c

The ground is one square as large as the picture. A larger one of 900 lies 0.06 below it, made of `UNCUT`: wood that nobody has carved. The hills stand on a ring 150 to 210 away, and sink by 60 when you are out, to leave only paper.

## plots
at: 183-281
sym: fn plots(&self
kind: runtime usage
concepts: kept-twice
hash: 27a6886093e5
up: 260e3f21

One `match` on the kind of each plot. This is where a new kind gets its body ([[activity:make-thing]]).

Points worth knowing:
- **`grown`** starts at 0, passes 1 and comes back to it within 0.42 s, for whatever has just changed.
- **`luck` and `more`** come from the plot's place ([[src/world.rs#chance]]) and pick the shape, size, turn and a nudge off the middle of the plot. Because of the nudge the hexagons don't show. Water and the frame aren't nudged, as they must meet their neighbours.
- **ducking**: trees between you and the eye, or in front of a law you could read, are drawn at 0.42 of their height. (`duck` is used for trees only, though it's worked out for all.) It's switched off in proofs and at the end.
- **fire** changes shape and height eight times a second instead of moving smoothly, "as if from separate prints".
- a likeness is drawn by [[#person]] with a black hat. Only you have a red one.

## person
at: 283-304
sym: fn person(&self
kind: usage
concepts: likeness
hash: b7a4eeb9b05f

You and your likenesses are the same five pieces: robe, head, hat and two eyes. The hat tells them apart. Yours is made of `HAT`, which is printed red. Theirs is of `CROWN`, like a tree's.

## blocks
at: 306-352
sym: /// The blocks where they stand
kind: runtime
concepts: recorded-causes laws-in-the-graph
hash: 7265365490bb
up: 0577e8a5

A block shows the law as the graph has it at this moment, four [[#tile]]s and an arrow. A standing block's arrow is red. A carried one floats above your head with no legs, and its arrow is the colour of paper: asleep.

`kick` is the jump when its law was obeyed, over in 0.3 s. The chain behind it: the engine's record, then `fired` ([[src/world.rs#step]]), then `obeyed` ([[src/game.rs#step]]), then here. While a law is at work it's obeyed at every step, 0.175 s apart, so its block shakes.

Blocks always turn to face the camera's yaw.

## tile
at: 354-373
sym: /// A picture on its piece of paper
kind: usage
hash: 71c2454ddd82
up: 59b24a6f

Paper with the picture on it, piece by piece, each on a layer and with an object number of its own. That order comes from [[src/shapes.rs#icon]]. The biggest picture has 18 pieces, so there is room for it in the 40 numbers that a picture in an open law gets. On a standing block all four share their numbers, which is harmless as they don't touch.

## chips
at: 375-390
sym: fn chips(&self
kind: runtime
hash: 730117d834aa
up: e82ab71d

A chip is stored as where and when it began, and its place is worked out from its age: up, then down at 8t², and flat on the ground. Nothing is updated from tick to tick.

The 1.6 s after which it has shrunk to nothing is also written in [[src/game.rs#step]], where old chips are thrown away.

## sign
at: 392-480
sym: /// Letters, and the law
kind: runtime
hash: 88c2e8958640
up: 8af0e209

The two lines of text, then, if a law is open, one or two boards side by side. Each board is 1.62 wide, and two of them with the gap just fit the 3.56 of a 16:9 window. In a narrower window the outer ends would be cut off (worked out, not tried).

The strip above the chosen law shows [[src/law.rs#motto]]. The words under the pictures are [[src/law.rs#names|Kind::word]].

## write
at: 482-522
sym: fn width(&self
kind: runtime usage
hash: d7267e0a993e
up: ae1851c8

Letters are meshes, one instance each ([[src/shapes.rs#letters]]). A line that is too long is made smaller until it fits.

`luck` shifts and resizes every letter a little, by its number in the line and what letter it is. So a caption looks cut by hand but doesn't tremble from frame to frame.

A character without a shape leaves a gap as wide as a space, and no error.

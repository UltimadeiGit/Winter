Notes on draw.rs: how a world is drawn, with itself inside it.

## file
at: file
kind: overview subgoals
concepts: drawn-again shown-and-true
hash: d78a618caeea
up: 48e2edb3

Turns worlds into lists of instances. There's no texture with a picture of a world in it, no portal and no camera inside a globe: what's in a globe is **drawn again**, smaller ([[concept:drawn-again]]).

1. **The step into a globe**, one matrix: [[#into-globe]].
2. **What it needs to know** for a frame: [[#pose]], [[#figure-struct]], [[#moving]], [[#now]].
3. **The recursion**: [[#world]] draws a world and calls [[#globe]] for each globe in it, which calls `world` for what's inside.
4. **The things**: [[#thing]], [[#person]].
5. **The ending's sheet of paper**: [[#sheet]].
6. **What never moves**: [[#fixed]], a list made once.

Everything is laid out in numbers in this file. To find out where something is, look in [[#fixed]] for what's the same in all worlds, and in [[src/world.rs#new]] for things.

## into-globe
at: 23-31
sym: How far the ground of a globe is above
kind: purpose usage invariant
concepts: power-of-nine drawn-again
hash: 3aacf3f71a64
up: 27d16fce

**The most used matrix in the game.** It takes a point in the world of a globe to where it's seen, for a globe standing at `at`: up by `STAND` (2.6), down to a ninth, and to the globe's place. The ground of the world in the globe is therefore 2.6 / 9 = 0.29 above what the globe stands on.

An example, for the globe on the table at (-2.9, 0.45, 6.9): the rock at (3, 0, 4.3) is seen at (-2.57, 0.74, 7.38).

- Forwards, for drawing what's in a globe and for the place of your hand ([[src/game.rs#hand]]).
- Its inverse, for drawing the world around ([[src/game.rs#view]]) and for carrying things and the camera across ([[src/game.rs#arrive]], [[src/game.rs#reach]]).

It has no rotation, so north is the same in all worlds. Globes can't be turned, and `Pose.yaw` is ignored for them.

`GLASS` is the ball of glass in the same units: its middle at 5 up, its radius 14.9.

## pose
at: 33-42
sym: Where a thing is shown
kind: purpose
concepts: shown-and-true blend
hash: 5ca004875d5c
up: 2d77354c

The picture's own idea of where a thing is, kept from tick to tick by [[src/game.rs#settle]]. `level` is an `f32` here and an `int` in the graph, so a thing can be half-way between two sizes. `fall` is how fast it's falling, and `hold` for how long it's been held, which makes it follow your hand more and more tightly.

## figure-struct
at: 44-56
sym: You, wherever you are drawn
kind: purpose
hash: 6b9bce9f98a1
up: 52f0d1ad

You, as drawn, worked out anew for each frame ([[src/game.rs#figure]]). `place` is what makes you appear in every picture of your world: [[#world]] draws the figure whenever the world it's drawing has that ID, however many times that is.

`hand` is set while your right mitten is somewhere other than at your side, in the coordinates of your world.

## moving
at: 58-63
sym: What moves in a world without being in its graph
kind: purpose
concepts: shown-and-true
hash: f630722634d6
up: 2d77354c

How far gates and plates have moved, from 0 to 1, for each world. The graph only knows open or shut. [[src/game.rs#settle]] eases these towards it. The sizes 2 and 3 are the lengths of `GATES` and `PLATES` again.

## now
at: 87-99
sym: pub struct Now
kind: purpose
hash: cbcb499ef570
up: 74075b33

All that a frame needs, borrowed, so that the recursion can hand it down in one piece. `figure` is `None` in the ending, when you're drawn by other means ([[src/game.rs#draw-selves]]).

`lever` is one number for all worlds. Pull it in yours, and it moves in every print too.

## chance
at: 101-103
sym: fn chance
kind: rationale
concepts: random
hash: 38a889c6a035

A made-up number from 0 to 1 that's always the same for the same `n`. It places flowers, snowflakes and hedge blossoms. It isn't the generator of the rules: drawing must not use that one, or how a game goes would depend on how many frames were drawn.

## hides
at: 105-115
sym: Whether something tall stands between
kind: purpose
hash: 59548b4daf44

Is this thing on the line from the camera to you? If so it's left out, so that you're never lost behind a tree. It's only asked in the world you're in, not for those in globes or in the sky.

It goes by the place it's *shown* at, and disappears as a whole from one frame to the next. Shadows go with it.

## world
at: 129-168
sym: One world and all that is in its globes
kind: subgoals invariant
concepts: drawn-again
hash: 06eb0a1540d3
up: e5d8ce6b

Draws world `id` through matrix `m`, with its globes to a depth of `deep`. First it asks whether the whole of it would be under 2 pixels. Then come the fixed pieces, what moves by the clock, plates and gates, things, and you.

**Nothing in it knows whether it's drawing your world, one in a globe, or one in the sky.** The three differ in `m` alone. The single exception is `top`, true when `m` is exactly the identity, for [[#hides]] and for showing just your arm.

A world that has itself in it would be drawn for ever. Three things stop that: `deep` counts down, small worlds are left out, and `skip` names the one globe in the world outside that you're in, so it isn't drawn a second time.

Every piece costs a matrix product, and small ones are thrown away only after that ([[src/shapes.rs#is-seen]]).

## by-the-clock
at: 171-186
sym: for k in 0..26
kind: rationale
hash: 91f153ac148c

The glitter on the water, and the snow further down, are formulas in `now.time` and nothing else. No list of snowflakes is kept, and all worlds have the same snow at the same moment, which is right for worlds that are one world ([[concept:self-held-world]]).

White is `PAPER`, no ink. It's drawn `plain`, without outline or shadow.

## plates-gates-press
at: 187-268
sym: for (i, (at, reach, level, _))
kind: runtime invariant
hash: 398d71a9b517
up: 4f5c480f

What moves and is in every world. Places come from the constants in [[src/world.rs#places-in-the-world]], states from [[#moving]]. A plate that's down turns orange when it's more than half-way.

The footprints on a plate are as large as the feet it waits for: `grown(level)`. The big pair in front of the second gate is the clue to its puzzle.

The press's drum is at (-9.2, 1.75, -7.2), in its own numbers. The body of the press is in [[#fixed]], and what you bump into is in `world.rs`. Move one and you have to move all three.

## things-and-you
at: 295-315
sym: for thing in &place.things
kind: runtime
concepts: shown-and-true
hash: 682c0c930e1a
up: 2d77354c

Things are drawn at their pose, not at their place in the graph. A thing without a pose is skipped: that would be one that came into being since the last [[src/game.rs#settle]].

The size is `K.powf(pose.level)`. The last lines draw you, if this is your world. In the picture of your world inside your globe that's the small you, and in the world outside it's the giant.

## globe
at: 317-368
sym: A globe and the world in it
kind: subgoals
concepts: drawn-again
hash: 4b84dc763e30

A foot, a ring, the glass, and the world in it. **The glass isn't there**: it's a thin circle where the edge of a ball would be seen, and two bent glints. The sum with `part` finds that circle. The edge of a ball seen from nearby is a little nearer to you than its middle and a little smaller than its widest part.

Inside the glass, and very close to it, there's no such edge and none is drawn.

The foot is printed in the run of the world *inside*, which tells a print from an original before you look in.

## thing
at: 370-555
sym: fn thing(&self, b
kind: usage
concepts: four-inks
hash: 209672160f65
up: 3558036e

One arm for each kind, in units of the thing's own size, standing on the origin. `run` is the *thing's*, not the world's, so things carried from a print keep their colours.

Trees come in two shapes and three colours, chosen by `chance(yaw)`. The yaw goes along when a thing crosses, so the tree in your hand is the one you took.

To add a kind, draw it here and call `b.next()` between parts that should have a line between them ([[src/shapes.rs#next]]). The pencil lies along z, which [[src/world.rs#bridged]] relies on.

## person
at: 570-661
sym: pub fn person
kind: usage
concepts: drawn-again
hash: d06268678104
up: 859db327

You, your twin and all the selves of the ending, 2.03 high to the top of the bobble, facing -z. (The 1.75 in [[src/world.rs#kind]] is what a hand and a camera reckon with.) The `hands` are given, and the sleeves reach to them however far that is. So an arm that goes down into a globe is nothing special: a long sleeve.

`only_arm` draws just the right one. It's for when you look over your own shoulder into a globe and would be in your own way.

`GRIP` in [[src/game.rs#constants]] depends on that 2.03.

## sheet
at: 663-705
sym: The sheet that all of this is printed on
kind: purpose
hash: 0ef675ce48c5

What's outside of everything: a sheet of paper on a teal table, with crop marks, a colour bar and the title, printed twice, a little out of line. The title's second ink is `[3, 3, 0, 0]`, not teal, because the finish shows one surface at each point. Two inks over each other have to be asked for as one recipe.

## fixed
at: 708-1012
sym: All that never moves
kind: purpose invariant
concepts: four-inks
hash: e77d76e959e5
up: 2727bad8

The scenery, worked out once when the game starts and drawn in every world from then on. Pieces with one `group` number are one object and have no lines between them. Group 0 has no outlines at all.

Because it's shared, **no world can differ in it**. A press that's missing in one print, or a hedge that a rule can cut down, would have to become a thing or a node first.

It has to match what you bump into, step onto and put things on:
- hedges and gates use the same constants as [[src/world.rs#blocked]];
- the table's top is at 0.27 + 0.18 = 0.45, and those of the bed and the tray at 0.16 + 0.05 = 0.21. Those are the heights in [[src/game.rs#take-or-put]] and [[src/game.rs#print]], and in the first globe's place ([[src/world.rs#new]]);
- the steps at the exit go with [[src/world.rs#floor]].

Flowers are scattered by [[#chance]] and left out where something stands.

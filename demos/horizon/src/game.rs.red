Notes on game.rs: you, what you see, and keeping the picture in time with the world.

## file
at: file
kind: overview subgoals
concepts: game-loop world-ahead undo-patches
hash: cb3b411d69ee

`Horizon` is the game as Winter sees it: `tick` 120 times a second, `view` for each picture ([[#tick]], [[#view]]). It never touches the graph. It has meshes, which patches from the world keep up to date, and it has you.

Three clocks meet here:
- the game's ticks, 120 a second, for walking and looking;
- the world's ticks, 30 a second, asked for four in advance ([[#go-on]]);
- `time`, in seconds, which the GPU reads to place every moving point. It can run backwards ([[#go-back]]).

To read the file, follow a change: [[#heave]] asks for it, [[#go-on]] fetches the result, [[#show]] puts it in the picture and keeps what would undo it.

## constants
at: 21-29
sym: const SPEED
kind: invariant
concepts: numbers-twice world-ahead
hash: 562467edd6e8
up: b4cef1ab

`AHEAD` is in world ticks: 4 of them are 133 ms. That is the most the world can be late before the picture has to wait. It is also how long your own changes take to show ([[#heave]]).

`LARGE`, 4.2, is the hole's final radius. The rules swallow what comes within 4.5 ([[rules/horizon.grg#near-the-hole]]).

After `PATIENCE`, 100 s without being woken, the hole wakes by itself.

## undo
at: 31-36
sym: /// What brings back
kind: purpose
concepts: undo-patches
hash: 92fd9f13d53e
up: a09a66be

The opposite of a `Change` ([[src/world.rs#frame]]). `Torn` needs no mesh: to undo it, the thing is drawn as one of its kind again, and its own mesh is left lying about until the next time.

## you
at: 38-48
sym: #[derive(Clone, Copy)]
kind: purpose invariant
concepts: face-and-weights
hash: fce9e30dbab7

You have no position. `place` is a face and three weights, `high` is how far your feet are above it, and where that is in space is worked out when needed ([[#walk]]). So whatever the ground does, you do too.

`up` and `ahead` are directions in space, and have to be turned as the ground turns. `pitch` is an angle above `ahead` and doesn't.

Small and `Copy`, since one is kept for every tick while the hole is awake.

## horizon-struct
at: 57-81
sym: pub struct Horizon
kind: purpose
hash: 06184619a8e4
up: f16fc8ac

Some fields that aren't plain from their names:
- `asked` and `shown`: the last world tick ordered, and the last one put into the meshes;
- `done`: for each tick since waking, how to undo it;
- `was`: you, at each game tick since waking;
- `you: [You; 2]`: last tick and this one, for [[winter:concept:blend]]. `last_time` is the same for `time`;
- `points`: node ids of the land, by vertex number ([[src/world.rs#placed-and-start]]);
- `rewind`: 0 as long as time goes forward. It is both a switch and a speed.

## new
at: 83-143
sym: impl Horizon
kind: runtime
hash: 57169eeb222f
up: 28e39b2a

Every thing gets an empty mesh of its own at the start, 368 in all, to be filled if it's torn loose. So undoing never has to take a mesh away again, which may be the reason (inferred).

You are put on the ground by a ray from 200 m up, the same `hit` that finds where you point ([[src/walk.rs#hit]]).

`2.399963` is the golden angle in radians. Turning by it for each star, from the top of the sky to the bottom, spreads 420 of them evenly without rows.

## wake
at: 145-161
sym: pub fn wake(&mut self)
kind: runtime invariant
concepts: world-ahead
hash: 6d29bf3810ad
up: 7ef24925

`woke = asked`, not `shown`: the order stands in line behind every tick already asked for, so that is the tick at which the world will carry it out. The two halves never tell each other. They agree because orders keep their order ([[src/flow.rs#orders]]).

So `awake()` is a little *below* 0 for the first 133 ms, as the picture hasn't got there yet. It is −1 while the hole sleeps.

`hole()` is the radius: 0.35 asleep, 4.2 from 5 s after waking.

## show
at: 163-191
sym: fn show(&mut self, frame: Frame)
kind: runtime pitfall
concepts: undo-patches skin
hash: 272fd70fb0d1
up: 4bbc4ca9

Applies a tick's changes to the meshes. Each patch gives back the one that undoes it ([[winter:crates/winter-render/src/scene.rs#patch-mesh]]), and those are kept from waking on. Before that nothing can be undone, so there's nothing to keep: raised ground stays raised.

**Pitfall:** the time in the window's title is `skinning`, how long it took to find out what to redraw. The rules' own time isn't in it. While 2,900 points were falling, one tick took 30 ms and the title would have said 6.5.

`busy` is the longest whole tick so far, and [[#describe]] prints it.

## go-on
at: 193-204
sym: fn go_on(&mut self, seconds: f32)
kind: runtime invariant
concepts: world-ahead path-in-time
hash: 4ce63208afee

Time moves on. The first loop orders ticks until four are ahead. The second takes finished ones until the picture has all that has *begun*.

**A frame must not be shown early.** Its paths start at its own tick, and a patch replaces the paths before them. A point given its new path too soon would be drawn on a part of the curve that comes before the start.

Four game ticks make one world tick, so mostly neither loop has anything to do.

## go-back
at: 206-241
sym: /// Undoes one change after another.
kind: runtime subgoals
concepts: undo-patches path-in-time
ask: activity:explain-undo
hash: 863a84bba53b
up: e4318e63

1. **Turn `time` back**, faster and faster: up to 9 times as fast as it ran, reached in a second and a half.
2. **Undo every tick that is now in the future**, last to first, and within a tick last to first as well. Two patches of one tick may touch the same place.
3. **Put you where you were.**
4. **At the tick of waking**, tell the world to return to its copy ([[src/flow.rs#go-back]]) and start counting from there again.

Between two undos the picture still moves smoothly. A path is a formula in `time`, and it doesn't care which way time goes ([[winter:concept:path-in-time]]).

Nothing is rounded or worked out again, so you arrive at *exactly* where you left. The picture taken before waking and the one after the return are the same file, byte for byte ([[demo:the-whole-story]]).

## walk
at: 243-282
sym: fn eye(&self
kind: runtime subgoals
concepts: face-and-weights walker
hash: 796416bd32a1
up: 9972032c

1. **Which way is up**: the ground's turn since the beginning, applied to straight up ([[src/walk.rs#bent]]). It is approached over about a fifth of a second, so walking from face to face doesn't jerk the view. It isn't the normal of the face: on a slope you stand upright, as people do.
2. **Which way is ahead**: turned by your look, then laid flat against `up` again.
3. **Step**: 8 m/s along the surface ([[src/walk.rs#walk]]).
4. **Be stopped** by things. Distances are measured in the flat world, where nothing has moved, so this works in the same way on the ball.
5. **Jump and fall**: a number above the ground, with gravity towards wherever `up` is down from. You can't fall off anything.

A step is allowed if it takes you further from the thing, so you never get stuck in one. But a blocked step is dropped whole, with no sliding along: walk straight at a tree and you stop. Holding W from the start leads to a thing 80 m out, and there you stay.

The widths `[0.45, 1.0, 2.1]` are for tree, rock and house in that order ([[src/world.rs#place]]).

## heave
at: 284-305
sym: fn look(&self
kind: runtime
concepts: world-ahead
ask: activity:predict-heave
hash: 1fd581654141
up: d1aee2c3

Finds the land you look at within 60 m, takes the nearest corner of that face, and orders `Heave` for it ([[rules/horizon.grg#heave]]). Here the promise is used that vertex numbers lead to nodes ([[src/world.rs#placed-and-start]]). A torn face has other vertices, so it must be whole.

The order waits behind four ticks already asked for, and its effect is shown when the tick after them is. So the ground answers about 0.15 s after the click.

The ray tests all 13,621 faces, once per click.

## describe
at: 307-322
sym: pub fn describe(&self)
kind: usage
hash: 3bfe434113f0

How things stand in one line, printed after a script: time, seconds awake, faces left, things torn loose, where your eyes are, the longest tick, and the last news. "awake -1.0" means that the hole sleeps, whether it never woke or time has run back.

## tick
at: 325-360
sym: impl Game for Horizon
kind: runtime subgoals
concepts: game-loop fixed-step
hash: 4f2a63ee9372

1. While time runs back, do that and nothing else. You have no say in it.
2. Otherwise time and the world go on, then you walk, and are remembered.
3. Raise, dig, wake.
4. **Is it over?** Yes if your eyes are inside the hole, if the face you stand on has been swallowed, 75 s after waking, or when you press R. Then `rewind = 0.01` turns time round.

75 s is far more than is needed: by 40 s nothing is left, and you go with your ground. Standing still where you begin, you are torn loose with your ground at about 31 s and taken at about 34 s. It is a way out for when something keeps you or the land from falling in (inferred). An example is in [[activity:modify-bend]].

## view
at: 362-442
sym: fn view(&mut self, blend: f32)
kind: runtime
concepts: blend
hash: 07c124fc94e5
up: 15ff7920

Works out where you are between two ticks, then lists what to draw. The land is **one** instance that never moves: its points do that, on the GPU.

Your eyes are blended too, and so is `time`. Each of your two places is put on the ground at the *same* blended time, so you stand on the ground as it's drawn and not as it was a tick ago.

Day becomes night over 7 seconds: sky, letters, stars and the reach of the lamp in the hole all hang on `night`. The lamp is the only warm light there is, which is why the land turns cream as it folds round it.

`scene.hole` bends the light behind it in the last pass ([[winter:crates/winter-render/src/ink.wgsl#behind-hole]]).

## draw
at: 383-399
sym: for (i, prop) in self.props
kind: runtime rationale
concepts: shared-shape bend-map
hash: f97a6b4f9b16
up: c8312543

A thing that hasn't been torn loose is one instance of its kind's mesh: put at the middle of its face, turned as the face has turned, and scaled as it has shrunk. No point of a tree is worked out while the land bends under it.

That is right only because this bend keeps angles: at any one place everything turns and shrinks alike, so a small tree stays tree-shaped. With a bend that squeezes sideways, every tree would need its own mesh from the start.

A torn thing is drawn from its own mesh, with no transform: its points are in world space ([[rules/horizon.grg#plant]]).

## bindings
at: 454-479
sym: pub fn bindings() -> Bindings
kind: usage
concepts: scripted-play
hash: c20285b0d699

The names here are those a script uses: `tap wake`, `tap raise`, `axis move 0 1`, `motion look 0 -0.5`. For `look`, x is to the right and y is **down**, in radians.

To add an action, add it here, handle it in [[#tick]] and give it a line in the help ([[src/main.rs]]). A test makes sure that it has a button on the gamepad.

## tests
at: 481-521
sym: #[cfg(test)]
kind: usage
concepts: undo-patches scripted-play
hash: 1dbc7b90e0b1

`it_all_goes_back_to_how_it_was` plays 35 s of the end of the world, turns back, and compares positions and triangles with those of the beginning. They must be *equal*, not close. Triangle places beyond those of the beginning may exist but must be empty: a mesh grows and never shrinks.

Then it wakes the hole again, to see that the world came back to a state that can go on.

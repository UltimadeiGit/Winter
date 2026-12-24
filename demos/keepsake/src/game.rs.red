Notes on game.rs: you, your hands, the camera, and what is said.

## file
at: file
kind: overview subgoals
concepts: self-held-world shown-and-true game-loop
hash: b8f2526f017e
up: 4c4f8f2c

The largest file. It has the game's state ([[#keepsake-struct]]) and everything that happens 120 times a second. In reading order:
1. **What you're doing** is a [[#mode]]: walking, reaching, falling, rising, looking outwards, out.
2. **Begin**, at the start or further on ([[#skip-to]]).
3. **Where things are**: whose hand is where ([[#hand]], [[#figure]]), and how everything moves to where the graph says it is ([[#settle]]).
4. **What your hands do**: [[#take-or-put]], [[#print]], [[#reach]], with [[#under]] and [[#landing]] to look before acting; [[#act]] and [[#arrive]] for going in.
5. **Where you look from** ([[#wanted-eye]]), and the ending's endless zoom ([[#outwards]]).
6. **What to say** ([[#hint]]).
7. **The loop**: [[#tick]] and [[#view]].

This file decides *whether* something may happen and shows it happening. What then changes in the world is always a rule, called through [[src/world.rs#apply]].

## constants
at: 26-41
sym: const SPEED
kind: invariant
concepts: fixed-step
hash: f015d39bb75f
up: fc86e910

Units a second, seconds, and lengths in the world you're in. Some have to fit others:
- `TURN` (0.1) sets how fast the rules' time goes. The 4% in [[rules/keepsake.grg#wander]] is per turn, so a shorter one makes livelier sheep.
- `GRIP` (2.92) is the height of a giant's mitten that has you by the hat. The hat ends 2.03 above your feet, and the mitten is 0.125 × 9 = 1.125 thick from its middle. So it reaches down to about 1.8, over the bobble. It must change with the figure in [[src/draw.rs#person]].
- `SELVES` and `OUTWARDS` go with the five lines of text in [[#text]].

[[play.script]] depends on `SPEED` and `HAND_SPEED` to the tick.

## mode
at: 43-72
sym: enum Mode
kind: purpose rationale
hash: 55f6598905db

What you're doing now, each with just the data it needs. `Reach` can't be without a glass, and `Walk` can't have a stale one. The order of play is `Walk` ⇄ `Reach`, `Walk` → `Fall` → `Walk`, and once `Reach` → `Rise` → `Outwards` → `Out`.

It's `Copy`, and [[#tick]] takes it apart and builds a new one each time. That looks clumsy, but lets a method borrow all of `self` while it works on the values (inferred).

The mode isn't in the graph. The rules know that you hold something, not that you have an arm in a globe.

## keepsake-struct
at: 80-108
sym: pub struct Keepsake
kind: purpose
concepts: shown-and-true blend
hash: 103ffe03bfa2
up: 74b1a890

- **Pairs** (`you`, `free`, `eye`) are `[last tick, this tick]`, for drawing in between ([[winter:concept:blend]]).
- `poses` and `moving` are where things are *shown*. They have no truth in them and could be thrown away at any time, as `skip_to` does.
- `outside` is the way you came: which world, and which globe in it. It answers what's in your sky ([[#outside-of]]).
- `slip` is how far the printing plates are out of line, from 0 to about 3. It jumps when something lands and fades away. The finish and the camera's shaking both read it ([[src/riso.wgsl#shifted]]).
- `lessons` counts down. The first five times you do something in a globe that shows your own world, the camera looks up to show what it did here ([[#point-out]]).

## held-by
at: 119-126
sym: From the frame of someone who is held
kind: purpose
concepts: drawn-again
hash: e28cc3bfbfea

The ending in one matrix: it takes a point from the frame of who is held to that of who's holding them. Read it from the bottom: put the point `GRIP` above their feet at the origin, make it nine times smaller, turn it a little, and move it to the mitten.

Its inverse goes outwards. [[#draw-selves]] applies one or the other again and again, and [[#outwards]] finds the single point that it doesn't move.

## skip-to
at: 166-255
sym: Begins further on: with the rock gone
kind: purpose runtime pitfall
hash: c51d044a1f3c

For `--chapter N`, and for the tests ([[#tests]]). It doesn't load a saved game: it *plays* the puzzles that come before, by calling the same rules, only without walking. So apart from where you stand, a chapter can't be in a state that the rules couldn't produce.

| Chapter | Already done |
|---|---|
| 1 | nothing |
| 2 | the rock is a pebble at (5, 7) |
| 3 | the pencil is a bridge, and the globe has been carried over |
| 4 | there's a print, your twin is on plate 0, the first gate is open |
| 5 | your twin is a giant on plate 2, both gates are open |

**Pitfall:** the order counts: `Turn` must run while you and your twin are both on their plates, or the gate stays shut.

## outside-of
at: 278-286
sym: The world this one is seen from
kind: purpose
concepts: self-held-world shelf
hash: 77191ed38980

What is around the world you're in, one or two steps out: it's drawn as your sky by [[#view]]. If you came here through a globe, it's the world that globe stands in. If the list has run out, it's the first world, seen through globe 0. That one stands in itself, so it can go on for ever.

`outside` is kept to six, and only two are ever asked for. It's also *cleared* when you reach into a globe that shows your own world ([[#act]]). Say you've come home through a print: then your sky is the print. The hand you put into the globe must come out of your sky, so the sky has to be your own world again.

## hand
at: 288-299
sym: Where a hand in a globe is
kind: runtime
concepts: drawn-again
hash: 17617154de16
up: 743deef1

Your mitten, in the world *you* stand in: a point in the globe, brought outside by [[src/draw.rs#into-globe]]. That's all there is to the giant hand. You're drawn wherever your world is drawn, one of those is around you and nine times as large, and its arm comes down where yours goes in. No code draws a hand in the sky.

While you rise, the glass is written as `0`. [[src/world.rs#lift-yourself]] explains why it can't be another.

## figure
at: 301-331
sym: fn figure(&self, blend
kind: runtime
concepts: blend power-of-nine
hash: 727595634c99

How you look at this moment. Only in `Fall` is there more to it: you shrink from 1 to 1/9 by `K^-t`, which is even in *levels*, and move in two parts, first to above the globe and then down into it.

The comment "as fast as you shrink" is about `near`. It follows your size, not the time, so your distance to the ground shrinks along with you, and falling looks equally fast all the way.

In the graph you haven't moved during any of this. `Enter` runs at the end ([[#arrive]]).

## seen
at: 260-271
sym: fn seen(&self, id: GraphId) -> Place {
kind: purpose rationale
concepts: shown-and-true
hash: 0f6563f4b94e
up: 6b813871

A copy of a world in which sheep are where you *see* them, not where they are going ([[rules/keepsake.grg#wander]]). Everything here that asks what you bump into, stand near or would pick up asks this and not `world.place()`.

Only sheep, as they alone take seconds to walk somewhere. Other things are where the graph says as soon as you let go: you may walk on the pencil while it's still falling.

## settle
at: 333-437
sym: Lets every thing move on towards where it is
kind: purpose subgoals pitfall
concepts: shown-and-true
hash: b3c4a8f1ea93
up: a61812ef

Takes every thing in every world a tick further from where it's shown to where it is:
1. **Work out the goal.** For most it's the place in the graph. For what you hold it's over your head, at your side if it's small, or under your hand in the globe.
2. **Find its pose**, or make one if it's new. New ones start at `seed`, or at the goal if there's none.
3. **Move it**: held things are drawn in ever faster, sheep walk, others slide across and *fall*. A landing makes a thump that throws the printing plates out of line.
4. **Forget** the poses of what's gone.
5. **Ease** gates and plates.

**Why there's a `seed`:** crossing between worlds deletes a node and makes another ([[rules/keepsake.grg#put-in]]). To this function the pebble in your hand is a stranger. So the caller says where the old one was shown, translated into the new world, and the eye sees one thing moving.

**Pitfall:** *every* thing without a pose gets the seed, in all worlds. Callers make sure there's just one, by settling with 0 seconds right after each rule. [[#print]] is an exception, as it makes several.

Pencils of level 1 are turned to lie along z here, in the picture alone.

## within-reach
at: 445-457
sym: The thing on the ground nearest
kind: runtime
hash: 09513b481933

"In front of you" is a point half a unit ahead, and distance counts from a thing's *edge*, so a house can be reached as easily as a pencil. What can't be lifted has 5 added to its distance. It's chosen only if there's nothing else, and then only to tell you that it's too big ([[#take-or-put]]).

The place asked is `seen`, not the graph's: a sheep is touched where it is drawn, and not where it is going.

## at-lever
at: 470-475
sym: fn at_lever
kind: rationale
hash: 9d3b24a41f17

The lever isn't a thing in the graph, only a place. It's checked before [[#within-reach]], so it wins over whatever stands beside it. In a print that would be a nuisance: your twin stands exactly where you stood when you pulled it. So the lever doesn't count while a twin is near.

## take-or-put
at: 477-522
sym: fn take_or_put
kind: subgoals
hash: 930bb03c24b7
up: 9e0544f1

One button, three meanings, in this order: put down what you hold, or pull the lever, or lift what's in front.

Putting down looks for room: it snaps a globe to the table or the press and a twin to a plate, then tries 70 points on a spiral (turning by 2.4 radians, near the golden angle, so they spread evenly) and takes the first that's free and not on you. All of this is Rust, because it's about space. The rule is only told the result ([[rules/keepsake.grg#put]]).

The heights 0.45 and 0.21 are the tops of the table and of the press's bed as drawn in [[src/draw.rs#fixed]]. The snapping isn't only for looks: [[#print]] wants a globe within 0.5 of the bed.

## print
at: 524-564
sym: fn print(&mut self)
kind: subgoals
concepts: print-parts-ways shown-and-true
hash: f73c5221f1cb
up: fb332eae

Checks that there's a globe on the bed, room in the tray and ink left, then applies [[rules/keepsake.grg#print]].

After it comes a trick that needs explaining. The copied world is new to [[#settle]], and everything in it would start from the seed. So all poses of the original are first copied, with the new world and **the same node IDs**. That works because `copy` keeps IDs: node 7 in the print is the copy of node 7. (Checked for all 21 things of the first world.) Without it, a whole world would come flying out of the press.

Your twin is left over. You have no pose, so it has none to copy and starts from the seed with the new globe. It takes a fraction of a second to get to its place.

## under
at: 566-586
sym: What a hand over a place in a globe would close on
kind: purpose invariant
concepts: self-held-world
hash: c753c01b390a
up: 55934757

The nearest thing under your hand, or you. The last item of the triple is the thing, and `None` there means *you*.

Three filters are laws of the game: nothing that's held, **no globes**, and nothing of level -1. Globes are left out because they can't cross ([[rules/keepsake.gm#thing]]), small things because they'd get 81 times smaller than usual ([[src/world.rs#can-be-lifted]]).

`place.you` is only there if the glass shows the world you're in. For the ending there's no special case: you come up in the same list as the rocks.

## landing
at: 588-622
sym: Where something let go of over a place
kind: purpose
hash: 7feca30b6367

The laws of putting into a globe, in the coordinates of the world in it and at the size the thing will have there. It may move the place a little (a twin onto a plate of its size, a pencil across the canal) or refuse, with the reason as the `Err` that's shown.

Things of level 1 may be put on top of trees and hedges: `blocked` is asked only for `level < 1`. A giant doesn't mind.

`reach` calls it every tick to draw the ring of dots where the thing would land, and once more when you let go.

## reach
at: 624-728
sym: fn reach(&mut self, tick
kind: subgoals
concepts: across-worlds shown-and-true
hash: 5f2378d09a5a
up: 6e86b07e

A tick with your arm in a globe:
1. leave, if asked to;
2. move the hand, unless the camera is showing you something;
3. mark what it would take, or where it would put;
4. on `act`, one of three: **put in** what you hold, **take out** what's under your hand, or, if that's you, **lift yourself**;
5. let the hand sink or rise to its goal.

Both crossings have the same shape. Note where the thing is *shown*, translate that into the other world with [[src/draw.rs#into-globe]] or its inverse, apply the rule, then `settle(0.0, Some(pose))` with a level one higher or lower. That keeps it at the same place on the screen, and at the same size, while everything about it changes.

`fall: -11.0` throws what you let go of upwards first. The comment says why: it gives you time to look up.

## point-out
at: 730-736
sym: Shows what a hand in a globe has just done
kind: purpose
hash: 3a1a5c51e851

Without this a new player looks at their hand in the globe, and misses the rock leaving the sky behind them. For 2.1 seconds the camera turns to it and the hand waits ([[#wanted-eye]]). It happens five times at most, and only for globes that show your own world.

## walk
at: 747-768
sym: fn walk(&mut self, tick
kind: runtime
concepts: walker
hash: f18f7db68aee
up: 62d4ec09

About twenty lines of character controller. x and z are tried one after the other, so you slide along a wall instead of sticking to it. A step is taken if it doesn't take you *deeper* into something ([[src/world.rs#blocked]]).

At the end it tells the graph where you are ([[src/world.rs#set-you]]), since plates and the exit are rules and look there.

## act
at: 770-822
sym: fn act(&mut self, tick
kind: runtime invariant
hash: c360964d7ca8
up: 4a8520c6

What the buttons do while you walk. For [[#reach]] and [[#arrive|going in]] you must be near a globe that isn't held.

**`full`** means a globe in your hands. With one you may neither reach nor enter, and the game says a globe can't go into a globe. The reason is in the rules: a crossing doesn't carry `glass` along, so they refuse globes ([[rules/keepsake.grg#held-and-picked]]). Take the guard away and reaching in with one does nothing, and going in leaves it behind.

A tap of `enter` only begins the fall. `footing` finds a free place first, because where you stand here may be a hedge there.

## arrive
at: 824-854
sym: fn arrive(&mut self, glass
kind: subgoals
concepts: drawn-again shown-and-true
hash: a067ec0b4ed7
up: 66aec117

The end of a fall, and the one moment when you change worlds:
1. note where everything is shown;
2. apply [[rules/keepsake.grg#enter]];
3. remember the way you came ([[#outside-of]]);
4. put yourself and **both camera points** into the new world's coordinates, through the inverse of [[src/draw.rs#into-globe]].

You've just shrunk to 1/9 and are drawn from 1/9 of the distance. Now everything is measured nine times larger, and the picture is all but the same as the tick before. The change of worlds can't be seen, since nothing on the screen moves.

## wanted-eye
at: 862-911
sym: fn wanted_eye
kind: runtime
hash: 675ad1139f74

Where the camera would like to be, for each mode. [[#tick]] lets the real one follow, at 30 a second while you fall and 5 to 9 otherwise.

Everything about you is multiplied by `f.size`. If you shrink, the camera comes closer by as much, and you look the same size while the world grows. When reaching, it looks into the globe from only 2.7 away, over your shoulder.

## outwards
at: 913-937
sym: Those who hold each other
kind: purpose rationale
concepts: drawn-again
hash: 0b250ba31ff9

The zoom at the end, out past yourself four times in 15 seconds. It never gets far from the origin. Going out by one person is the same picture again at nine times the size, so the code counts whole persons in `near`, and moves the eye only for the `part` in between.

`still` is the point that [[#held-by]] leaves where it is. Applying a map that shrinks to 1/9 twelve times to any point ends up there, to within 9⁻¹². Growing and turning around that point is what makes the end of one step fit the start of the next: at `part = 1` the eye has grown by 9 and turned by -0.9, the very opposite of `held_by`.

Without this, coordinates would grow to 9⁴ = 6,561 times and lose precision (inferred).

## hint
at: 941-1062
sym: fn hint(&self)
kind: usage
hash: 0b5dc3cfb0da

What to do next, worked out from the state each frame rather than remembered. So it's right after any detour, and in every chapter. Read from the top: the first case that fits wins, in the order in which the puzzles come.

It's also the shortest description of the whole game. To change a puzzle, look for its lines here too.

"Home" is `inside(0)`. Any other world gets the hint for a print, also a print of a print.

## text
at: 1064-1121
sym: fn text(&self)
kind: runtime
hash: 14499763edf7

Three lines: the hint's two, the first of which gives way to news for 4.5 seconds, and what the buttons do. `Fall` returns three *empty* lines, not none, which keeps the strip at the bottom of the same height (seen in [[demo:the-press]]).

The five texts of the ending are indexed by how far out you are, so there must be `SELVES + 1` of them ([[#constants]]).

## describe
at: 1123-1137
sym: pub fn describe
kind: usage
hash: fcb010542949

One line of state, printed at the end of a script and in failed tests. It's enough to check a puzzle without a picture: `gates [true, false]`, `plates [true, false, false]`. The check for [[activity:modify-gates-shut]] reads it.

## tick
at: 1150-1263
sym: fn tick(&mut self, tick
kind: subgoals runtime
concepts: fixed-step game-loop
hash: 890683e8b4f6
up: 130993bf

1. Start again, if asked: a new `Keepsake` in place of this one.
2. Let time pass for `slip` and `lever`, and look around.
3. Keep the last tick's places, for blending.
4. Do what the mode says.
5. Every 0.1 seconds, `Turn` all worlds ([[rules/keepsake.grg#turn]]). If a gate opened *where you are*, say so.
6. [[#settle]], then let the camera follow.

The order of 4 and 5 matters: you walk first, then the plates look at where you are.

`Turn` runs in every mode, the ending too. While you admire yourself, the sheep go on.

## view
at: 1265-1362
sym: fn view(&mut self, blend
kind: subgoals
concepts: drawn-again blend
hash: 685b63e98181
up: 8afaaedd

Makes the picture between two ticks:
1. blend you and the eye, and shake them if something heavy has landed;
2. **draw your world** with three levels of globes in it ([[src/draw.rs#world]]);
3. **draw two worlds around it.** `m` is multiplied by the inverse of `into_globe` each time, so the first is nine times as large and the second 81 times. The globe you're in is skipped there, or your world would be drawn twice;
4. choose the sky, the light and the text, and tell the finish about slip and size.

The other two modes draw something else: the chain of selves, or the sheet.

- `near` and `1.0 / size` follow your size. As you shrink, what's near and what's pale must shrink too ([[src/riso.wgsl#amount]]).
- `900.0` in `sharp` is the height of a picture. It decides what's too small to draw ([[src/shapes.rs#is-seen]]), and doesn't change with the window.
- The dark blue of the text (0.030, 0.040, 0.215) is the blue ink of [[src/riso.wgsl#finish]], written a second time.

## sky
at: 1340-1345
sym: let sky =
kind: invariant
concepts: four-inks
hash: e123386f9344
up: 1ce72903

The table of [[src/shapes.rs#printed]] again, for parts of ink instead of steps from 0 to 3. The two must agree, or a print's sky won't match its ground. If you add a fifth loading of the drums, add it twice.

## draw-selves
at: 1365-1404
sym: Where the globe you came out of stands
kind: runtime
concepts: drawn-again
hash: 69f02f7dc0e4

From two inside to three outside the one you're looking at, but never beyond `SELVES`: the outermost stands on the sheet of paper. Six at most are enough: a third one inside would be about half a pixel high, and those further out are too large to be seen as people (inferred).

Each is drawn with a globe, and it's always glass 0. All these worlds are one world, so there's nothing to choose. Their colours differ only because each gets another print run.

## bindings
at: 1429-1463
sym: pub fn bindings
kind: usage
hash: 795018947b79
up: 57e3d08c

The names that scripts use: `move`, `look`, `act`, `reach`, `enter`, `back`, `again` ([[winter:crates/winter-app/src/input.rs#bindings]]). It's a free function as well as a method of `Game` because [[src/main.rs#run-a-script]] needs the names before anything runs.

`reach` also takes your arm out again, so `back` is a second way for those who look for one.

## tests
at: 1465-1529
sym: mod tests
kind: usage
concepts: scripted-play
hash: 3867f497eaf8

- The game can be played to its end ([[play.script]]).
- All of it can be done with a gamepad.
- A sheep on its way is bumped into where it's seen ([[#seen]]).
- **Whoever only presses buttons can't break it**: 20 games of 250 random inputs, spread over the five chapters. At the end of each you must still be on the land. It's the test most likely to find a hole in [[#reach]] or [[#act]], as it does things in orders nobody would think of. A panic in `world.inside` would show up here.

`play` needs no graphics card, because its scripts take no pictures.

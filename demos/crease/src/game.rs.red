Notes on crease's game: walking, folding in time, and the picture.

## file
at: file
kind: overview subgoals
concepts: game-loop fixed-step three-positions moving-paper
hash: 4a93bd0ce29b

The largest file, because everything with a *when* or a *look* is here. What can happen is decided in [[src/world.rs]]. In reading order:
1. **State**: [[#crease-struct]], and where in the game you are ([[#phase]], [[#doing]]).
2. **Making it**: [[#new]], [[#open]] for each page, [[#join]] for the end.
3. **Where things are**: [[#frame-turn]], [[#to-desk]], [[#anchor]].
4. **Folding in time**: [[#flap]], [[#aim]], [[#fold]], [[#unfold]], [[#land]].
5. **Walking**, and the hint: [[#walk]], [[#hint]].
6. **The last folds**: [[#stage]], [[#bake-whole]].
7. **Drawing**: [[#bake]], [[#draw-page]], [[#words]], [[#follow]].
8. **The loop**: [[#tick]] and [[#view]].

To follow one fold all the way: [[#play]] hears the button, [[#fold]] starts the swing, [[#bake]] turns it into paths for the GPU, and [[#land]] tells the world.

## constants
at: 21-34
sym: const SPEED
kind: usage
hash: 2d2de0e96d89

Things to tune by feel. `SPEED` is squares a second, so the page is crossed in 3 seconds. `LIFT` is an angle in radians, 7 degrees. `PATH` is in seconds ([[#bake]]).

## corners
at: 26-32
sym: /// Where each page is
kind: invariant
concepts: crane-from-a-square
hash: 3952e0ccf992
up: 3028fbc9

Which quarter of the big sheet each page is: page 1 near left, 2 near right, 3 far right, 4 far left. So the four go round in a circle.

Three other things count on it:
- [[src/surface.wgsl#patterns]] finds the pattern from the point on the big sheet. That is why every page is printed with its corner added, long before the four are joined;
- the crane's folding lines, printed on the back of each page, are cut to it ([[src/sheet.rs#printed]]);
- [[src/crane.rs#small]] has the same four corners written out.

## surface-numbers
at: 36-42
sym: // What surface.wgsl knows
kind: invariant
concepts: surface-numbers
hash: 9c824cb07fdb
up: fce3cfed

The six kinds of surface, for `Instance::surface`. They are written again in [[src/surface.wgsl#kinds]], and two of them as bare numbers in [[src/finish.wgsl#finish]]. No compiler compares them. See [[concept:surface-numbers]].

## doing
at: 72-80
sym: enum Doing
kind: runtime
concepts: fold-in-time
hash: 39ea4507e9d5

What the paper is doing. A fold goes `Nothing` → `Lifting` → `Folding` → `Nothing`. While a crease is chosen and you stand well, its flap is always held up a little. If you step too near or choose another crease, it goes `Lowering` first. `Lifting` is the normal state in play, and also the sign that shows what would fold.

`Folding` and `Unfolding` are *busy*: you can't walk, and no button does anything but "again". In the other states you can.

It is also used for `wants`, what a button has asked for but the paper isn't ready to do.

## phase
at: 82-90
sym: enum Phase
kind: runtime
hash: 632dbec7f215

`Enter` (0.9 s, the page slides in), `Play`, `Leave` (2.4 s, the crane flies up and the page slides out), then the next page. After the last one, `Whole(0)` to `Whole(4)`.

Each holds the *time it began*, not how long is left. So anything can be worked out from the clock, such as how far the page has slid ([[#to-desk]]), and nothing needs counting down.

## ahead
at: 92-108
sym: /// The paths of the large crane
kind: rationale runtime
concepts: moving-paper
hash: f12cd7b18c6f

Work for a moment that hasn't come yet, done on another thread. The big crane's three meshes take longer than a frame to work out. But its movement is known in advance, since nobody can change it once a fold has begun. So the next `PATH` of 0.12 s is worked out while the last one is shown ([[#bake-whole]]).

It can do that without copying the paper: `cuts` is in an `Arc`, and [[#stage]] needs nothing from the game.

## stands-struct
at: 116-125
sym: /// Something that stands
kind: runtime
hash: f56ba82636a8

A tree or house. Not in the graph: it stops nobody and lies down when you come near ([[#stands-tick]]). Where they stand is decided by [[#standing]] when the page opens.

## crease-struct
at: 127-174
sym: pub struct Crease {
kind: purpose invariant
concepts: three-positions
hash: fbeb9cf64eb6

The whole game. The fields that are easy to misread:
- `at`: where you are **on the paper**, not on the desk. When the paper moves, this doesn't.
- `frame` and `shift`: how the page as a whole is held. The graph knows nothing of either ([[#frame-turn]]).
- `swing`: the movement under way. `None` means that all lies flat.
- `stale`: "the meshes must be made again". Set it whenever something printed or folded changes, or you will not see the change ([[#bake]]).
- `seconds`: the clock. Everything timed compares with it.
- `folds`: counts folds and unfolds, for [[#describe]] only.

## standing
at: 191-220
sym: fn standing
kind: runtime
hash: 4b07c2bbbf07

Trees and houses for a page, "random" but always the same: [[#speck]] turns a number into another without any state. They keep off water, the start, the squares with and next to a half picture on the front, and creases, where a fold would go through them.

They are only put on the front. That is one way to tell the sides apart.

## speck
at: 187-189
sym: fn speck
kind: usage
hash: 7a0552030d4d

A cheap hash: the same number in gives the same number in [0, 1) out. The different additions (`k + 90`, `k + 200`) only see to it that one tree's place, turn and size aren't related.

## print
at: 222-238
sym: /// A page nobody has walked
kind: runtime
hash: e41657948f74

The three meshes of a page: front, back, and all ink in one. Printed new when a page is started again, which is what takes the old footprints away ([[#tick]]).

Page 1 has 3,840 points of paper on each side. Its ink has 6,837 when new, and more with each footprint (counted in a test).

## new
at: 241-315
sym: pub fn new(page: usize)
kind: runtime
concepts: game-loop
hash: 5776659fac83
up: 12c7cf16

Makes all meshes once. Those that change (paper, ink, arrow, words) begin empty, to have an id to be set by later.

All four pages are printed at the start, whatever page you begin on, since the end needs them all. `page` counts from 0 here, and from 1 on the command line ([[src/main.rs#run]]). A number too large gives the last page.

The world is made twice, here and in [[#open]], because every field must have a value.

## open
at: 317-342
sym: /// Lays out a page
kind: runtime pitfall
concepts: three-positions
hash: d6b060e3d04b
up: 2c64675e

Begins a page: the next one, or the same one again. It must put back everything that a page can change, so a new field usually needs a line here.

**Pitfall:** you start at `y + 0.62`, not in the middle of the square. In the middle, the point would be on the edge between four triangles. 0.12 further up is in the upper one, quarter 0, and that is where [[src/world.rs#new]] has put you in the graph. The two are set separately. Change 0.62 to 0.4, and Rust says you are on one scrap and the graph on another.

The hint's thread isn't stopped. Dropping its handle lets it finish and be forgotten.

## join
at: 354-380
sym: /// Makes one sheet
kind: runtime
concepts: crane-from-a-square
hash: a73288aadd8d
up: 83cea955

Takes the four pages as they are now, with every footprint, and cuts them along the crane's creases ([[src/crane.rs#cut-add]]). That is why the end shows where *you* walked.

The ink of the two sides is added separately, because [[src/crane.rs#cut-add]] decides by the first point of a sheet which way is out. The points of the other side stay in the list, with no triangle using them.

`--whole N` comes here straight away ([[src/main.rs#run]]), with unused paper.

## describe
at: 387-398
sym: pub fn describe
kind: usage
concepts: scripted-play
hash: 64a5a971bb11

One line about the state of the game, for people running scripts and for tests that fail. It is also how the checks of this course look into the game: [[activity:modify-moth]].

## frame-turn
at: 402-408
sym: /// The frame, with the turn
kind: rationale runtime
concepts: turned-over three-positions fold-in-time
hash: 2eeff0554245

How "the world turns over under you" is made. The page itself is folded back as always. But while you ride, it's shown through a turn that is exactly the opposite of what the flap does. The two cancel for the flap, so you stand still, and everything else swings round instead.

At the start of the unfolding the angle is half a turn, and `turn(PI) * turn(PI)⁻¹` is nothing. At the end it is 0, and `turn(PI)` is left. [[#land]] then makes that a part of `frame` for good. Without the second step the page would jump back.

## to-desk
at: 414-445
sym: /// Takes the page to where
kind: runtime
concepts: three-positions
hash: a9bf215cee34

From the page to the desk: turn it, find its lowest point, and lift it so that this point just touches. That is why a page being turned over rolls along the desk instead of sinking into it.

It goes through all scraps, two points of each, every time it's called, which is at least once each tick and once each frame.

`slide` is the page's entrance and exit.

## anchor
at: 447-463
sym: /// Somewhere to stand
kind: usage
concepts: three-positions
hash: ea1a808d8044

The tool for putting anything on the paper: give it a scrap, a point and a side, and get a matrix whose y is away from the paper there, even in the middle of a fold. x is found by asking where a second point, 0.05 further on, has gone.

You, trees, cranes, bridges and the hint's ring are all placed with it. So nothing that stands on paper needs code of its own to move with it.

## off-centre
at: 472-483
sym: /// How far the page is
kind: runtime
hash: 84dda27ec215

A folded page is smaller, and its middle is elsewhere. [[#tick]] uses this to slide it back under the lamp.

## flap
at: 512-527
sym: /// The flap of a crease
kind: invariant
concepts: fold-in-time layers
hash: 8693b79455ad
up: 4ada69b3

Which scraps move, and how high the hinge is. Both must agree with the rules:
- **which** is the test of [[rules/crease.grg#swing]] once more, here by the matrices;
- **how high**: `top + 0.5` layers. Mirroring a pile at that height sends layer `l` to `2 top + 1 - l`, which is exactly the rule's formula. So the paper lands where its new layers say, and nothing jumps when the graph takes over.

For a page that is turned over, `way` is -1, and the hinge is below.

## go
at: 529-539
sym: fn go(&mut self
kind: runtime
concepts: fold-in-time
hash: 41ca0c28afe6

Sends the flap to a new angle, starting from wherever it is now. So a lift can turn into a fold, or be lowered halfway, without a jump. Its *speed* does jump, as every movement starts from rest.

## aim
at: 541-556
sym: /// What the chosen crease
kind: runtime
concepts: fold-in-time
hash: 98b0de6f6047

Which fold is on offer now, if any. If the chosen crease would fold nothing, it goes on to one that would.

`near` is one more reason to say no, which the rules don't know: within 0.3 of the crease. The flap would swing up right in front of your face (inferred). Then [[#fold]] tells you to stand further away.

## fold
at: 562-604
sym: fn fold(&mut self)
kind: runtime subgoals
concepts: fold-in-time try-and-keep
hash: 06fbba770ee4

Called every tick. It brings together what you want (`wants`), what is possible (`aim`) and what the paper is doing (`doing`):
1. If busy, only see if the time has come to [[#land]].
2. If you want to unfold and nothing is lifted, [[#unfold]].
3. If something is lifted:
   - and it is the crease you want folded: try it on a copy of the world, then start, or say why not;
   - and it is no longer the right one, or you want to unfold: lower it;
   - and it has come down: forget it.
4. If nothing is lifted but something could be, lift it.
5. If you want to fold but can't, say so.

So pressing "unfold" takes a moment to act: the flap that is held up must come down first. `wants` remembers it until then.

The world isn't changed here at all, only a copy. [[#land]] does the real fold.

## unfold
at: 606-637
sym: fn unfold(&mut self)
kind: runtime rationale
concepts: fold-in-time turned-over
ask: activity:explain-lies
hash: 489545ab98a5

Unlike a fold, the world is changed **at the start**, and the picture follows. The swing then runs backwards, from half a turn to 0.

It has to find the hinge again. The height is halfway between a scrap's level before and after. The side is where that scrap lies *now*, back in its place.

If you ride, `way` is turned round once more: the world already counts as turned over, but the paper has to unfold the way it was folded. The camera and [[#frame-turn]] do the rest.

## land
at: 639-667
sym: /// The paper has come to rest
kind: runtime
concepts: fold-in-time
hash: 789518a48904

The end of a swing. A fold is done in the world only now. An unfold was done at the start, and may need its turn added to `frame`.

Then [[#look]]: has anything come together? So a moth flies up when the paper lands, and not when you press the button.

The texts are for moments, by page and number of folds: they come each time that situation does, and not only the first. The one about a bridge is said here and not in `look`, because a bridge stays whole and `look` is also asked at every step you walk ([[#arrive]]). There it would cover any other text, such as the words of a hint.

`arrow` is emptied, as the next arrow has other paper to move ([[#point]]).

## look
at: 676-717
sym: /// Whether anything has come
kind: runtime
concepts: halves-and-wholes
hash: 11e287abf21d

Reacts to keys and moths that are whole. `places` is worked out before `take`, as the pictures are gone after it, and the moth needs somewhere to fly up from.

[[#arrive]] calls it for as long as anything is whole, and a bridge is until its paper is moved. So it says nothing that is true for longer than a moment.

## reprint
at: 711-740
sym: /// Prints the page anew
kind: runtime pitfall
concepts: halves-and-wholes
hash: 2aba64754700
up: 19976a47

Takes used-up halves off the paper by throwing away their triangles. Which triangles? All ink on that side of that square, whatever it is: **your footprints there go too.** The only exception is the crane's folding lines, and they are recognised *by colour*: more than 190 blue and less than 190 red.

That is a hidden agreement with [[src/sheet.rs#printed]], where the lines are `[170, 194, 206]`. Print something else in light blue, and it will stay when it should go. Change the lines' colour, and they will get holes.

## walk
at: 744-793
sym: fn walk(&mut self
kind: runtime subgoals
concepts: three-positions
hash: b968e818f4bc

One step, with all three kinds of position:
1. **Stick to page.** Turn the push by the camera, then by the inverse of `frame`. On the back, right and left on the page are swapped, and this swaps them back.
2. **You on the desk**: `lies.to` applied to `at`.
3. **Try** the full step, then only its x, then only its y. That is what lets you slide along a shore.
4. **Ask the world** twice: is there a way to the point 0.13 *ahead*, which keeps your feet off the edge, and to the point itself.
5. **Step** from scrap to scrap by the rules.
6. **Back onto the paper**: the inverse of the *new* scrap's matrix.

Step 6 is where you cross from one sheet onto another. The point on the desk is the same, but the place on the paper may be at the other end of the page, or on its other side.

A footprint every 0.3 squares is printed into the page's own ink, on the side you walk on.

## arrive
at: 795-810
sym: fn arrive(&mut self)
kind: runtime
hash: 46c97e742e1b

After each step: is something whole here to take, and is this the seal? It comes at the end of [[#walk]], so both are only asked while you push the stick. For pictures made by a fold as you stand still, [[#land]] looks for itself.

## hint
at: 812-837
sym: fn ask(&mut self)
kind: runtime pitfall
concepts: thinking-ahead background-job
hash: ddf3a8c2fde9
up: f58712c3

`ask` sends a copy of the world to another thread to be solved. `answer` looks on each tick whether it has finished, and shows the first move only. After that move you have to ask again.

**Pitfall, and a real fault:** the answer is for the world *as it was when you asked*. You can fold while it thinks. [[#fold]] clears `hint`, but not `help`, so the answer still arrives. Tried on page 4: ask, fold at once, and when the paper has landed the ring and "FOLD THIS CREASE FROM WHERE THE RING IS" are about the fold you've just made. It lasts until you fold, unfold, choose a crease or ask again. Mending it is [[activity:modify-hint]].

This is a plain thread, not one of the engine's jobs ([[winter:concept:background-job]]). It needs nothing from them, as the copy is thrown away.

It also makes the game's course depend on the computer's speed, if only in what is shown. That is probably why the script writer solves by itself (inferred) ([[src/play.rs#page]]).

## play
at: 839-874
sym: fn play(&mut self
kind: runtime
hash: d8d6bdbda670

A tick of play. Buttons first, then walking, then the hint's answer, then the paper. Buttons only set `wants` and `chosen`. [[#fold]] acts on them in the same tick.

"Previous" is written as "next, `count - 1` times", which saves dealing with negative numbers. Creases that would fold nothing are passed over.

## lasts
at: 878-880
sym: fn lasts
kind: invariant
hash: 371ee8dc14cb
up: 6bb8e5ba

Seconds that each step of the end takes: 0 is the four pages coming together, and 1 to 4 are the folds. [[src/play.rs#play]] waits 340 ticks, 2.83 s, before it presses the button for the next one. If one of the first four becomes longer than that, the button is pressed too early, nothing happens, and the test that plays the game to its end fails.

## stage
at: 882-904
sym: fn stage(step
kind: runtime
concepts: crane-from-a-square moving-paper
hash: e190f91ef62e

From a time to a pose of the crane: folds before this step are at 1, later ones at 0, this one on its way. It is a function of time and nothing else, which is what makes [[#ahead]] possible.

After the last fold, `flap` and `bend` beat the wings. `bend` has the same beat but isn't in step with `flap`, so the ends of the wings don't move together with their roots.

## bake-whole
at: 952-983
sym: /// Moves the large crane
kind: runtime subgoals
concepts: moving-paper
hash: d35144472ac0

1. If what is being worked on is for an old fold, or for a time already past, begin again from now.
2. If the next paths aren't due, or not ready but only a little late, leave the old ones. The GPU goes on along them for a while ([[winter:concept:path-in-time]]).
3. Start on the paths after these.
4. Hand these over, waiting for the thread if need be.

A script draws only when it takes a picture. If the last one was more than 0.05 s ago (6 ticks), `smooth` is false, and it waits for the thread. So pictures are right, however slow the computer. Pictures closer together than that, in the middle of a fold, may show the paper a little late (read from the code).

## bake
at: 985-1014
sym: /// Works out the paths
kind: runtime rationale
concepts: moving-paper path-in-time
hash: da6dd4f0d7b2
up: c065b145

The meshes of the paper are made again only when needed: when `stale` is set, or when the paths they hold have run out. While paper moves, that is every 0.12 s, not every frame. In between, the GPU moves each point along a curve by itself.

A page at rest is made once, with a path of no length, and `baked` is then set to "never". So if you change something that shows on the paper and forget `stale`, nothing happens until the next fold.

The closure is the whole link to the folding: "where is this point at time t?" ([[src/sheet.rs#place]]). [[src/sheet.rs#mesh]] asks it four times for each point.

## draw-page
at: 1016-1126
sym: fn draw_page
kind: runtime subgoals
concepts: surface-numbers halves-and-wholes
hash: 08c1f5ff5edb

What stands on the page:
1. trees and houses, squashed flat by `up`;
2. the crane on its seal. It is found by going through both sides of all squares until there is an `S`;
3. its cage, if the page has a key and you don't;
4. whole bridges and keys. A moth isn't drawn here, as it has already flown;
5. the arrow over the crease, and the hint's ring.

`object` numbers (30, 31, 40 + k…) must only be more than 0. With outlines off and a finish of its own, crease never looks at them otherwise, so it doesn't matter that some overlap.

The `debug_assert!` checks nothing useful. It looks like a way to keep `swing` used (inferred).

## point
at: 1128-1160
sym: /// The arrow over the chosen crease
kind: runtime
hash: 98b856bdbe96

Makes the arrow's mesh, from the middle of what moves to where that lands. `now` is a key that says if the arrow is still the right one: crease and side. That is enough while the paper lies as it does. When it lands in another way, [[#land]] empties `arrow`, and a new page does too ([[#open]]).

## words
at: 1258-1333
sym: /// A strip of paper
kind: runtime
concepts: surface-numbers
hash: c130b6879332
up: 7473d14c

The text is a real strip of paper held 2 units before the camera, with letters as meshes ([[src/shapes.rs#words]]). It isn't the engine's `Scene::text`. The `LABEL` surface keeps it out of the lamp's light and out of the shade in [[src/finish.wgsl#finish]].

Meshes are only made when a text has changed. The second line, with the controls, is chosen here and not by `say`.

## follow
at: 1335-1376
sym: /// Where to look from
kind: runtime
hash: 5a654245f746

The camera goes part of the way with you, so that the whole page stays in view: 0.45 of your distance sideways and 0.22 in depth. While you ride it goes further out, because the page stands on its edge below you, several squares high.

It eases by a share of what is left each tick. That is only right because ticks have one length ([[winter:concept:fixed-step]]).

## spring
at: 1379-1383
sym: /// A spring that ends
kind: usage
hash: 54b064c37df7

For things that pop up: trees, houses, the crane ([[#stands-tick]]). 190 is how hard it pulls and 15 how much it is braked. That is too little to stop it dead, so it overshoots a bit.

## tick
at: 1390-1466
sym: fn tick(&mut self
kind: runtime subgoals
concepts: fixed-step
hash: 45c11296026a

1. The clock, and looking around.
2. "Again": print this page anew and open it, or after the end start the whole game over. Moths found on this page are lost, others stay.
3. What the [[#phase]] asks for.
4. Outside the last folds: slide the page back to the middle, and raise or lower [[#stands-tick|what stands on it]].
5. The camera.

## stands-tick
at: 1438-1463
sym: for stands in &mut self.stands
kind: runtime
hash: d37807ec0d0f

Trees and houses fold up flat while paper moves and wherever other paper covers them, and stand up when they can be seen. Near you, or a little in front of you towards the camera, they lie down to 0.18, so they never hide you or stop you.

The crane on its seal does the same, and is then seen for the first time when its side faces up.

## view
at: 1468-1565
sym: fn view(&mut self, _: f32)
kind: runtime pitfall
concepts: moving-paper finish-shader
hash: 230293692cfc
up: 672f96c1

A frame: new paths if needed, then everything as a list of instances, then light, and the numbers for the shaders.

**It ignores `blend`.** Everything is drawn where it was at the last tick, and the scene's clock is the tick's too. With 120 ticks a second and a screen of 60 that is hard to see. On a faster screen, or one out of step with the ticks, movement can be less even than it might ([[winter:concept:blend]]).

Two things here belong together with WGSL, by position only:
- `lamps[0]` is the real lamp. **`lamps[1]` isn't a lamp**: its position is what the lamp is aimed at, and [[src/surface.wgsl#surface]] reads it as that;
- `tune`: the view's size, how dark, how deep the shade, then the camera's right, up and back ([[src/finish.wgsl#file]]).

Most of what a frame changes is about drawing: which paths are baked, what is worked out ahead, when it last drew. The exception is `self.facing`, which is set in here during the last folds. Nothing depends on it but the figure's direction.

## bindings
at: 1606-1655
sym: pub fn bindings
kind: usage pitfall
hash: a38222b0b0a8
up: 07302b8b

Every control, by name. Scripts use the same names, such as `tap fold` ([[winter:crates/winter-app/src/script.rs#file]]). A test makes sure that a gamepad can do everything ([[src/play.rs#tests]]).

**Pitfall:** `RightTrigger` here is the *shoulder* button R1, as the help says. The analogue trigger below it is another button.

## situation
at: 1657-1682
sym: /// What a player who already
kind: purpose
concepts: scripted-play
hash: 830c2c0db1cc

A window for the automatic player ([[src/play.rs]]). It may *look* at this, but acts only through buttons and sticks, as a person does. That keeps the test honest: the game can really be finished with the controls it has.

`busy` includes `wants`, so a button that is waiting for the flap to come down counts as not finished.

## tests
at: 1684-1695
sym: #[cfg(test)]
kind: usage
hash: d3e3f81d04a2
up: 07302b8b

- One begins the last fold and draws a frame before any tick. From the name, there was once a crane that didn't move in that case (inferred).
- One makes the bridge of page 3, puts another text in place, and walks: the text has to stay ([[#land]]).
- One makes the first two folds of page 4 in both orders. The arrow for the third has to differ ([[#point]]).

`fold`, `unfold` and `go` do at once what takes time in a game. Whole games are played in [[src/play.rs#tests]].

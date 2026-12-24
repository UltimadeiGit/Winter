Notes on the four scenes: each drawn from how far its events have come.

## file
at: file
kind: overview
concepts: how-far
hash: 68663345cf37
up: ac5e5704

The largest file and the plainest. Four long functions draw a house, a street, a hotel and an office out of [[src/draw.rs]]'s shapes. Don't read it from top to bottom. Read [[#shown]], the [[#helpers]], and then one event right through, such as the vase ([[#vase]]).

**The rule of this file: nothing is remembered.** A thing's place is worked out from `a(event, thing)` and `clock`, every time. That is why each event can run backwards. If you ever want to write "if it has just started…", there's no place to keep that.

- What each page needs besides its drawing: [[#light]], [[#floors]], [[#blocks]].
- Page one: [[#house]], [[#vase]], [[#grey]].
- Page two: [[#street]], [[#taxi-moves]], [[#piano-falls]], [[#vance]].
- Page three: [[#hotel]], [[#lift]], [[#shot]].
- The last page: [[#pictures]], [[#office]].

The rules know nothing of any place in here. That the vase hits the floor over the wire is told twice: as a tie in [[src/cases.rs#page-one]], and as numbers here.

## shown
at: 17-18
sym: pub type Shown<'a>
kind: usage pitfall
concepts: how-far
hash: 35f84384d0d9
up: 61591201

A question: "how far has this come?", with an answer from 0 to 1. The game asks its own table, or that of a picture on the office wall ([[src/game.rs#pictures]]), so one function draws both.

**It answers 0 for whatever it doesn't know.** `a("Feel", "vase")` compiles, runs, and gives a vase that never falls. If something won't move, compare the two strings with [[src/cases.rs#file]].

## block
at: 30-32
sym: pub struct Block(
kind: usage
hash: 33f950c4121c
up: bdc56690

A rectangle on the ground, [x0, z0, x1, z1], and the conditions under which it's there: *this event is (or isn't) more than half shown*. All must hold, and with none it's always there. It has no height. All of them are in [[#blocks]], and [[src/game.rs#floor]] asks them.

## helpers
at: 34-57
sym: pub fn hash(n: u32) -> f32 {
kind: usage
concepts: how-far
hash: 06845e654790

- `hash(n)`: a number from 0 to 1 that looks like chance and is always the same for the same `n`. With real chance every splinter would jump about, since each picture is drawn from nothing.
- `part(t, a, b)`: a stretch of an event for itself. `part(fell, 0.0, 0.7)` is the fall, and `part(fell, 0.7, 1.0)` the breaking. This is how one number becomes a sequence.
- `ease`: starts and stops gently.
- `arc`: from one place to another in a curve. At t = 0.5 it is `high` above the straight line.

## light
at: 140-204
sym: pub fn light(case: usize, a: Shown) -> Light {
kind: invariant
concepts: pale-not-colour
hash: 8467c6748048

One hard light for each page, and up to 5 small lamps. The engine takes 8 lamps at most, and the pictures of the last page have to share those.

Lamps follow the events: page one's lamp shrinks as it goes out, and the fire's grows. `reach` is a ball around what can cast shadows. Make it no larger than it must be, since the shadow map is spread over it.

`sky` is what shows where there is nothing: paper on three pages, ink on page two.

## floors
at: 206-238
sym: pub fn floors(case: usize, at: Vec3) -> Vec<f32> {
kind: usage
hash: 9cf33d15e0c4
up: bdc56690

The heights at a place, written by hand to go with the drawing. Stairs are slopes. Where there are two (under page three's gallery) both are given, and [[src/game.rs#floor]] takes the one in reach.

**Outside of these rectangles there's no ground**, and so you can't go there. That is what stops you at the walls.

## blocks
at: 240-289
sym: pub fn blocks(case: usize) -> &'static [Block] {
kind: usage
concepts: how-far
hash: d796b12aff5f

What is solid. Page one's is all furniture, always there. Some have conditions: the taxi, what falls from above, and the stranger in the door. See [[#ghost-piano]].

A new piece of furniture in one of the drawing functions can be walked through until it gets a line here.

## ghost-piano
at: 266-277
sym: Block([1.1, -4.6, 2.7, -3.5], &[(("Dropped", "piano"), true)])
kind: rationale pitfall
concepts: how-far
hash: e2a1c8b54abd
up: 486a488e

**A block asks for the event that put the thing there**, not for what came of it. The piano asks for `("Dropped", "piano")`. `("Crushed", "vance")` is true as well in the first story, but not if you pull the umbrella and she steps aside, and the piano lies in the street all the same.

The taxi has four blocks, one for each place where it can stop: at the hydrant, on the pavement, where it runs her down, and at the dog. If it doesn't swerve it does both of the last two and ends at the dog ([[#taxi-moves]]), so the block for running her down has a second condition.

When the sign falls instead, the piano hangs in the air and it is the *sign* that lies there, so that has a block of its own.

**Pitfall:** the numbers follow the drawing by hand. Move where the taxi stops, or where something lands, and its block must move too. `what_came_to_rest_in_the_street_is_in_the_way` in [[src/game.rs#tests]] knows the same places.

## room
at: 307-315
sym: fn room(d: &mut Draw, lo: Vec3
kind: rationale
hash: b1e26c213c6f
up: 43fe4225

Three walls and a ceiling, all seen from inside only. So the far view, from outside and above, looks in ([[src/draw.rs#shapes-new]]). The left wall is left out because each room has a window there, made with `wall_with`.

## wake
at: 359-373
sym: fn wake(d: &mut Draw, at: Vec3
kind: usage
hash: 5a112f212f27

Speed lines behind something that moves. `4.0 * t * (1.0 - t)` turns up everywhere as its strength: 0 at the start and the end, 1 in the middle, so the lines are gone when the thing has stopped. An example is in [[#cat]].

## house
at: 377-462
sym: fn house(d: &mut Draw, a: Shown, clock: f32) {
kind: usage
hash: 99005d1e6c03
up: 7f29c6b2

Page one. The hall is at y = 0 and the study at 1.5, with the stairs between x = 0 and 2.4. The same numbers are in [[#floors]]. If you move the stairs, move both.

The window's hole is given along the wall from its corner at z = 3.5, going towards -Z ([[src/draw.rs#wall]]).

## cat
at: 584-600
sym: // The cat sleeps on a mat
kind: usage
concepts: how-far
hash: 39163697adad

Waking and leaping in one: `woke` lifts it and turns it round, and `leapt` carries it along an arc. Look at how the two are simply added. In every story it wakes before it leaps, but the drawing doesn't need to know.

## vase
at: 602-649
sym: // The vase, whole and then not.
kind: runtime subgoals
concepts: how-far
hash: b690d8784d22

The best event to study, since it has everything:

1. `down` is the first 70% of it: the way through the air. `2.0 * down * down` makes it fall faster and faster.
2. `broken` is the rest. At that moment the whole vase is no longer drawn, and shards, a puddle and flowers are.
3. Each shard's place comes from `hash(k)` and `spread`, so they slide outwards, and when undone, back together.

Then the wire: `Soaked` draws a second puddle over the first, which grows longer towards the wire.

## grey
at: 664-717
sym: // Mr. Grey.
kind: runtime
concepts: how-far
hash: fe79f6741760
up: 53865926

Mr. Grey in every story of the page. The three falls are drawn alike, and `max` takes whichever has happened. Then come shock and answer. The `if` / `else if` is safe because [[rules/because.grg#falls]] lets only one of them happen.

His way to the top of the stairs is part of *waking* (`part(woke, 0.3, 1.0)`), since no event stands for the walk.

## rain
at: 731-739
sym: fn rain(d: &mut Draw, clock: f32) {
kind: runtime
concepts: how-far
hash: abaddb2e6401

520 drops without a list of drops. Each one's height is `start - clock * 7`, wrapped round at 9 metres. The clock stands still while you walk, so the rain hangs in the air, and when something is undone it rises.

It's most of why page two has about 1,350 instances and page one 520.

## street
at: 869-999
sym: fn street(d: &mut Draw, a: Shown, clock: f32) {
kind: usage
hash: 5ce05f008947

Page two. The walls at y = 11.5 at the start are never meant to be seen: they are roofs that cut the light into bars.

The sign is drawn here too. It leans when the piano swings into it, and falls when `("Dropped", "sign")` says so.

## taxi-moves
at: 1040-1078
sym: // The taxi.
kind: runtime pitfall
concepts: how-far
hash: f2c0348d6b91
up: d9fe6aa8

The taxi's place is a chain of `lerp`s, one for each event that moves it, and each starts from where the ones before have left it. So the order of the lines matters: a `lerp` with 1 at the end wins over all before it.

One place for each story: beside the hydrant, on the pavement, on the crossing where it hit her, or over the dog.

The order shows if you take away "the taxi swerved", as then it hits the dog *and* her. The game tells an ending last, and here that is the dog ([[src/story.rs#story-struct]]). So you see the taxi run her down first, and then go back to the dog, where it stays, with her lying metres away. By the beats of the rules the dog came first.

## piano-falls
at: 1128-1157
sym: // A beam sticks out over the street
kind: runtime
concepts: how-far
hash: 1c9d2a941350

Falls for the first three quarters of `Dropped` and lands in the last. Two causes come together in one drawing:
- `swung` moves it aside, towards the sign, if it doesn't fall;
- `low` is where it ends: 0.62 on top of somebody, 0.15 on the ground. It asks if she is crushed *and the sign has not fallen*, since then the sign did it.

This is the sort of question that comes up when one event can have two causes. The rules don't care which it was, but the picture does.

## vance
at: 1193-1241
sym: // Miss Vance.
kind: runtime
concepts: how-far
hash: 65aeffca4838

Seven events may move her, and all are in one chain. Her umbrella is drawn from `opened`, closed if it is 0, and follows her hand unless she is down.

## hotel
at: 1259-1364
sym: fn hotel(d: &mut Draw, a: Shown, clock: f32) {
kind: usage
hash: ac6de9d61c96

Page three: a hall 7.6 m high with a gallery at 3.4, the lift's shaft at the back, and stairs on the right. `clock` isn't used here, hence the `let _ = clock` near the end.

## lift
at: 1366-1487
sym: let (held, rode) = (a("Held", "lift")
kind: runtime
concepts: how-far
hash: c90846b11f9c
up: 4c7de53d

The cage is at y = 3.4, less 3.32 if it fell, less 3.32 if it rode down. **Both at once would put it under the floor.** The rules make sure that it can't be: `Plunge` needs `Held`, and `Ride` happens only if it was not held ([[rules/because.grg#ride-plunge-arrive]]).

The Countess stands on `y`, so she goes along with no code of her own.

## shot
at: 1580-1616
sym: // The guard.
kind: runtime
concepts: how-far
hash: 8b515628ce71
up: d714dd27

The bullet flies to the chandelier if that has dropped, and else to the cable. It asks what has *happened*, not what will. So if you pull the cable, the line of the bullet still points at the cable until the chandelier begins to fall, and then jumps over. "He fired" isn't told again, as it is in both stories ([[src/game.rs#pull]]).

## pictures
at: 1701-1707
sym: pub const PICTURES: [Vec3; 3] = [
kind: usage
concepts: window
hash: 0faeb8429068
up: fb2ebd59

Where the other pages hang. The game uses the same numbers to place the windows ([[src/game.rs#pictures]]), and the numbers on the wall in [[src/cases.rs#last-page]] are set around them by hand.

## office
at: 1709-1892
sym: fn office(d: &mut Draw, a: Shown, clock: f32) {
kind: usage
concepts: how-far
hash: 8512881c37ac

The last page. You sit at the desk with your hat on, and you also walk about: the figure in the chair is the one from the story.

The bullet stops "just short": fired from the door, at `shot` = 1 it is about 0.9 m from the chair. The page is a moment that stands still, before the end and not after it.

If he waited across the street, the same event is drawn from the window (`from_window`).

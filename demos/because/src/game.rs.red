Notes on the game itself: walking, aiming, pulling, showing what comes of it, and the page around it.

## file
at: file
kind: overview subgoals
concepts: how-far pulled-thread game-loop
hash: a0d82a51f83e

The stories come from [[src/story.rs]]. This file lets the player walk about in one, and turns the difference between two into a comic.

The one idea to hold on to: **the story changes at once, the picture follows.** `story` is the truth from the moment of the pull. `shown` is how much of it has been drawn as happened ([[#because-struct]]).

1. **What the game knows**: [[#mode]], [[#because-struct]].
2. **Following a story**: [[#follow]].
3. **A page**: [[#new]], [[#open]], [[#tell]].
4. **Walking and aiming**: [[#aim]], [[#walk]], [[#floor]].
5. **Pulling**: [[#pull]] makes a list of shots, [[#act]] decides what the button means, [[#tell-on]] plays the shots.
6. **Each tick and each picture**: [[#tick]], [[#view]], [[#camera]].
7. **Threads and numbers**: [[#draw-threads]], [[#thread]], [[#number]].
8. **The page**: [[#draw-sheet]], [[#walk-sheet]], [[#tell-sheet]], and the last page's [[#pictures]].
9. **Playing it without hands**: [[#tests]].

## constants
at: 24-31
sym: const EYES: f32 = 1.62;
kind: usage
hash: ee1aa1d34298

Metres and seconds. `FOV` is in radians: 1.08 is about 62°. `LAST` is the *index* of page four, 3. The same page is "page 4" on the command line and in [[#describe]].

## shot
at: 33-42
sym: struct Shot {
kind: purpose
concepts: how-far
hash: 6a683504d586

One picture in the telling of a pull. Three sorts:
- `cut`: the thread is snipped. Nothing moves, and the clock stands;
- `happens: false`: an event is undone, its amount going down to 0;
- `happens: true`: an event happens, its amount going up to 1.

## mode
at: 44-60
sym: enum Mode {
kind: purpose runtime
hash: 79b55fb5f4c6

What the page is doing. Only `Walking` and `PuttingBack` let you walk, and only `Walking` lets you aim.

```
Opening -> Walking -> Telling -> Walking -> PuttingBack -> Walking
                              -> Walking (solved) -> Turning -> Opening of the next page
                              -> End (last page solved)
```

If you left no cards, the last page goes from `Opening` straight to `End`: nobody comes.

"Solved" is no mode of its own. It is `Walking` with something pulled and a story that ends well ([[#solved]]).

## because-struct
at: 69-96
sym: pub struct Because {
kind: invariant purpose
concepts: how-far pulled-thread
hash: 283f2fc82475

Four fields carry the game:
- `first`: the page as it happened. Never changes while you are on it;
- `story`: the page as it is *now*, with or without a pull;
- `pulled`: what was taken away. `None` means `story` equals `first`;
- `shown`: for each event an amount from 0 to 1. Everything is drawn from it.

`story` and `shown` disagree while a pull is being told. So for "has it happened?" ask `story`, and for "is it in the picture?" ask `shown`. [[#floor]] asks `shown`, since you should bump into what you see.

`clock` only moves with the story, and backwards when it's undone. `seconds` always moves, for what belongs to the page and not to the scene: the arrows on the threads, the hopping signs.

## follow
at: 98-118
sym: fn follow(shown: &mut Amounts
kind: runtime invariant
concepts: how-far
hash: 2e133f9e2226
up: 308d5b00

Moves *one* event one step, and says if there is more to do. First whatever is shown but no longer in the story, the latest first. Then what is new, in order.

"Latest" is judged by the order of `lines` in [[src/cases.rs#case-struct]], not by the story's own order, because an event that is gone has no place in the new story any more.

Used where nobody needs captions: putting a thread back, and the pictures on the office wall. The telling of a pull has its own list, [[#pull]].

## new
at: 130-159
sym: pub fn new(page: usize)
kind: runtime invariant
hash: 0c83230fe341
up: 43fe4225

`beyond`, the second scene that panels look into, is a clone made *after* `Shapes::new` has added its meshes. A mesh is known by its number in a scene, and the same `Shapes` is used to draw in both ([[src/draw.rs#shapes-new]]). Cloned a line earlier, the second scene would have no meshes for those numbers.

`cards` starts as all `true`, so a game begun with `--page 4` is one in which you signed everything. Going through a page overwrites its own card.

## open
at: 165-182
sym: fn open(&mut self, case: usize) {
kind: runtime usage
hash: 1abdf05bb501

A page always opens *after* the accident: `all_of` shows every event as fully happened. The first thing you see is the end.

It forgets what was tried here, but not `pulls` or `cards`. R comes here too and then skips the opening, so beginning again doesn't clear the count of threads on the last screen.

## tell
at: 184-196
sym: fn tell(&mut self, never: Option<Key>)
kind: runtime
concepts: pulled-thread
hash: 1ce3c53ef359
up: ee1dfa11

Pages one to three: one story. The last page: four, because the others must be run first to know who is dead ([[src/cases.rs#pages]]).

A side effect to know of: on the last page it also puts the new stories into `rooms`. The pictures on the wall then start following at once, three events a second, while the telling of your own page has hardly begun.

## solved
at: 212-214
sym: fn solved(&self) -> bool {
kind: invariant
hash: d48e79fc6aed

Not a comparison with `Case::answer`: whatever ends without harm is right. That there is only one such pull is the test's business ([[concept:one-answer]]).

## aim
at: 225-244
sym: fn aim(&self) -> Option<Target> {
kind: runtime
hash: 7c877f6fb6f9

You aim by angle and not by what a ray hits. The number nearest to the middle of the view is chosen if it's within 0.15 radians (about 9°). **Walls don't count**: a number behind a wall can be aimed at.

Once the page is solved the card and the way out are targets too, with 0.12 taken off their angle. They win over numbers that are nearer to the middle.

## walk
at: 246-265
sym: fn walk(&mut self, tick: &Tick) {
kind: runtime
concepts: fixed-step blend
hash: d1a8213848ed

`feet` is a pair, before and now, so that the picture can be drawn between two ticks ([[#camera]]).

The step is tried along x and then along z. If one is blocked the other still counts, and you slide along a wall. The height follows the ground at no more than 3 m a second, which makes stairs into a slope.

There's no physics engine here, and no falling: without ground at about this height, the step isn't taken.

## floor
at: 267-288
sym: fn floor(&self, at: Vec3) -> Option<f32> {
kind: runtime pitfall
concepts: how-far
hash: d90e3b6d5d34
up: a9433cec

Two lists from [[src/sets.rs]]: rectangles that block ([[src/sets.rs#blocks]]) and heights to stand on ([[src/sets.rs#floors]]). Many blocks count only if an event is, or isn't, more than half shown.

- **"Whoever a taxi was put back on top of may still walk out of it"**: a block that you are already inside doesn't hold you. Undoing moves large things, and it could move one onto you.
- A step up or down may be 0.45 m at most. Of several floors in reach the highest is taken.
- `self.case == 2 && at.y > 2.0` is page three's gallery. Nothing blocks up there, since the blocks have no height.

## pull
at: 290-325
sym: fn pull(&mut self, key: Key) {
kind: runtime subgoals
concepts: pulled-thread how-far
ask: activity:trace-shots
hash: d5a35c74ca0b

Runs the page without one event and makes a list of shots from the difference:

1. the cut, 1.2 s;
2. what is gone because of it, latest first, 0.5 s each;
3. the pulled event itself, undone, 1.0 s;
4. what is new, in order, 1.6 s each;
5. the end, 3.6 s, **even if it's the same as before**.

**"Gone" and "new" are judged by key alone.** An event in both stories is neither undone nor told, though its causes may be others now. Pull the piano on page two and Miss Vance is crushed in both. So she lies there all through, before the sign that now does it has come down.

`tried` keeps what it came to, for the line "TRIED THAT". If the story had no end, nothing would be noted and no last shot shown.

## act
at: 327-348
sym: fn act(&mut self) {
kind: runtime
hash: 3805fe5fe00c
up: ee1dfa11

One button, and the order of the arms decides what it means:
1. on the card or the way out: leave, with or without a card;
2. page solved: nothing. You can't put back the right one;
3. something pulled: put it back, **wherever you are looking**;
4. on a number that isn't the end: pull it.

So only one thread is ever pulled at a time. The exception is inside the last page ([[src/cases.rs#pages]]).

## tell-on
at: 350-395
sym: fn tell_on(&mut self, seconds: f32, skip: bool) {
kind: runtime
concepts: how-far
hash: 61c16dc464b4

Plays the list of shots. The change is over after 62% of a shot, or after 1.15 s at most, and the rest is for reading.

`max` and `min` make sure that an amount never jumps back. The last shot may be of an event that is already fully shown, and then it is only looked at.

At the end `shown` is set to exactly the story, so that small errors can't add up. Then the view is turned for you, to the card, and up to 0.2 rad towards the way out. The tests' player has to know about that turn ([[#tests]]).

## tick
at: 403-466
sym: fn tick(&mut self, tick: &Tick) {
kind: runtime
concepts: game-loop fixed-step
hash: fb12af5d17eb
up: 633a5fb6

The usual `tick` of a Winter game ([[winter:crates/winter-app/src/run.rs#game-trait]]). A few things hide in it:
- **the button only skips after a moment**: 0.3 s in an opening, 0.15 s in a shot, 4 s at the end. Otherwise the press that pulled a thread would skip the first picture;
- `R` is ignored in an opening, while a page turns, and at the end;
- `over` closes in on its goal by a part of what is left each tick, so stepping back starts fast and ends softly.

The rules don't run here. They ran once, in [[#tell]], when you pressed the button.

## view
at: 468-484
sym: fn view(&mut self, blend: f32)
kind: runtime rationale
concepts: game-loop media-rendering
hash: b21c8c071f40

Every picture is drawn from nothing: the list of instances is emptied and filled again, scene, threads and page.

`std::mem::take` lifts the scene out of `self` and puts it back at the end. That is for the borrow checker: the drawing functions read `self` while they fill the scene. Taking `instances` as well keeps its memory for the next picture.

## light
at: 487-493
sym: fn light(scene: &mut Scene
kind: invariant
concepts: pale-not-colour
hash: 2fe3b89267c1
up: 2c7aab36

`lamp_color` is 0.2 on purpose. The finish tells hard light (window, moon) from soft (lamps) only by how strong it is, and draws lamplight as dots ([[src/look.wgsl#drawn]]). Brighter lamps would turn into white patches with hard edges.

## camera
at: 513-544
sym: fn camera(&self, blend: f32) -> Camera {
kind: runtime
hash: 77964291829e

- **A shot**: from the line's `eye` to its `at`, leaning a little. The four leans take turns, and an event that happens is slowly closed in on.
- **Opening and end**: from `Case::over`, drifting.
- **Otherwise**: your eyes, mixed with the far view by `over`.

`blend` matters only for walking ([[winter:concept:blend]]). A script's pictures are drawn at a tick, so you won't see it there.

## rush
at: 546-559
sym: fn rush(&self) -> Vec4 {
kind: usage
concepts: finish-shader
hash: e52433cf43c4
up: e8a16e10

Four numbers for the finish, sent as `scene.tune[0]` and read as `params.tune[0]`: the middle of the picture (x, y), the strength of the lines, and a seed that changes nine times a second. The two sides agree only by this order ([[src/look.wgsl#finish]]).

A good end has none.

## draw-page
at: 571-587
sym: fn draw_page(&self, all
kind: runtime
hash: 2ef2ebcafee2
up: f458bacf

The scene, then you (only if the camera is more than 1.6 m from your own eyes), then the threads, and then the sound of what is happening.

The order matters for more than looks: things are numbered as they are drawn, and outlines are drawn between numbers ([[src/draw.rs#draw-struct]]).

## draw-threads
at: 603-667
sym: fn draw_threads(&self
kind: runtime
concepts: thread
hash: 4e5da7ed2df8

For each event in the picture: a thread from each of its causes, and its number.

- What led to the event you aim at is found by walking back through `causes` (`ancestry`, just above). Those threads are 2.6 thick, as is each one that leaves it. The others go down to 0.8.
- While something is undone, the threads are still those of the **first** story. The new story doesn't have the event any more.
- "The first thread of all comes from somewhere else": pages one to three have one thread that comes from the sky, into what the stranger did. It is the only thread that no rule made, and the last page explains it.

## thread
at: 669-698
sym: fn thread(&self, draw: &mut Draw
kind: runtime
hash: 25f757fc01ee

14 straight pieces that hang in a curve, with two arrows running along them. Thickness and gaps grow with the distance from the camera, so on the page they stay about the same size.

A thread is drawn only as far as its effect has happened. That is why it seems to be pulled tight, or to run back when it's cut. The 0.03 here has to go with the 0.026 in [[#number]]: a disc is 1.32 times that in radius with its rim, so about 0.034, and a thread ends just under the rim. With a much larger 0.03 there would be a gap. The aimed disc is half as large again and covers more of the thread.

## number
at: 700-730
sym: fn number(
kind: runtime
hash: a205c18ae4f2

A disc that faces the camera, 7% nearer than where it belongs so that it lies over the threads. Black means tried, or the end, which is an X. A red rim means aimed at.

Numbers count from 1 and are places in the story *now*. After a pull the same event may have another number.

## draw-sheet
at: 732-838
sym: fn draw_sheet(
kind: runtime subgoals invariant
concepts: sheet window
hash: 083b162c1f59

1. Skip 4,000 numbers, so that no letter gets the same one as a thing in the scene. The most a scene uses is about 530.
2. Draw what belongs to the mode, and collect the panels it wants.
3. Draw up to three panels, each a window into `beyond`.
4. Fill `beyond`: the scene once more, with you in it, or the three pictures of the last page.

All three panels look into **one** scene, so they show the same moment from different places. "Because" isn't a look into the past.

On the last page the windows are thrown away and used for the wall. The code before it therefore makes no panels there.

## pictures
at: 859-888
sym: fn pictures(&self, draw: &mut Draw
kind: runtime
concepts: window how-far
hash: 3fdafe6bf10c
up: f689f103

The three other pages, all standing in one scene, at places far enough apart (`OFFSETS`) not to be seen in each other's pictures. A window's `through` takes what is seen to where it appears: move the page to the middle, make it small, tilt it, hang it on the wall. Read the product from the bottom up ([[winter:crates/winter-render/src/scene.rs#window]]).

They are drawn from `rooms`, so they really are the pages as they now end, not pictures of them.

Lamps are limited to 8 in a scene, and there are three pages to light: `picture_light`, just above, picks two or three for each.

## walk-sheet
at: 890-1023
sym: fn walk_sheet(&self
kind: runtime
hash: d4d3050bab0e

The words while you walk. Above, what to do: the first advice, then after three failed tries the page's hint. Below, what you aim at, why it happened, and if you've tried it, what came of it.

On both sides are the causes (up to three) and **one** effect: `.next()` takes the first. The taxi hitting the hydrant leads to three things, and only the threads show the other two.

`BECAUSE` is written out only for an event without causes, or on the last page, where there are no panels.

## tell-sheet
at: 1025-1089
sym: fn tell_sheet(
kind: runtime
hash: 66c6a9f3cf50
up: c8365dab

The words of a shot. An undone event is struck through. One that happens gets its causes from the story, joined with AND, and then its hand-written `why` ([[src/cases.rs#line-struct]]).

The verdict on the last shot compares ends by key: "NO DIFFERENCE" if it is the same as at first, "NO BETTER" if it's another. A piano or a sign: to her it makes no difference.

## end-sheet
at: 1091-1115
sym: fn end_sheet(&self
kind: purpose
hash: bf50b3ec7d66

Two endings with the same screen. `quiet` is the one without a pull on the last page: you left no cards, nobody came. The lines come one after another, and the title last. How you get to each: [[#mode]].

## describe
at: 1117-1129
sym: pub fn describe(&self) -> String {
kind: usage
concepts: scripted-play
hash: 44f1b947e5df

One line about where the game stands. `because run` prints it at the end, and the tests use it when they fail. The easiest way to find out what a script was aiming at.

## bindings
at: 1171-1205
sym: pub fn bindings() -> Bindings {
kind: usage
hash: 6d772a89e15e
up: 7a722782

Three buttons and two directions. The names (`pull`, `back`, `again`, `move`, `look`) are what scripts use. A test makes sure that nothing needs more than a gamepad has ([[winter:crates/winter-app/src/input.rs#beyond-gamepads]]).

## tests
at: 1207-1345
sym: mod tests {
kind: usage
concepts: scripted-play
hash: 6d3bdf38bcbe

`Player` writes a script the way a person would play who knows where everything is, and the script is run without a window. So these tests play the whole game. One pulls a wrong thread first and then all four answers, and leaves its card each time: five pulls. One leaves no cards: three pulls, and the last page ends well by itself. A third climbs the stairs.

It keeps its own idea of where it stands and looks, and never asks the game. If you change where a page starts, how fast you walk or how the view turns after a solution, it will aim at the wrong thing. `motion look` is a *turn*, so an error stays.

(The comment above `mod tests`, about "the turn needed to look from one way to another", describes something that is no longer there.)

Notes on game.rs: walking, painting and putting the picture together.

## file
at: file
kind: overview subgoals
concepts: game-loop picture-copy ways
hash: 93924861db6c
up: 633a5fb6

The game as Winter sees it: a value with `tick` and `view` ([[winter:crates/winter-app/src/run.rs#game-trait]]). It knows nothing of how things grow. It turns input into strokes, moves the traveller along ways, and shows the copy of the world that [[src/world.rs]] keeps.

- **What is remembered**: [[#downstroke-struct]], [[#walker]].
- **Each tick** ([[#tick]]): the world grows, the traveller walks ([[#walk]]), the brush paints ([[#paint]]) and feels ahead ([[#foresee]]).
- **What is written on the paper**: [[#advice]].
- **Each frame** ([[#view]]): groups of things as meshes ([[#groups]]), the scroll itself ([[#scroll]]), the brush in your hand ([[#draw-hand]]).
- **The end**: [[#set-seal]], [[#ending]].

If you come from an engine with scenes: there are no objects that live in one. `view` lists everything anew for each frame, and only meshes are kept.

## constants
at: 22-29
sym: const SPEED
kind: invariant
hash: 685be5228d68

`VIEW` is half the height of what's seen. The width is taken as 16/9 of that throughout, so the game is made for that shape of window.

`REST`, where the traveller sits, is also where [[#new]] puts the pavilion. `FORESIGHT` is 85 ticks, the README's "eight seconds". Bamboo of ten has landed after about 55 and one that drank after about 75, so the faint picture shows whether a bridge will hold.

## key
at: 31-37
sym: enum Key
kind: purpose
hash: 8c1e9c7247e7

What a mesh is of, so it can be found again: one layer of one stroke, a line of text, pale text for the table, or something there is only one of. See [[#set]].

## walker
at: 39-48
sym: /// Where the traveller is
kind: purpose invariant
concepts: ways
hash: 9e13cfdb07aa

The traveller is not at an x and a y but *on an edge*: at `from`, or a share of the way from `from` to `to`. `at` is worked out from that.

**`from` is always the hindmost end**, also when walking back. Then the share runs from 1 down to 0. That keeps one rule for both directions, and turning round in the middle of a way needs nothing special.

`stride` and `pace` are only for drawing the legs.

## foresight-struct
at: 57-63
sym: /// What the brush feels coming
kind: purpose
concepts: foresight
hash: ae426f5b92bd

`asked` is the shape that was sent off last, `job` is the work under way, and `seen` the last answer. All three are needed: the old answer stays on the paper until the new one is there.

## downstroke-struct
at: 65-93
sym: pub struct Downstroke
kind: purpose
hash: e7601181a12e

What isn't obvious:
- `meshes`, `spare` and `busy` belong together: which mesh shows what, which are free, and until when each still changes ([[#groups]]).
- `reads` is what the line would become if you let go now, or why nothing would.
- `since` is the time since the world's last tick, for blending ([[#view]]).
- `hint` is the advice shown ([[#advice]]), its place and how far it has faded in. `news` is a short message and when it was said.
- `patient` makes background work wait to be finished, for scripts.

## new
at: 126-179
sym: pub fn new(seed: u64)
kind: runtime invariant
hash: c4efabaa788d
up: 2d41697d

Makes the world and the few meshes that never change.

**The ground and its grass are painted here, once.** Anything that moved ground or added tufts later wouldn't be seen. No rule does ([[rules/downstroke.gm#ground]]).

`scene.outlines = false`, as this game has no ink lines of the engine's kind.

## begin-at
at: 181-192
sym: /// Puts the traveller further
kind: usage
hash: d7b2defaa4e3
up: 66bffe9c

For `--at` ([[src/main.rs#modes]]) and the tests. It sets both halves of "where you are": the walker here and the `Stands` edge in the graph. The camera starts at its goal, so there's no sliding at the beginning.

## goal-tip
at: 198-210
sym: /// Where the camera would like
kind: runtime
concepts: mirrored
hash: 17e19f7ff14a

The camera looks 4.5 ahead of the traveller, further if the brush is pushed to the edge, and never past the mount of the scroll.

`tip` is where left and right are swapped for the brush: `self.middle - self.brush.x`. Moving the brush left on the screen makes x larger.

## walk
at: 218-283
sym: fn walk(&mut self
kind: runtime subgoals
concepts: ways furthest-ahead
hash: 99b676c34a85
up: f3a8586a

1. **If the place underfoot is gone**, stand on the nearest one that has a way. Washing can do that, though not to the stroke you stand on. A culm without ways counts as gone: its bamboo has lost what it rested on ([[rules/downstroke.grg#slip]]).
2. **At a place, choose a way.** Walking on: the one that leads furthest (`ahead`), and among equals the flattest. With the stick up or down, the steepest that way. Walking back, `ahead` says nothing and only slope counts.
3. **Move along it**, at 3.3 a second on the level and slower the steeper it is, down to about half.
4. **On arrival**, tell the graph with `Stand`.

There is no collision and no gravity here. If there's no way on, you stop. That is why nobody can fall in this game, and why a bridge has to be made of edges ([[concept:ways]]).

## feet
at: 291-304
sym: fn feet(&self
kind: runtime
concepts: blend
hash: bd7343fb8c1d

Where the feet are, from the places' own positions, blended between ticks. So the traveller goes up and down with a bridge that is still sinking.

## paint
at: 306-356
sym: fn paint(&mut self
kind: runtime subgoals
concepts: ink-economy stroke-as-seed
hash: f26e51e71808
up: 3229c7cc

1. Move the brush, by mouse or stick, within the view.
2. **While held**, add a point for each 0.12 moved and read the line anew. If it would now cost more than there is, the point is taken back. The line simply stops getting longer.
3. **On letting go**, read it once more, and plant it, or say why not.

A line that couldn't be planted still soaks in for a moment, 0.7 seconds shorter than others.

`self.world.plant` is given the price that `read` worked out. The rules take it off without asking ([[rules/downstroke.grg#plant]]), so this is the only check.

## wash
at: 358-370
sym: fn wash(&mut self
kind: runtime
hash: 92e6fe51ab89
up: 5578be28

Refuses in two ways: here if either end of the way you're on is part of the stroke, and in the rule if the place you last came to is ([[rules/downstroke.grg#wash]]). The first is needed as the graph doesn't know that you have set out for the next culm.

## foresee
at: 372-386
sym: /// Grows the stroke on a copy
kind: runtime rationale
concepts: foresight scripted-play
hash: 1a2d4b638318

At most one job runs at a time. When it's done its picture is taken, and if the shape has changed since, the next one starts. While you draw fast, shapes in between are skipped, so the forecast lags a little but never piles up.

With `patient` set, it takes the job at the next tick whether it's finished or not, and so waits for it. Otherwise a script's pictures would depend on how fast the computer is. The game itself wouldn't: nothing but drawing reads `seen`.

## advice
at: 388-467
sym: /// What to write on the paper
kind: runtime invariant
concepts: furthest-ahead
hash: 0951f0935dc0
up: 8135f2a9

The hints are chosen by `ahead` of where you stand, meaning how far you *could* get, and not by where you are. So the hint for the first gap vanishes the moment a bridge holds, before you have taken a step.

**The numbers 14, 31, 42, 64, 89 and 114 are where stretches in [[src/world.rs#land]] begin or end, written out again** (89 is just short of 90). Move a gap and its hint is gone, without any error.

The number of birds still needed is here as well ([[rules/downstroke.grg#gather]]).

## missed
at: 469-479
sym: /// Whether a way further on
kind: runtime
hash: 200129ff79ab

Looks back over up to 14 places. If one of them could have led more than 1.5 further than where you are now, you've walked past the start of a bridge. Where several ways lead here, it looks back along all of them, one step at a time.

## set-seal
at: 483-508
sym: fn set_seal
kind: runtime
concepts: grown-of
hash: 3a3573482ccb

Counts what you painted and makes a sentence of it. Only things without a root count, so young bamboo and springs are left out. Birds are counted here and never again, so the sentence stays true to that moment.

## ending
at: 510-529
sym: /// Sets the view for the end
kind: runtime
hash: 317a7934ad21

The whole ending is a function of one number, the seconds since the seal. Nothing is stored and nothing can get out of step: at 2.6 it rolls shut, at 6.6 it opens again while the view follows, and from 27 to 33 the view draws back to show all of it. That's how pressing the button again can jump straight to 27 ([[#tick]]).

## describe
at: 531-543
sym: pub fn describe
kind: usage
hash: 2999a61a1bf2

One line about the state of things. `downstroke run` prints it, and the tests print it when they fail.

## set
at: 547-584
sym: fn set(&mut self, key
kind: runtime
hash: c102a5b5c31d

Puts a mesh under a name: into the same place if there's one already, into a spare one if there is, or else into a new one. Growing things change shape every frame, and this way the scene's list of meshes doesn't grow with them.

Text is made once for each sentence and kept.

## groups
at: 586-662
sym: /// Paints every group
kind: runtime subgoals
concepts: layers-of-ink grown-of
hash: 04c8ee4c3598
up: 0cb5aeac

One mesh for each layer of each stroke, painted again only if it has to be:
1. sort things into groups by root and layer ([[src/draw.rs#layers]]);
2. free the meshes of strokes that are gone;
3. order them from back to front, and older ones first within a layer. **That order is the picture**, as washes are laid in the order of the list;
4. skip what is out of sight;
5. make a `stamp` of all positions. If it differs from last time, the group counts as changing for another 4.5 seconds, enough for the slowest thing to come out on the paper (4 seconds, for mist);
6. paint it again if it's changing or belongs to a layer that never rests.

The `Farthest` layer rests, except where it has the moon's clouds in it, which drift ([[src/draw.rs#group]]). The far echoes of a mountain are in the same layer.

## tied-groups
at: 616
sym: order.sort_by
kind: rationale
concepts: layers-of-ink
hash: 76834d511de9

**Three things to sort by: the layer, the age, and then the node's id.** The last decides between groups of the same layer and age. `order` comes out of a `HashMap`, which Rust shuffles anew each time, and a sort leaves ties as it finds them.

The ten lotus leaves are such a tie: each is a root of its own, as it is `Of` nothing, and all open in the same tick. Without the id, overlapping leaves would change places from one picture to the next. See [[demo:moonlit-lake]].

## land
at: 667-677
sym: fn land(&mut self
kind: runtime
hash: 32d20ad4d32f

The ground, and the lake if it's in sight. It's put in the middle of the list, between mountains and rivers. It paints the lake anew each frame, since its ripples move.

## scroll
at: 679-760
sym: /// The table, the scroll
kind: runtime invariant
hash: 8df57acafc70
up: 44bfc7d7

Everything solid: table, paper, silk, gold trim and rollers, as flat sheets a few thousandths apart in depth. The last argument of `put` is the `surface` number that [[src/finish.wgsl#kinds]] looks at, so the two must agree.

The scroll is never really rolled up. A piece of table is laid over the part that isn't to be seen yet, and a roller drawn at its edge. Ink there would be hidden too, as washes behind something solid aren't drawn.

## placed
at: 763-782
sym: /// Something painted on the scroll
kind: runtime
concepts: mirrored wash
hash: 1e53b8d59273
up: d9210446

`world_wash` is the mirror: x is multiplied by -1, so what lies ahead is on the left. Writing and the seal are the only things on the paper that go through `placed` without it, or they'd be in mirror writing.

`number` gives numbers as words, up to twelve, because the alphabet has almost no digits ([[src/letters.rs#letter]]).

## tick
at: 789-855
sym: fn tick(&mut self
kind: runtime subgoals
concepts: fixed-step ink-economy
hash: c232d7e3fbc2
up: 8cc0e6fa

120 times a second:
1. `again` held for 0.7 seconds: a new game with the next seed.
2. Every tenth of a second, the world's own tick ([[src/world.rs#tick]]).
3. After the seal, only the ending's clock runs.
4. Walk. **If you are past `HOME`, "paint" sets the seal**, so nothing can be painted there any more.
5. Paint, and foresee.
6. Drink dew that's near. `Sip` deletes the node, and the next read may be up to 0.1 seconds away, so it's taken out of `now` by hand. Otherwise the same drop would be asked for again, with a node that is gone.
7. Move the view, and fade advice out before the next fades in.

## view
at: 857-923
sym: fn view(&mut self
kind: runtime subgoals
concepts: blend layers-of-ink
hash: 3ea2a4eaaa2e
up: 11991be0

`blend` from the engine says how far it is from one *game* tick to the next. The world ticks twelve times more slowly, so the first line works out how far it is between two of *its* ticks. `now` is the time to draw at.

Then the list, from back to front: scroll, groups, traveller, seal, hand, writing.

- The first 2.4 seconds are the scroll being unrolled. **A script that takes a picture before about tick 300 gets a picture of the table.**
- The camera stands straight before the paper, just so far away that `half` fits its 50 degrees.
- `tune[0]` tells the finish where it is and how high the view is ([[src/finish.wgsl#where]]).

`self.world.now` is taken out and put back only to please the borrow checker: `groups` changes `self` while it reads the picture.

## draw-hand
at: 925-1003
sym: /// The brush, what it paints
kind: runtime
concepts: foresight layers-of-ink
hash: 50cec6ee6693
up: cf3a0ac1

Four things: what would grow, at a strength of 0.30; the line itself, and older lines that soak in for 1.6 seconds; the pool of ink; and the brush.

The forecast is drawn by the same code as the real thing, `draw::group`, from a `Picture` like any other ([[src/world.rs#look-ahead]]). That is what the copy in plain Rust makes possible.

The pool shows what you have in grey and, over it in black, what would be left. Its *area* goes with the ink, hence the square root.

## write
at: 1005-1063
sym: fn write(&mut self
kind: runtime
hash: 019cd7bb10f3
up: 6eae3a5d

The title, the advice, the news, and the name of what you're painting beside the brush. Later, the closing lines on the paper and again, large, on the table.

`0.066` is the size that [[#set]]'s text was written with, used here to find how wide a line is ([[src/letters.rs#write]]).

## bindings
at: 1066-1105
sym: pub fn bindings
kind: usage
hash: 875d1a059a6c
up: 107f9b00

`walk` is an axis, and `brush` is a *motion*: how far it moved since the last tick, for a mouse or a stick alike ([[winter:crates/winter-app/src/input.rs#bindings]]). In a script, `motion brush 0 0.5` moves the brush half a unit up in one tick.

The screen's left is onward, so [[#tick]] turns the walking axis round.

## tests
at: 1107-1184
sym: #[cfg(test)]
kind: usage
concepts: scripted-play
hash: a30ee408f4a0

Whole games without a window, `cargo test -p downstroke`. `play` leaves out the `shot` lines, since pictures need a graphics card.

The most telling pair is `dry_bamboo_crosses_the_first_gap_but_not_the_wide_one` and `nobody_crosses_the_gulf_alone`: they check that the obstacles *are* obstacles. A change that makes the game too easy fails here, and [[play.script]] fails if it gets too hard.

Eight more are about one law each: what was foreseen comes true, bamboo grows from drinking only once, it doesn't rest on what leads nowhere, nobody walks on bamboo that hangs in the air, bamboo goes with the mountain it grew on, reeds keep their distance, a way passed by is found on any way back, and leaves lie in the same order in every picture. They plant shapes directly and count ticks, which is shorter than a script.

`bamboo(ground)` writes a script that paints the longest bamboo at the edge. Use it as a pattern for tests of your own.

Notes on draw.rs: how each kind of thing is painted.

## file
at: file
kind: overview
concepts: layers-of-ink picture-copy
hash: 0b5414e14f05
up: 34ff24ec

One function for each thing on the scroll, all built from the few strokes in [[src/brush.rs]]. They get a `Thing` and a time and add ink. They change nothing and remember nothing, so the same code draws the real world and the faint one ([[src/game.rs#draw-hand]]).

Read these first; the rest are painting recipes you can look up when you need them:
- [[#layers]]: what lies behind what;
- [[#shown]]: how things come out on the paper, and where the unevenness comes from;
- [[#group]]: which function draws what;
- [[#culm]] and [[#river]]: a simple and a more involved example.

Shapes are drawn along the journey, x growing onward. The mirroring happens later ([[concept:mirrored]]).

## layers
at: 13-44
sym: /// What lies behind what
kind: invariant
concepts: layers-of-ink grown-of
hash: fa6fccb98a81
up: a3490072

From back to front, **in the order of the enum**: `PartialOrd` is derived, and [[src/game.rs#groups]] sorts by it. Putting a new layer in the wrong line puts it in the wrong depth.

`layer` looks at the thing's class first and then at the *root's* class. So a pine on a mountain is painted with the mountain, behind the ground, and an old pine, a root itself, stands in front with the bamboo.

`Layer::Ground` isn't a group: ground and lake are painted elsewhere ([[src/game.rs#land]]).

## shown
at: 46-58
sym: /// How far a thing has come out
kind: usage invariant
hash: b1344b454ed0
up: 9ef1ff89

`shown` makes everything come out on the paper by itself: 0 at birth, 1 after so many seconds. It needs `born` and `time` to be on the same clock, which is why the world begins at 8.0 seconds ([[src/world.rs#new]]).

`seed` gives a thing its own unevenness from its place and birth. While something moves its seed changes too, so its bristles stir a little until it's at rest.

`wind` is two waves that travel along the scroll.

## group
at: 60-132
sym: /// Everything in one layer
kind: runtime
concepts: layers-of-ink
hash: c8234c938013
up: 2f30ae03

Paints all things in one layer of one stroke, class by class. The order of the calls is the order of the ink: in a mountain, mist comes last, over folds and trees.

A class that no arm mentions isn't drawn, with no warning. If you add one, it goes here, in [[#layers]] and in [[src/world.rs#laws]].

`river` is called in two arms. A spring is part of its mountain and so is in the mountain's layer.

## chains
at: 134-153
sym: /// The lines that things
kind: runtime
hash: d04bd82e1882
up: b98a6b1f

Turns "each knows what comes before it" (`after`, see [[src/world.rs#thing]]) back into lines: ridges, ranges, rivers. Things whose `after` is of another class, or absent, begin a line.

## range
at: 155-191
sym: fn range(ink
kind: runtime
hash: 533d41694479
up: efd14747

A range in the distance: a paper mask to hide the ranges behind it, then thin ink that fades downwards. Tone goes by `n`, the `k` of the rules ([[rules/downstroke.gm#mountain]]).

`roughen` puts three more points between every two, finer than the graph needs to know about.

## mountain
at: 193-237
sym: fn mountain(ink
kind: runtime
hash: ca61d904c54d

Mask, wash, outline, moss. The outline's pressure comes from noise along the line, so it swells and thins like a brush. The moss is dots where another noise is high.

## fold
at: 239-260
sym: fn fold(ink
kind: runtime
hash: 51891187a373
up: c3c8c2e1

A dry stroke down the face and a shadow beside it. `fold.n` is how deep in the chain it is: each next one is paler ([[rules/downstroke.grg#folds]]).

## bough
at: 262-288
sym: fn bough(ink
kind: invariant
hash: 4669001d93bd
up: e0a2a224

`root_size` goes back to the first bough and divides its length by 0.75 to learn how big the tree is. That undoes `b.long = 0.75 * p.size` in [[rules/downstroke.grg#pines]]. Nothing ties the two numbers together but this note.

## needles
at: 290-316
sym: fn needles(ink
kind: runtime
hash: 575877d1155e
up: 38ff6893

A soft cloud with five fans of eight needles over it. They sway, so pines are painted anew each frame ([[src/game.rs#groups]]).

## culm
at: 318-350
sym: fn culm(ink
kind: runtime invariant
hash: d628f51567f8
up: 0dd6af57

Drawn from the joint below to its own place. The first culm has none below and draws nothing; it's only the foot.

- The sway grows with the square of the number, so the top moves most. It's only for show. The graph's places stay still.
- **Young bamboo is told by its length: under 0.75.** The rules give young culms at most 0.72 and others at least 1.02 less 0.012 for each number ([[rules/downstroke.grg#lengthen]]). From about the 23rd culm on, an old one can be shorter than 0.75 and is painted thin.

## spray
at: 352-375
sym: fn spray(ink
kind: runtime
hash: e7c8e01982c9
up: f157eef0

One random number `a` from the rules ([[rules/downstroke.grg#leaf-sucker]]) decides all: the side, the angle, 3 to 5 leaves, dark or pale. `(a * 97.0) as usize % 3` takes digits further back in the same number, so they seem independent.

## moon
at: 377-412
sym: fn moon(ink
kind: rationale
concepts: layers-of-ink
hash: d037e05eb13e

The moon isn't painted. The sky round it is shaded and it is left bare, as painters in ink do, since nothing can be lighter than the paper.

## stone
at: 414-480
sym: fn stone(ink
kind: runtime
hash: 681bac1c10ab
up: 3229c7cc

A fixed shape, scaled, with a flat top to stand on. The top is at `size * 0.55` in the rules ([[rules/downstroke.grg#plant]]), and here at about 0.12 + 1.06 × 0.52 = 0.67 of the size, so feet stand slightly within it.

## river
at: 482-551
sym: /// Water: two banks
kind: runtime subgoals
concepts: picture-copy
hash: 410432891daa
up: a06f91b4

1. Make a middle line and widths from the pieces of water. On ground it's put 0.44 to 1.16 lower and winds, so the water runs in front of the way and not under the feet. `more[0]` says whether it's on ground ([[src/world.rs#read]]).
2. The newest piece comes out of the last one, by `shown`, so the river's head creeps forward and doesn't jump.
3. If the end stands still on ground, a pool.
4. Paper, a thin wash, two banks, and two broken lines that change their seed every 1.7 seconds: that's the glitter of running water.

## lotus
at: 553-604
sym: fn lotus(ink
kind: runtime
hash: 242ad11bacb3
up: 85e8128b

Three smaller leaves round one that can be stood on, and a flower if `flag` is set ([[rules/downstroke.grg#open]]). The petals are ink with a paper spot in each, so that they look white.

## dew-grass
at: 606-639
sym: /// Ink the world gives back
kind: runtime
hash: 9e20872f7d79
up: 91b4f717

`dew` hovers, so that it's seen as something to take ([[rules/downstroke.grg#drip]]). `grass` serves for both tufts (still, painted once) and reeds (in the wind).

## ground
at: 641-744
sym: // ---- What was on the scroll before
kind: runtime
hash: 1c51d19fc7bc
up: de4945b2

Finds each stretch by following ways from places with no ground before them, then paints it: mask, wash, overlapping strokes, small marks below, a cliff at each drop, grass.

**Called once**, before anything is planted ([[src/game.rs#new]]). It follows only ways from ground to ground, so a stretch ends where a bridge would begin.

## cliff
at: 746-785
sym: /// The face of a ledge
kind: runtime
hash: 2e1a4abfe2fb
up: 2d41697d

`side` is that of the `Brink` ([[rules/downstroke.gm#ground]]): 1 if the drop is ahead. The face leans back under the edge.

## lake
at: 787-830
sym: /// The lake, which carries
kind: runtime
hash: dd0a464ac90a
up: 670925ac

34 short waves at places given by noise, and the moon's reflection as seven bars, wide in the middle. The lake is a constant of the world ([[src/world.rs#constants]]), so it needs no node to be drawn.

## pavilion
at: 832-878
sym: /// An open pavilion
kind: purpose
hash: 159540f64a10
up: de4945b2

Where the journey ends. It is drawn into the ground's mesh once ([[src/game.rs#new]]), and has no node: the rules don't know of it.

## flight
at: 880-889
sym: // ---- Those who move
kind: runtime invariant
hash: 3d73f56a2f67
up: 462e6943

Where a flying bird is: quick at first, slowing as it comes near, on an arc 1.2 high. The rules only write down where from, where to, when and how long ([[rules/downstroke.gm#visitors]]). The flight in between exists only here.

It lands at 97%, a tenth of a second before the rules think so ([[rules/downstroke.grg#link-spans]]).

## birds
at: 891-928
sym: fn bird(ink: &mut Ink
kind: runtime invariant
concepts: seven-birds
ask: activity:make-heron
hash: 87b916383c31

Picks a shape by the numbers the rules use: 1 crane, 2 magpie, 3 swallow, and **anything else is a goose**. Holding up the bridge they're all drawn as flying cranes of one size, only the real cranes paler, so there's room for feet.

If you add a kind, its arm has to come before `_` ([[activity:make-heron]]).

## bird-shapes
at: 930-1121
sym: fn dabs<const N
kind: runtime
hash: 7b1777cbb674

For [[#birds]]. `dabs` mirrors a list of points by `facing`. The cranes are painted in paper first and then in ink, so a mountain doesn't show through. `beat` is where the wings are, from -1 to 1.

## traveller
at: 1123-1212
sym: pub struct Pose
kind: runtime
hash: 186829dfaa69
up: 732f5432

All of the walking comes from two numbers: `stride` (how far through a step) and `pace` (how much of one, 0 when standing), both from [[src/game.rs#walk]]. With `pace` at 0 every swing is 0, so there's no standing pose to blend with. `sits` takes the legs away and lowers the rest.

## brush
at: 1214-1273
sym: /// The brush in the player's hand
kind: purpose
concepts: ink-economy
hash: c88ac696b030

How far up the hairs are black shows how much ink is left after this stroke. It's a second gauge, where you're looking anyway.

## seal
at: 1275-1315
sym: /// The one thing in red
kind: runtime
concepts: layers-of-ink
hash: 1beb34980775

A red block, with 山 (mountain) and 水 (water) cut out of it by painting strokes in paper. It is a stroke like any other, so its edges get the same grain.

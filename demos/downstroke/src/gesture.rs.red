Notes on gesture.rs: from a line on the paper to something that can grow.

## file
at: file
kind: overview subgoals
concepts: stroke-as-seed
hash: b86f56a6097b
up: b643ce00

A stroke is read in two steps:
1. **What gesture is it?** Up, jagged, wave or round, from its shape alone, wherever it was drawn: [[#kind]].
2. **What does that mean here?** A round stroke is a moon in the sky and a stone on the ground. This step asks the world where the ground is, and may answer with a reason why not: [[#read]].

The answer is a `Shape`, which [[src/world.rs#plant]] turns into nodes. Nothing is planted in this file.

[[src/game.rs#paint]] calls `read` for each new point while you paint, so the name beside the brush and the faint picture are what you'd get if you let go now.

## shape
at: 8-52
sym: /// What a stroke is planted as
kind: purpose
hash: b23daac19fb2
up: e83b41b6

`Kind` is the gesture and `Shape` the thing with its place. There are four kinds and five shapes, since `Round` gives a moon or a stone.

`PartialEq` on `Shape` matters: the game compares the newest shape with the last one it looked ahead for, and does no work if they're equal ([[src/game.rs#foresee]]).

## kind
at: 59-100
sym: /// The four gestures
kind: runtime rationale
hash: efd21d480a6d

Tested in this order, and the first that fits is taken:

| Kind | Test |
|---|---|
| none | shorter than 1.2 |
| round | its ends are near each other, it isn't a thin sliver, and it covers at least 45% of its box |
| up | it rises by more than 62% of its own length |
| wave | it falls by as much (a waterfall) |
| jagged | it strays from the straight line between its ends by more than 1.5, and more than 24% of its width |
| wave | anything else |

62% is a slope of about 38 degrees for a straight line. So a straight line that climbs 35 degrees is a *river*, and one at 45 is bamboo (run). A wobbly line has more length for the same rise, so it needs to be steeper.

Only ratios and two sizes are used, so untidy hands and either direction work. `gestures_are_told_apart_however_untidy` tries each gesture at three sizes, two directions, with and without a shake ([[#tests]]).

`area` is the shoelace formula: it sums cross products round the line, as if the last point were joined to the first.

## read
at: 109-114
sym: /// What a stroke would become
kind: usage runtime
concepts: ink-economy
hash: 1c276dcefd51
up: 0c6a09ee

Gives the shape and its price in ink, or a sentence to show. An empty sentence means "say nothing", for a mere dot.

| Shape | Ink, for a line of length L |
|---|---|
| bamboo | 14 + 1.2 L |
| mountain | 10 + 2 L, at most 62 |
| river | 8 + 1.3 L, at most 34 |
| moon | 22 |
| stone | 9 |

The pool holds 100, and only 45 of it comes back by itself ([[rules/downstroke.grg#refill]]).

Rivers and mountains are never refused. A mountain may hang in the air over a gap, and bamboo can rest on it.

## read-up
at: 115-137
sym: Kind::Up
kind: runtime
hash: 7fbcd9db9a77
up: 94e9a585

Bamboo grows from the ground under the *first* point if that is within 2.8 in height, or else from a brink within 2.2. So a stroke begun a little way out over a gap still counts.

- `toward`: a stroke that slants by more than 0.35 to 1 bows that way. An upright one gives 0 and the rules decide ([[rules/downstroke.grg#lean]]).
- `want`: a line under 3.75 gives 8 culms, one of 5 or more gives 10. **Longer than 5 only costs more.** The advice "longer strokes grow longer" ([[src/game.rs#advice]]) is true only up to there.

No dry bamboo gets over the second gap, however it's painted. In 40 seeds each, stands of 8, 9 and 10 crossed the first gap every time and the second never ([[activity:predict-gap]]).

## read-jagged
at: 138-156
sym: Kind::Jagged
kind: runtime
concepts: ways
hash: 2391d5431408
up: 65e621cc

The painted line is thinned to its corners ([[#skyline]]) and fitted to the land. An end near ground (within 3.8 in height) is set on it, or else on a brink within 2.6. Points in between are lifted so they stay 0.3 above the ground.

This is generous on purpose (inferred): the mountain can only be walked on if its ends meet something, and the rule that joins them allows only 0.9 ([[rules/downstroke.grg#foot]]).

It's sorted by x at the end, because snapping an end to a brink can move it past its neighbour, and the rules need the first point to be the hindmost.

## read-wave
at: 157-172
sym: Kind::Wave
kind: runtime rationale
concepts: stroke-as-seed
hash: b5ad24171dd5
up: 1e03cc90

The line, as a few even points ([[#spread]]), is followed only until it comes within 2 of the ground. That point is set *on* the ground and the rest is thrown away. From there the rules find the way ([[rules/downstroke.grg#run]]).

So a river painted along the ground is one point and a direction, and the length you paint only makes it dearer. `way` is that direction, the sign of last x minus first x.

## read-round
at: 173-194
sym: Kind::Round
kind: runtime
hash: 4e2ee1593359
up: 698197a5

The sky begins 2.2 above the ground and at least at 2.5. Lower down it's a stone.

- Over the lake, a stone goes to the water's height, wherever you drew it, and is `on: None`. That's what makes it a stepping stone: [[rules/downstroke.grg#hop]] leaves out stones that lie on ground.
- Over a gap, or far below the ground, there's nothing for it to rest on, and that's the one case that is refused.
- `size` is about the radius. Moons are kept between 0.8 and 1.7 and stones between 0.5 and 1.1.

## spread
at: 198-213
sym: /// Points at even distances
kind: usage pitfall
hash: 797a295438f2

Walks along the line and puts down `count` points at even distances. A mouse gives many points where it moved slowly and few where it was quick, and this evens that out.

**Pitfall:** it needs at least two points and a `count` of at least 2, or it divides by 0 or reads past the end. Its callers see to that: [[#kind]] has already refused anything shorter than 1.2.

## skyline
at: 215-245
sym: /// The line as seen from the side
kind: subgoals
hash: 8cbb5d59772e
up: 7134df4c

Makes any scribble into a mountain's outline:
1. cut the width into strips of about 0.3 and keep the highest point in each, so loops and overhangs vanish;
2. keep only the corners.

`corners` is the Ramer-Douglas-Peucker method: draw a straight line from end to end, find the point furthest from it, and if that is more than 0.4 away keep it and do the same for both halves. A single peak comes out as three points, and the rules make it rough again ([[rules/downstroke.grg#ridge-line]]).

## tests
at: 247-280
sym: #[cfg(test)]
kind: usage
hash: 68f640f82b1d

Run with `cargo test -p downstroke gestures`. If you change a number in [[#kind]], this is the test that tells you which gesture no longer works. It has no case for a slanted line near the limit, so that one can move without a test noticing.

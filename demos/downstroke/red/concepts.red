Ideas particular to Downstroke. General ideas about Winter and its rule language are in the engine's concepts: [[winter:red/concepts.red#host-graph]].

## stroke-as-seed
kind: concept rationale
needs: concept:rule concept:exec
up: 5fef3965

**What you paint is only the start symbol of a grammar. The rest is grown by rules.** A grammar for sentences begins with one symbol and replaces it, step by step, until a sentence stands there. A *graph* grammar does so with nodes and edges. Here the start symbol is a stroke:

| Stroke | Start | A few of the rules that go on from it |
|---|---|---|
| bamboo | one culm | [[rules/downstroke.grg#lengthen]], [[rules/downstroke.grg#leaf-sucker]] |
| mountain | a few points | [[rules/downstroke.grg#ridge-line]], [[rules/downstroke.grg#folds]] |
| river | one point | [[rules/downstroke.grg#run]] |

Unlike a sentence, the plants never stop being open to more. Rules keep looking at the *whole* graph, so bamboo from two minutes ago notices the river you paint now. No code says "a river helps a bridge". It follows from three rules: roots near water drink, bamboo that drank grows on, and a tip that touches ground is held.

If you want something new to happen, look first for the rule that would make it follow by itself.

## ways
kind: concept
needs: concept:edge-class
up: 71f695ce

**What can be walked on is decided by `Way` edges, and never by shape.** A `Way` from a to b means that one can go on from a to b, and back again. It always points onward, towards greater x.

Ground has ways from the start. All else gets them from a rule, at the moment it makes sense: bamboo when its tip is held ([[rules/downstroke.grg#onward]]), a mountain after 1.5 seconds ([[rules/downstroke.grg#foot]]), leaves on a lake as they open ([[rules/downstroke.grg#open]]), birds as they arrive ([[rules/downstroke.grg#link-spans]]).

So the traveller needs no collision and can't fall ([[src/game.rs#walk]]), and a new kind of bridge needs no Rust. The price is that ways and picture can disagree: forget to take a way off, and someone walks on air ([[rules/downstroke.grg#slip]]). Compare a navigation mesh in other engines, which is worked out from shapes afterwards. Here the ways come first.

## furthest-ahead
kind: concept
needs: concept:ways concept:sequence
up: bcb6a516

**Each place knows how far the journey can go from there.** That's `ahead`, the greatest x that can be reached along ways. Say place 13 leads to 14, a brink, and to bamboo that ends at 21. Then 14 has ahead = 14, and 13 has whatever the far bank has, 31.

It's worked out by handing numbers backwards along the ways until nothing changes ([[rules/downstroke.grg#look]]). It is used twice: to choose at a fork without being asked ([[src/game.rs#walk]]), and to know where you're stuck and which hint to write ([[src/game.rs#advice]]).

Numbers handed on like this can only grow. When a way disappears they must all be set back first ([[activity:explain-forget]]).

## grown-of
kind: concept
needs: concept:edge-class
up: 230a2dd1

**`Of` edges say which stroke a thing grew from.** A leaf is `Of` its bamboo, a needle `Of` its pine, that pine `Of` its mountain. Follow them to the end and you're at the stroke that was painted, the *root*.

Much hangs on it:
- washing away a stroke takes all that's `Of` it, level by level ([[rules/downstroke.grg#wash]]);
- the graph is read and drawn in groups by root ([[src/world.rs#read]], [[src/game.rs#groups]]);
- the brush washes the whole plant though you point at one leaf ([[src/world.rs#stroke-near]]).

`On`, `Likes` and `Bears` say other things: what it sits on, what it came for, what it comes after. A bird only *likes* its bamboo, and lotus on the lake is only *on* it. Neither belongs to a stroke, and so neither is washed away by the general rule.

## check-again
kind: concept rationale
needs: concept:all-bracket concept:exec
up: ff068fd2

**Find candidates with one rule, then let each call a second rule that asks once more whether it still holds.** Here is why. `[R]` finds all matches first and only then rewrites them ([[winter:concept:all-bracket]]). If five pieces of water lie near one bamboo, "it hasn't drunk yet" is true for all five, and it would drink five times.

So the first rule only does `exec(Feed(b, w))`. Those calls run one after the other, and `Feed` looks for the `Drinks` edge itself. The second call finds the one that the first made and does nothing.

You'll see the pair in [[rules/downstroke.grg#drink]], [[rules/downstroke.grg#land]], [[rules/downstroke.grg#mount]], [[rules/downstroke.grg#seedling]], [[rules/downstroke.grg#spring]], [[rules/downstroke.grg#sedge]] and [[rules/downstroke.grg#other-birds]]. The condition is written twice on purpose. Taking away the second one is a mistake that looks like tidying up.

Applying the rule once, without brackets, would do for a single bamboo, but then two stands couldn't drink in the same tick.

## one-coin
kind: concept
needs: concept:random concept:all-bracket
up: 210d5f09

**`random() < 0.05` in a condition is one toss for the whole rule, not one for each match.** It mentions nothing that has to be found first, so the engine asks it before the search ([[winter:crates/winter-graph/src/plan.rs#random-once]]).

What that means here:
- rules for a *single* thing, such as a crane for one bamboo, work as expected: "about 5% each tick";
- rules for *many* act in bursts. All ten lotus leaves open in the same tick, and all culms that may put out leaves do so together;
- [[rules/downstroke.grg#dress]] runs only once, so it gives grass to all ground or to none.

`random()` inside `eval` is different: that runs for each match, so sizes and angles do vary. For a chance each in a condition, let the number depend on what is matched: `random() < 0.05 + 0.0 * c.x` ([[activity:modify-tufts]]).

## ink-economy
kind: concept
needs: concept:stroke-as-seed
up: 1ecc6c0a

Ink is the one thing that limits you. The pool holds 100, and all of these change it:

| | Ink | Where |
|---|---|---|
| Painting | -9 to -62 | [[src/gesture.rs#read]] |
| By itself, only while below 45 | +3.5 a second | [[rules/downstroke.grg#refill]] |
| Washing a stroke away | +80% of its price | [[rules/downstroke.grg#wash]] |
| A drop of dew | +14 | [[rules/downstroke.grg#drip]], [[rules/downstroke.grg#spring]] |

It is balanced so that you can never be stuck but may have to wait, and so that a scroll with water in it is richer than one without. Prices are worked out in Rust, and the graph only subtracts them.

## seven-birds
kind: concept
needs: concept:ways concept:negative
up: 3f5f2928

**The gulf at the end can only be crossed on seven birds, and each kind comes to something you painted.** How many come at most is set by `negative` patterns in [[rules/downstroke.grg#cranes]] and [[rules/downstroke.grg#other-birds]].

If you paint one of everything, a river with bamboo that becomes a bridge, a mountain with at least two pines and a moon, then exactly seven come ([[activity:count-birds]]). So the end asks whether you have used the whole of the game. A second bridge brings another swallow, and so makes up for something you left out.

What follows is in [[rules/downstroke.grg#gather]], [[rules/downstroke.grg#alight]] and [[rules/downstroke.grg#link-spans]].

## picture-copy
kind: concept rationale
needs: concept:host-graph
up: b6975780

**The game never draws from the graph. It draws from a copy in plain Rust, made anew after each world tick.** `Picture` has a list of things and a map of places ([[src/world.rs#thing]]).

- Drawing needs each place *twice*, now and a tick ago, to blend between them. The graph has only now.
- A forecast is a `Picture` too, so it is drawn by the same code ([[concept:foresight]]).
- Class and attribute names are looked up in one place ([[src/world.rs#laws]]).

The price: the copy is up to a tenth of a second old, and must be read again after any change that shows ([[src/world.rs#tick]]).

## foresight
kind: concept
needs: concept:snapshot concept:background-job
up: 7f46429a

**While you paint, a copy of the whole world has already grown your stroke for eight seconds.** What it became is drawn faintly under the brush.

There is no second set of rules for it. The copy is ticked by the same `Tick` as the world ([[src/world.rs#look-ahead]]), so everything is in it: whether the river is near enough, whether the tip lands. It is a forecast and not a promise. Chance goes on in the real world while you draw, so the plant may come out a little differently ([[src/world.rs#look-ahead]]).

One runs at a time, on another thread ([[src/game.rs#foresee]]). See it in the second picture of [[demo:drinking-bridge]].

## mirrored
kind: concept
up: 93e87958

**x grows to the left.** A handscroll is read from right to left, so the journey's onward is the screen's left. Rules, positions and drawing all work with x growing onward, as if it were an ordinary world. Three places turn it round:
- the picture, by a scale of -1 ([[src/game.rs#placed]]);
- the brush ([[src/game.rs#goal-tip]]);
- the walking stick ([[src/game.rs#tick]]).

So "right" in a rule, such as `e.side > 0`, is onward and thus left on the screen. Scripts use the screen's directions: `axis walk -1 0` walks on.

## layers-of-ink
kind: concept
needs: concept:wash
up: be955cff

**The picture is made as a painter would make it: one layer over another, from back to front.** All ink is washes, which lie in the order in which they're listed, and nothing hides what's behind it. Two habits follow:
- **The order of the list is the depth.** Things are sorted by layer before they're drawn ([[src/draw.rs#layers]], [[src/game.rs#groups]]).
- **To hide something, paint paper over it.** A mountain is first a patch in the colour of paper, then ink ([[src/draw.rs#mountain]]). The moon is only that: bare paper with a shaded sky round it ([[src/draw.rs#moon]]).

Edges, grain and bleeding come later, over the finished picture ([[src/finish.wgsl#file]]).

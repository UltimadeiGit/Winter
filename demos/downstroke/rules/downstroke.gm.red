Notes on the model: everything that can be on the scroll.

## file
at: file
kind: overview
concepts: graph-model inheritance ways grown-of
hash: 005edc2166f8
up: 2f30ae03

The words the rules are written in ([[winter:concept:graph-model]]). There are 34 node classes, and the way to keep them apart is to ask three questions of each:
1. **Can it be stood on?** Then it extends `Place` ([[#place]]): ground, culms, ridges, lotus leaves, stone tops, birds in the bridge.
2. **Was it painted, or is it a plant of its own?** Then it extends `Stroke` ([[#stroke]]) and other things are `Of` it.
3. **Is it only there to be seen?** Then it is a plain `Thing`: leaves, folds, mist, clouds, needles.

Both kinds of edge that matter most have no attributes: `Way` is where one can walk ([[concept:ways]]) and `Of` is what something grew from ([[concept:grown-of]]).

**Every class that is to be seen must also be listed in Rust**, by name, in [[src/world.rs#laws]]. A class only added here grows and works, but nothing of it is drawn and nobody can stand on it.

The linter reports the attribute name `long` three times: GrGen has a type of that name and refuses it as a name used more than once. Winter allows it.

## place
at: 3-9
sym: // Somewhere to stand
kind: purpose invariant
concepts: ways furthest-ahead inheritance
hash: dc39c7397a4d
up: 859a1f6c

`Thing` gives everything a place on the paper and a birthday. `born` is counted in ticks, ten a second, and drawing uses it to let things come out slowly ([[src/draw.rs#shown]]).

`x` is how far along the journey, and grows to the **left** of the screen ([[concept:mirrored]]). `y` is height. The paper is from -4 to 134 and from -7 to 8 ([[src/world.rs#constants]]).

`Place` adds one number, `ahead`: the greatest x that can be reached from here along `Way` edges. It is worked out by [[rules/downstroke.grg#look]], and a new place has to start with its own x.

## ground
at: 11-14
sym: node class Ground
kind: purpose invariant
concepts: inheritance
hash: 9e07c86f8631
up: 0193485a

`Brink` is a piece of ground at a drop, and `side` says on which side the drop is: 1 ahead, -1 behind. Bamboo leans that way ([[rules/downstroke.grg#lean]]) and rivers fall that way ([[rules/downstroke.grg#run]]).

`Last` and `Far` are the two edges of the gulf, one of each. They are classes of their own so that a rule can name them without comparing places ([[rules/downstroke.grg#gather]]).

Because of inheritance, `p:Ground` also finds brinks. Where plain ground alone is meant, a rule has to say so: `typeof(p) != Ground` in [[rules/downstroke.grg#hop]].

Ground is made in Rust ([[src/world.rs#new]]), and no rule makes, moves or deletes any. [[src/game.rs#new]] relies on it: it paints the ground once and never again.

## you
at: 16-17
sym: node class You
kind: purpose
concepts: ink-economy
hash: 8112dfeb00f3
up: fa8d14a5

You are one node with a number for your ink. Your exact place is in Rust ([[src/game.rs#walker]]); the graph knows only the last `Place` you came to, by a `Stands` edge. Two rules need that: `Wash` refuses to take away what you stand on ([[rules/downstroke.grg#wash]]), and `Gather` waits until you are at the gulf ([[rules/downstroke.grg#gather]]).

## stroke
at: 19-25
sym: // A stroke of the brush
kind: purpose
concepts: grown-of stroke-as-seed retype
hash: 68cdb1b80582
up: 85d6709c

`cost` is remembered so that washing can give part of it back.

"Stroke" is wider than what you paint. The old pines, a spring on a mountain and young bamboo are strokes too, made by rules at no cost. What you painted is a stroke that isn't `Of` another. [[src/world.rs#stroke-near]] and the count at the end ([[src/game.rs#set-seal]]) both use that test.

A `Mark` is a point of a line that hasn't been told yet what it is. In the first tick after planting it becomes a `Ridge`, a `Water` or a `Peak` and keeps its edges ([[winter:concept:retype]], [[rules/downstroke.grg#ridge-line]]).

## bamboo
at: 27-41
sym: // ---- Bamboo
kind: purpose invariant
concepts: attribute edge-class
hash: 7d56a151b3a8
up: b47dfb7d

The state of a stand of bamboo is on the `Bamboo` node, and the shape is a chain of `Culm` nodes (the pieces between two joints) joined by `Bears`.
- `has` counts the culms and `want` is how many it will have. **Culm numbers `n` must run from 0 to `has` - 1**, as several rules find the tip by `c.n == b.has - 1`.
- `has` starts at 1, since [[rules/downstroke.grg#plant]] makes the first culm.
- `toward`, `bow` and `held` are its life in order: which way it leans, how far, and whether it has come to rest.
- `young` bamboo came from other bamboo. It is short, never leans and never drinks.

Three edges say what it has found: `Roots` (where it grows), `Drinks` (its water) and `Reaches` (what its tip rests on). A rule can ask "does it drink yet?" by looking for the edge, so no flag can disagree with it. `drunk` says something else: that it has had the seven culms that water gives, which stays true when the water is gone ([[rules/downstroke.grg#drink]]).

A `Culm` is a `Place` from the start, but nothing leads to it until the bamboo is held ([[rules/downstroke.grg#land]]).

## mountain
at: 44-57
sym: // ---- Mountains
kind: purpose
concepts: attribute
hash: 82e464ddea7f
up: df86bead

`Slope` joins the points of a ridge as they are drawn. `Way` joins them as they are walked, and is added later ([[rules/downstroke.grg#foot]]).

`Ridge` has two heights: `y` is where it is now and `ty` where it is going. Rules that place something on the finished mountain use `ty`, such as [[rules/downstroke.grg#folds]].

A `Peak` is a point of a range in the background. `k` says how far back: 1 and 2 are the echoes of your own mountain, and 3 the ranges that were always there. Drawing picks tone and layer by it ([[src/draw.rs#layers]], [[src/draw.rs#range]]).

## water
at: 59-66
sym: // ---- Water
kind: purpose
concepts: inheritance
hash: 98969fe24ffe
up: b9a25087

`left` is how many more steps a river may run, 16 for a painted one and 9 for a spring. It makes sure that running ends.

A `Lake` is `Water` too, so **bamboo beside the lake drinks from it**, with no river painted. That is easy to miss when reading [[rules/downstroke.grg#drink]]. Where only running water is meant the rules say `Water\Lake` ([[rules/downstroke.grg#bloom]]).

A `Lotus` is a `Place` even on a river, where nobody can get to it.

## visitors
at: 74-84
sym: // ---- What comes by itself
kind: purpose invariant
concepts: seven-birds
hash: 37d9fe5c89a8
up: 727da087

`kind` is a number and not four classes, so one rule can count all birds. The numbers are also in [[src/draw.rs#birds]], which picks the shape by them: 1 crane, 2 magpie, 3 swallow, 4 goose. Nothing checks that the two agree, and a number Rust doesn't know is drawn as a goose.

A bird's `x` and `y` are where it **will** sit. `fx`, `fy`, `since` and `lasts` describe the flight there, and only drawing works out where it is now. For the rules it has arrived when `since + lasts` has passed ([[rules/downstroke.grg#link-spans]]).

`Likes` is what drew it here. A bird isn't `Of` that thing, so washing needs a rule to send it away ([[rules/downstroke.grg#wash]]).

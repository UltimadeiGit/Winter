Notes on the model: what the island is made of.

## file
at: file
kind: overview
concepts: graph-model host-graph
hash: 013f5255b6f0
up: 5be17850

The vocabulary for [[rules/seasons.grg]]. It has no behaviour. In reading order:
1. [[#plot]]: ground, with its weather in it.
2. [[#seams]]: how pieces of ground touch. This is the part to understand first, because half the rules turn on which *class* of edge lies between two plots ([[concept:ways-between-plots]]).
3. [[#lamp-and-seed]]: things that lie on a plot and can be carried.
4. [[#plant]] and [[#parts]]: a plant is one node held by a plot, and its body is a tree of further nodes ([[concept:body-of-nodes]]).
5. [[#walker]]: you, as far as the world knows ([[concept:player-as-a-node]]).

Rust looks these names up as strings when the program starts ([[src/world.rs#names]]). Rename a class here and in the rules, and Rust still builds. The game then panics at its start with "the rules define it". (Rename it here only, and the rules don't load.)

## plot
at: 6-25
sym: // A piece of ground
kind: purpose invariant pitfall
concepts: node-class attribute season-by-place
hash: b87c159bfce3
up: e3fd60ea

There are 901 plots, one for each digit in [[island.txt]], and none is ever made or deleted while the game runs.

- **Set once** by [[src/world.rs#lay-out]]: `x`, `z`, `base`, `lag`. The first two are the only reason a rule can measure a distance, which just one does ([[rules/seasons.grg#gather]]).
- **Worked out afresh every tick**, so a value written there by anything else is lost: `spring` to `winter` and `light` ([[rules/seasons.grg#climate]]), and `rifts` ([[rules/seasons.grg#loosen]]).
- **Carried on from tick to tick**: `heat`, `water`, `sink`, `roots`.

**`roots` is a count kept by hand.** A rule that roots or uproots a plant must change it: Sprout and Land add 1, LiftOff and Wither take 1. `rifts` needs no such care, as Loosen counts the edges again each tick. If you add a way for a plant to come or go, `roots` is what you'll forget, and [[rules/seasons.grg#crack]] is where it shows.

`water = 0.6` is all the water there will ever be: 901 × 0.6 is about 541 ([[concept:closed-water]]).

## seams
at: 27-43
sym: // Ground that touches
kind: purpose rationale
concepts: edge-class inheritance ways-between-plots retype
hash: d44bb98a9356
up: ac36df72

Two abstract classes that cross:

| Class | Is a `Seam` (touches) | Is `Open` (lets heat, water and light through) |
|---|---|---|
| `Joined` | yes | yes |
| `Rift` | yes | no |
| `Fold` | no | yes |

A rule names the *property* it needs, not the kinds of edge that have it. [[rules/seasons.grg#spread]] says `Open`, so heat stops at a crack and passes through a fold, and Spread mentions neither.

A seam never goes away. When it breaks, the same edge changes class from `Joined` to `Rift`, and it changes back when it heals ([[rules/seasons.grg#crack]], [[rules/seasons.grg#widen]]). `grain` and `strain` are declared on `Seam`, so they survive the change, and the land heals with the same weak spots it had before.

`Seam` and `Open` can't be made themselves, only their subclasses. That's what `abstract` means here.

## lamp-and-seed
at: 45-53
sym: node class Lamp
kind: purpose pitfall
concepts: node-class player-as-a-node
hash: c409fbc1422d
up: c5521591

A lamp or seed is `On` a plot, or a `Walker` `Carries` it, and never both. Picking up swaps one edge for the other and leaves the node as it was ([[rules/seasons.grg#take-and-put]]).

So a lamp in your hand is on no plot. All the rules about lamps begin with `:Lamp -:On-> p:Plot`, and it does nothing for the ground while you hold it, though it still lights the picture ([[src/game.rs#furnish]]).

`wait` is how much longer a seed needs good conditions, in seconds. `age` is how long it has existed. `glow` is 1 for every lamp, and no rule changes it.

## plant
at: 55-66
sym: node class Plant
kind: purpose
concepts: node-class edge-class retype body-of-nodes
hash: f303591cb208
up: 4af196cb

One node for the whole plant. `sap` is what it lives on (at 0 it withers, and it can't pass 3), `parts` counts the nodes of its body, and `lift` is what its bulbs pull minus what it weighs.

The edge to its plot says what state it's in: `Rooted` on the ground, `Tether` in the air. A rule that doesn't mind says `Holds`. Changing state changes the class of that edge ([[rules/seasons.grg#lift-off]]).

`height` and `speed` matter only while it floats. `age` is counted by [[rules/seasons.grg#drink]] and read by nothing, in the rules or in Rust.

## parts
at: 68-83
sym: // A plant's body is a tree
kind: purpose runtime
concepts: inheritance retype body-of-nodes
hash: 496d842424ce
up: 6185c4fb

Each part has two edges for two different questions:
- `Bears`, from a part to the ones that grow out of it: *where is it?* Only drawing follows these ([[src/look.rs#plant]]).
- `Of`, from every part straight to its plant: *whose is it?* With it, a rule gets from a bulb to its plant in one step, instead of climbing down a stem of unknown length.

`lean` and `turn` are relative to the part below, so nothing here knows where a bulb is in the world.

Every part swells to full size, but only a `Tip` can put out new parts. It turns into a `Stem` with new tips on it, or into a `Bulb`, which is the end of that branch ([[rules/seasons.grg#grow]]).

## walker
at: 85-87
sym: node class Walker;
kind: purpose
concepts: player-as-a-node
hash: 320babd78f3b
up: 7d76914f

No attributes at all. The world knows which plot you stand on and what you carry, and nothing else: not your position, your speed or which way you look. Those are fields in Rust ([[src/game.rs#seasons-struct]]).

With no `Stands` edge, nobody is there. That isn't an error: it's how the forecast is run ([[src/world.rs#standing]]).

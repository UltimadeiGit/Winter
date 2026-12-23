Notes on the rules: how the island works.

## file
at: file
kind: overview subgoals
concepts: rule exec all-bracket
hash: d16f566e17de
up: d7c17a1a

Everything that happens on the island apart from your own body. Rust applies [[#begin]] once, then one rule, [[#tick]], ten times a second, and the player's rules when a button is pressed ([[src/world.rs#act]]).

The parts, in the order of the file:
1. **The year**: how much of each season every plot has ([[#season-fn]], [[#climate]]).
2. **Light and heat** ([[#shine]], [[#shade]], [[#warm]], [[#spread]]).
3. **Water**, which goes round and is never used up ([[#weather]], [[#condense]], [[#melt]], [[#level]]).
4. **Chasms**: seams strain, break and heal ([[#tire]] to [[#loosen]]).
5. **Folds**: two hot lamps join two places ([[#gather]]).
6. **Plants**: from seed to falling apart ([[#wake]] to [[#wither]]).
7. **The player** ([[#stand]], [[#take-and-put]], [[#plant-seed]], [[#pick]]).

No rule names a season as a state. There is no `if winter`. They multiply by how much winter there is ([[concept:season-by-place]]), so most things come and go gently. Two places do ask a yes-or-no question about an amount: Bloom wants `p.spring > 0.25` ([[#grow]]), and Condense looks whether the mean of winter is below 0.05 ([[#condense]]).

**Every rate is per tick**, not per second or per year ([[concept:rates-per-tick]]). `0.1` for the length of a tick is written four more times by hand: in Begin, Wait, Wake and Drink.

## globals
at: 5-19
sym: var ::dt:double;
kind: purpose invariant
concepts: computation closed-water
hash: 90944ec2caae
up: f3b4cc2e

Numbers that belong to the whole island. They are part of the graph's state, so a snapshot takes them along ([[winter:crates/winter-graph/src/graph.rs#snapshot]]) and the forecast has a sky and a mirror of its own.

- **State** that lasts: `year`, `seconds`, `sky`, `mirror`, `level`.
- **Sums**, good for one part of a tick only: `plots`, `cold`, `warm` are cleared and filled by [[#weather]]. `below` and `depth` are filled by Reckon and cleared by Settle ([[#level]]).

After Weather, `cold` and `warm` are means over the island, from 0 to 1, and `plots` is still the number of plots. Rain divides by it afterwards, so it can't run before Weather: in the very first tick `plots` would still be 0, and 0 / 0 would spread through all the water.

[[rules/check.grg]] borrows these sums for its own totals.

## begin
at: 21-36
sym: rule Begin(var long:double)
kind: runtime pitfall
concepts: exec rule-parameters season-by-place
hash: ae2d931cf704
up: 94477037

Applied once, by [[src/world.rs#new]], with the length of a year in seconds. `var` marks a parameter that is a value, not a node.

The year starts at 0.03, not 0. As most plots lag behind, it's still largely winter there. That's why up to 18 units of water gather in the mirror at the very start of a 240-second year, before spring.

**`::dt = 0.1` must agree with `TICK` in Rust** ([[src/world.rs#constants]]). Rust decides when to apply Tick and this decides how much time it stands for. Nothing compares the two.

## tick
at: 38-52
sym: rule Tick {
kind: purpose runtime invariant
concepts: exec sequence all-bracket repeatable-future
hash: 944e0ab832a9
up: da77cebf

The whole simulation is this list of about 40 rules. `[A] ;> [B]` means: find every match of A, change them all, then go on to B whether or not A matched ([[winter:concept:all-bracket]]). Weather and Settle have no brackets because they have no pattern: they happen once.

The order carries meaning. Some of what depends on it:
- **Climate, Shine, Shade, Warm.** Climate *sets* the light, lamps add to it, plants overhead then multiply what there is, and only then does it warm the ground.
- **Reckon, then Settle**: measure, then move the mirror.
- **Widen, then Heal.** In autumn a rift is widened before it's tested for being closed. [[activity:make-stitch]] runs into this.
- **Weigh, then Pull, then Rise.** Weigh *resets* the lift, and each bulb then adds its own.
- **Wither last**, so a plant whose sap ran out in Drink or in Fork dies in the same tick.

The order of *matches* within one `[A]` matters too, though less visibly: Gather's first pair of lamps wins, Wither takes the first neighbour it finds, and random numbers are handed out one by one. That order comes from lists in the graph, which a copy takes along, and from the search plan, which each engine makes for itself ([[winter:crates/winter-graph/src/engine.rs#planned]]). For the forecast to come true, both have to come out the same ([[concept:repeatable-future]]).

### deeper
How often each rule fired in three years with nobody there (7,128 ticks, counted with the engine's record): Spread 15.2 million, Climate 6.4 million, Crack 3,814, Heal 2,556, Sprout 538, Wither 535, LiftOff 229, Land 24, Mend 7, Gather 12. Most of the time goes on arithmetic for each plot and seam, not on changing the graph.

## season-fn
at: 54-60
sym: // How much of a season
kind: purpose runtime
concepts: computation season-by-place
ask: activity:trace-season
hash: 3544accb2d0c
up: bab3875e

One bump of a cosine: 1 at the season's height, 0 a quarter of a year before and after, and held at 0 for the rest. The heights are an eighth, three, five and seven eighths of the way through the year.

As the heights are a quarter apart, two seasons overlap at any time except exactly at a height. Halfway between two heights both are 0.71, so the four don't add up to 1. Anything that wants shares must divide by the total, as [[src/game.rs#walk]] does for gravity.

`phase` may be negative or beyond 1. The cosine repeats, so no rule ever needs to wrap the year.

## climate
at: 62-74
sym: // Also sets the light
kind: runtime invariant
concepts: eval season-by-place
hash: bac6289ad77b
up: 16aa701c

Each plot looks at the year from where it is: `::year - p.lag`. `lag` runs from about -0.01 in the south-west to 0.28 in the north-east ([[src/world.rs#lay-out]]), so the far corner is more than a season behind.

It writes `light` with `=`. This is what clears last tick's lamps and shadows. Winter adds nothing to the light, so it leaves only the 0.12 that is always there.

## shine
at: 78-85
sym: rule Shine {
kind: runtime pitfall
concepts: pattern either-direction negative ways-between-plots
ask: activity:trace-lamp-light
hash: 6159c601c887

A lamp adds 1.0 to its own plot, 0.6 to each plot next to it, and 0.15 *per way there* to those two steps off.

**Two steps off isn't one ring of equal light.** A match is a lamp and a *route* `p, q, r`. On a hex grid half of the outer plots have two routes and get 0.30. Measured on the island: six at 0.30 and six at 0.15.

The `negative` in ShineFar keeps out plots that are next to the lamp as well. Without it each of the six neighbours would be reached by way of the other neighbours too.

The edges are `Open`, so light stops at a rift and goes through a fold. A lamp lights the ground around the *other* end of its fold.

## shade
at: 87-96
sym: // Whatever floats
kind: runtime pitfall
concepts: condition all-bracket
hash: 6e925652c332

A floating plant leaves its own plot 35% of the light, lamplight included. A plant that lifts off from the very plot a lamp stands on can so cool it below what a fold needs ([[#gather]]).

ShadeNear is for plants of more than 12 parts, and multiplies once for each such plant around. **In three simulated years it never fired**: plants on the island as it is don't get beyond 8 parts, for the reason in [[#fork]].

## warm
at: 98-103
sym: rule Warm {
kind: runtime
concepts: eval
hash: 158f5ba5467d

Heat goes 6% of the way each tick to `light × 0.7 + summer × 0.6 - winter × 0.5`, which is most of the way in 3 seconds.

Worth working out once, for the height of summer:
- open ground: light 0.82, so heat heads for 1.17;
- under a lamp: light 1.82, so it heads for 1.87. The hottest lamp plot in a real run reached 1.85.

A fold needs 1.55 ([[#gather]]). So summer alone never opens one, and a lamp alone never does either (0.12 + 1.0 gives only 0.78). It takes both.

## spread
at: 105-116
sym: // Heat and water even out
kind: runtime invariant
concepts: pattern ways-between-plots closed-water
hash: 59726dca4f0b

Every open edge evens out 2% of the difference in heat and 1.2% of that in water. What one side loses the other gains, in the same rule, so nothing appears or vanishes.

`a -:Open-> b` has one direction. Each pair of plots has a single edge, whose direction means nothing, so this visits each once. With `<-:Open->` every pair would match twice.

A new fold conducts at full strength at once: `size` isn't looked at here.

## weather
at: 118-146
sym: rule Weather {
kind: purpose runtime
concepts: exec sequence computation closed-water
ask: activity:predict-water
hash: c04f179a99ef

Weather is a small program: clear the sums, run Dry on every plot, turn two sums into means, then let water fall and rise. The bits in `{ }` are assignments inside a sequence.

Dry does two jobs in one pass. It moves water from ground to sky, faster with heat, autumn and winter, and it counts plots, winter and spring for the means.

Dry's `eval` stands after `---` because it changes global variables. GrGen refuses that before the line. Winter would allow it, but the rules are checked against GrGen too ([[rules/check.grg]]).

## condense
at: 148-172
sym: // Winter brings the sky down
kind: runtime invariant pitfall
concepts: closed-water
hash: 197b4f853678
up: 6f660ac9

Water falls from the sky into the mirror as far as there is winter anywhere, and rises back with spring. The second part of `rises` empties what's left when hardly any winter remains (`::cold < 0.05`).

Rain is spring's way back to the ground: each plot takes a share of the sky unless it has 1.2 already.

**Keep both sides of every transfer.** `water_is_neither_made_nor_lost` in [[src/world.rs#tests]] adds up ground, sky and mirror for a year and allows a difference of one millionth. A new rule that gives or takes water fails there unless it says where the water went.

## melt
at: 174-190
sym: // A lamp melts a little
kind: purpose
concepts: closed-water
hash: abc00f22e219
up: 6f660ac9

This is what lets you save a plant. In winter the ground near a lamp gets water back from the mirror, 0.02 a tick at most, up to 0.7.

The test `a_lamp_decides_whether_a_plant_lives` ([[src/world.rs#tests]]) puts lamps on the plots of four plants in autumn. In the spring after, all four are alive. Without lamps, none is.

`:Lamp` without a name means some lamp that the rest of the rule needn't refer to. A plot next to two lamps matches twice and gets twice as much. The mirror pays both times, so the total still holds.

## level
at: 192-216
sym: // How much the mirror would hold
kind: runtime rationale
concepts: closed-water mirror
hash: b1db88f53e41
up: 87d93c75

How high does a given amount of water stand on uneven ground? Solving that exactly means sorting the plots by height. Instead, Reckon asks how much the mirror *would* hold at its present height, and Settle moves it a little towards the truth, by at most 0.05 a tick. It's always slightly wrong and always getting better, and it looks like a tide.

`+ 12.0` probably stands for sea around the island (inferred). It also keeps the division safe when no plot is under water.

-6.0 is the lowest it goes, and is also written in Begin. What you see isn't quite `::level`: Rust pulls the mirror down further while it's nearly empty ([[src/world.rs#sea]]).

## tire
at: 220-235
sym: // Dry ground shrinks
kind: runtime pitfall
concepts: player-as-a-node rates-per-tick
hash: 8cb99c80a001

Strain builds up in a seam from autumn, dryness and heat, and drains away when they are gone. It gains slowly (× 0.0042) and loses faster (× 0.02), so a spring undoes an autumn. Beside a rift it gains only a third as fast, or less: that ground has already given way.

Tread is you. All the seams at your plot gain 0.012 × autumn a tick, which at the height of autumn takes a seam of average strength to breaking in about 10 seconds. The README says standing on *dry* ground strains it, but the rule doesn't look at water, only at autumn.

It shows: in [[demo:a-year-from-one-spot]] the first crack opens under your feet.

## tear
at: 237-244
sym: // The end of a crack
kind: purpose runtime
concepts: pattern either-direction
hash: c01ed51e5ace
up: 16aa701c

This is what makes cracks into *lines*. The pattern is a triangle: a rift between `a` and `b`, and a plot `c` still joined to both. That is the tip of a crack. Once the rift is open by more than 0.15, the seam from `a` to `c` gets extra strain, and as `a <-r:Rift-> b` matches both ways round, so does the one from `b`.

`grain` is squared, so weak seams gain much faster, and the crack follows the veins of weak ground laid down in [[src/world.rs#lay-out]].

## crack
at: 246-256
sym: rule Crack {
kind: runtime subgoals
concepts: iterated negative retype ways-between-plots
hash: c4f803138973

A seam breaks when its strain passes its strength. Each rooted plant at either end adds 1.5 times the strength again, which is what "roots hold it" amounts to.

1. **Find** a seam strained too far.
2. **Relax the rest**: for each other seam at `a`, and then at `b`, cut the strain to 35%. The `negative` leaves out neighbours that touch both `a` and `b`. Those lie ahead of the crack, and their strain must stay so that it can go on.
3. **Turn the edge into a rift.** `a -r:Rift<s>-> b` doesn't add an edge. It's the edge `s` with a new class ([[winter:concept:retype]]).

`iterated` finds as many `c` as there are, none included, and each has a `modify` of its own ([[winter:concept:iterated]]). The `negative` says `Seam`, not `Joined`: a neighbour across a rift is still a neighbour.

## widen
at: 258-275
sym: rule Widen {
kind: runtime
concepts: retype ways-between-plots
ask: activity:make-stitch
hash: 0d37d94bdeee

A rift opens with autumn, up to 1, and closes with spring, faster where the ground is wet. With neither it closes very slowly: 0.0008 a tick is over two minutes for a rift that is fully open.

Heal is the opposite of [[#crack]]: the same edge becomes `Joined` again, with its strain cleared. Its `grain` stays.

A rift starts at 0.02, so one that appears where there's no autumn heals again in 25 ticks.

## loosen
at: 277-287
sym: // Ground with little left
kind: runtime
concepts: computation
hash: bcf720262db0
up: 4c9bb035

`countIncident(p, Joined)` counts the edges of a class at a node, in both directions. A plot with no whole seam left drops 3 cm a tick, down to 4 metres, and comes back at 2 cm a tick once one has healed.

"Little left" in the comment means *none*: `held < 1`. Plots at the shore have fewer seams to begin with, so they are likelier to go: at year 0.8 half of the 8 plots that had dropped were at the shore, where only one plot in seven is.

[[src/land.rs#new]] takes `sink` off the height. The mirror counts it too ([[#level]]), so a hole in the ground fills with water.

## gather
at: 289-320
sym: // Two lamps on hot ground
kind: purpose runtime subgoals
concepts: negative condition exec check-again fold
ask: activity:explain-check-again
hash: 9079308e97d8
up: b911dc12

The life of a fold:
1. **Gather** looks for two lamps on ground hotter than 1.55, more than 12.25 m apart (the square root of 150), neither with a fold already.
2. **Bring** makes the edge, if both are *still* without one ([[concept:check-again]]).
3. **Meet** grows it while both ends are above 1.3, by 3% of what's missing. You can go through at 0.55 ([[src/game.rs#travel]]), after about 26 ticks.
4. **Fade** shrinks it by 0.01 a tick once either end cools, and **Part** removes it at 0.

Opening at 1.55 and fading at 1.3 leaves a gap on purpose (inferred): with one number for both, a fold at the limit would flicker.

On the untouched island two form, at about year 0.37 and 0.43, and they are gone by 0.71 and 0.77. The lamps are all alike, and *which* two pair up is down to match order and heat. One pair is ruled out by distance: the two in the middle stand 12.21 m apart, a hand's breadth too close.

`-f:Fold->;` in Part is a pattern of an edge alone. Its ends must exist, but nobody needs their names.

## wake
at: 322-338
sym: rule Wait { s:Seed;
kind: runtime pitfall
concepts: negative check-again
hash: 96f6254af1cb

A seed sprouts after 2 seconds in all of good conditions: water, light, warmth, no plant on its plot and none on the plots around. The seconds needn't be in a row. `wait` only counts down while everything is right.

Wait ages **every** seed, also those you carry, while Rot only removes seeds that lie on a plot. So a seed carried for more than 1.1 years looks fine until you plant it, and is gone on the next tick. Checked by running. See [[#plant-seed]] and [[activity:modify-seed]].

## sprout
at: 339-356
sym: rule Sprout(s:Seed
kind: runtime pitfall
concepts: check-again delete random
hash: fef94417e381

The seed is deleted and a plant with a single tip takes its place. `n:Plant -:Rooted-> p` in the rewrite adds both a node and an edge, because `n` isn't in the pattern.

**Neighbours do get plants.** Wake promises that "plants keep their distance", and checks it when it looks for matches. Two seeds next to each other that finish waiting in the *same* tick both match before either has sprouted. Sprout looks again, but only at its own plot, so both grow. It isn't rare: up to 45 such pairs at once in three simulated years, and in every pair sampled both plants were of exactly the same age. A plant that withers leaves a seed on its plot and one beside it, at the same moment ([[#wither]]), which makes such twins.

Bring, above, looks at everything again ([[#gather]]). The cure here would be the second `negative` of Wake.

## drink
at: 358-371
sym: // Water and light make sap
kind: runtime
concepts: closed-water
hash: de39fe39fea7

Sap comes in with water × light and goes out with the number of parts. A bigger plant needs more, so it can grow itself to death. In winter it uses 45% less. Light above 1.6 is no further help.

A quarter of what it drinks is taken from the ground and given to the sky, so the water still adds up. The sap itself isn't water: `drunk × 5` comes from nowhere, and nothing counts it.

Its `0.1` is the length of a tick, written out again.

## swell
at: 373-387
sym: rule Swell {
kind: runtime
concepts: pattern
hash: f203733e7d7d

Two different things. *Swell* lets any part grow to full size, 5% of the rest each tick. *SwellBulb* fills bulbs in spring, half as much in summer, and lets them shrink later.

`b:Bulb -:Of-> :Plant -:Holds-> p:Plot` is one chain: a bulb, its plant, the plot that holds it.

## fork
at: 389-407
sym: rule Fork {
kind: runtime pitfall
concepts: retype all-bracket check-again body-of-nodes
ask: activity:modify-fork
hash: 56938aa16c6a

A tip becomes a stem with two new tips, for 0.5 sap. `s:Stem<t>` is the tip itself, with another class. It keeps its size, its angle and its edges, so whatever bears it still does.

**A large plant kills itself here.** At a depth of 4 a plant has *two* tips, which have grown in step. When the sap passes 0.9, `[Fork]` finds both before changing either, and both take 0.5. That leaves -0.1, and Wither removes the plant at the end of the same tick. In three simulated years 4 plants came this far, and all 4 died in that very tick with 0.89 to 0.90 sap the tick before. Fed plants do the same every time: 77 of 77 in the check of [[activity:modify-fork]].

So `parts < 26` is never what stops a plant, and [[#shade]]'s rule for more than 12 parts never applies. With the fault cured, plants reach 16 parts, which is all the depths allow.

## grow
at: 408-429
sym: rule Lengthen {
kind: runtime subgoals
concepts: retype random body-of-nodes
hash: 5e0f244bf579
up: 472e50ed

What a tip does depends on its depth, which makes every plant the same shape in outline:
- depth 0: lengthen; depth 1: fork; depth 2 and 3: lengthen; depth 4: fork; depth 5: lengthen; depth 6: stop.
- From depth 3 on, if there is spring, it becomes a bulb instead (Bloom).

Bloom needs a size of 0.5 and Lengthen 0.7, so in spring blooming always comes first. The result is a stem, a fork, two more stems and two bulbs: 6 parts. Every floating plant counted in three years had just that shape. Those that miss the spring go on to 8 parts and mostly starve.

Lengthen has the fault described in [[#fork]] too, at 0.25 a tip: four tips at once are one too many.

Angles are random, set after `---`, from the generator in the graph ([[src/world.rs#new]]). `t.depth` can still be read after `t` has become `s`.

## float
at: 431-446
sym: rule Weigh { n:Plant;
kind: runtime
concepts: rates-per-tick
hash: 3d9ac9634bb2

Weigh sets the lift to minus the weight, then Pull runs once for *each bulb* and adds to it. A sum over parts is written as a rule applied to all matches.

An example: 6 parts weigh 0.9 + 6 × 0.05 = 1.2. Two bulbs with a swell of 1.2 pull 2 × 1.2 × 0.75 = 1.8. The lift is 0.6, and the plant leaves the ground.

Rise is a spring with damping: it pulls towards a resting height of 1.5 + 2.2 × lift, 9 at most, and loses a tenth of its speed each tick.

## lift-off
at: 447-462
sym: rule LiftOff {
kind: runtime rationale
concepts: retype
ask: activity:parsons-lift-off
hash: fe7f01423e70

The `Rooted` edge becomes a `Tether` and back. The plot loses its root, so a plant in the air no longer holds the ground together ([[#crack]]).

It leaves at a lift of 0.35 and lands only at 0 or below, close to the ground. As with folds, the gap stops it from bobbing up and down at the limit.

Landing is rare: 24 in three years, against 229 that lifted off. Most floating plants wither in the air.

## mend
at: 463-468
sym: // What comes down on broken
kind: runtime pitfall
hash: 409d12b1870d

Closes a rift beside a rooted plant by 0.02 a tick, more than autumn opens it.

**It hardly ever happens.** It asks for more than 8 parts, and a plant only has that for the rest of the tick in which it kills itself ([[#fork]]). All 7 firings in three years came from such plants. The comment speaks of plants that "come down", but any rooted plant of that size would do.

## wither
at: 470-489
sym: // A plant without sap
kind: runtime pitfall
concepts: iterated delete
hash: 252ff678de02

The plant goes, with all its parts and its edge. `iterated` collects the parts, however many there are.

The seeds have the trouble described in [[concept:check-again]]. If two plants wither in the same tick, both looked for an empty neighbour before either left a seed, and they can choose the same plot. Then two seeds lie on it. It's rare: first seen at year 2.44 with nobody playing.

The two `optional` blocks leave seeds: one on a neighbouring plot with no seed or plant, and one on its own plot. `optional` is `iterated` at most once.

**The comment says "leaves seeds if it ever bloomed", but nothing checks that.** A seedling that dies of thirst leaves up to two seeds as well. So seeds pile up: 38 at the start, 146 after a year and 274 after two.

`typeof(h) == Rooted ? 1 : 0` is needed because `h` may be a tether, and that plot had its root taken off already.

## stand
at: 493-496
sym: rule Stand(w:Walker
kind: usage
concepts: rule-parameters player-as-a-node
hash: db30a9be0588
up: c16ea50e

Moves you to a plot, from another or from nowhere. That is why the old edge is in an `optional`: the rule must match when there is none.

Called by [[src/flow.rs#live]] when the plot under your feet has changed. There is no rule for *leaving*. That is done in Rust, by deleting the edge ([[src/world.rs#standing]]).

## take-and-put
at: 497-510
sym: rule TakeLamp(w:Walker
kind: usage
concepts: rule-parameters negative delete player-as-a-node
hash: 553423ea143e
up: 4a2afebe

You can carry one lamp and any number of seeds. The difference is one line: TakeSeed has no `negative`. These rules put at most one lamp and one seed on a plot, though it may have one of each. (Withering plants can break that for seeds: [[#wither]].)

Rust chooses *which* lamp or plot, by distance ([[src/game.rs#act]]). The rule decides *whether*. When it doesn't match, nothing happens and nobody is told, except that the forecast needn't start over ([[src/flow.rs#live]]).

## plant-seed
at: 511-516
sym: rule PlantSeed(w:Walker
kind: usage pitfall
ask: activity:modify-seed
hash: b2536e030026

Puts down the first seed found among those you carry, and lets it sprout after 1 second of good conditions instead of 2.

**It resets `wait` but not `age`.** A seed that has been carried for more than 1.1 years (264 seconds at the usual length) rots on the tick after ([[#wake]]). You see it go down and vanish.

It may be planted next to another plant, but Wake won't let it sprout there. The game doesn't say so.

## pick
at: 517-525
sym: // Picks a bulb
kind: usage
concepts: delete body-of-nodes
hash: de6ebbb0a88a
up: a0e94cb6

Takes one bulb off a plant and puts a new seed in your hand. The stem under it stays, and nothing grows from it again, since only tips grow. With less lift the plant may come down.

The 0.5 must match `ripest > 0.5` in [[src/look.rs#plant]], which decides whether the game offers it.

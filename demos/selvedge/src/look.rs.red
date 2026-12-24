Notes on look.rs: the shapes of wool, and what is made of them.

## file
at: file
kind: overview
concepts: stitch-everything tone-and-dye
hash: 677120ff8164

Everything you see is a few meshes drawn very many times. This file makes the meshes once, at the start, and has a method for each thing that is put together from them. It knows nothing of rules or of play.

1. What surfaces are, as the shader knows them: [[#surfaces]].
2. Making meshes: [[#yarn]] is the heart, and [[#knit-mesh]] and the others are built on it.
3. [[#look-new]] registers them. [[#made]] makes an instance of one.
4. Drawing: [[#stitch]], [[#strand]], [[#wound]], [[#sheep]], [[#moth-and-flower]], [[#window]].
5. Patterns: [[#row]] and [[#stitch-of]] say where the stitches of a bridge go. **These two are play and not only looks**, as they decide what a row costs.

Most of the feel of wool isn't here but in the finish, [[src/wool.wgsl]].

## surfaces
at: 13-21
sym: // What surfaces are made of
kind: invariant pitfall
concepts: finish-shader tone-and-dye
hash: 22a2110d4e6a
up: 4563f572

These numbers travel with every instance to the shader, which has **the same list written out again** ([[src/wool.wgsl#constants]]). WGSL can't see Rust's constants and nothing compares the two. `WOOL` has no name over there: it's whatever is left when all the others are ruled out.

`GLOW` is a third copy of a number that belongs to the engine. `0.36` is the middle of its three flat tones ([[winter:crates/winter-render/src/scene.wgsl]]). By making everything glow just so much, no point is ever drawn in the darkest tone, and there are only two: 0.36 and 1. The finish undoes that by dividing. Change it here alone and shadows come out too dark: [[activity:predict-glow]].

## yarn
at: 40-83
sym: fn color(shade: f32)
kind: runtime
hash: 95348e2cd59c

Yarn along any line: a tube whose cross-section bulges in three places, which turn as you go along. That is three strands twisted together, for the price of one tube.

Shade is baked into vertex colours, darker in the grooves between strands and wherever `shade` says. So a stitch looks deep without any light being worked out in it. The vertices' alpha is 0. For the engine alpha is a vertex's own glow, and the instance's `glow` is used where it is larger.

`twists` of opposite sign on the two legs of a stitch make them mirror each other, as in real knitting.

## knit-mesh
at: 85-125
sym: /// The dark behind a stitch
kind: purpose
hash: 0d797697090c

A knit stitch is a V: two legs that lean out and up, higher than 1 so that they go under the next row. A purl is the same loop from behind, two bumps. Both have a dark plate behind them (`back`), "so that nothing is seen through closed cloth". `open` leaves that out, which is what makes lace see-through ([[#row]]).

Every mesh is one stitch wide and one high, centred on 0, and faces +z. [[#stitch]] relies on that.

## hairs-and-pompom
at: 127-203
sym: /// Loose fibres that stand
kind: rationale
hash: 87b0d73c9128
up: 8ee38c4a

Hairs are nine thin ribbons for each stitch, drawn only close by. Their normals are all set to face out of the cloth, for a ribbon lit by its own thin side would flicker (the comment says as much). The pompom is 420 spikes on a ball, spread by the golden angle, 2.4 radians, which also spreads the turns of a ball of yarn in [[#wound]].

`hash` makes every hair the same in every run ([[src/land.rs#hash]]). There is one mesh of hairs, so every stitch has the same nine.

## look-new
at: 265-285
sym: pub fn new(scene: &mut Scene)
kind: usage
hash: 9fe311b74ec9

Adds all meshes to the scene, once. The pairs are detail, (along, around): the finest knit stitch has 2 legs of 11 by 10, and the coarsest 3 by 4. How they are chosen is in [[#stitch]].

## made
at: 287-294
sym: fn made(&self, mesh: MeshId
kind: invariant
concepts: tone-and-dye
hash: 2a0e29e2b031

Every instance in the game comes from here, apart from what callers change afterwards. All have **object number 1**. In most Winter games that number decides where ink lines go. Here there's no ink, as [[src/wool.wgsl]] has replaced it, so it needn't tell things apart. (`small` still takes an `_object` that it ignores, perhaps left over from before.)

## stitch
at: 296-339
sym: /// A stitch, in as much detail
kind: runtime
hash: 71eadf8bc6dc
up: 97a13a4e

One stitch, at a `Place` ([[src/world.rs#stitch-struct]]): its three directions and position are, as they stand, the columns of the matrix.

Detail depends on how large it looks, `size / far`. For the land's stitches that means the fine mesh and hairs within 14 m, the middle one to 24 m, and the coarse one beyond. The sky's stitches are nearly four times as large and stay fine nearly four times as far. Beyond 34 m a stitch casts no shadow.

Callers may lie about `far`. A swatch passes 7, to be drawn with hairs always.

## strand
at: 341-363
sym: /// Yarn along a line of points
kind: usage
hash: 6f3ee11b1654

Rope between points, a piece for each pair, stretched a little (1.04) to close the gaps at bends. It's used for whatever is thin and long: the working yarn, legs, stalks, feelers, and the last loose end.

## wound
at: 405-441
sym: /// A ball of yarn, wound
kind: runtime rationale
concepts: winding
hash: 68cdf0bac754

A ball as a dark core with turns of yarn round it, each in the dye of the stitch at that depth. So **the fleece shows what you'll knit next**, the outermost turn being the end of your yarn.

It doesn't draw all of it. At most 64 turns are drawn, or 150 thin ones once the ball is larger than 1.5 m (about 2,300 stitches). A turn's direction comes from its number **counted from the inside**, so that when yarn is added, turns already there keep the way they lie. (That holds only while each drawn turn stands for the same length of yarn. The length goes up at 120, 180, 240 and 300 stitches, and in the largest balls at every 230. At those moments all turns are dealt out anew.)

## sheep
at: 443-557
sym: /// You: a sheep whose fleece
kind: runtime
hash: 1e04f7574e3b
up: 4ed29a22

With fewer than 5 stitches the sheep is drawn shorn: a body knitted in pink that shivers. Otherwise the body *is* the ball ([[#wound]]). Everything else hangs on its radius: head, legs and tail move out as it grows, and the head grows too, but less.

It never asks `yarn` for a dye when shorn. That matters, because the closure that [[src/game.rs#view]] passes would underflow on an empty ball.

## moth-and-flower
at: 559-636
sym: pub fn moth(&self
kind: usage
concepts: stitch-everything
hash: 53222ce4d0cd

Both are made of the same stitches as the land. The moth swells with what it has eaten (`full`, from 0 to 1). A flower is seven stitches as petals round a pompom. `open` tilts and enlarges them, and `height` is where it has grown to.

## window
at: 638-672
sym: /// The real window, and the sill
kind: usage
hash: 165f654704a8
up: d84b15f7

What the knitted land turns out to be lying on. It's drawn from the moment the last pull begins, and never before ([[src/game.rs#view]]). The panes are flat boxes with `surface = PANE`, on which the finish paints a garden ([[src/wool.wgsl#garden]]). The bars and the panes lie beyond z = -31, a limit the shader uses to leave them out of the shadow of their own bars ([[src/wool.wgsl#wool]]).

## size-of-ball
at: 685-688
sym: /// The radius of a fleece
kind: rationale
hash: 29516783adac
up: 2d135599

A cube root, since yarn fills a volume. The first tree gives a ball of radius 0.67 m, and all of the world one of 3.7 m. It feeds the camera's distance, how far cloth sinks underfoot, and where the moth hovers, so more yarn is felt in many places ([[src/game.rs#view-from]], [[src/game.rs#draw-cloth]]).

## row
at: 690-727
sym: /// A row of a pattern: for each
kind: invariant usage
concepts: pattern-number yarn-conserved
hash: a921e1d4f37f
up: 7cab97d9

The definition of a pattern's look **and of its price**. `cost` is just the length of this list. So plain and rib take 7 stitches a row, lace 4 larger ones, and cable 11: a ground of 7 purls and 4 strands lying over it, that cross with the row number `n`.

What may depend on `n` is where each stitch sits and how it looks. A cable's strands move sideways, in and out, and lean with it, and lace leans to and fro. The *number* of stitches must not: [[src/game.rs#knit-one]] finds rows by dividing by `cost`, which looks at row 0 alone. A pattern with rows of different lengths would break the division.

How far a pattern reaches is not here but in the rules ([[rules/selvedge.grg#reach]]).

## stitch-of
at: 729-751
sym: /// Where a stitch of a row goes
kind: invariant
concepts: there-and-back
hash: ac8f94a989a2
up: b5f8813a

`k` counts stitches in the order they are *worked*. In odd rows that runs from right to left, so `k` is turned round before looking up the place. This line is what makes your knitting go to and fro. [[src/game.rs#knit-one]] counts on it when it works out which stitch lies underneath.

`right` and `up` are given for the whole row, and "out" follows from them. The caller passes `way × Y` as right, so that the front of a bridge faces up.

## swatch
at: 753-776
sym: impl Look {
kind: pitfall
concepts: pattern-number
ask: activity:make-garter
hash: 6dbf72b58e32

A sample on a needle, where a pattern can be learnt. It uses the same `stitch_of` as your bridges, so what it shows is what you get.

**Pitfall:** the colours are an array of four, indexed by the pattern. A fifth pattern with a swatch compiles, passes every test, and panics the first time the swatch is drawn, for the tests draw nothing. I tried it: "index out of bounds: the len is 4 but the index is 4". See [[activity:make-garter]].

## half
at: 793-794
sym: /// The width of what is knitted
kind: pitfall
hash: 9ebdc49bdb91
up: ecbc10a3

**Half** the width of what is knitted, whatever the comment says: 3.5 stitches, 0.98 m. It's only used to tell which flowers are under a row ([[src/game.rs#finish-row]]), and is the same for every pattern.

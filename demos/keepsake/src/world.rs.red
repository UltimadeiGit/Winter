Notes on world.rs: the shelf as a graph, and plain Rust copies of every world on it.

## file
at: file
kind: overview subgoals
concepts: shelf self-held-world host-graph
hash: 1c78755a378c

`World` is badly named for a newcomer: it's the **shelf**, with all the worlds on it. One world is a `GraphId` in the graph and a [[#place|Place]] in Rust.

In the file's order:
1. **Constants**: where the things stand that never change ([[#places-in-the-world]]).
2. **What there is**, as plain Rust: [[#kind]], [[#body-and-thing]], [[#place]].
3. **What walking needs to know** about a place: [[#blocked]], [[#floor]], [[#bridged]].
4. **Build** the first world and put it on the shelf ([[#new]]).
5. **Change** things, by rules: [[#apply]], [[#apply-at]], [[#take-out]], [[#lift-yourself]]. The one exception is [[#set-you]].
6. **Read** it all back ([[#read]]).

The graph is the truth and `glasses` and `places` are copies of it, made again after every rule. The rules are in [[rules/keepsake.grg]].

## rules-path
at: 8
sym: const RULES
kind: usage pitfall
hash: abb89127c58a
up: 99e5b338

The path is fixed when the game is compiled, but the file is read when it *starts*. So a change to `keepsake.grg` needs a restart and no rebuild. `src/riso.wgsl` is the other way round: `include_str!` builds it into the program ([[src/main.rs#config]]).

A built `keepsake` stops working if this folder moves.

## places-in-the-world
at: 12-44
sym: How many times larger a world is
kind: invariant pitfall
concepts: power-of-nine
hash: da8f443d76e6
up: 7f315359

`K` is the nine in "nine times smaller". The rules only count levels, so this is the single place that says what a level is worth ([[#grown]]).

Points are `vec2(x, z)`: a `Vec2`'s `y` is the world's **z** throughout this file. Negative z is north, away from where you start. South of the canal is home, north of it are the press, the gates and the exit.

These are the same in every world, prints included, because they aren't in any graph. Some of it is written down twice, and must be changed twice:
- `PRESS`, the box you bump into, and the press that is drawn in [[src/draw.rs#fixed]], centred on (-9.2, -7.2) by its own numbers, with its drum in [[src/draw.rs#plates-gates-press]];
- `EXIT_REACH` and the three steps drawn around the exit;
- `GATES` and `PLATES`, whose *order* is what ties them to nodes in the graph ([[#read]]).

`PLATES` is (middle, reach, level of the feet, which gate).

## kind
at: 46-89
sym: pub enum Kind
kind: invariant usage
hash: ee137d41a709
up: 3d585927

The Rust side of `enum Kind` in [[rules/keepsake.gm#kind]]. To add a kind, add it in the same place in **five** lists: the enum here, `ALL`, `name`, `radius` and `height`, plus the model's own. The arrays have fixed lengths, so forgetting one of them is a panic the first time such a thing is read or asked about. A different *order* is no error at all: things just turn into other things.

`radius` and `height` are for bodies and hands, not for drawing. The shapes in [[src/draw.rs#thing]] have their own sizes and only roughly agree.

`is_light` is a fact about a kind at its usual size. See [[#can-be-lifted]] for the whole law.

## grown
at: 91-93
sym: pub fn grown
kind: usage
concepts: power-of-nine
hash: bd957f90ab24
up: ac030892

Level to size: `grown(-1)` is 1/9, `grown(0)` is 1, `grown(1)` is 9. While something is on its way between two sizes it's shown with a level that isn't whole, by `K.powf` in [[src/draw.rs#things-and-you]].

## body-and-thing
at: 95-128
sym: pub struct Body
kind: purpose
concepts: shown-and-true
hash: efa3f58e62f4
up: 8878c857

Copies of a `Body` and a `Thing` in the graph, small enough to pass around. `node` is the way back to the graph: rules are given it, and poses are kept by it ([[src/game.rs#settle]]).

`at` is where the thing *is*. Where it's *drawn* is a [[src/draw.rs#pose|Pose]].

## can-be-lifted
at: 121-123
sym: pub fn can_be_lifted
kind: purpose invariant
concepts: power-of-nine
ask: activity:trace-levels
hash: 149debdca911
up: db93aa29

The whole law of lifting: anything small, and of what has its usual size only pencils, sheep, twins and globes. Never something large.

**This keeps levels between -1 and 1.** You can only put into a globe what you hold, which is -1 or 0, so what comes out of the sky is 0 or 1. A hand in a globe only closes on things of level 0 or 1 ([[src/game.rs#under]]), so what you get is -1 or 0. Loosen either and there could be things 81 times too large, which nothing here is ready for.

The rule `Lift` doesn't check it ([[rules/keepsake.grg#lift]]).

## place
at: 130-140
sym: One world, as it is now
kind: purpose
concepts: shelf
hash: c6e265e29f6b
up: 6bf42a5f

One world, in the form in which walking and drawing want it. `you` is `None` in all worlds but one.

`down` and `open` have fixed lengths, 3 and 2, matching `PLATES` and `GATES`. A rule that made a fourth plate would be obeyed by the rules and ignored by the drawing.

`lifted` is the ending: something holds you ([[rules/keepsake.grg#lift-yourself]]).

## held-and-globe
at: 142-150
sym: impl Place
kind: usage pitfall
concepts: glass-number
hash: 38fa6eacee94

`held()` finds a *thing* that's held. When you hold yourself it says `None`, since you aren't a `Thing`. Use `lifted` for that.

`globe(glass)` finds a globe in this place by the number of the world in it. It returns the first. There's never a second, because each print makes one globe with a new number, and a copy of a globe is always in another world.

## bridged
at: 152-157
sym: fn bridged
kind: purpose
concepts: power-of-nine
hash: 0bdf1e3acfab
up: 2d77354c

What makes a pencil a bridge: it's nine times as large and lies across the canal. No rule and no attribute says "bridge". A twin or a rock of level 1 in the same place is none.

It's 1.5 wide to feet, though the pencil drawn is 0.8 across, so nobody falls off by a hair (inferred). Pencils of level 1 are always *drawn* along z, whatever their `yaw` ([[src/game.rs#settle]]), and that's the only direction this function knows about.

## blocked
at: 159-187
sym: How deep something round is inside
kind: purpose rationale usage
concepts: shown-and-true
hash: 65b988a2e882
up: fa266a10

The whole collision system. It returns a **depth**, not yes or no. A step is allowed if it doesn't make the depth larger ([[src/game.rs#walk]]), so if a giant pencil or a closing gap leaves you inside something, you can always walk out. A plain "is it free?" would lock you in for good.

It takes the deepest of: the edge of the land, hedges and the press as boxes, gates that aren't open, the canal unless bridged, and things as circles.

- A gate only blocks you from the west (`p.x < gate.x + 0.2`). Anyone who has got beyond one can come back, whatever happens to the gate. In a print the gates are shut while you might enter it on the far side.
- Small things (level -1) and pencils of any size are no obstacle.
- What you hold isn't either.

The canal is a box 40 long, so there's no way round its ends. The land ends first anyway.

## floor
at: 189-199
sym: pub fn floor
kind: runtime
concepts: drawn-again
hash: 70ea0515d177
up: fa266a10

There are three heights: the ground, the bridge (0.75) and the steps at the exit. The bridge's 3.2 is about half the length of a pencil times nine (0.7 × 9 / 2 = 3.15), and its top is near 0.81, so your feet sink in by a few hundredths.

It reads oddly because it finds the *highest* step you're within reach of. [[src/game.rs#walk]] eases your feet towards the result, which makes stepping up look like a step.

## world-struct
at: 202-209
sym: pub struct World
kind: purpose invariant
concepts: shelf glass-number
hash: fd3916a494b1
up: 67902649

`glasses[n]` is glass number `n`: its node on the shelf and the graph it refers to. That indexing works only while the numbers have no gaps ([[rules/keepsake.gm#shelf]]).

`here` is the *node* `Here`, not the world. For that, call `here()` ([[#where-you-are]]). The two are easy to mix up in this file.

`places` is a `BTreeMap`, not a `HashMap`. Everything that goes through all worlds then does so in the same order each time, which scripts rely on (inferred).

## new
at: 212-321
sym: pub fn new() -> Result<Self, Failure>
kind: subgoals
concepts: self-held-world shelf attribute
hash: 6964c6675255
up: 459664a8

1. **Load and check the rules** ([[winter:crates/winter-graph/src/check.rs#program-new]]).
2. **Fill a graph that will be the first world**: sheet, you, things, plates, gates, exit. `set` adds a node and gives it attributes by name. Anything not named starts at its default.
3. **Tie plates to gates** with `Opens`, from the last number in `PLATES`.
4. **Make a second graph, the shelf.** Seed its random numbers with 11 and set `glasses` to 1.
5. **Put the world on the shelf once and refer to it twice**: `place` goes into a `Glass` and into `Here`. This line and the `("glass", 0)` of the globe on the table are all it takes to make a world that has itself in it.
6. **Make the engine and read** everything ([[#read]]).

A tree's `yaw` is its x, and a bush's its z. That gives each a different one, and [[src/draw.rs#thing]] picks a tree's *shape* by it. Move a tree here and it may change from fir to ball.

Trees, bushes, house and rock block the way as circles only. The hedges aren't things at all.

## where-you-are
at: 329-347
sym: The world you are in
kind: usage invariant
hash: e7f7822b9d64
up: 2b89b546

`here()` reads the graph each time instead of a copy, so it's right even before [[#read]] has run.

`you()` expects that you're in the world that `Here` refers to. [[rules/keepsake.grg#enter]] sees to it. Don't keep the node it gives you: after going into a globe you're a new one.

`inside(glass)` panics for a glass that doesn't exist, -1 included.

## apply
at: 349-365
sym: Applies a rule to the shelf
kind: usage pitfall
concepts: across-worlds
ask: activity:predict-empty-hands
hash: 39165e0b8791

Two doors to the graph: `apply` for rules about the shelf, `apply_in` for rules in one world. `graph.within` is what `in g { … }` is in a rule: it lends the inner graph the shelf's random numbers and globals, and runs the work on it. Using the wrong door isn't an error. The rule just matches nothing.

**Pitfall:** "Says whether it did anything" is true of simple rules and **false of those that cross worlds**. The result says whether the rule's own *pattern* matched. `PutIn`, `TakeOut`, `Enter` and `Print` are given their nodes as parameters and match always. Their real work is in a sequence, whose failure isn't reported. Checked: `PutIn` with empty hands changes nothing and returns `true`. If you need to know, look at `place()` afterwards.

All worlds are read back after each rule, however small it was. With five worlds of about twenty things, that hasn't mattered.

## apply-at
at: 367-372
sym: As a rule about a glass and a point
kind: usage
hash: 676e4da1a29a
up: 0caa7455

For the three rules that start with `(h:Here, g:Glass, x, y, z)`: [[rules/keepsake.grg#put-in]], [[rules/keepsake.grg#enter]] and [[rules/keepsake.grg#print]]. Arguments go by position and are checked only when it runs. The point is in the coordinates of the world *in* the glass for the first two. For `Print` it's in the world you're in.

## take-out
at: 374-385
sym: Takes out what is given
kind: subgoals
concepts: picked-mark
hash: efad4af69c79

Pick, take, unpick: three rules and three complete reads for one thing. `Unpick` is for when nothing was taken. After a success there's nothing left with a mark.

The `bool` is the one from `TakeOut`, so it's always `true` ([[#apply]]). The tests assert it, which proves less than it seems to. What proves something is the line after, on what you hold.

## lift-yourself
at: 387-396
sym: pub fn lift_yourself
kind: purpose invariant
concepts: self-held-world picked-mark
hash: 98933804e46a
up: c04ec408

Here the result *is* meaningful, because the conditions are in the pattern of [[rules/keepsake.grg#lift-yourself]].

The check `place != self.here()` says "the glass must show the world you're in". **Only glass 0 in the first world ever does.** A print has in it just those globes that were in the world it was copied from, all with smaller numbers than its own, and any that are printed inside it later have larger ones. So no print has itself in it, and nobody can be lifted out of one. [[src/game.rs#hand]] relies on this when it writes glass `0` for the hand that lifts you.

## can-print
at: 398-400
sym: pub fn can_print
kind: rationale
hash: 6883855d4189
up: f880f838

At most five worlds with the first, so four prints. Each world costs a step of all rules ten times a second, a read after every rule, and up to a few thousand things to draw. The limit seems to be there for the last of these (inferred). To the player the press "has run out of ink" ([[src/game.rs#print]]).

## set-you
at: 402-415
sym: pub fn set_you
kind: rationale invariant
concepts: shown-and-true attribute
hash: 019bed1bb8b4
up: 75749603

The one place that writes to a world **without a rule**, on every tick you walk. A rule would do as well, but each would be followed by a full [[#read]], 120 times a second. This writes four attributes and mends the copy by hand.

Both must be done. If only the copy changed, [[rules/keepsake.grg#tread]] wouldn't feel you on a plate. If only the graph did, the picture would lag behind until the next read.

## read
at: 417-486
sym: fn read(&mut self)
kind: subgoals invariant pitfall
concepts: shelf
hash: 52645d32b759
up: b36c0478

Makes `glasses` and `places` anew:
1. look up classes and slots by name;
2. collect the glasses, sorted by number;
3. for each, turn its graph into a `Place`: bodies, things, plates, gates, you.

Things that are only true by agreement:
- **Slots of `You` are used for things too.** `body_slots` is looked up in `You` and used on every `Body`. An attribute has the same slot in all classes that have it ([[winter:crates/winter-graph/src/model.rs#slot]]), so that's safe.
- **Plates and gates are known by order.** `nodes_of` gives them in the order they were added, as none is ever deleted, and `copy` keeps it. Plate `i` here is `PLATES[i]`.
- **An enum item is a number**, used as an index into `Kind::ALL` ([[#kind]]).

**Pitfall:** a name that isn't in the model is a panic, but a value of a type it doesn't expect is quietly 0, or a `Rock`. If everything has moved to the middle of the world, look here.

## tests
at: 495-612
sym: mod tests
kind: usage
concepts: print-parts-ways
hash: 77ed9fe6f2d4

Four short stories, and the best place to see the API in use:
- take the rock out, and there's only the one ([[concept:self-held-world]]);
- a print goes its own way, still has the first world in it, and you come home through it with your twin;
- you can lift yourself at the exit and nowhere else;
- plates: one body isn't enough for the first gate, a small twin not for the second.

They run on `World` alone, with no game, no ticks and no graphics card. `cargo test -p keepsake world` takes well under a second once built. To try out a rule, add a test here: you can `apply` anything, and conjure a twin with `Make`.

Activities for Keepsake, roughly in the order of [[path:how-keepsake-works]]. They follow PRIMM: *predict* before reading or running, *run* to check, then explain, *modify* working code, and *make* something new.

## predict-one-rock
kind: activity predict
about: [[concept:self-held-world]]
demo: [[demo:a-rock-out-of-the-globe]]
up: 09d86b3c

The game begins with a rock in a gap of the hedge, and a globe on the table. In the globe there's a small hedge, with a small rock in its gap.

You reach into the globe, take the small rock and pull your arm out. Write down:
1. how many `Thing` nodes of kind `ROCK` there were in the program before, and how many there are after;
2. what's in the gap of the *big* hedge now;
3. what you'd see if you put the rock down into the globe again.

Then run the demo and look at its third and fifth picture.

### hints
How many graphs are there at the start? See the last lines of [[src/world.rs#new]].

### answer
1. **One, and one.** There was never a small rock and a large one. There's one graph, drawn at many sizes.
2. **Nothing**: the gap is free. The one rock is in your hand now, with level -1.
3. It comes down out of your own sky, at its usual size: -1 + 1 = 0.

The usual answer is "two rocks", and with it that somebody must copy the change from the small world to the large one. Look for the code that does so. There isn't any. The test `a_world_inside_itself_is_one_world` in [[src/world.rs#tests]] counts the rocks.

## explain-glass
kind: activity explain
about: [[rules/keepsake.gm#shelf]]
up: 1cbbed2f

Explain in three or four sentences, in your own words: **how can a world be inside itself without the program going on for ever, or using endless memory?** Use the words *shelf*, *glass*, *number* and *world*. Say as well what would be needed if each globe *contained* its world, as a box contains a box. Then ask the tutor to check it.

### hints
Draw it as boxes and arrows: the shelf, one `Glass`, `Here`, one world, and the globe in that world. How many times do you draw the world?

### answer
A good explanation has these points:
- the worlds stand on the shelf, each once. A globe has only the number of a glass, and the glass on the shelf refers to the world;
- so a globe *in* world A can have the number that leads back to world A. That's a circle of references, which costs nothing, not a box in a box;
- if globes contained their worlds, the first would need a copy of itself in it, with a copy in that, without end. You'd have to stop somewhere, and carry every change through all the copies;
- only *drawing* follows the circle round and round, and it's made to stop: three globes down, or when it gets too small to see ([[src/draw.rs#world]]).

## trace-levels
kind: activity trace
about: [[src/world.rs#can-be-lifted]]
up: 8934e0d5

You're in the first world, with the rock and the pencil at level 0. Fill in the level after each step, and whether you could lift the thing from the ground with your bare hands at that size. Each row goes on from the one before.

| Step | Rock | Liftable? | Pencil | Liftable? |
|---|---|---|---|---|
| at the start | 0 | ? | 0 | ? |
| take it out of the globe | ? | ? | ? | ? |
| put it into the globe | ? | ? | ? | ? |
| *now lift it here, if you can,* and put it into the globe | ? | ? | ? | ? |
| take it out of the globe | ? | ? | ? | ? |

Then: can anything in the game ever get to level 2, or -2?

### hints
`l - 1` and `l + 1` are in [[rules/keepsake.grg#take-out]] and [[rules/keepsake.grg#put-in]]. Look at what [[src/game.rs#under]] leaves out.

### answer
| Step | Rock | Liftable? | Pencil | Liftable? |
|---|---|---|---|---|
| at the start | 0 | no | 0 | yes |
| take it out of the globe | -1 | yes | -1 | yes |
| put it into the globe | 0 | no | 0 | yes |
| lift it here, and put it into the globe | *can't be done* | | 1 | no |
| take it out of the globe | -1 | yes | 0 | yes |

The rock can't be lifted at level 0, so it never gets to 1. A rock nine times as large is not something you can make.

Nothing gets past -1 or 1. To go *up* a thing must be held, and only levels -1 and 0 can be. To go *down* it must be under your hand in a globe, and that leaves out level -1. Neither rule says "no further than this". It follows from the two together, so it's easy to break by changing one of them.

## parsons-take-out
kind: activity parsons
about: [[rules/keepsake.grg#take-out]]
up: 684efe61

Put these lines in order to make `TakeOut`: what's marked in the glass's world disappears there and is in your hand here, nine times smaller. **Two lines don't belong.**

### lines
```
rule TakeOut(h:Here, g:Glass) {
    modify {
        ---
        exec(k:Kind ;> l:int ;> r:int ;> yaw:double ;> ok:boolean
            ;> in g.inside { (k, l, r, yaw) = Picked && Remove } => ok
            ;> if { ok; in h.place { Hand(k, l - 1, r, yaw) } });
    }
}
            ;> in h.place { (k, l, r, yaw) = Held && Drop } => ok  //! distractor
            ;> if { ok; in h.place { Hand(k, l + 1, r, yaw) } });  //! distractor
```

### answer
The first distractor belongs to `PutIn`: it takes what you *hold*, from the world you're *in*. The second would make things larger as they come out.

Three things to notice in the right order. The variables come first, because both worlds need them and neither owns them. The deletion comes after the reading, joined by `&&`, so that nothing is deleted if nothing was read. And `if { ok; … }` keeps you from getting a thing out of thin air when nothing was marked ([[concept:across-worlds]]).

## predict-empty-hands
kind: activity predict
about: [[src/world.rs#apply]]
up: 0a9c72dd

You stand in the first world and hold **nothing**. A test calls:

```rust
let mut world = World::new().unwrap();
let before = world.place().things.len();
let done = world.apply_at("PutIn", 0, Vec3::ZERO);
println!("{done}, {before} -> {}", world.place().things.len());
```

The comment on `apply` reads "Says whether it did anything". What's printed: `true` or `false`, and which two numbers? Or does it panic?

To check, put it in a `#[test]` in `src/world.rs` and run `cargo test -p keepsake NAME -- --nocapture`.

### hints
What's the *pattern* of [[rules/keepsake.grg#put-in]], the part before `modify`? What does it ask for?

### answer
**`true, 21 -> 21`.** Nothing happened, and it says yes.

`apply` reports whether the rule's own pattern matched. `PutIn`'s pattern is only `h` and `g`, which were given to it, so it always does. What failed is `Held`, inside the sequence. That made `ok` false and skipped `Make`, and nobody outside was told.

`false` is the tempting answer, since it's true of rules like `Lift`, whose conditions *are* in the pattern. The game is safe because it looks at what you hold before calling ([[src/game.rs#reach]]). A test that says `assert!(world.take_out(…))` proves nothing by it.

## predict-print
kind: activity predict
about: [[rules/keepsake.grg#print]]
demo: [[demo:the-press]]
up: 452a9aba

You're in the first world, which is glass 0. The only globe stands on the bed of the press. You pull the lever, and then go into the new globe in the tray. Before you look:
1. The globe on the bed *in here* was copied with everything else. Which number does it have, and which world does it show: this print, or the first?
2. Right after the lever fell, how many `You` nodes were there in all the worlds together?
3. Standing in the print, you reach into that globe and take a tree out. In which world is a tree missing now?
4. Is there a globe anywhere in the print that shows the print?

Then run the demo. In the fifth picture, look at the colour of the trees in the globe behind your twin.

### hints
`copy` copies attributes as they are. What kind of attribute is `glass`?

### answer
1. **Number 0, the first world.** Its number was copied as a number. The firs in it are green, those around you orange.
2. **One.** The copied `You` was retyped into a twin by [[rules/keepsake.grg#double]] in the same step.
3. **In the first.** You reach into a different world from the one you're in, so nothing happens in your sky. The first has 9 of its 10 trees left. The tree in your hand keeps its green, as it carries the run it came with.
4. **No.** The new globe was put into the first world, after the copy was made. That's why you can't lift yourself out of a print ([[src/world.rs#lift-yourself]]).

The tempting answer to the first is "the print itself", by analogy: in the first world the globe shows the world it's in, so in the copy it should too. That would be so if the globe meant "here". But it means "number 0".

## predict-feet
kind: activity predict
about: [[rules/keepsake.grg#tread]]
up: 668e5cd2

Plates 0 and 1 wait for feet of level 0, plate 2 for feet of level 1. For each case, is the plate down after the next `Turn`?

| On the plate | plate 1 | plate 2 |
|---|---|---|
| a twin, level 0 | ? | ? |
| a twin, level 0, while you hold it | ? | ? |
| a twin, level 1 | ? | ? |
| a twin, level -1 | ? | ? |
| a sheep, level 0 | ? | ? |

You can check any of them with the pattern of the test `gates_wait_for_the_right_feet` in [[src/world.rs#tests]].

### answer
| On the plate | plate 1 | plate 2 |
|---|---|---|
| a twin, level 0 | **down** | up |
| a twin, level 0, while you hold it | up | up |
| a twin, level 1 | up | **down** |
| a twin, level -1 | up | up |
| a sheep, level 0 | up | up |

Two of ten. The one that surprises is a giant on the small plate: surely that's heavy enough? The rule says `==`, not `>=`. The plates don't weigh, they compare feet with footprints. That's also what is painted on them ([[src/draw.rs#plates-gates-press]]).

## predict-print-colours
kind: activity predict
about: [[src/shapes.rs#printed]]
demo: [[demo:the-press]]
up: 1ce72903

Using `printed` and the recipes above it, what do these become in a print of the first world (run 1)? Give the recipe and the colour.

1. A tree, `GREEN` = `[0, 2, 3, 0]`
2. A hat, `TEAL` = `[0, 3, 0, 0]`
3. The orange tree, `ORANGE` = `[2, 0, 3, 0]`
4. The outlines, `BLUE` = `[0, 0, 0, 3]`

And what colour is a green tree in a print of a print (run 2)? Compare your answers with pictures 3 and 5 of the demo.

### answer
Run 1 swaps the first two numbers.
1. `[2, 0, 3, 0]`, which is exactly `ORANGE`.
2. `[3, 0, 0, 0]`, `PINK`.
3. `[0, 2, 3, 0]`, exactly `GREEN`. So the firs and the one orange tree trade colours. The two round pink trees turn teal, like the hat the other way round.
4. The same. Blue is never swapped.

In run 2, `[p, t, y, b]` becomes `[y, t, p, b]`, so green turns into `[3, 2, 0, 0]`: pink with teal over it, a purple.

It's easy to think of run 2 as "swapped again", which would bring green back. But a run isn't applied to the colours of the run before. It's always worked out from the first recipe.

## modify-gates-shut
kind: activity modify
about: [[rules/keepsake.grg#open]]
sandbox: yes
up: edf719b8

**Make gates shut again when a plate is let go of.** A gate should be open while *all* its plates are down, and shut otherwise. You only need the rules.

When Check passes, go one step further: run `cargo test` in the sandbox. One test fails now. Before you look at which, work out what your change has done to the game.

### hints
[[rules/keepsake.grg#rise]] and [[rules/keepsake.grg#tread]] make every plate up to date before `Open` looks. What would the rule for the other direction match? It has the opposite condition, "there *is* a plate that's up", which is simpler to say than `Open`'s.

A rule that nobody calls does nothing. Where is `Open` called?

### check
```
node red/activities/checks/gates-shut.js
```

### answer
A rule beside `Open`:

```
rule Shut {
    g:Gate <-:Opens- p:Plate;
    if { g.open && !p.down; }
    modify { eval { g.open = false; } }
}
```

and `[Shut]` in `Advance`, after `[Open]`: `… ;> [Tread] ;> [Open] ;> [Shut] ;> [Wander]`. No `negative` is needed, because one plate is enough to shut a gate. If two are up, the rule matches twice and writes the same thing twice.

The test that fails is `it_can_be_played_to_the_end`. The first gate needs both of you on its plates, and to go through it one of you has to step off. The gate shuts a tenth of a second later at most, and it's two metres away. "Gates never shut" looks like a missing rule and is really what makes the puzzle work.

Is the game lost, then? Not quite: a second print would give you a second twin, for the other plate. (That follows from [[rules/keepsake.grg#double]] and [[rules/keepsake.grg#tread]]; it hasn't been played.) A small change to a rule has made a different puzzle.

## make-stamp
kind: activity make
about: [[rules/keepsake.grg#double]]
sandbox: yes
up: 287f19b9

**Add a second use for the press: stamp a copy of one thing.** If you pull the lever while holding something other than a globe, a copy of it appears in the yellow tray, in the inks of the next run. You keep the original in your hand.

Plan first. Which part is a rule? Does it run on the shelf or in a world? And in [[src/game.rs#take-or-put]], what does the button do now when you stand at the lever holding a thing?

When it works, ask the tutor to review it. Think about these beforehand:
- Can you now open the first gate without ever going into a print?
- What happens with a second copy while the first is still in the tray?

### hints
It's far simpler than `Print`: only one world is involved, so there's no `in`, and no need to carry values in variables. A new node can be given attributes as in [[rules/keepsake.grg#make-and-hand]].

The rest of the game needs no telling. New things get a pose by themselves ([[src/game.rs#settle]]).

### check
```
node red/activities/checks/stamp.js
```

### answer
One way. The rule:

```
rule Stamp(var x:double, var y:double, var z:double) {
    :You -:Holds-> t:Thing;
    if { t.kind != Kind::GLOBE; }
    modify {
        n:Thing@(kind = t.kind, level = t.level, run = t.run + 1, yaw = t.yaw,
            x = x, y = y, z = z, hx = x, hz = z);
    }
}
```

and in `take_or_put`, right after `let here`:

```rust
if flat(self.you[1]).distance(LEVER) < 1.5 {
    let at = [TRAY.x, 0.21, TRAY.y].map(|v| Value::Double(v.into()));
    if self.world.apply_in(here, "Stamp", &at) {
        (self.lever, self.slip) = (1.0, 1.8);
        self.say("A COPY.");
        return;
    }
}
```

Here the result of `apply_in` *can* be trusted, since the condition is in the rule's pattern. With empty hands or a globe it's false, and the button does what it did before. The check pulls the lever with a sheep, a pencil, a globe and nothing in hand, and then runs all of the game's own tests, to see that nothing else broke.

About the questions. You can't stamp yourself, as you don't hold yourself, so the first twin still has to come from a print. The puzzle holds. And nothing stops you from stamping twice: the copies stand in each other. [[src/game.rs#print]] shows how to look whether the tray is free.

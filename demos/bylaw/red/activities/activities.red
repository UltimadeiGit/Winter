Activities for bylaw, in the order of [[path:how-bylaw-works]]: first predict and trace, then explain and investigate, then change things and make something new.

## predict-turned
kind: activity predict
about: [[rules/bylaw.grg#turn]]
demo: [[demo:thinning]]
up: ea4455b8

The first law says *tree beside nothing becomes tree beside tree*, and has filled the wood: 155 trees. You turn it round, so that it says **tree beside tree becomes tree beside nothing**, and wait until nothing changes any more.

What is left of the wood? No trees, one tree, about half of them, or something else? What can you say for certain about any tree that is left? Commit to an answer, then run the demo and look at its last picture.

### hints
When does the law *stop* fitting anywhere?

### answer
**A thin wood: 44 trees, and no two of them side by side.** The law needs a tree *beside a tree*. A tree on its own fits nothing, so it's safe for ever. The world comes to rest when no pair is left, and that happened after 7 steps.

The usual wrong answer is "none", from reading the law as "trees become nothing". Turning a law round doesn't undo what it did. It gives another law, with its own resting place.

The number 44 depends on the order in which matches are found. That no pair is left doesn't. River and fire do the same when their pictures say "water, water → nothing, nothing": a few puddles always remain, on their own.

## trace-write
kind: activity trace
about: [[src/law.rs#write]]
up: 37a11f19

The law that gets you through the wall is **you beside stone becomes you beside nothing**: `[You, Stone, You, Nothing]`, on block 3. Follow [[src/law.rs#write]] and [[src/law.rs#rule]] by hand and answer:

1. How many rules are written, and what are they called?
2. What are the classes of `a` and `b` in each?
3. In the one about you yourself, which extra line is there?
4. What stands in `modify`?

To check, print it. In a sandbox copy, add `println!("{}", law::write(3, LAWS[3]));` to a test in `world.rs` with that law in `LAWS`, and run it with `-- --nocapture`.

### hints
`you` goes through `None`, `Some(0)` and `Some(1)`. Which of them does the `if` skip here? And `changes` holds only places where before and after differ.

### answer
1. **Three**: `Law3`, `Law3By0` and `Obey3`, which runs `Law3(law, now)* ;> Law3By0(law, now)*`. There's no `Law3By1`, as the second picture isn't YOU.
2. In `Law3`: `a:Someone`, `b:Stone`. In `Law3By0`: `a:Plot`, `b:Stone`.
3. `:You -:At-> a;`. The class says only `Plot`, and this line says which plot: yours.
4. In both, `d:Nothing<b>;` and `eval { d.turn = now; }`. Nothing about `a`, since YOU stays YOU.

Many people miss `Law3`. It lets every likeness of you clear stones as well, if there are any ([[concept:likeness]]).

## parsons-law
kind: activity parsons
about: [[src/law.rs#rule]]
up: 47b88bd6

Put the lines of the wood's first law in order, *tree beside nothing becomes tree beside tree*, as the game writes it. The test of the distance is left out. Two lines don't belong.

### lines
```
rule Law0(law:Block, var now:int) {
    a:Tree <-:Beside-> b:Nothing;
    if { a.turn < now && b.turn < now; }
    negative { :Body -:At-> b; }
    modify {
        d:Tree<b>;
        eval { d.turn = now; }
    }
}
    negative { :Body -:At-> a; }  //! distractor
        d:Tree;  //! distractor
```

### answer
- `d:Tree;` would make a **new** node, a tree that is beside nothing and nowhere. `d:Tree<b>` turns the plot `b` itself into a tree ([[winter:concept:retype]]). That one letter in brackets is why no law can flood the world.
- `negative { :Body -:At-> a; }` guards the wrong plot. Only `b` changes, so `b` is where nobody may stand. With that line in its place, a tree would grow where *you* are.

The `if` and the `negative` can go in either order.

## trace-reach
kind: activity trace
about: [[rules/bylaw.grg#spread]]
up: 33864261

You cut a new law on a block. A pair of plots that it fits lies away from you, with the first of the two, `a`, exactly **20** from the block.

1. In which step after the cut is the pair first changed? The reach starts at 0, and [[rules/bylaw.grg#sweep]] adds 2.6 at the *beginning* of each step.
2. About how many seconds after the cut is that? The first step comes 0.25 s after it, and then there's one every 0.175 s.
3. In that same step, how far from the block can a plot lie and still be changed?

### hints
The test is `distance² < reach²`. For the third question, ask whose distance that is ([[src/law.rs#rule]]).

### answer
1. **The 8th.** After 7 steps the reach is 18.2, after 8 it is 20.8.
2. **About 1.5 s**: 0.25 + 7 × 0.175 = 1.475.
3. **Almost 22.8.** Only `a` has to be within 20.8. The changed plot may be `b`, a neighbour 2 further on. Most people answer 20.8.

You can see the last point in numbers. When the first law was turned, the trees that vanished in step 5 (reach 13.0) were up to 14.42 away.

## explain-ends
kind: activity explain
about: [[src/world.rs#step]]
up: 09bafa82

Suppose that a player makes this law: **water beside nothing becomes nothing beside water**. It always fits somewhere, as it only makes water and nothing change places. And the game applies it with `Law1(law, now)*`, which means "until it doesn't fit".

In two or three sentences: why does a step end all the same? And why does the *world* never come to rest under this law, although each step ends? Ask the tutor to check your explanation.

### answer
A plot can change once in a step. The rule only fits plots whose `turn` is less than `now`, and it sets `turn = now` on both that it changes. So each time uses up two of the 731 plots, and after 365 times at the most there's no pair left. The `*` is then done.

In the next step `now` is one higher, so all plots are free again, and the water goes on wandering. The step ends, but the law never rests. The test in [[src/world.rs#flood-test]] uses this very law as its "restless" one, beside all others.

If your answer was that the law "runs out of water": it doesn't, there is as much as before.

## predict-proof
kind: activity predict
about: [[src/game.rs#proof-loop]]
up: 3ab4707f

You open a law, turn it, watch the proof to its end, and cut. Then you stand still and watch the real world.

Will it end up **exactly** as the proof did, plot for plot, or only roughly? What if you walk about while the law is spreading? Think about where chance might come in, and about what [[src/world.rs#split]] copies.

### answer
**Exactly, if you stand still.** Proof and world both start as a copy of the same draft, with fresh engines, and there's no `random()` in any rule. Two copies of one draft were run for 70 steps and all 731 plots agreed. Only the pace differs: a proof steps every 0.1 s, the world every 0.175 s.

**Not if you walk.** The plot you stand on is left alone ([[concept:protected-ground]]), and in the proof you stand still. Another plot spared means another neighbour that finds a partner, and so on. The *kind* of result is the same, the pattern may not be.

A proof can also stop too soon. It must not give up before every law has got everywhere: see [[src/game.rs#proof-loop]].

## predict-burn
kind: activity predict
about: [[src/world.rs#laws]]
demo: [[demo:wrong-order]]
up: a58b9081

You've thinned the wood and dried up the river: the first two obstacles are gone. Now you go back to the first law and turn it round **once more**, so that it reads as at the start: tree beside nothing becomes tree beside tree. The fire's law hasn't been touched: fire beside tree becomes fire beside fire.

What does the world look like when it comes to rest? Say it for the wood, the river bed and the open ground beyond. Then run the demo.

### hints
What kept the wood in its place before? It wasn't the wood's law.

### answer
**Everything from the fire southwards burns.** The trees grow over the river bed and the open ground until they touch the fire, and the fire comes all the way back through them. No tree is left. Only the ground between the fire and the wall stays bare, as no tree ever got past the fire. You and the blocks stand on your own plots among the flames, and beside you the fire has nothing more to do.

The tempting answer is "as at the start, but without a river". Laws act on what there is now. The river did nothing by itself (its law wrote no rule at all), but it was what kept wood and fire apart ([[src/world.rs#map]]). Undo gets you out of it.

Notice that no rule says "a wood can burn down". Two short laws and a gap in the river do.

## investigate-way-out
kind: activity investigate
about: [[concept:pictures-kept]]
demo: [[demo:whole-game]]

The README says that more than one law lets you out. The demo's way is *frame beside frame becomes frame beside nothing*, for which the law about you gives up its NOTHING.

Find **another**, using only what is there when you stand at the edge: the frame's law with its four FRAMEs, and *you beside stone becomes you beside nothing* in your hands. One trade of two pictures is enough. Which two? What else must you do before it works? Try it in the game, or edit the demo's script from `5295` on.

### hints
The demo makes the edge fall apart by itself. How did you get through the *wall*?

### answer
Trade the wall law's **STONE for a FRAME**, so that it says *you beside frame becomes you beside nothing*. Then the edge gives way wherever you walk, like the wall before it. (Tried by script: free after walking north.)

What people forget is to **set it down**. Carried, it sleeps. In the demo's way the working law is the one that stands, so you can keep the other in your hands.

Take the *second* FRAME of the frame's law, and that law becomes "frame beside stone becomes frame beside frame": from now on the edge eats the *wall*, stone by stone, from both sides inwards. (Tried: after 8 steps 51 of 55 stones were frame. The four left over were the boulders, which don't touch the frame.) A traded picture always has a second effect, on the law that gave it.

## modify-local
kind: activity modify
about: [[rules/bylaw.grg#spread]]
demo: [[demo:thinning]]
sandbox: yes
up: 13ffe540

**Make laws local: no law may reach further than 12 from its block.** You work in a sandbox, a copy of the game. The change is small and all in one rule. Then press **Check**, which turns the first law, waits for 100 steps and measures how far off the changed plots are.

Before you start: how far away can a changed plot be if the reach is exactly 12?

### hints
1. Which rule makes `reach` grow, and when does it stop?
2. If Check says 14.42, the reach went *past* 12. Look at when the rule tests and when it adds.
3. GrGen has `Math::min(a, b)`.

### check
```
node red/activities/checks/run.js local
```

### answer
In `Spread`:

```
    if { b.reach < 12.0; }
    modify { eval { b.reach = Math::min(b.reach + by, 12.0); } }
```

Only changing 200 to 12 isn't enough. The reach goes 2.6, 5.2, 7.8, 10.4 and then, as 10.4 is less than 12, to 13.0. With the `min` the furthest changed plot is 14.0 away: 12, and one neighbour further ([[activity:trace-reach]]).

Run `cargo test --release` in the sandbox as well. The game can still be played to its end by [[whole.script]], but two tests fail. In `a_copy_can_be_changed_without_the_world_noticing` a flood no longer gets far enough, and in `a_proof_waits_for_what_is_far_away` a law never gets to the wall. The tests aren't wrong and neither are you: they had taken "everywhere" for granted.

## make-thing
kind: activity make
about: [[concept:kept-twice]]
sandbox: yes
up: 24e37acc

**Add an eighth thing to the world**, sand for example, or ice or a flower. It should lie somewhere in the picture, have a body of its own in the landscape and a picture for the blocks, and laws about it must work like all the others.

First make a list of every place that has to know of it, with [[concept:kept-twice]] at hand. Mark those where the compiler will remind you, and those where it won't. Then build it and press **Check**. After that, ask the tutor to review it, and run the thinning demo from the sandbox to see that nothing else broke.

### hints
1. Add it at the *end* of every list. Why there?
2. After the model and `law.rs`, let the compiler lead you: it names two more files.
3. If Check says that it's nowhere in the world: nobody has put it on the map.

### check
```
node red/activities/checks/run.js thing
```

### answer
One solution, with sand:
- `rules/bylaw.gm`: `node class Sand extends Plot;` after `Frame`;
- `src/law.rs`: `Sand` last in `Kind` and last in `KINDS` (now `[Kind; 8]`), and an arm each in `class` and `word`;
- `src/world.rs`: a letter for it, `'A' => Kind::Sand`, and a few `A`s in place of dots in `MAP`;
- `src/draw.rs`: an arm in [[src/draw.rs#plots]]. The simplest is `s.pool` made of `HILL`;
- `src/shapes.rs`: an arm in [[src/shapes.rs#icon]].

The compiler asks for the arms and for the length of the array. It says nothing if the *order* differs, if the letter is missing (an unknown letter is empty ground) or if the class name is misspelt. The first two just look odd, the last panics at the start.

At the end because numbers count from the front. Put it anywhere else in only one of the lists and every later kind is read back as its neighbour.

Nothing in [[src/law.rs#rule]] has to change. All 1,695 new laws compile at once, for the function that writes laws never asks which things there are. Two follow-ups: [[src/world.rs#flood-test]] has the 7 written into it and still tries only the old laws, and no block shows your thing yet, so no player can make a law with it.

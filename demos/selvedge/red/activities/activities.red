Activities for Selvedge, in the order of [[path:how-selvedge-works]]. They follow PRIMM: *predict* before you read or run, *run* to check, *investigate* what surprises you, *modify* what works, then *make* something new.

Checks run in a sandbox, a copy of the game made for the activity. The first one takes a while, as cargo builds the engine for sandboxes once.

**If you run the game in a sandbox yourself**, with `cargo run` or `cargo test`, run `node red/activities/checks/fresh.js` first. All sandboxes share one target folder, and cargo can't tell them apart: it may start the program built from another activity's copy, with that copy's rules. The checks do this for you.

## predict-first-colour
kind: activity predict
about: [[rules/selvedge.grg#knit]]
demo: [[demo:first-bridge]]
up: 986a2db1

The first tree is green with some white, and has a **red** brim at the bottom. You pull its loose end, which is at the very top, until the whole hat is in your ball. Then you knit a bridge from it.

What colour is the bridge where it begins? And what colour is the outside of your fleece just before? Write both down, then run [[demo:first-bridge]] and look at pictures 2 and 3.

### hints
Think of a pile of plates. Which stitch goes on to the ball last?

### answer
**Red, both.** The brim is pulled last, so it lies outermost, and [[rules/selvedge.grg#knit]] always takes the outermost. The hat's last 45 stitches are red, so the bridge is red for six rows and a bit, and then turns green.

The tempting answer is green: "the green came first, so it's used first". That would be a queue. A ball is a stack ([[concept:winding]]). It also means that pulling a bridge back puts your ball exactly as it was, as picture 5 shows.

## predict-hanging
kind: activity predict
about: [[rules/selvedge.grg#pull]]
up: 15d108b1

You pull 20 stitches off a tree. Then you cast on a bridge at the tree's new end and knit **one** stitch. What happens if you now pull:
1. the tree?
2. the bridge, and then the tree?

And a harder one. Someone casts on from the *middle* of a five-row bridge. How much of that bridge can still be pulled?

Check 1 and 2 with `cargo test -p selvedge nothing_can_be_pulled`, after reading what the test does ([[src/world.rs#tests]]).

### answer
1. **Nothing.** The new stitch hangs from the tree's end, and `negative { s <-:Hangs- :Stitch; }` makes `Pull` fail. One stitch pins the whole tree, because only its last can ever be taken.
2. Both give. When the bridge's stitch is pulled, its `Hangs` edge goes too, and the tree's end is free.

The harder one: everything worked **after** the stitch that carries the branch. Then it stops. I tried it with a branch on the third stitch: the bridge came undone down to 3 stitches. A pinned stitch doesn't lock the cloth, it only stops the unravelling when it gets there ([[concept:loose-end]]).

## trace-reach
kind: activity trace
about: [[rules/selvedge.grg#cast-on]]
up: 23f2b9a4

Limits: plain 12, rib 24, lace 4, cable 60. Each time you begin on land (reach 0), knit as far as it goes, and cast on the next piece from the last row. How many rows does each piece get? Use only the two conditions, in [[rules/selvedge.grg#cast-on]] and [[rules/selvedge.grg#next-row]].

| | first | second | third |
|---|---|---|---|
| a | plain | rib | cable |
| b | plain, stopping after 5 rows | lace | |
| c | lace | plain | |
| d | plain, which meets land and is joined | plain | |

Then: from where the sheep begins with `--at 69`, the last gap needs 43 rows of cable, at 11 stitches a row. You have 420 stitches. Is there a way?

### answer
| | first | second | third |
|---|---|---|---|
| a | 12 | 12 (rows 13 to 24) | 36 (rows 25 to 60) |
| b | 5 | **none**: 5 is not below 4 | |
| c | 4 | 8 (rows 5 to 12) | |
| d | 12 | 12, from 1 again | |

The common mistake in (a) is 12, 24 and 60, as if each piece began afresh. `reach` belongs to the row and not to the piece. (All four were run against the real rules.)

**The gap:** 43 rows of cable are 473 stitches, too many. But begin with 12 rows of plain, 84 stitches, and go on in cable. In a run of the game from there that took 30 rows, 330 stitches, so 414 in all, and the sheep got across. (The script of the whole game starts a little further north and needs only 42 rows.) Plain sags a little on the way, which cable, kept level, carries on from.

## explain-two-copies
kind: activity explain
about: [[concept:two-copies]]
up: dc5cb712

`World::pull` applies a rule, and then does `stitches.pop()`, takes the stitch out of a grid, changes its owner and pushes it on a list. In three or four sentences of your own: **why does Rust keep a second copy at all, and what would tell you if the two came to differ?** Then ask the tutor to check it.

To test your answer: suppose someone writes a new rule, `Drop`, that takes your outermost stitch and hangs it on nothing, and applies it without touching `yours`. What is the first thing to go wrong, and where?

### answer
Drawing and walking ask about thousands of places many times a second. Lists by number and a grid of squares answer that quickly. The graph is good at the other question: what hangs from what, and so what may be done. Places aren't in it at all.

With `Drop`, the graph's outermost stitch is now one further in than Rust's. Nothing happens at once. The next time you knit, the rule returns one stitch and Rust pops another. In a debug build `debug_assert_eq!(popped, Some(n))` in [[src/world.rs#knit]] stops there. In a release build it goes on: the stitch the graph took is given its place and drawn, the one Rust popped is in no list any more, and from then on each step is one out. That is why the tests are worth running *without* `--release` after a change to [[src/world.rs]].

## parsons-knit
kind: activity parsons
about: [[rules/selvedge.grg#knit]]
up: 986a2db1

Put the lines in order to make `Knit`: the outermost stitch of a holder's ball becomes the last stitch of a cloth. Two lines don't belong.

### lines
```
rule Knit(h:Holder, c:Cloth) : (Stitch) {
    h -w:Winds-> s:Stitch;
    c -:Last-> r:Row;
    optional { s -n:Then-> next:Stitch; modify { delete(n); h -:Winds-> next; } }
    optional { c -t:Tip-> last:Stitch; modify { delete(t); s -:Then-> last; } }
    modify {
        delete(w);
        c -:Tip-> s -:In-> r;
        return(s);
    }
}
    c -t:Tip-> last:Stitch;  //! distractor
        delete(s);  //! distractor
```

### answer
The first distractor makes the cloth's old end a *requirement*. The rule would then never match for a new cloth, which has no `Tip` yet, and so no first stitch could be knitted. `optional` says "if there is one".

The second destroys the yarn. The stitch isn't taken out of the ball by deleting it but by deleting the edge `w` that led to it ([[concept:yarn-conserved]]).

The two `optional`s may come in either order, and so may the two patterns before them.

## investigate-hom
kind: activity investigate
about: [[rules/selvedge.grg#splice]]
sandbox: yes
up: 010323f5

`Splice` has a line that looks as though it did nothing: `hom(top, outer);`.

1. In your sandbox, delete it and run `node red/activities/checks/tests.js`, which runs the game's tests. One of them plays the whole game, which splices 29,576 times. What do they say?
2. So, is the line needed? Draw a ball of four stitches, and go through splicing the second, the third and the fourth from the outside. In which case are `top` and `outer` the same stitch?
3. Write a test that fails without the line, put the line back, and see it pass.

### hints
Different names in a pattern must be different stitches, unless `hom` says otherwise ([[winter:concept:hom]]). Then ask what `outer` is when the stitch you want lies right under the outermost.

### answer
1. **All 11 pass.** In the script's run the stitch wanted is never the second from the outside (I counted: 0 times).
2. It's needed for the second stitch. Its outer neighbour is the top itself. Without `hom` there's no match, `splice` gets `None`, and its `assert!` panics with "what you have is on one thread", which is misleading, as it is.
3. For example, in the `tests` of `src/world.rs`:

```rust
#[test]
fn the_second_stitch_can_be_spliced() {
    let mut world = World::new().unwrap();
    let tree = world.cloths.iter().position(|c| c.kind == Kind::Tree).unwrap();
    for _ in 0..5 {
        world.pull(tree, false);
    }
    world.splice(3);
}
```

`yours` has places 0 to 4, so 3 is the second from the outside. It passes with the line and fails without it.

What to take from this: a run through the whole game is a strong test, but it only shows that what *happened* works. A changed island or another order of dyes could bring the missing case up, for a player, at the very end.

## predict-glow
kind: activity predict
about: [[src/look.rs#surfaces]]
sandbox: yes
up: 9c7657ca

Everything in the game is given a glow of `GLOW = 0.36`, "how much shows without light". Suppose you lower it to 0.10 in [[src/look.rs#surfaces]] and change nothing else. Predict for a stitch of dye *d*, using what [[concept:tone-and-dye]] says of the engine's tones (0.05, 0.36 and 1):
1. what does the finish take its dye to be in full light?
2. in half-light?
3. in full shadow?

Then try it in the sandbox. This script takes one picture, from among the trees:

```
10 shot k.png
11 end
```

Save it as `one.script`, run `node red/activities/checks/fresh.js`, and then `cargo run --release -- run one.script before --at 60`. Change `GLOW`, and run it again with `after` in place of `before`.

### answer
The finish divides by 1 if alpha is above 0.7, otherwise by 0.36.
1. *d*. The tone is 1. **No change.**
2. *d*. The tone is 0.36, and it divides by 0.36. **No change.**
3. The tone is the larger of 0.05 and the glow: 0.10. Divided by 0.36 that's **0.28 *d***, little more than a quarter.

So sunlit wool looks the same and shadows turn deep and hard-edged: under the trees the ground goes nearly black-green. A likely guess is that everything gets darker, as "glow" sounds like brightness. Here its job is to *remove a tone*, so that two are left to tell apart.

## modify-reach
kind: activity modify
about: [[rules/selvedge.grg#reach]]
sandbox: yes
up: 92681b5c

**Make plain knitting reach 16 rows in place of 12**, and leave the other patterns as they are. Work in the sandbox, then press Check. It knits out over the widest gap in the real game and counts.

Before you change anything: how many files will you have to touch? And which of the game's tests do you expect to fail afterwards?

### hints
The words the player sees are in Rust. Where is the *decision*? Follow `None` and `false` from [[src/game.rs#too-far]] back to where they come from.

### check
```
node red/activities/checks/reach.js 16
```

### answer
One number, in `reach` in `rules/selvedge.grg`: `pattern == 0 ? 16`. The rules are read when the game starts, so nothing in Rust knows the limit. `CastOn` and `NextRow` both ask the same function.

One test does know it. `yarn_is_never_made_or_lost` knits 12 rows and expects the next to be refused (`k < 11`), and now it isn't. That test needs changing along with the rule. Its name doesn't tell you so.

Is 16 good for the game? Those rows span 4.5 m, and no gap is between 3.4 and 4.5 m, so no puzzle is solved by it. But plain sags by 0.0052 more with every row, 62 cm after 16.

## modify-rejoin
kind: activity modify investigate
about: [[src/game.rs#finish-row]]
sandbox: yes
up: c52e3d66

**There's a real bug here, and you're to mend it.** Knit a bridge over the first gap. Pull part of it back, let go, and knit on. More often than not it stops in mid-air, and holding the button does nothing more.

See it first. Save this as `bug.script` in the sandbox, and run `node red/activities/checks/fresh.js` and then `cargo run --release -- run bug.script out --at 12`:

```
0    axis move 1 0
120  axis move 0 0
125  press knit
360  release knit
365  press pull
415  release pull
420  press knit
600  shot bug.png
601  end
```

The line it prints ends with `made [(Plain, 9, true)]`, joined. The yarn is 125 out of 167. How many rows is the bridge really? Find out why the game thinks it has arrived, and mend it. Then press Check, which tries four lengths of pull.

### hints
1. Which function decides that a bridge is joined, and at which *place* does it look for land?
2. `works[..].rows` is a plan. When is it cut to fit the stitches that are left? What if you stop pulling in the middle of a row?
3. `knit_one` knows the number of the row it has just finished.

### check
```
node red/activities/checks/rejoin.js
```

### answer
167 - 125 = 42 stitches, so **6 rows**, three short of land.

`finish_row` takes `w.rows.last()` to be the row just finished. But `rows` is only cut (`truncate(n)`) when a *new* row is begun. If the pull stopped in the middle of row 6, that row is filled up without a new one being begun, `rows` still has all 9, and the land beyond the ninth is found. The bridge becomes `bound`, and [[src/game.rs#knit-one]] never goes on with a joined piece.

Pass on the row's number, and use it:

```rust
self.finish_row(work, n);

fn finish_row(&mut self, work: usize, n: usize) {
    let w = &self.works[work];
    let (cloth, (at, _), way) = (w.cloth, w.rows[n], w.way);
```

With that the check passes for all four, and so do the game's tests. Cutting `rows` in `pull` would do as well, but the moth pulls too, by another way, and would need the same.

## make-garter
kind: activity make
about: [[concept:pattern-number]]
sandbox: yes
up: 91a5ce8e

**Add a fifth pattern, garter stitch**: rows of knit and purl by turns, 7 stitches wide, reaching 20 rows. It is learnt from a swatch of its own on the last island.

Plan before you write. Make a list of every place that has to know about a new pattern. Then compare it with the table in [[concept:pattern-number]]. Which of them will the compiler remind you of? Which will only show when you play?

When it works, run `node red/activities/checks/fresh.js` and play it with `cargo run --release -- run SCRIPT OUT --at 84.5` and **take a picture**, or in a window. Then press Check. It walks along the last island to learn garter, knits it out over the widest gap and counts the rows, and runs the old tests. It can't tell whether your stitches *look* like garter. Look at your picture, and ask the tutor to review the rest.

### hints
1. Begin with the order. `whole` is the last of the enum on both sides. What is garter's number if it goes before it, and what is it if it goes after?
2. `SWATCHES` has to be in the order in which patterns are learnt. So where, west to east, must the new one be?
3. The tests never draw anything.

### check
```
node red/activities/checks/garter.js
```

### answer
One way that works, with garter as number 4 and `whole` as 5:

- `rules/selvedge.gm`: `enum Pattern { plain, rib, lace, cable, garter, whole }`.
- `rules/selvedge.grg`: in `CastOn`, `pattern == 4 ? Pattern::garter`, and in `reach`, `pattern == 4 ? 20`.
- `src/world.rs`: `Garter` before `Whole` in the enum, and `(Pattern::Garter, "GARTER")` at the end of `PATTERNS`, which is now 5 long.
- `src/look.rs`: in `row`, `Pattern::Garter => plain([Face::Knit, Face::Purl][n % 2], 0.0).collect()`. And a fifth colour for the swatch.
- `src/land.rs`: `(Pattern::Garter, vec3(86.0, HIGH, -0.8))` at the end of `SWATCHES`.
- `src/game.rs`: an arm in `find` with something to say.

The compiler insists only on `row`, and on the lengths of the two arrays. **I left out the swatch's colour at first: all 11 tests passed, and the game panicked at the first picture** ([[src/look.rs#swatch]]). Leave out `reach`, and garter goes on for a million rows.

`whole` changing from 4 to 5 is harmless, as `reach` has it as "anything else". And all of this for one pattern shows what the design costs. How would you make it a single table?

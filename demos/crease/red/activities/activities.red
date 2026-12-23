Activities for crease, roughly in the order of [[path:how-crease-works]]. Predict before you run, then change things, then make something.

## predict-on-you
kind: activity predict
about: [[src/world.rs#outcome]]
demo: [[demo:the-back]]
up: f2382a7a

Page 2 has two creases: the diagonal x + y = 6 and the line x = 4. You start on square (4, 3), so at about (4.5, 3.6). Squares go from 0 to 7, x to the right and y away from you.

"The far side folds over to yours. A side can't land on you."

1. Which of the two can you fold from where you start?
2. For each crease, where on the page would you have to stand to fold it?

Mirroring in x + y = 6 takes (x, y) to (6 - y, 6 - x).

### hints
What would land on you is whatever lies at your own mirror image. When is there nothing?

### answer
1. **Neither.** Your mirror image in the diagonal is (2.4, 1.5), and in x = 4 it is (3.5, 3.6). There's paper at both, so it would come down on you.
2. For the diagonal: where your mirror image is off the page. (6 - y, 6 - x) is off it when y > 6 or x > 6: **the two columns on the right and the two rows furthest away.** That's why the demo begins by walking into the near right corner.
   For x = 4: **nowhere**, on the flat page. The crease is in the middle, so every point has paper opposite. It can only be folded after the first one has been.

The tempting answer is "stand a little back from the crease". Distance from the crease isn't what counts, but whether the other side *reaches* you.

(Checked by asking `outcome` from all 256 scraps.)

## trace-levels
kind: activity trace
about: [[rules/crease.grg#swing]]
up: 4ada69b3

Page 2 again. You stand on the right, at (6, 3), and fold the diagonal, then the line x = 4. The left side comes over to the right both times.

Before the second fold, at the desk's square (3, 3), upper quarter, there are two scraps:

| level | scrap from | front up? |
|---|---|---|
| 0 | (3, 3) | yes |
| 1 | (2, 2) | no |

At (4, 3), upper quarter, there are two as well: level 0 from (4, 3), front up, and level 1 from (2, 1), front down. The highest level anywhere is 1. The page isn't turned, so `::way` is 1.

Write down the pile at (4, 3), upper quarter, after the second fold: levels, scraps, sides. What do you see from above?

### hints
Which of the four scraps move? Use `a.level = ::way * (2 * ::top + 1) - a.level` for those, and flip them.

### answer
| level | scrap from | front up? |
|---|---|---|
| 3 | (3, 3) | no |
| 2 | (2, 2) | yes |
| 1 | (2, 1) | no |
| 0 | (4, 3) | yes |

New levels are 3 - 0 = 3 and 3 - 1 = 2. So (3, 3), which was at the *bottom* of its pile, is now on top of everything, and you see its back.

The usual slip is to keep the order and give 2 and 3 to (3, 3) and (2, 2). That's how you stack plates. Folding turns the pile over.

(Read from the graph after the real rules had run.)

## predict-ride
kind: activity predict
about: [[rules/crease.grg#unfold]]
demo: [[demo:the-back]]
up: 7f4bdf19

You fold the corner of page 2 over, step onto the flap and unfold. On the screen the flap stays still under your feet, and the rest of the page, almost three quarters of it, swings round and lands on its other side.

Now think of the **graph**. Compare it with the one from before you folded. Which scraps have a different place, level or `up`? What else is different?

### hints
Read `Return` and look for `ride` in it. Then look for `ride` in `Unfold`.

### answer
**Not one scrap is different.** `Return` knows nothing about riding. It sends the flap's 72 scraps back where they came from, and they lie as they did at the start. What has changed is `h.turned`, one boolean on the `Page`. (And you, of course: you stand somewhere else.)

The natural answer is "all scraps that swung round". It is right about the picture and wrong about the model. "The world turned over and the flap stayed" and "the flap went back and we look from below" are the same thing, and the second is far less work.

After `Settle` the *conclusions* are different: what shows is the back of each scrap, so there are other ways to walk.

(Checked: 0 of 256 scraps differed.)

## parsons-show
kind: activity parsons
about: [[rules/crease.grg#show]]
up: ddc4e8d9

Put the lines in order to make the rule that finds which scrap you see at each place: the one with no other above it. One line doesn't belong.

### lines
```
rule Show {
    s:Scrap -a:At-> p:Place;
    negative { p <-b:At- :Scrap; if { b.level * ::way > a.level * ::way; } }
    modify { p -:Shows-> s; }
}
    negative { p <-b:At- :Scrap; if { b.level > a.level; } }  //! distractor
```

### answer
Both negatives say "no scrap at this place is higher". The one that doesn't belong forgets that the page can be **turned over**. Then the lowest number is on top, and `::way` is -1 to make up for it ([[concept:turned-over]]).

The wrong one is hard to catch by playing: page 1 works perfectly, as it has nothing to do on the back. With it, the solver finds no way on page 2, and three of the tests fail (tried): the two that solve pages, and the one that plays the game to its end.

## predict-meet
kind: activity predict
about: [[rules/crease.grg#meet]]
up: b58671ce

In `Settle`, nearly every step is in brackets: `[Show] ;> [Join] ;>` and so on. One has a star: `Meet(h)*`.

Someone tidies up and writes `[Meet(h)]`. On page 1 you fold, and the moth's two halves touch. How many `Whole` nodes are there now? And what happens next in the game?

### hints
`Join` makes a `Touch` edge in each direction. How many matches has the pattern of `Meet`, if a and b are the two halves? When does each kind of repetition look at the `negative`?

### answer
**Two**, and then the game crashes.

The pattern is found twice: a is the one half and b the other, and the other way round. Brackets find *all* matches first, when there is no `Whole` yet, so the `negative` holds for both, and both are applied. With the star, the second search sees the first `Whole` and finds nothing.

Then `Free` takes *one* `Whole` and `Use` deletes it with both halves. The second is left, `Of` nothing. When [[src/world.rs#read]] asks for its two halves, it stops with "index out of bounds: the len is 0 but the index is 0".

It's a good habit to ask of each `[Rule]`: could one of its matches make another one wrong? See [[winter:concept:all-bracket]].

(Tried in a copy, with exactly this result.)

## explain-lies
kind: activity explain
about: [[src/game.rs#unfold]]
up: 62d052ae

When you fold, the world's graph is changed when the paper **lands** ([[src/game.rs#land]]). When you unfold, it is changed at the very **start**, before anything has moved.

Explain why in two or three sentences. Then ask the tutor to check your explanation.

### hints
[[src/sheet.rs#place]] works out where a point is from two things: `lies`, and the swing's angle. What does an angle of 0 mean? What would you see if the world were folded *and* the swing said "half a turn"?

### answer
The swing's angle is measured from the **unfolded** paper: 0 is flat, half a turn is folded over. So for as long as it swings, `lies` must describe the paper as it is without this fold. When folding, that's the world before the change, so the change has to wait for the end. When unfolding, it's the world after the change, so the change has to come first.

If a fold were done at the start, the flap would be folded twice in the first picture: it would lie on the far side, then swing back to yours.

A bonus: at the moment of change the picture is the same before and after, so there's no jump.

## predict-seal
kind: activity predict
about: [[rules/crease.grg#sealed]]
up: 849082e4

On page 4 the crane is locked in. You make a key from two halves and pick it up, and `Take` sets `y.key = true`.

Which part of the rule `Sealed` makes sure that you have the key? Suppose someone changes `Take` so that it no longer sets `y.key`. Does the seal still open?

### answer
It isn't in `Sealed` that `y.key` is looked at. **No rule ever reads it.** `Sealed` asks that no key *half* be left in the graph, and `Use` deleted both when you took the key. So yes, the seal would still open.

What would go wrong is on the Rust side: `has_key` would stay false. The cage would still be drawn round a crane that you can wake, and you'd never be told "A REAL KEY".

With the condition written like this, a page without a key needs no special case. The other way round would have to say "you have it, *or* there never was one", and the graph doesn't remember what there was.

(Checked: on the seal before and after taking the key, `Sealed` says no and yes. That nothing reads `y.key` was found by searching the rules.)

## modify-moth
kind: activity modify
about: [[rules/crease.grg#take]]
demo: [[demo:first-page]]
sandbox: yes
up: 8453caba

**Make moths wait for you.** Now a moth is freed as soon as its wings meet, wherever you are. Change it so that you have to walk to it, as you do for a key.

You're working in a copy of the game, so you can't break anything. Check and the demo compile the game again each time, for a reason that has nothing to do with rules: see `red/fresh.js`.

Then run the demo from your sandbox. In which picture does the moth fly now?

### hints
Put `Take` and `Free` next to each other. What does one ask for that the other doesn't?

### check
```
node red/activities/checks/moth.js
```

### answer
```
rule Free {
    y:You -:Stands-> :Scrap <-:On- :Half <-:Of- w:Whole;
    if { w.picture == Picture::MOTH; }
    modify { --- eval { y.moth = true; } exec(Use(w)); }
}
```

In the demo, the third picture now shows both wings lying still on the paper, joined at the rim. The moth flies in the fourth, as the script has walked over them by then.

No Rust has to change. [[src/world.rs#take]] is already asked on each step while something is whole ([[src/game.rs#arrive]]), for the key's sake.

But something is missing now: before you fetch it, nothing is *drawn*. The print is still there, but [[src/game.rs#draw-page]] shows nothing for a whole moth, as there never was one for more than an instant.

One of the game's own tests minds as well: `one_cannot_get_stuck` now stops with "the moth cannot be freed" (tried). It is the solver that's behind the times: [[src/world.rs#gather]] walks to keys and not to moths. To finish the change, send it to moths too.

## modify-hint
kind: activity modify investigate
about: [[src/world.rs#solve]]
sandbox: yes
up: fb91496c

**Mend a real fault.** On page 4, ask for a hint and fold at once, while it still says "THINKING...". When the paper has landed, the hint tells you to make the fold you have just made ([[src/game.rs#hint]]).

Find out why, and make sure that a hint is never about a world that is gone.

### hints
1. The thread has a *copy*. What does the game do when it folds, so that an old hint isn't shown? What does it forget?
2. A `JoinHandle` that is dropped doesn't stop its thread. It only means that nobody will ask for the result.

### check
```
node red/activities/checks/hint.js
```

### answer
Starting to fold clears `hint`, the last answer, but leaves `help`, the question still being thought about. The answer then comes in as if nothing had happened. It is enough to forget the question too, in both places in `src/game.rs` where the paper starts to move. In `fold`:

```rust
self.go(Doing::Folding, PI, 1.15);
self.hint = None;
self.help = None;
```

and the same after `self.hint = None;` in `unfold`.

That leaves "THINKING..." on the strip, for an answer that will never come. Better still is to ask again when the paper has landed. You need to remember that a question was open: `let asked = self.help.take().is_some();`, kept in a field, and `self.ask()` in [[src/game.rs#land]].

The general lesson: work on a snapshot in another thread always comes back late. Whoever takes the answer must know if the question is still the right one.

## make-page
kind: activity make
about: [[src/pages.rs#pages]]
sandbox: yes
up: f90b405c

**Make a first page of your own that takes two folds.** Change the first of the `PAGES` in `src/pages.rs`, so that the crane can't be reached with one move but can with two.

Then tell the game's own test that two is what you want: in [[src/world.rs#tests]], change `[1, 3, 3, 6]` to `[2, 3, 3, 6]`. The solver decides whether you're right. The other tests hold for your page too: one mustn't be able to get stuck, and there must be a moth that can be freed.

Draw it on squared paper first and fold it. Really.

### hints
1. The page as it is needs the crease y = 6, to cross the river. What if the crane weren't in sight even after crossing?
2. Paper has a back. What is printed on the back of the *nearest* row comes into view when that row is folded over.
3. Add a second crease. Make sure that folding only the second one doesn't also make a way across.

### check
```
node red/activities/checks/page.js
```

### answer
One that works. The seal is on the back of the nearest row, and a second crease, y = 1, folds that row up into view. The river goes on over the back of that row, so the row isn't a way across by itself.

```rust
Page {
    front: [
        "....~~..", "....~~..", "....~~..", "....~~..", "....~~..", "....~~..", "....~~..",
        "....~~..",
    ],
    back: [
        "........", "........", "........", "........", "........", "........", "........",
        "....~~S.",
    ],
    creases: &[[0.0, 1.0, 6.0], [0.0, 1.0, 1.0]],
    start: [1, 1],
    halves: &[half(Moth, true, [1, 3], 0), half(Moth, false, [1, 7], 0)],
},
```

Things to try from here: a page with a bridge as the only way, or one where the order of two folds matters. Making pages by hand is slow. The author let the computer make many and kept the good ones ([[src/pages.rs#file]]).

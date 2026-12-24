Activities for seasons, roughly in the order of [[path:how-seasons-works]]: *predict* and *trace* first, then *explain*, then *modify* and *make*.

## trace-season
kind: activity trace
about: [[rules/seasons.grg#season-fn]]
up: 251ba0ef

It is year 0.25. Work out `spring`, `summer`, `autumn` and `winter` for two plots, with `season(phase, height)` and the four heights 0.125, 0.375, 0.625 and 0.875:
1. one in the south-west, with `lag` 0;
2. one in the far north-east, with `lag` 0.27.

Use turns, not radians: the cosine of an eighth of a turn is 0.71, and of a quarter of a turn or more it's 0 or less. Then look at the first picture of [[demo:a-year-from-one-spot]], taken a little later and looking about north. Which side of it is further on in the year?

### hints
What counts is how far the phase is from each height. The cosine doesn't mind whole turns: a phase of -0.02 is as good as 0.98.

### answer
1. Phase 0.25 is an eighth from spring's height and an eighth from summer's: **0.71, 0.71, 0, 0**.
2. The phase is 0.25 - 0.27 = -0.02. From spring it's 0.145 away: cos is **0.61**. From winter, at 0.875, which is the same as -0.125, it's 0.105 away: **0.79**. Summer and autumn are 0.

So at one moment one end of the island is going into summer and the other is still more in winter than in spring. In the picture the ground is yellowing on the left, in the west, and fresh green on the right. The tempting mistake is to give up at a negative phase, or to wrap it by hand. The cosine does that ([[concept:season-by-place]]).

## trace-lamp-light
kind: activity trace
about: [[rules/seasons.grg#shine]]
up: dca86449

A lamp stands on whole ground, far from any other. Leave out the sun. How much light does each plot get from it: its own, the 6 around it, and the 12 around those? Draw the hexagons, and count *matches* of each rule.

### hints
ShineFar matches a lamp and a way of two steps, `p` to `q` to `r`. How many different `q` lead to the same `r`?

### answer
- Its own plot: **1.0**.
- The 6 around: **0.6**.
- Of the 12 two steps off, 6 lie straight out and have one way there: **0.15**. The 6 in between have two: **0.30**.

These are the values measured on the island after one tick.

Most people say 0.15 for all twelve, reading the rule as "each plot two steps away". But `[ShineFar]` rewrites every *match*, and a match includes the `q` in the middle ([[winter:concept:all-bracket]]). The `negative` is needed for the same reason: neighbours of the lamp can be reached in two steps as well.

## predict-length
kind: activity predict
about: [[src/main.rs#report]]
up: 80e8f07a

`--length` says how many seconds a year has, 240 as a rule. You let one year pass at `--length 240` and one at `--length 60`. Predict for the second: will about as many seams have broken by the end of the year? Will plants float?

Then run both and compare the columns `rift` and `float`:

```
cargo run --release -p seasons -- years 1
cargo run --release -p seasons -- years 1 --length 60
```

### hints
Find something in [[rules/seasons.grg]] that depends on `::seconds`. How many things are there?

### answer
Near year 1 it's **over 1,200 rifts against none**, and in the short year **nothing ever floats**. The plants there also live through the winter: 38 of them, for want of time to die.

Only two rules use `::seconds`: Tick, to move the year on, and Rot. Everything else goes by so much a *tick*, and the short year has 600 ticks instead of 2,400 ([[concept:rates-per-tick]]). It's natural to take `--length` for a speed. Holding T is that: more ticks a second, and the same year.

(`Begin` also takes the length, only to store it.)

## predict-water
kind: activity predict
about: [[rules/seasons.grg#weather]]
up: bc0d6c61

At the start all the water, about 541 units, is in the ground. Predict where most of it is (ground, sky or mirror)
1. at year 0.72, in autumn;
2. at year 0.97, in winter;
3. at year 1.34, in the next spring to summer.

Then run `cargo run --release -p seasons -- years 2` and read the columns `sky`, `mirror` and `water`. The last is a mean, so multiply it by 901.

### answer
1. In the **sky**: 390, with 5 in the mirror and 0.16 × 901 = 144 in the ground.
2. In the **mirror**: 449, with 35 in the sky and about 54 in the ground.
3. In the **ground** again: 0.57 × 901 = 514.

Each adds up to about 541. The surprise is usually the first: nothing on the screen says that the air is full of water in autumn. But it has to be, for winter to have something to bring down ([[concept:closed-water]]). It's also why the ground is driest, and cracks, just then.

## predict-still
kind: activity predict
about: [[src/game.rs#sinking]]
demo: [[demo:into-the-mirror]]
up: 9ba42fe5

In winter you walk out onto the mirror, stop, and take your hands off the keys. What happens to you in the next ten seconds, and where are you at the end?

Decide, then play [[demo:into-the-mirror]].

### answer
You sink, 0.45 metres a second. After 1.6 metres, 3.6 seconds, the mirror lets go. You fall to -22, are put at +34 above the nearest land, and come down out of the sky, on the island or on the mirror over it.

It isn't a death, and nothing is lost. The sky and the abyss are one place ([[src/game.rs#travel]]). If you keep moving, at 1 metre a second or more, you don't sink at all.

## explain-check-again
kind: activity explain
about: [[rules/seasons.grg#gather]]
up: 74e6121f

Gather has two `negative` blocks that say "neither place has a fold yet". Then it calls Bring, which has the same two again. In two or three sentences of your own: why isn't once enough? What would happen on an island with three lamps, all on hot ground and far apart, if Gather made the edge itself?

Then ask the tutor to check your explanation.

### hints
How many matches does `[Gather]` have with three hot lamps, and when are they found?

### answer
`[Gather]` finds all its matches before it changes anything. With three lamps there are six: three pairs, each both ways round. At that moment no fold exists, so all six pass the `negative`. If Gather made the edge, there would be six folds at once, two between each pair of places. Bring runs after each rewrite and sees the folds made so far. The first pair gets its fold and the other five are refused.

This is [[concept:check-again]]. Now look for a place where it's missing: [[activity:modify-fork]].

## parsons-lift-off
kind: activity parsons
about: [[rules/seasons.grg#lift-off]]
up: ef1a1ab5

Put these lines in order to make LiftOff: a rooted plant that is pulled up hard enough comes loose from its plot, and hangs from it by a tether. One line doesn't belong.

### lines
```
rule LiftOff {
    n:Plant -r:Rooted-> p:Plot;
    if { n.lift > 0.35; }
    modify {
        n -:Tether<r>-> p;
        eval { p.roots = p.roots - 1; n.speed = 0.02; }
    }
}
        n -:Tether-> p;  //! distractor
```

### answer
The distractor *adds* a tether and leaves the root. `modify` keeps whatever it doesn't mention. The plant would be rooted and floating at once, and as it's still rooted, the rule would match again on the next tick, and add another tether.

`Tether<r>` turns the edge `r` into a tether ([[winter:concept:retype]]). `p.roots` has to be counted down by hand, because it's just a number that somebody chose to keep ([[rules/seasons.gm#plot]]).

## modify-seed
kind: activity modify
about: [[rules/seasons.grg#plant-seed]]
sandbox: yes
up: d6a5a59d

**A seed you have carried for more than 1.1 years vanishes as soon as you plant it. Cure that.** Seeds left lying on the ground for that long should still rot.

You work in a sandbox, so the real game isn't changed. First find out why it happens: which rule deletes the seed, and what did it look at? Then press **Check**.

### hints
Follow `age` through Wait and Rot ([[rules/seasons.grg#wake]]). Which of the two asks whether the seed is on a plot?

### check
```
node red/activities/checks/rules.js seed
```

### answer
Wait ages every seed, also in your hand. Rot only looks at seeds on a plot. So the old seed is safe until the moment it's planted. Two cures, both of which pass:
- in PlantSeed, `eval { s.wait = 1.0; s.age = 0.0; }`: planting starts it afresh;
- `rule Wait { s:Seed -:On-> :Plot; ... }`: a seed doesn't age while it's carried.

They aren't the same. With the first, picking a seed up and planting it again makes any seed new. With the second, one that was nearly gone still is. Which do you want?

## modify-fork
kind: activity modify investigate
about: [[rules/seasons.grg#fork]]
sandbox: yes
up: 3c37a811

**Large plants drop dead. Find out why, and cure it.** A plant with plenty of sap reaches 8 parts, and in the next tick it's gone.

Before you change anything, follow it through one tick on paper. The plant has sap 0.95 and two tips at depth 4, both of size 0.7. What do `[Fork]` and then `[Wither]` do?

Then change the rules in your sandbox and press **Check**. It feeds every plant a little sap for a quarter of a year. None may die, and some must grow past 8 parts.

### hints
1. How many matches does Fork have for this plant, and when is `n.sap > 0.9` looked at?
2. Another pair of rules in the same file had this trouble and got over it: [[concept:check-again]].
3. If plants of 12 parts die now, you're halfway. Which other rule spends sap for each tip?

### check
```
node red/activities/checks/rules.js fork
```

### answer
Both tips match, since both are looked at while the sap is 0.95. Each takes 0.5, which leaves -0.05, and Wither, last in the tick, takes the plant away.

One cure looks again before spending:

```
rule Fork {
    t:Tip -:Of-> n:Plant;
    if { t.size > 0.6 && n.sap > 0.9 && n.parts < 26 && t.depth % 3 == 1; }
    modify { --- exec(Split(t, n)); }
}
rule Split(t:Tip, n:Plant) {
    if { n.sap > 0.9; }
    modify { ...what Fork did before... }
}
```

The other is to ask for more than all tips together can spend: `n.sap > 1.0` in Fork, for two tips. But then the four tips after that die of Lengthen, which also asks too little (0.7 for up to 4 × 0.25), so that needs `> 1.0` as well. The first cure passes with Fork alone. All of these were run. In the unchanged rules 44 plants died in the check, and with a cure the largest have 16 parts, all that the depths allow.

Lengthen can kill in the same way in the first cure too, though none did in the check. Guard it likewise if you want to be thorough.

Run `cargo test --release two_years` in the sandbox after pressing Check. With Fork alone cured it still passes, because no plant on that small island forks with too little sap for all its tips. Change Lengthen as well and it fails, and rightly: its expected text came from the old rules ([[rules/check.grg#file]]).

## make-stitch
kind: activity make
about: [[rules/seasons.grg#widen]]
sandbox: yes
up: c27686fa

**Give the player a way to mend the ground: spend one carried seed to close one rift at the plot in front of you.**

Write the rule first, as `rule Stitch(w:Walker, p:Plot)`, and get the check to pass. It tries your rule in *autumn*, looks one tick later, and also makes sure that nothing happens without a seed. Then add a button for it, and ask the tutor to review the whole.

### hints
1. PlantSeed shows how a rule finds a carried seed, Heal how a rift is closed.
2. If the check says the rift is still there one tick later, look at the order of Widen and Heal in [[rules/seasons.grg#tick]].
3. For the button: a name in [[src/game.rs#bindings]], and a few lines like those for `plant` in [[src/game.rs#act]]. Which pad button is free?

### check
```
node red/activities/checks/rules.js stitch
```

### answer
One rule that passes:

```
rule Stitch(w:Walker, p:Plot) {
    w -:Carries-> s:Seed;
    p <-r:Rift-> q:Plot;
    modify {
        delete(s);
        p <-j:Joined<r>-> q;
        eval { j.gap = 0.0; j.strain = 0.0; }
    }
}
```

The tempting short version sets `r.gap = 0.0` and leaves the rest to Heal. It matches, it takes your seed, and the rift stays: Widen comes before Heal, and in autumn it has already opened the rift again. So the rule has to change the class of the edge itself.

In Rust: `.action("mend", &[key(KeyCode::KeyR), pad(PadButton::LeftTrigger)])`, and in `act`, if it's pressed and `carried_seeds > 0`, take `self.spot()` and call `self.change("Stitch", plot)`. Add the key to the text in [[src/main.rs#help]]. This was built and played with a script: the seed was gone afterwards.

Worth talking over with the tutor: which rift is closed if there are several? And should you be able to see what the button will do ([[src/game.rs#marks]])?

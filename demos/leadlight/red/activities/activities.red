Activities for Leadlight, roughly in the order of [[path:how-leadlight-works]]. They follow PRIMM: *predict* before reading or running, *run* to check, *investigate*, *modify* working code, then *make* something new.

## predict-crack
kind: activity predict
about: [[rules/leadlight.grg#unmix]]
demo: [[demo:first-light]]
up: c0d5ff31

You are in a **green** pane and face straight **up**. You press the crack button.

1. Which side of the crack is yellow, and which is blue?
2. The same in a **violet** pane, facing straight **down**. Which side is red, as *seen on the screen*?
3. On the tick of the crack, before you move, what colour are you in case 1?

### hints
`off` is positive to the **right** of the way you face ([[rules/leadlight.grg#off-along]]). Which of `p` and `q` gets `low`, and which of them is on the right?

### answer
1. **Left yellow, right blue.** The left part stays `p` and gets `low`, which for green is 2, yellow. The new pane `q` gets the rest: 6 - 2 = 4, blue.
2. **Red on the right of the screen.** Red is `low`, so it's on *your* left, and when you face down your left is the right of the screen.
3. **Yellow**, nearly always. The chip you are in keeps its node and stays in `p`, and `Dye` runs straight afterwards. (Only if the line passes so close to the edge of your chip that it isn't cut can the whole chip go to the right: [[rules/leadlight.grg#crack]].) On the next tick you may be found on the other side, since you stand exactly on the line ([[src/game.rs#act]]).

So by turning round before you crack, you choose which side gets which colour.

## trace-run
kind: activity trace
about: [[rules/leadlight.grg#run]]
up: ad0797bc

A crack is struck in the middle of a large field of `Loose` glass, with no small chips. Follow `left` through `Strike`, `Land`, `Race` and `Run`, for one of the two tips.

1. What is `left` when the tip has landed at the edge of your own pane?
2. How many more panes does this tip cut?
3. How many panes are cut at most, by both tips, with your own?
4. How long does it take, at 30 rule ticks a second?
5. What if the third pane on the way is `Lit`?

### answer
1. **8.** `Strike` sets 9, and `Land` takes one off, in your own pane too.
2. **8.** `Run` needs `left > 0`, and each run lands once: 8, 7, ... 1, and then 0 stops it.
3. **17**: 8 + 1 + 8.
4. Your own pane is cut at once. Then one pane a tick makes 8 ticks, about **0.27 seconds**. In the ninth, `Run` fails and `Stop` deletes the tip.
5. `Run` asks for `p:Loose`, so it finds no match, and this tip has cut only 2. The other one isn't affected.

The most found in 1,536 trial cracks was 17.

## trace-mixed
kind: activity trace
about: [[rules/leadlight.grg#mixed]]
up: f43bbbde

Fill in what you become. Write - where the glass will not melt.

| you | into yellow (2) | into blue (4) | into orange (3) | into violet (5) |
|---|---|---|---|---|
| red (1) | ? | ? | ? | ? |
| green (6) | ? | ? | ? | ? |
| clear (0) | ? | ? | ? | ? |

Then: you are green and need red. What is the smallest number of buttons to press, and which?

### answer
| you | into yellow (2) | into blue (4) | into orange (3) | into violet (5) |
|---|---|---|---|---|
| red (1) | 3, orange | 5, violet | 3, orange | 5, violet |
| green (6) | 6, green | 6, green | - | - |
| clear (0) | 2, yellow | 4, blue | 3, orange | 5, violet |

**Two**: let your pane fall, and melt into red. No crack helps, as green has no red in it. If there is no red glass near, as in the sea, melt into violet instead and then crack it: three.

## parsons-melt
kind: activity parsons
about: [[rules/leadlight.grg#melt]]
up: 80f29e04

Put these lines in order to make the rule `Melt`: the lead between two panes runs out, and they become one pane with a mixed colour. One line doesn't belong.

### lines
```
rule Melt(w:You, a:Loose, b:Loose) {
    if { mixed(w.hue, b.hue) != 7; }
    modify {
        ---
        eval { w.hue = mixed(w.hue, b.hue); a.hue = w.hue; ::melts = ::melts + 1; }
        exec([Loosen(a, b)] ;> [Pour(a, b)] ;> Empty(b));
    }
}
        exec([Pour(a, b)] ;> [Loosen(a, b)] ;> Empty(b));  //! distractor
```

### answer
The distractor pours first. Then all chips are in `a`, `Loosen` looks for lead between `a` and `b` and finds none, and the lead stays for good, in the middle of one pane. Nothing reports an error: the rule matches, and you change colour as you should. Tried: after such a melt there is no `Drip`, and never a `Weld`.

## explain-sparks
kind: activity explain
about: [[rules/leadlight.grg#catch]]
up: 917b649c

It would be shorter to have no sparks, and write the rule as "a `Dark` pane of a shape that is done, next to a `Lit` pane, becomes `Lit`", still called as `Catch*` in `Tick`.

Explain in three or four sentences what would be different: what you would *see*, and what it would *cost*. Then ask the tutor to check your explanation.

### hints
What does `*` do when each step makes a new match possible? And in a finished window, how many `Lit` panes have to be looked at in every tick?

### answer
You would see no wave: `Catch*` goes on until nothing matches, and each pane that is lit makes its neighbours match, so the whole figure would light in a single tick. A spark has to be 3 ticks old before it passes light on, and one made in this tick isn't, which is what gives light a speed.

It would also cost more. A search would start from all `Lit` panes, or all `Dark` ones, 30 times a second for the rest of the game. Sparks are only at the edge of the wave, and when it's over there are none, so the search ends at once.

A good answer may add a third thing: a spark that goes out is also the *moment* at which the pane is cut finer ([[rules/leadlight.grg#fade]]).

## predict-gap
kind: activity predict
about: [[rules/leadlight.grg#drop]]
up: 8a41ec05

You are in a yellow pane and let it fall. You stay in the hole and don't touch anything for 20 seconds. New glass comes after 14.

1. After the 20 seconds, what class has the pane, and what colour are you?
2. Now you melt into the blue pane ahead, from the hole. What colour are you, and what class has the pane you are in, one rule tick later?

### hints
Look at the `negative` in `Mend`. For the second, which rule deals with a `Gap` whose `hue` isn't 0?

### answer
1. Still a **`Gap`**, and you are still **clear**. `Mend` refuses while you are in it. It would be mended in the first tick after you left.
2. **Blue**, in **`Loose`** glass. `Gap` extends `Loose`, so `Melt` accepts it; `mixed(0, 4)` is 4; and `Settle` turns a gap with a colour into plain glass at the next tick. The yellow in `was` is forgotten.

## predict-leak
kind: activity predict investigate
about: [[rules/leadlight.grg#leak]]
up: a01c0366

At the start, the whale has 32 loose neighbours, and the tree, if its part were open, would have 1. Both get a try at `Leak` every 50 ticks, with `random() < 0.15` in the pattern.

How often does a try succeed, for each of them? Choose, and say why:
- **a.** about 15% for both
- **b.** about 99% for the whale (1 - 0.85³²), 15% for the tree

### answer
**a.** In 1,000 tries each, with the same seeds, both leaked exactly 166 times. A shape with no loose neighbours never did.

The condition `random() < 0.15` says nothing about any node in the pattern, so the engine tests it **once, before the search** ([[winter:crates/winter-graph/src/plan.rs#random-once]]). If it fails, no neighbour is looked at.

To give each neighbour a chance of its own, make the choice in a rule that is called for each one. That's what `Stroll` and `Wander` do for glints ([[rules/leadlight.grg#stroll]]).

## predict-remade
kind: activity predict
about: [[src/glaze.rs#update]]
up: bdcda37c

There are 2,038 sides in the window at the start. `Glaze::update` counts how many it makes again. Guess the number for each frame:

1. the very first;
2. one in which you fly about but do nothing;
3. one just after a crack through a pane of one or two chips;
4. one half a second later, when nothing else has happened. (Is it 0?)

### hints
For 3: which *nodes* did the crack change? When a chip changes, all its sides are made again. For 4: read [[rules/leadlight.grg#cool]].

### answer
1. **All 2,038.** `seen` starts as an empty graph, so everything is new.
2. **0.** You are a node with a colour and an edge, and none of that is drawn from the graph here.
3. **About 20** (21 in the one measured): the sides of the chips on both sides of the cut and next to it.
4. **Not 0 but a few**, in each frame that follows a rule tick: 5 in the one measured, and 4 to 10 in eight others, more the further the crack ran. The new lead is still hot, and its `heat` goes down in every tick, so it is drawn a little darker each time. After 1.2 seconds it is 0 again.

## modify-hot
kind: activity modify
about: [[rules/leadlight.grg#cut-chip]]
sandbox: yes
up: 8895c885

**Give players more time: let a crack stay hot for 3 seconds instead of 1.2.**

You work in a sandbox, a copy of the game made for this activity. The rules are in `rules/leadlight.grg`. Think first: how many rule ticks are 3 seconds? And is there only *one* place where new lead gets its heat?

Then press **Check**. It plays the game three times: cracks a green pane, waits 0.5, 2.5 and 3.5 seconds, steps to the left, and looks at what colour you are.

Afterwards, look at a hot crack in the game. It should glow in full for longer before it starts to fade. Why? Look in [[src/glaze.rs#make]].

### hints
`Tick` runs 30 times a second. Search the rules for `36`.

### check
```
node red/activities/checks/hot.js
```

### answer
3 × 30 = **90**, in `w:Hot@(heat=36)` in `CutChip` **and** in `h.heat = 36` in `Border`. The check only cuts glass, so it passes with the first alone. Without the second, a crack that runs along an old weld would still go cold after 1.2 seconds while the rest of it glows.

The glow is `heat / 36`, and never more than 1. So it is at its brightest until the heat is down to 36, and then fades as before. To have it fade all the way, change that 36 as well: the same number in three places, two in the rules and one in Rust.

## make-solder
kind: activity make
about: [[src/game.rs#act]]
sandbox: yes
up: ff55eacd

**Add an ability: solder.** While a crack beside you is still hot, a new button closes it again: the pane across it and yours become one, with their colours mixed. When the lead is cold, the button does nothing.

Name the action `solder`, so that the check can press it. Plan before you write:
- which part is a *rule*, and what does Rust have to do?
- which rule does most of this already?
- where else must a new action be added? ([[src/game.rs#bindings]])

### hints
A rule can call another one: `exec(Melt(w, a, b));`. What you need is a pattern that finds `b`: from you to your chip, over a `Hot` side, to a chip in another pane. If two names in a pattern can't be the same node, what happens in a pane of one chip?

### check
```
node red/activities/checks/solder.js
```

### answer
One way that works. In the rules:

```
rule Solder(w:You) {
    w -:At-> c:Chip -:In-> a:Loose;
    c <-:Rim- :Hot -:Rim-> :Chip -:In-> b:Loose;
    if { mixed(w.hue, b.hue) != 7; }
    modify { --- exec(Melt(w, a, b)); }
}
```

In `act`, before the branch for `"fall"`:

```
} else if tick.input.pressed("solder") {
    self.world.apply("Solder", &[you]);
```

In `bindings`: `.action("solder", &[key(KeyCode::KeyX), pad(PadButton::East)])`.

Your chip is `c` in both lines. Had you written a second, unnamed `:Chip` for your side of the lead, it would have to be a *different* chip from `c` ([[winter:concept:isomorphic]]), and the rule could never match in a pane of one chip. The check doesn't find that mistake, as its pane has two.

`Melt` deletes `b`, and `self.ahead` may be `b`. Until the next tick `ahead` then names a pane that is gone. The text asks for that before it reads the pane ([[src/game.rs#stale-ahead]]), and anything you add that uses `ahead` after your rule has to do the same.

Activities about Downstroke, roughly in the order of [[path:how-downstroke-works]].

Three of the predictions can be watched as they happen. Open a sandbox from [[#modify-geese]] and run `node red/activities/checks/check.js` there, followed by `culms`, `river` or `birds`. Predict first.

## predict-culms
kind: activity predict
about: [[rules/downstroke.grg#lengthen]]
concepts: eval
up: 0dd6af57

A stand of bamboo is planted with one culm and `want` 10. All culms have `born` set to the tick they appear in. Each tick, `[Lengthen]` runs once:

```grgen
if { c.n == b.has - 1 && b.has < b.want && !b.held && ::tick - c.born > 1; }
```

How many culms are there after ticks 1, 2, 3, 4 and 5? In which tick does the tenth appear?

### hints
A culm that is born in tick 2: what is `::tick - c.born` in tick 3, and in tick 4? And can `[Lengthen]`, in one tick, match a culm that it has just made?

### answer
**1, 2, 2, 3, 3.** The tenth comes in tick 18.

The first was born in tick 0. In tick 1 the difference is 1, which isn't more than 1. In tick 2 it is, so one more. From then on it's one every two ticks: nine more culms, 18 ticks, 1.8 seconds.

The brackets don't make it grow faster. `[R]` finds all matches first and then rewrites them, so a new culm is seen in the next tick at the earliest ([[winter:concept:all-bracket]]). And it couldn't match anyway, being just born.

*Watch it:* `check.js culms`.

## trace-river
kind: activity trace
about: [[rules/downstroke.grg#run]]
concepts: alternative
up: 1e03cc90

You paint a low wave on this ground and lift the brush. The river starts as one `Water` at x = 39, in no `On` relation to any ground, and with `way = 1`.

| x | 37.88 | 38.91 | 39.94 | 40.97 | 42.00 (a brink, the drop is ahead) |
|---|---|---|---|---|---|
| height | 2.61 | 2.38 | 2.53 | 2.50 | 2.29 |

There's no ground below the gap. Go through [[rules/downstroke.grg#run]] and write down each step: which of the six rules matches, and where the new piece of water is.

Then do the same with `way = -1`, painted from left to right. Where does that river end?

### hints
1. The first step isn't `Along`. Look at what `Along` needs of `w`.
2. At the brink, `Along` and `Down` are asked first. Why do they fail there?
3. For the second river, work out `2.38 + 0.22`.

### answer
With `way = 1`:

| Rule | New water at |
|---|---|
| `Drop` | 38.91, 2.38: the first isn't on any ground yet, and this one is within 0.75 |
| `Along` | 39.94, 2.53: 0.15 higher, and 0.22 is allowed |
| `Along` | 40.97, 2.50 |
| `Along` | 42.00, 2.29 |
| `Over` | 42.55, 0.79: no ground ahead, and what lies behind is higher |
| `Plunge` | 42.65, -7.50, and it stands still |

`Drop` is tried before `Plunge`. The brink itself would be near enough, but this river is already on it.

With `way = -1` it's `Drop` to 38.91, and then **it stays there**. The ground behind is at 2.61, more than 2.60, so `Along` fails. `Down` wants something lower, on either side, and there is nothing. So `Pool`. A few hundredths decide between a waterfall and a pond.

*Watch it:* `check.js river`.

## predict-gap
kind: activity predict
about: [[rules/downstroke.grg#land]]
demo: [[demo:drinking-bridge]]
up: 896a2887

The first gap is about 5.5 wide and the second 10. A culm is a little over 1 long. A painted stroke gives 8 to 10 culms, and bamboo that has drunk has 7 more.

For each of the two gaps, say which of 8, 9, 10 and 17 culms will make a bridge: always, sometimes or never. Bamboo grows from the edge.

Then: why isn't a stand of 10 enough for a gap of 10?

### hints
The tip doesn't have to touch. How near is near enough in `Land`? And what shape does the stalk have by then: is it a straight line?

### answer
Tried on 40 different scrolls each:

| Culms | 5.5 wide | 10 wide |
|---|---|---|
| 8, 9, 10 | 40 of 40 | 0 of 40 |
| 17 | 40 of 40 | 40 of 40 |

So there is no luck in it, though lengths and twists are random. The design leaves a margin on both sides. In between there is luck: 11 culms never crossed the second gap, 12 did on 24 of the 40 scrolls, and 13 on 39.

Ten culms are only a little over 9 long, as the first is just the foot. And they stand as an *arch*. The foot stays nearly upright and only the top bends, so the tip comes down far short of 10 away. The 1.55 that `Land` allows doesn't make up for that.

## parsons-feed
kind: activity parsons
about: [[rules/downstroke.grg#drink]]
concepts: check-again negative
up: 13b4c687

`[Drink]` calls `Feed(b, w)` for each piece of water near a stand of bamboo, and a river has several. Put `Feed` together so that the bamboo drinks **once**, and then wants seven more culms. One line doesn't belong.

### lines
```
rule Feed(b:Bamboo, w:Water) {
    negative { b -:Drinks-> :Water; }
    negative { b -:Drinks-> w; }  //! distractor
    modify {
        b -:Drinks-> w;
        eval { b.want = b.want + 7; b.bow = b.bow * 0.4; }
    }
}
```

### answer
The distractor asks "has it drunk from *this* piece of water?". That's false for each piece in turn. With six pieces near, a stand of 8 wanted 8 + 6 × 7 = 50 culms instead of 15 (run).

`:Water` without a name means *any* water. `Drink` asks the same already, but for all matches at once, before the first has drunk: [[concept:check-again]].

## explain-forget
kind: activity explain
about: [[rules/downstroke.grg#look]]
concepts: furthest-ahead
up: c6caa329

A bridge of bamboo crosses the first gap, and you wash it away. Suppose `Wash` didn't call `[Forget]`:

```grgen
exec(Remove(s));
```

`[Look]*` still runs in every tick. What is `ahead` now on your side of the gap: 14, where the ground ends, or 31, the end of the far bank? Why? Name one thing the player would notice.

Then ask the tutor to check your explanation.

### hints
When exactly does `Look` change a number, and in which direction?

### answer
**It stays 31, for ever.** `Look` only acts where the next place has a *greater* number, so numbers go up and never down. The far bank's 31 was handed back over the bridge and has been written into every place on this side. Taking away the way takes away the reason, but not the number. Run both ways: without `[Forget]` it is still 31 on the ground by the gap, and with it 14 again after one tick.

The player notices that **the advice for this gap doesn't come back**. It is chosen by `ahead` ([[src/game.rs#advice]]), and with 31 the game believes the gap has been crossed. It goes on with advice about the mountain instead.

`Forget` throws away everything that was worked out and lets `Look` start afresh. That's simpler than finding out which numbers depended on the bridge, and at this size it costs nothing you'd notice.

## predict-tufts
kind: activity predict
about: [[rules/downstroke.grg#dress]]
concepts: one-coin random
up: 9f97f110

There are 88 pieces of ground. `[Dress]` runs once, on a new scroll:

```grgen
rule Dress {
    g:Ground;
    if { random() < 0.5; }
    modify { t:Tuft -:On-> g; ... }
}
```

About how many tufts of grass do you expect? Write down a number for each of six scrolls. Then look at the answer.

### hints
When is a condition checked: before or after a `g` has been picked? What if it doesn't mention `g`?

### answer
On scrolls 1 to 6: **0, 0, 88, 88, 88, 0.** Not one is near 44.

The condition mentions nothing that has to be found, so the engine asks it once, before it begins to look: one toss for the whole `[Dress]` ([[concept:one-coin]]). It's an optimisation that is right for any condition except one with chance in it, and here it gives something nobody meant (inferred). [[activity:modify-tufts]] puts it right.

## modify-tufts
kind: activity modify
about: [[rules/downstroke.grg#dress]]
concepts: one-coin random
sandbox: yes
up: 9f97f110

**Give each piece of ground its own chance of grass.** About half of the 88 should have a tuft, on every scroll.

You work in a sandbox, a copy made for this activity. One small change in `Dress`, in `rules/downstroke.grg`, is enough. Then press **Check**, which counts the tufts on six scrolls. The first run also builds the game, so it takes longer.

### hints
1. The toss has to come *after* `g` was found. What makes the engine wait?
2. A condition is asked as soon as all it mentions is known. Mention `g`, without changing the number.

### check
```
node red/activities/checks/check.js tufts
```

### answer
```grgen
if { random() < 0.5 + 0.0 * g.x; }
```

`g.x` is known only once there is a `g`. This gave 37, 46, 43, 41, 49 and 45 tufts. It's a trick, so in real code it deserves a comment.

There are other ways: call a rule for each piece of ground with `exec` and toss there, or keep the toss in an `eval`, which does run for each match, and only draw some of the tufts.

## count-birds
kind: activity trace
about: [[rules/downstroke.grg#other-birds]]
concepts: seven-birds negative
up: 63d22981

You painted a river, bamboo beside it that has drunk and become a bridge, a mountain with several pines, and a moon. Then you wait for two minutes.

Go through the `negative` patterns in [[rules/downstroke.grg#cranes]] and [[rules/downstroke.grg#other-birds]]. How many birds of each kind are there in the end? Are there enough for the gulf?

What if you had left out the moon but built *two* such bridges, each with bamboo that drank from the same river?

### hints
For each rule ask: which node do the birds `Like`, and when does the `negative` begin to fail? Look closely at which node a crane's mate likes.

### answer
| Kind | Birds | Why no more |
|---|---|---|
| Crane | 1 + 1 | one that likes the bamboo, and a mate that likes the river |
| Magpie | 2 | one for a pine, two for a mountain |
| Swallow | 1 | one for a bridge |
| Goose | 2 | two *different* birds that like the moon make the `negative` fail |

**Seven**, and the gulf needs seven. It was the same on twelve different scrolls, with a mountain as broad as the first step.

Without the moon, with two bridges and one river, it depends on *when* you painted them:
- **ten seconds or more apart:** a crane for each bamboo, but one mate, since it is the river that a mate likes. 3 cranes, 2 magpies, 2 swallows: seven again.
- **together:** both cranes come in the same tick, and later `[Mate]` matches both of them before either mate is there. 4 cranes, so eight birds. (A few seconds apart, it can go either way.)

The second case is easy to miss in reading. `Mate` lacks the second check that `Perch` has ([[concept:check-again]]).

"Several pines" matters too. A small mountain may grow only one. Then a single magpie comes, and you're a bird short.

*Watch the first:* `check.js birds`.

## modify-geese
kind: activity modify
about: [[rules/downstroke.grg#other-birds]]
concepts: negative isomorphic
sandbox: yes
up: 9d2bcd07

**Let three geese come to the moon instead of two.** Change `Goose` in your sandbox's `rules/downstroke.grg`. Then press **Check**, which waits by the moon for a minute, on three scrolls.

There is no number 2 in that rule. Where is it?

### hints
1. The `negative` describes a picture that must *not* be found. Which picture is that now?
2. What would be found if there were three?

### check
```
node red/activities/checks/check.js geese
```

### answer
```grgen
negative { a:Bird -:Likes-> m; b:Bird -:Likes-> m; c:Bird -:Likes-> m; }
```

Two named nodes in a pattern are always two different ones ([[winter:concept:isomorphic]]), so the pattern counts. With 2 geese there's no third for `c`, the `negative` isn't found, and another comes.

Afterwards, think about the game: one of everything now gives eight birds, so you may leave one thing out.

## make-heron
kind: activity make
about: [[src/draw.rs#birds]]
concepts: seven-birds one-coin check-again
sandbox: yes
up: ed4df920

**Add a heron that comes to still water.** One heron, `kind` 5, comes to each river that ends in a pool on the ground. None comes to a waterfall or the lake. All other birds must still come as before.

Plan before you write:
1. A rule. Which nodes and edges say "a pool, on ground, that belongs to a river"? What says "not a second one"?
2. When does it run? Rules run only if [[rules/downstroke.grg#tick]] names them.
3. Who else asks about birds that like a river? Read [[rules/downstroke.grg#cranes]] again.
4. How is it drawn? Look at the last arm in [[src/draw.rs#birds]].

**Check** looks at the rules only: the pool has one heron, and bamboo beside the same river still gets both its cranes. To see it, run `node red/demos/in-sandbox.js` in the sandbox, which opens the game, and paint a low wave from left to right near the start. If it looks like a goose, step 4 isn't done.

Then ask the tutor to review it.

### hints
1. `Swallow` is a good one to start from: the same shape, and one for each bridge.
2. `w.still` is true for the last piece of water, also for one that fell off the paper. That one isn't `On` any ground. And a `Lake` is a `Water`: `Water\Lake` leaves it out.
3. If the check finds a heron but only one crane, look at `Mate`: `negative { :Bird -:Likes-> r; }` means *any* bird.

### check
```
node red/activities/checks/check.js heron
```

### answer
One way to do it. The rule, with `;> [Heron]` after `[Mate]` in `Tick`:

```grgen
rule Heron {
    w:Water\Lake -:Of-> r:River;
    w -:On-> g:Ground;
    if { w.still && random() < 0.04; }
    negative { o:Bird -:Likes-> r; if { o.kind == 5; } }
    modify { h:Bird -:Likes-> r; --- eval { h.kind = 5; h.x = w.x + 0.9; h.y = g.y; } exec(Fly(h)); }
}
```

In `Mate`, "no bird" becomes "no crane":

```grgen
negative { m:Bird -:Likes-> r; if { m.kind == 1; } }
```

In `src/draw.rs`, before the arm `(1, _)`, a smaller crane:

```rust
(5, _) if flying => draw(0.6, &|i| crane_flying(i, facing, beat, 5)),
(5, _) => draw(0.7, &|i| crane_standing(i, facing, time + bird.born)),
```

Without the change to `Mate` a heron that comes first takes the place of the second crane. The number of birds is still the same, so you might never notice. That's the danger of a `negative` that is wider than what was meant: it's right until somebody adds a case.

Washing the river away also sends the heron off, with nothing more to do: `Shoo` takes all birds that like a stroke ([[rules/downstroke.grg#wash]]).

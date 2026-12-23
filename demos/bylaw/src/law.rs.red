Notes on law.rs: writing a law down in GrGen's language.

## file
at: file
kind: overview
concepts: law-as-rule kept-twice
hash: 37dfdabba22a
up: a29a4153

The heart of bylaw, in 156 lines without a graph or an engine in sight. It knows what a law *is* ([[#law-type]]) and turns one into text three ways:
- [[#write]]: GrGen rules, for the engine to compile ([[src/world.rs#compile]]);
- [[#plain]]: a sentence, for the bottom of the screen;
- [[#motto]]: a line that looks like the rule, for the strip above an open law.

Everything here is a pure function from pictures to text, so you can try out a law by calling `write` and reading what comes back. The note on [[#rule]] has a whole example.

## kinds
at: 3-23
sym: /// What a picture can show.
kind: invariant pitfall
concepts: kept-twice
hash: a18b746f9ff1
up: f7933297

`Kind as i32` is the number stored in the graph as `Picture.of` ([[src/world.rs#new]]), and `KINDS[n]` turns it back ([[src/world.rs#law]]). So the enum and the array must be in the same order, and that is the order of the classes in [[rules/bylaw.gm#kinds]]. The compiler checks the array's length but not its order. Swap two entries and trees are read back as fire.

Add new kinds at the end. `match`es elsewhere ([[src/draw.rs#plots]], [[src/shapes.rs#icon]]) will then refuse to build until they know the new one.

## names
at: 25-50
sym: impl Kind {
kind: usage
concepts: likeness kept-twice
hash: 2c167f6cba83
up: 5b600ec6

`class` must be the class's name in the model, letter for letter. It goes into the text of rules, and [[src/world.rs#new]] looks it up. A slip shows as a panic at start-up.

`Kind::You` is the odd one: its class is `Someone`, though the picture says YOU. What that means for matching is in [[concept:likeness]].

`word` is written on the screen, so it has to be made of letters that [[src/shapes.rs#letters]] can cut: capitals, digits and some punctuation.

## law-type
at: 52-53
sym: /// Two neighbours before
kind: usage
hash: 464c6a77de50

`[a, b, c, d]` means "a beside b becomes c beside d". `law[i]` becomes `law[i + 2]`, for `i` 0 or 1. Which of the two neighbours is `a` isn't said, so [Tree, Nothing, …] and [Nothing, Tree, …] with the after-side swapped as well describe the same change. They aren't quite the same *law*, because distance is measured from `a` ([[#rule]]).

There are 7⁴ = 2,401 laws. In 49 of them the two sides are equal, and `write` returns nothing at all for those. All the others give at least one rule (counted by writing all 2,401).

## write
at: 55-89
sym: /// The rules for a law, and the one that applies them
kind: runtime subgoals
concepts: law-as-rule likeness sequence exec one-change-a-step
ask: activity:trace-write
hash: b3eedfdc8745
up: ef3b0422

Text for block `number`:
1. up to three rules, one for each way that *you* can take part: not at all (`Law3`), as the first of the two (`Law3By0`), or as the second (`Law3By1`). The last two are only written when the picture in that place is YOU;
2. one more, `Obey3`, that runs them all.

`Obey3`'s pattern is `law -:At-> :Plot`. This is where a carried law falls asleep: nothing is unloaded, the rule just doesn't match ([[concept:reach]]).

`Law3(law, now)*` means "again and again until it no longer fits". `;>` goes on to the next whatever happened. A `*` round a rule that anyone may write sounds like an endless loop. Why it isn't is the point of [[concept:one-change-a-step]].

[[src/world.rs#step]] depends on two spellings here: it applies `Obey{number}` by name, and it counts rules whose name starts with `Law`. If you rename either, change it there too.

**Pitfall:** a law with nothing to do gives an empty string, so there is no `Obey1` at the start of the game. Applying a rule that doesn't exist is an error, which is why `step` looks for the name first.

## rule
at: 91-132
sym: /// None if it would change nothing
kind: runtime invariant
concepts: law-as-rule one-change-a-step protected-ground reach retype either-direction
ask: activity:parsons-law
hash: ac01a5525787

The law that the wood starts with, as this function writes it (with `dx*dx + dz*dz` for the longer original):

```
rule Law0(law:Block, var now:int) {
    a:Tree <-:Beside-> b:Nothing;
    if { a.turn < now && b.turn < now; }
    if { dx*dx + dz*dz < law.reach * law.reach; }
    negative { :Body -:At-> b; }
    modify {
        d:Tree<b>;
        eval { d.turn = now; }
    }
}
```

Line by line, what each is for:
- **the pattern**: only the "before" half of the law. A picture that stays the same (the tree, here) is needed but not touched;
- **`turn < now`, for both**: neither has changed yet in this step. It guards `a` too, so a tree that has just grown can't seed another before the next step. A law therefore moves one plot a step;
- **the distance**: from the block to `a` only;
- **one `negative` for each plot that changes**: nobody stands on it;
- **the retyping**, again only for what changes. A law can't make or delete a plot, because this function has no way to write that.

If you are one of the pair (`you` is `Some(i)`), that side is matched as `:You -:At-> a` with class `Plot`, and is never in `changes`.

### deeper
**Pitfall:** since distance is measured to `a`, a changed `b` can be up to 2 further away than the reach. In the first step after turning the wood's law, with a reach of 2.6, trees up to 4.0 away vanish (measured). When both pictures are of the same kind either plot may be `a`, so this holds for both.

## plain
at: 134-141
sym: /// What a law says, in words.
kind: usage
hash: 0790d25ba201
up: cd9d9e67

The sentence for people. It compares whole sides, so TREE BESIDE NOTHING BECOMES NOTHING BESIDE TREE counts as a change, as it does in [[#rule]] (both plots are retyped). Shown by [[src/game.rs#text]].

## motto
at: 143-156
sym: /// The heart of the rule
kind: purpose pitfall
concepts: law-as-rule
hash: f990f2539230
up: aaf538d8

"Short enough to be read on the block." It is written separately from [[#rule]] and isn't a piece of its output. So it can't be pasted into a rule file: it's in capitals, leaves out both conditions and the `negative`, and calls you YOU where the real rule says `Someone` or `Plot`. If you change what `rule` writes, this doesn't follow by itself.

Drawn by [[src/draw.rs#sign]], which shows ASLEEP IN YOUR HANDS instead for a law you carry.

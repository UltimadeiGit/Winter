Activities about Winter's rules and the engine under them, roughly in the order of [[path:how-rules-run]]. For making a game with it, see the activities of the demos and the engine's other path.

Run everything from the root of the repository. `winter` below stands for `cargo run -q --release -p winter-cli --`. So `winter graph FILE Setup All` applies the rules `Setup` and `All` once each to a new graph, and says how many nodes and edges there are after each. The rule files are in `red/activities/rules`, and are about balls with a number `n`, and ropes between them.

There is no sandbox for these, as copying the whole repository is slow and rarely needed. Where you change something, the task says where to put your copy.

## trace-order
kind: activity trace
about: [[crates/winter-graph/src/engine.rs#apply]]
up: d66119e0

There are three balls, made in the order 1, 2, 3. `Pick` and `Other` both match any ball and print its number. `Every` runs `[Pick]`. Here is what is applied:

```
winter graph red/activities/rules/order.grg Setup Pick Pick Every Other Pick
```

Write down what each of the last five prints. Then run it.

### hints
Two questions: from which end is a class read, and what is remembered from the last search? If something is, does it belong to the rule or to the balls?

### answer
| | |
|---|---|
| Pick | 3 |
| Pick | 2 |
| Every | 1, 3, 2 |
| Other | 1 |
| Pick | 3 |

The usual guess is 1 each time: the first ball made, found again and again. In fact a search reads a class from the back, so the newest comes first (until deleting has moved them about), and **a search goes on from where the last one stopped**, so that the same places are not tried over and over ([[crates/winter-graph/src/engine.rs#apply]]). After 3 comes 2.

`Every` shows both sides of that. `[Pick]` *starts* where `Pick` left off, which is why it begins with 1. It does not *move* that place, which is why `Other` gives 1 as well.

**The place belongs to the balls, not to the rule.** It is kept in the graph, with the list of all `Ball`s ([[crates/winter-graph/src/graph.rs#resume]]). So `Other`, which had never been applied, goes on from where `Pick` stopped, and moves the place for `Pick` in turn: the last one begins again at 3. If each rule had a place of its own, `Other` would have said 3 and the last `Pick` 1.

None of this is written in the rules. If your game needs a certain ball, say so in the pattern ([[concept:match-order]]).

## investigate-lonely
kind: activity investigate
about: [[crates/winter-graph/src/engine.rs#lock]]
up: 67d92b2c

A rope runs from ball 1 to ball 2. Ball 3 has none. Four rules each look for a ball `x`:

```grgen
rule A { x:Ball; negative { x -:Rope->; } ... }
rule B { x:Ball; negative { y:Ball; } ... }
rule C { x:Ball; negative { :Ball -:Rope-> :Ball; } ... }
rule D { x:Ball; negative { y:Ball; if { y.n > x.n; } } ... }
```

Say in words what each asks for, and predict which balls it finds. One of them can never find anything, in any graph. Which, and why? Check with `winter graph red/activities/rules/lonely.grg Setup All`.

### hints
What is `x` doing inside each `negative`? Where it is not mentioned, can the `negative` know about it?

### answer
- **A** finds 3 and 2: balls from which no rope leaves. 2 has a rope *coming in*, which is not asked about.
- **B** finds nothing, ever. It reads like "x is alone", with `y` as another ball. But `x` is not mentioned in the `negative`, so `y` may be `x` itself. If there is an `x`, there is a `y`.
- **C** finds nothing here, since there is a rope *somewhere*. It asks about the whole graph, not about `x`.
- **D** finds only 3, the greatest. This is B with a condition that `y` cannot meet by being `x`.

To say "another ball", tie the two together: mention `x` in the `negative`, as D does in its condition, or ask for something only another could have. [[crates/winter-graph/src/engine.rs#lock]] shows how the search decides what may be used twice.

## predict-both-cases
kind: activity predict
about: [[concept:alternative]]

Four balls have the numbers 3, 4, 6 and 7. A rule prints what is special about one:

```grgen
alternative {
    Even { if { b.n % 2 == 0; } ... }
    Three { if { b.n % 3 == 0; } ... }
}
```

`Say` applies it once; `All` runs `[Say]`. How many lines will `All` print? What will be said about 6 by `Say`, and what by `All`? Check with `winter graph red/activities/rules/cases.grg Setup Say Say Say Say All`.

### answer
`All` prints **four** lines for three balls: 4 is even, 3 is a multiple of three, and 6 is both, once for each case. 7 fits no case, so it does not match at all.

`Say` says only that 6 is even, however often it comes round to it. It takes the first case that fits.

If you said three, you were thinking of `if ... else`. An `alternative` is part of the *pattern*, and `[ ]` asks for every way to match it. Where a case has an effect, such as a reward, the player gets both. To have only one, let the cases exclude each other: `if { b.n % 3 == 0 && b.n % 2 != 0; }`.

## predict-coin
kind: activity predict
about: [[crates/winter-graph/src/plan.rs#random-once]]
up: 3a8cfece

There are 1,000 balls, each with `n = 1`. `TossHalf` runs `[Half]`, and `TossEach` runs `[Each]`:

```grgen
rule Half : (Ball) { b:Ball; if { random() < 0.5; } ... }
rule Each : (Ball) { b:Ball; if { random() < 0.5 * b.n; } ... }
```

As `b.n` is 1, both compare with 0.5. About how many balls does each take? Check with `winter graph red/activities/rules/coin.grg Setup TossHalf TossHalf TossEach TossEach --seeds 5`.

### answer
`Each` takes about 500. In five seeds I saw 478 to 539. **`Half` takes all 1,000 or none.** With seeds 3 to 5 it was 1,000 and then 0, and with seeds 1 and 2 it was 0 both times.

A condition is asked as soon as everything it mentions has been found. `random() < 0.5` mentions nothing, so it is asked once, before the first ball is looked for: one coin for the whole search. Mentioning `b` holds it back until there is a ball, and each gets a coin of its own.

This looks like a detail and changes games: "each plot has a 45% chance" becomes "now and then, all plots at once". The safest way is to leave chance out of the pattern: match all, and write `if (random() < 0.5) { ... }` in an `eval` after the `---`, which runs for every match.

## trace-phases
kind: activity trace
about: [[crates/winter-graph/src/rewrite.rs#phases]]
up: f725d9a2

There is one ball, with `n = 1`. Trace this by hand:

```grgen
rule Trace {
    a:Ball;
    modify {
        exec(Tell(a));
        emit("one: ", a.n, "\n");
        eval { a.n = a.n + 10; }
        b:Ball@(n = a.n + 100);
        ---
        emit("two: ", a.n, " and ", b.n, "\n");
        eval { b.n = b.n + a.n; }
    }
}
rule Tell(a:Ball) { modify { --- emit("Tell: ", a.n, "\n"); eval { a.n = 0; } } }
```

What are the three lines, in order? Check with `winter graph red/activities/rules/phases.grg Setup Trace`.

### hints
The order on the page is not the order of work. Make a list first: what is made, what is worked out, what is said or run. Then fill in the numbers.

### answer
```
Tell: 0
one: 0
two: 0 and 112
```

1. **What is new is made first**, with its first values: `b.n = 1 + 100 = 101`.
2. **Then every `eval`**, top to bottom, on either side of the `---`: `a.n = 11`, `b.n = 101 + 11 = 112`.
3. **Then `exec` and `emit`**, in the order written. `Tell` is a rule of its own with the same phases, so its `eval` sets `a.n` to 0 before its `emit` says so. Both later lines see that 0.

The usual answer begins with "Tell: 1", from reading downwards. If you need to say what something *was*, keep it first, or use `emithere`, which speaks before any `eval`: with it, `one: 1` comes out, and comes first. GrGen would refuse `exec` and `emit` before the `---`, and the linter says so of this file ([[crates/winter-lint/src/lints.rs#wrong-side]]).

## predict-endless
kind: activity predict
about: [[crates/winter-lint/src/lints.rs#endless]]
up: 0ed9bd41

One ball, with `n = 1`, and four sequences:

```grgen
#using "lesson.gm"
rule Go { modify { --- exec(Any*); exec((Any && Odd)*); exec(Grow*); exec([Move]*); } }
test Any { b:Ball; }
test Odd { b:Ball; if { b.n % 2 == 1; } }
rule Grow { modify { :Ball; } }
rule Move { b:Ball; if { b.n < 3; } modify { eval { b.n = b.n + 1; } } }
```

Taken one at a time, which of the four would never end? And of which does the linter warn? Save it outside the repository, with `red/activities/rules/lesson.gm` beside it, and run `cargo run -q -p winter-lint -- YOUR-FILE`. Do **not** apply `Go`.

### answer
The first three never end. **The linter warns of the first alone.**

- `Any*`: a test changes nothing, so what succeeded once always will. The linter knows this case.
- `(Any && Odd)*`: the same, but it looks only at single rules.
- `Grow*`: asks for nothing, so it can always be applied, and the graph grows until the memory is full. The linter leaves alone whatever changes the graph.
- `[Move]*` ends: it fails once every `n` is 3.

The question to ask of every `*` is: *what does each round use up?* `Move` uses up the distance to 3. If you can't name it, there is a bug. Then do [[activity:modify-link]].

## parsons-embed
kind: activity parsons
about: [[crates/winter-graph/src/lib.rs#file]]

Put these lines in order to run rules from Rust: load a file, apply `Setup`, then `Pick` everywhere, and print what the rules said. One line doesn't belong.

### lines
```
let rules = syntax::load(path)?;
let program = Arc::new(Program::new(&rules)?);
let mut engine = Engine::new(program.clone());
let mut graph = program.new_graph();
engine.apply(&mut graph, "Setup", &[])?;
let picked = engine.apply_all(&mut graph, "Pick", &[])?;
println!("{picked} matches\n{}", engine.output);
let mut graph = Graph::new(&rules);  //! distractor
```

### answer
Text, program, engine and graph, rules, output. `engine` and `graph` could change places: neither knows of the other until `apply`. With `order.grg` from the first activity it prints `3 matches` and then 3, 2, 1.

The distractor would make a graph from the text. A graph needs the *checked model*, where each attribute has its slot, and the program holds that. `Graph::new` does exist and takes a model, but a graph made so has none of the program's global variables: use `program.new_graph()` ([[crates/winter-graph/src/graph.rs#file]]).

Rule names are strings, so a misspelt `"Pikc"` compiles and fails when it is applied.

## explain-two-bridges
kind: activity explain
about: [[crates/winter-graph/src/job.rs#merge]]
up: e17d7312

A rule builds a bridge, unless there is one:

```grgen
rule Build {
    a:Bank; b:Bank; if { a.side == 1 && b.side == 2; }
    negative { a -:Bridge-> b; }
    modify { a -:Bridge-> b; }
}
```

A background job applies it to its copy. Meanwhile the game applies it to the live graph. Then the job is merged. How many bridges are there, and does the merge complain? Explain in two or three sentences why, and say how you would prevent it. Then ask the tutor to check your explanation.

### hints
What does the merge compare: what the rules meant, or what became of each node and edge?

### answer
**Two bridges, and no complaint.** I ran it to be sure. Each side saw no bridge and was right to build. The merge looks for things that both sides *changed*, or that one changed and the other deleted. A new edge on the same node is neither, as two jobs that both attach things to a busy node should be able to merge.

A `negative` is a promise about what is *not* there, and nothing in the graph records it. So the promise has to become something that both sides write to. If the rule also has `eval { a.crossed = 1; }`, both have changed the node `a`, and the merge is refused with a conflict, leaving the one bridge. That worked when I tried it.

Other ways are to look for doubles after each merge, or to let only one side build. See [[crates/winter-graph/src/job.rs#same]] and [[concept:background-job]].

## modify-link
kind: activity modify
about: [[crates/winter-graph/src/rewrite.rs#sequences]]
up: 72514bb4

**Make this end.** Ten balls are numbered 1 to 10. `Go` should tie each to the next with one rope, nine in all, and do nothing if it is applied again.

```grgen
rule Link { a:Ball; b:Ball; if { b.n == a.n + 1; } modify { a -:Rope-> b; } }
rule Go { modify { --- exec(Link*); } }
```

Work outside the repository. Copy `red/activities/rules/link.grg` and `lesson.gm` into a folder `winter-lesson` in your temporary folder, or anywhere you like, and change `link.grg` there. As it is it never ends, and its graph grows all the while: let the check run it, as it stops it after 5 seconds.

### hints
What does each round of `Link*` use up? At the moment, nothing. What is true of two balls before they are tied, and not after?

Only the pattern needs a line. `Go` can stay.

### check
```
node red/activities/checks/link.js
```

(If your copy is elsewhere, add its path.)

### answer
```grgen
rule Link { a:Ball; b:Ball; if { b.n == a.n + 1; } negative { a -:Rope-> b; } modify { a -:Rope-> b; } }
```

Now each round uses up a pair without a rope, and when there are none `Link` fails and `*` stops. "Unless it is there already" is the commonest use of `negative`.

Writing `[Link]` in `Go` instead ends too, and gives nine ropes the first time. The second time it gives nine more, which is why the check applies `Go` twice. With the `negative`, either form works.

## make-arcsin
kind: activity make
about: [[crates/winter-graph/src/rewrite.rs#builtins]]
up: 6819a4b7

**Give rules a new function, `Math::arcsin`.** It takes a number and gives one, as `Math::arctan` does.

Work in a copy of the crate, so that nothing else is touched. This makes one in `winter-lesson/engine` in your temporary folder (add a path to put it elsewhere):

```
node red/activities/checks/engine-copy.js
```

Before you write, follow `Arctan` through the crate. How many places know of it, and what does each do? What happens if you forget the last one?

When it works, ask the tutor to review it. Then think about `Math::arcsin(2)`: what should a rule get?

### hints
Search the copy for `Arctan`. One place gives it a name inside the engine, one says what it takes and gives, and one does the work. Those in `write.rs` are only for rules that are compiled, and it works without them.

### check
```
node red/activities/checks/arcsin.js
```

(If your copy is elsewhere, add its path. It also runs the engine's own tests.)

### answer
Three lines:

1. `code.rs`: `Arcsin` in the enum `Builtin`.
2. `check.rs`, in `function`: `("Math::arcsin", 1) => (B::Arcsin, &[Double], Double),`. From here on, `Math::arcsin(1)` works with a whole number too, as arguments are converted.
3. `rewrite.rs`, in `builtin`: `Builtin::Arcsin => Some(libm::asin as _),`. `f64::asin` works too, but comes out a little differently on another system ([[crates/winter-graph/src/rewrite.rs#sums]]).

The parser needs nothing: it takes any `Name::other(...)` for a call, and leaves the checker to know the name.

A compiled rule that uses it is interpreted there. To have Rust for it as well, it needs its type and its text in `write.rs`, as `Arctan` has ([[crates/winter-graph/src/write.rs#expressions]]).

Without the third it still compiles, and only fails when a rule uses it: `cannot work out Arcsin: something is null, deleted or out of range`. The `match` ends with a case for everything else, so the compiler cannot point at what is missing. That is why a new function should come with a line in `tests/fixtures/meaning.grg` ([[crates/winter-graph/tests/rules.rs#file]]).

`asin(2)` gives a value that is not a number, as `Math::sqrt(-1)` does already. To stop the rule instead, it would have to join the checked cases further down, with a condition on its value.

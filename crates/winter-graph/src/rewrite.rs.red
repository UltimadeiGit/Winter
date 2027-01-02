Notes on carrying out rewrites, and on running statements, sequences and expressions.

## file
at: file
kind: overview
concepts: rule eval exec sequence
hash: 734403ba851f
up: a6f23286

What happens once a match is found. [[crates/winter-graph/src/engine.rs#apply-matches]] calls `rewrite` for each match, with the match in the current frame. The file has four parts:
1. **Rewrites**: [[#phases]] is the order everything in a `modify` happens in, whatever order it was written in. Learn this one first.
2. **Statements**, the language of `eval`: [[#statements]], [[#calls]], [[#changes]], [[#places]].
3. **Sequences**, the language of `exec`: [[#sequences]], [[#random-choice]], [[#match-loops]], [[#inside]].
4. **Expressions**: [[#expressions]], [[#arithmetic]], [[#builtins]], and how values are written as text, [[#describe]].

It runs trees of [[crates/winter-graph/src/code.rs#file|checked code]] directly. Only conditions in patterns have something like byte code ([[crates/winter-graph/src/flat.rs#file]]), and a program can be built with Rust for the rest ([[crates/winter-graph/src/compiled.rs#file]]). What a program *may* say is decided in [[crates/winter-graph/src/check.rs#file]], so much here trusts that types are right. The exceptions are null and deleted elements, which only show up when running.

## deferred
at: 29-30
sym: pub(crate) type Deferred
kind: runtime
concepts: exec
hash: 043018629e46

Work to do after a rule is finished: `exec`s, and `emit`s after `---`. Each item has a **copy of the frame** as it was then. A nested pattern's or subpattern's `exec` goes in the same list as the outer rule's. It comes first, since nested rewrites run first.

## phases
at: 35-230
sym: pub(crate) fn rewrite<'p>(
kind: runtime invariant subgoals
concepts: rule exec yield-def
ask: activity:trace-phases
hash: 9d497595a1ff

**The order of a rewrite is fixed. Where you write things in `modify` hardly matters:**

1. `def` variables get their starting values.
2. New nodes are made.
3. Nodes are retyped, and merged.
4. Edges are retyped.
5. Edges are moved ([[concept:redirect]]).
6. New edges are made.
7. Starting values written `@(...)` are set, all at once at the end of the building.
8. Rewrites of nested patterns run, each with all these phases of its own.
9. `evalhere`, `emithere` and calls of subpatterns, in the order written.
10. `eval` blocks, in the order written, both before and after `---`.
11. `return` values are worked out.
12. Things are deleted.
13. Later, after the history is written: `exec` and `emit`, in the order written.

Consequences:
- An `eval` can read what is going to be deleted, and so can `return`. **A returned node may be a deleted one.**
- An `emit` written above an `eval` shows the values *after* it. `emithere` does not.
- An `eval` never sees the outcome of an `exec` in the same rule. Put it in a rule of its own and `exec` that second.
- A new edge can go to a node that is being deleted, and is gone at the end.

Practise with [[activity:trace-phases]].

## initial-values
at: 129-150
sym: for (slot, values) in rewrite
kind: pitfall
concepts: retype attribute
hash: fe5b9c850dd4
up: e17d5c42

Starting values, the `@(...)`, are worked out in phase 7, after retyping in phase 3. **A retyped element can be read in them by its old name, and has its old values**, just as in an `eval`. Say `A` has an attribute `only` which `B` lacks:

```
modify { b:B<a>@(z = a.only); }
modify { b:B<a>; eval { b.z = a.only; } }    // the same
```

This holds for other new elements in the rule too, and for the rewrites of nested patterns. It works because the old values are saved first ([[#keep]], [[crates/winter-graph/src/check.rs#kept]]).

**Reading is all the old name is good for.** `a.only = 3` after retyping writes to the node as it is now. If its class has no such attribute it is an error, or changes another that has the same slot. Write to the new name.

## nested-rewrites
at: 151-210
sym: // Then nested rewrites
kind: runtime
concepts: iterated subpattern
hash: a784eb0044ea

For each repetition of an `iterated`, the values it matched are copied back into *this* frame, where its variables have fixed slots, and its rewrite is run. So all repetitions share the outer frame, which is what lets a `yield` add to an outer `def`.

A subpattern gets a frame of its own instead. Its rewrite only runs if the rule calls it ([[concept:subpattern]]). What it hands back is copied out by `outputs`.

## keep
at: 257-267
sym: fn keep(
kind: runtime
concepts: retype
hash: 223a1f2e5e2d

Before a node is retyped, its old values are saved as an array in a slot, if the checker found that something reads them later. `last_node_values` is used so that it works even if the node is gone. `in` keeps the values of outer elements the same way ([[#inside]]).

## statements
at: 269-416
sym: // Statements
kind: runtime pitfall
concepts: eval computation
hash: 5e04ccc61a6a
up: 00172605

Each statement says how it ended (`Flow`), so `break` and `return` inside nested blocks find their way out.

- **`for (i:int in [a:b])` counts down if `b` is less than `a`.** It includes both ends. So `for (i:int in [0:size - 1])` with a size of 0 runs *twice*, for 0 and -1. The comment says that this is GrGen's way.
- A loop over something that is null does nothing.
- An array that is null becomes an empty one when something is added to it.
- `Ready` stands for a whole body that there is Rust for. It always ends as `Next`, as it is never inside a loop.
- After an error, blocks stop at once ([[crates/winter-graph/src/engine.rs#outside]]).

## calls
at: 435-453
sym: /// Calls a function or procedure
kind: runtime pitfall
concepts: computation
hash: f1c12e68caef
up: 797dcc12

Arguments are worked out straight into the new frame. What is returned goes through `self.returned`, one shared place, so whoever calls must take it before calling anything else.

A function that calls itself without end is stopped with an error, "this goes too deep, and may be calling itself without end" ([[crates/winter-graph/src/engine.rs#stack]]). **So is one that is only deep.** In a release build with 1 MiB of stack, as Windows' main thread has, a function that is one expression could go 291 deep. Use a loop, or a job ([[concept:background-job]]), for anything deep.

**A function that is a single `return`** goes through `call_for` instead. It still gets a frame, but not a list of statements, nor `self.returned`, and what it returns can be worked out as a plain number. `call_for` also looks at `self.error` first: a function that calls itself *twice* would otherwise try the second call at every level after the first went too deep, and take for ever to stop.

## changes
at: 479-538
sym: fn change(&mut self
kind: runtime
concepts: computation
hash: 3c3c62c4a660
up: 231f4b7f

`add`, `rem`, `retype` and the others, as called in an `eval` or procedure. Unlike the declarative forms in `modify`, these happen *at once*, in the middle of the `eval`. Anything null or deleted is an error here, except that removing something already gone is fine.

They also count for the history: what they make is in `made` of the rule being applied ([[crates/winter-graph/src/engine.rs#history]]).

## places
at: 540-618
sym: // Places
kind: runtime
concepts: attribute
hash: 6fa0e3b31c58

Writing to a variable, an attribute, a global or an item of an array. `put` does the common ones quickly. `change_place` is for changing part of a value, as in `n.items[2] = 5`: it takes a closure and applies it in place, so that the array is not copied if nothing else holds it.

If something else does hold it, `Arc::make_mut` copies it. Arrays are therefore values: `a = b;` and then changing `a` leaves `b` as it was.

## sequences
at: 622-652
sym: // Sequences
kind: runtime pitfall
concepts: sequence all-bracket
hash: c9b18bb84f67
up: 91b37534

Runs an `exec`. Every sequence gives true or false: a rule gives whether it was applied.

- `&&` and `||` are **lazy**, `&` and `|` always do both sides. `A & B` is "do both, and say whether both worked".
- `A*` is always true, as it needs no successes. `A+` needs one.
- `?A` tests without applying. It still moves the place where the next search starts ([[crates/winter-graph/src/engine.rs#matches]]).
- `A*` ends only when `A` fails. If `A` can always be applied, it runs for ever: there is no limit. The linter finds some of these ([[crates/winter-lint/src/lints.rs#endless]]), and [[activity:modify-link]] lets you end one.
- With `(x) = [R]`, `x` is an array with one item for each match. If nothing matched, `x` keeps its old value.

Each rule applied here ends with `stepped`, which adds a `Step` to a trace even if nothing matched ([[crates/winter-graph/src/engine.rs#event]]). That is why `?R` and `[?R]` no longer return from the middle: they count their matches like the others, and return after the step.

## random-choice
at: 656-668
sym: Apply::Random(count)
kind: runtime
concepts: random
hash: da0b5d915210

`$[R]` and `$n[R]`: find every match, then apply a random few. It is a partial shuffle: position `i` is swapped with a random later one, as often as needed.

It uses the graph's own random numbers and draws one per match chosen. Adding or removing a random choice anywhere shifts all that come after it, so recorded games made with the old rules will play differently.

## match-loops
at: 761-775
sym: Sequence::ForMatches {
kind: pitfall
concepts: sequence
hash: 667b3fcc543d

`for { m:match<R> in [?R]; ... }` finds all matches, then runs the body for each. **Matches are not looked at again** as they are for `[R]`. If the body for one match deletes a node in a later match, the later body gets a dead node. Applying a rule to it does nothing. Reading its attributes gives its last values, or an error once its place has been used again.

If `R` has an empty pattern the body runs once.

## inside
at: 791-803
sym: Sequence::Within {
kind: runtime pitfall
concepts: subgraph
hash: c232aa3ea411
up: 4f22080a

`in g { ... }`: lends the inner graph the global variables and random numbers and runs the body there ([[crates/winter-graph/src/graph.rs#within]]).

**A node of the outer graph is only a number in here**, and the inner graph has another node with that number, or none. So the checker keeps the two apart. It knows for each variable how many `in`s were around the place where it was last set (`levels` in [[crates/winter-graph/src/check.rs#sequences]]):
- **Attributes of an outer element can be read**: `in b.inside { Say(b.n) }` says what the outer `b` has. They are copied on the way in, all of them, for each element that is read. That is `keep`.
- Whether it is null can be asked.
- Anything else, such as giving it to a rule or changing it, is refused: "this belongs to the graph outside". So is a `graph`, an object, or an array of any of these.

**To take a node of the inner graph in, put it in a variable first**, from the attribute or global variable that remembers it: `{ under = x.face; } ;> in w.shape { (py) = Height(under) }` in [[horizon:rules/horizon.grg#uproot]]. What is remembered may be of any graph, so the checker takes your word for it. It cannot tell if you are wrong.

A variable that is set in here holds something of the inner graph from then on, as the text goes. **Not checked:** using it after the `}`, where its number means an outer node, and elements in global variables.

Entering a graph that is being worked in already is an error. Entering adds `Entered` to a trace and to the path each firing carries, inside the closure, so a graph that could not be entered leaves no `Entered` ([[crates/winter-graph/src/engine.rs#watching]]).

## expressions
at: 840-909
sym: // Expressions
kind: rationale
concepts: eval
hash: e6c1c1517aaf
up: 1664fb1e

Most of the engine's time in rules that compute goes here ([[docs/graph-engine.md]]: about 4 ns a step). Hence five layers:
- what there is Rust for is a call, and the tree is only asked if that gives up ([[crates/winter-graph/src/compiled.rs#ready]]);
- a whole condition of a pattern is flat code if it can be ([[crates/winter-graph/src/flat.rs#file]]), and comes here only if not;
- `peek` gives a *reference* to a constant, variable or attribute, without copying;
- `double` (below) works out numbers without wrapping each in a `Value`;
- `eval_other` has everything else and is kept out of line, so `eval` stays small enough to be fast.

If you add an expression, put it in `eval_other` and measure before doing more. Compiled rules that use it are interpreted there, until [[crates/winter-graph/src/write.rs#expressions]] knows it too.

`peek` reads an element's values even after it was deleted, until its place is used again ([[crates/winter-graph/src/graph.rs#last-values]]). Rewrites rely on this.

## arithmetic
at: 995-1023
sym: fn arithmetic(
kind: pitfall
concepts: computation
hash: e03291ad3d8a
up: 27439bd5

- Whole numbers wrap round at 2^31, with no error.
- `7 / 2` is 3. Whole numbers divide to whole numbers, and the linter warns of a constant division that loses its fraction.
- Division of whole numbers by zero is an error. Of doubles it gives infinity, which can spread through attributes unseen.
- Arithmetic on doubles is in [[crates/winter-graph/src/code.rs#op]] as `Arithmetic::of`, since flat conditions use it too.
- A value of the wrong variant, such as an `Int` in a `double` attribute set from Rust, is an error that names it: "cannot do arithmetic with Int(1), which is not of the type declared" ([[crates/winter-graph/src/graph.rs#values]]). A comparison or a call from a rule may let it pass.

## builtins
at: 1222-1380
sym: fn builtin(
kind: runtime usage
concepts: computation
hash: 48c6a8ed8a0b
up: 536e61c0

Functions of the language. To add one: a name in [[crates/winter-graph/src/code.rs#builtins]], its types in [[crates/winter-graph/src/check.rs#functions]], its work here, and a case in `tests/fixtures/meaning.grg`. [[activity:make-arcsin]] goes through it. Its Rust, if it is worth it, is in [[crates/winter-graph/src/write.rs#expressions]].

Some details: `Math::round` sends halves to the even number, as .NET does. `random(n)` gives 0 to n - 1. `adjacent` gives each node once even if several edges lead to it, but `incident` and the `count` functions count edges. `isReachable` goes depth first and visits each node once. A node is reachable from itself with `isReachableOutgoing` only through a loop or a cycle. `isReachable` ignores the direction of edges, so any edge will do: out along it and back.

## sums
at: 1235-1239
sym: Some(libm::sin as _)
kind: rationale pitfall
concepts: computation
hash: 8282a32ceeb9
up: 850207a4

Sines, powers and the like come from `libm` and not from Rust's `f64`, which asks the system. Those of Windows, Linux and macOS differ in their last bit, and so can two versions of one system. That is nothing to look at, but one bit grows: the same rules from the same seed part after a while, so that a recording made on one computer goes another way on the next. `floor`, `round` and `sqrt` may stay as they are, as their result is laid down exactly.

It only holds for what rules calculate. A game that wants it altogether has to do the same with its own sums, `glam`'s included, which has a feature for it. [[crates/winter-graph/tests/rules.rs#sums]] holds the result to the last bit.

## around
at: 1388-1423
sym: /// Calls `found` with each edge at a node
kind: runtime
concepts: edge-class
hash: e6f98eefa3dc

Edges at a node, for the functions above. Undirected edges are in the lists too, with one end called source and the other target. "Incoming" and "outgoing" leave them out, "incident" has them.

## absorb
at: 1425-1441
sym: /// Moves all of a node's edges
kind: runtime
concepts: retype
hash: e17c84f756c0

Merging nodes: moves every edge of one to the other and deletes the first. It loops on "the first edge" because moving an edge takes it off the list. An edge between two merged nodes becomes a loop. The values of the absorbed node are lost.

## describe
at: 1443-1489
sym: fn describe(
kind: rationale
concepts: rule
hash: cb514ab5f2ff

Values as text for `emit`, made to look like GrGen's output so that the two can be compared line by line: "True" with a capital, doubles to 15 digits. A node is written as its place and class, such as `3:Plot`. Places are used again, so this is for debugging and does not name a node for good.

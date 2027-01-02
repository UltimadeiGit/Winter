# Graph engine

How `winter-graph` is built, and why. The language it has to support is in
[graph-language-coverage.md](graph-language-coverage.md).

## Aims beyond matching GrGen
1. **Expensive rewrites during play.** They run on another thread and land in one
   step, so the game can hide them behind an animation or a slow door.
2. **Small rewrites during play**, cheap enough to run every tick.
3. **Trying things out.** Keep a snapshot, make changes, go back if they are no good.
4. **Remembered causes.** Optionally, which rule made each element, and from what.

None of these change GrGen's syntax.

## Storage
- Everything is in pages of 256 items, shared between copies until written to.
  Snapshots, background work and going back all rest on this.
- Topology is apart from attributes, so matching touches little memory.
- An attribute has the same slot in every class that has it, so reading one never
  involves looking up the class.
- IDs carry a generation. One held after its element is deleted is known to be
  stale, even if the index has been used again.

## Background jobs
`graph.in_background(work)` runs on a snapshot. `job.is_finished()` says when it is
ready, and `job.merge_into(&mut graph)` lands it between ticks.

The merge compares three graphs: the one the job started from, the job's result,
and the live one. Changes on both sides are kept. If both changed the same
element or global variable, or one built on something the other deleted, the merge
reports the conflict and leaves the live graph as it was.

A job is not told if something it only *looked at* has changed since. A rule
that added a bridge because there was none can still land after the game has added
one. Until rules record what they matched, keep the part of the world a job reads
from changing, or check again after merging.

## Remembered causes
`engine.record(true)` keeps which rule fired, what it matched and what it made, for
`engine.take_history()`. It is off unless asked for.

## Traces
For watching a program work, step by step. `engine.trace(true)` keeps a list of
`Event`s for `engine.take_trace()`:

- `Step { rule, arguments, how, count, inside, events }` each time a sequence, or
  `apply`/`apply_all`, applies a rule, **also when nothing matched or changed**. So a
  rule that does nothing, such as `rule Stage(var name:string) { modify { } }`, marks
  where one stage of a program ends: `Stage("rivers") ;> ...`. A step comes *after*
  what it caused, which is at `events` in the same list: its firings and the steps
  of what it `exec`s.
- `Fired(Firing)`, the same as in the history above.
- `Entered(g)` and `Left` around `in g { ... }`. Firings and steps say which graphs
  they were in, as a path of ids from the one the engine was given; `[]` is that one.
  `engine.within(&mut graph, g, ...)` does the same for work started from Rust.

`engine.on_step(Some(Box::new(|event, graph| ...)))` is called after each step, with
the graph it was in. Keep `graph.snapshot()` there, and `changes_since` between two
of them tells everything that changed, attributes and deletions included, which
firings do not. Inside an `in`, that is the inner graph: the outer one is not there
to be seen until it ends.

Neither changes what rules do: the same seed gives the same graph either way. Off,
they cost next to nothing. A trace costs what `record` does, plus a step per rule
applied.

## Which match comes first
GrGen promises no order, but rules come to rely on the one it has, so Winter
follows it. This was found by experiment, against GrGen 8.6:
- Elements of a class are looked at newest first, and edges at a node oldest first.
- A search that stops at its first match carries on after it the next time.
- A pattern is searched for from its first edge outwards. Nodes that no edge
  leads to come last, the last one written being the outermost loop.

Winter departs from this only to use an attribute that names the element, or when
starting elsewhere is far cheaper.

## How it is checked against GrGen
- `crates/winter-graph/tests/fixtures/meaning.*`: small rules for each part of the
  language, with GrGen's own output.
- `demos/seasons/rules/check.*`: 55 rules applied for 1,200 ticks. All fifteen
  digits of every total match.
- The dungeon grammar in GrGenRef, over many seeds. The two draw different random
  numbers, so only averages can be compared, and those agree.

## Speed
Times in milliseconds, with GrGen warmed up, on a Ryzen 5600X.

| Work | GrGen | Winter |
|---|---|---|
| The dungeon grammar, median | 2.0 | 2.2 to 2.4 |
| Adding 100,000 nodes one by one | 206 | 46 |
| Linking them | 48 | 16 |
| Matching triangles | 17 | 6.3 |
| Deleting one by one | 16 | 6.4 |
| Changing an attribute of 100,000 nodes | 13 | 15 to 18 |
| One tick of the seasons on 49 plots | 0.113 | 0.168 |

Matching and changing structure are level or faster. **Arithmetic is slower**, by
up to four times in rules that do little else, as GrGen compiles expressions to
machine code while Winter walks a tree, at about 4 ns a step. Conditions in patterns
are the exception: those over numbers and truths are turned into flat code. The
table is from before that, and from before the shortcuts below.

**A program can be built with its rules**, which makes up for it. `program.write_rust(...)`
in a `build.rs` writes Rust for the conditions, values and `eval`s of the rules it is
given, and `program.with_compiled(...)` uses that as the program starts. The example
`compiled` measures it: a rule with a distance as its condition took 1.1 ms in place of 3.6
for all pairs of 120 plants, and one with many sums in its `eval` 0.38 in place of 0.72. The
rules mean the same, and the rule files are still read: one that was changed since is
interpreted until the next build. The notes on `crates/winter-graph/src/compiled.rs` say how
to set it up.

A game has hundreds of rules, and in any tick most have nothing to do. Two shortcuts
keep those cheap:
- **A pattern that needs a class nothing is of** is not searched. 0.1 µs instead of
  15 µs with 300 edges to look through.
- **If something in a pattern is rare**, only what is joined to it is tried, wherever
  in the pattern it is written.

Neither changes what is found, or in what order, or how many random numbers are
drawn. A pattern whose conditions use `random()`, or a function that changes
something, is searched the long way. A mistake in a condition, such as an attribute
of null, goes unnoticed if there could have been no match anyway.

What no shortcut helps is **a rule with two parts that nothing joins**, such as
`a:Ball; b:Ball;` with a distance as its condition. It looks at every pair, so twice
the balls take four times as long. 300 of them took 46 ms, and 21 ms with flat code.

## The same every time
The same rules, seed and calls give the same graph. Random numbers are kept in the
graph, the order of matches in its lists, and no hash map decides anything.

The one thing that writes to a graph by the clock is `winter-audio`, which puts in it
how far the sound has got. Keep the music in a graph of its own if the world must not
depend on that.

A background job is as repeatable inside as anything else. What is not is **when it is
done**: a game that asks `is_finished()` each tick takes the result a tick earlier on
one computer than on another. If it must be the same every time, take it a fixed number
of ticks after it was started, with `merge_into` or `into_result`, which wait if they
have to. A game can wait only when it is being tested or played back, but then the
result must never decide anything that the game itself goes by.

## Graphs inside graphs
An attribute or variable of type `graph` refers to a graph kept in the one it belongs
to. As in GrGen, copying the value gives the same graph, and `copy(g)` gives a new one.
`copy(this)` copies the current graph, and `in g { … }` works inside another. Global
variables belong to the rules, so they are the same in all of them.
`tests/fixtures/nested.*` holds rules for all this with GrGen's own output.

From Rust, `graph.within(id, …)` does what `in` does. Snapshots, background jobs and
merging include the graphs inside. If a job and the game both changed the same one,
that is a conflict.

`graph.changes_since(&earlier)` lists the nodes and edges that differ from a snapshot.

## Graphs in files
`program.image(&graph)` gives a graph, with all graphs inside it, as plain data, and
`program.restore(&image)` makes a graph of it. With the feature `serde`, an `Image` can be
written in any format that describes itself, such as JSON. With `serde_json` turn on
`float_roundtrip`, or some numbers come back with another last digit.

Classes, attributes and enum items are in it by name, so a program whose model has changed
since can read it: what is new has its default, and what is gone is left out and listed in
`Losses`. Only a value that means nothing in its attribute's new type is an error. A value
that was at the default is not written, so it takes the new default.

A restored graph has the same ids and goes on exactly as the first would have, down to the
order of matches and to `random()`. An `Engine` is no part of that. It chooses its plans by
what it met before, so to have two graphs go on alike, give each a new one.

`restore` trusts nothing in an image: it returns an error, and does not panic.

For a file that only the very same model has to read, such as a cache, `graph.to_bytes()` and
`Graph::from_bytes(model, &bytes)` are quicker and smaller.

## Differences to know about
- Within `in g { … }`, attributes of elements from the graph outside can be read, but
  such an element cannot be changed, or given to a rule. A node of `g` that an attribute
  outside remembers can be: copy it to a variable first.
- A `test`, and a `yield { … }` in a pattern, cannot change the graph.
- Graphs cannot be compared with `==`, only with `null`.
- GrGen refuses `if`, loops, procedures and global variables in an `eval` before `---`.
  Winter allows them there.
- `copy<x>` is not supported, only `clone<x>`.
- A global that was never set is an error in GrGen. In Winter it is 0, so a rule
  file can work here and fail there.

Concepts of Winter and of GrGen, the graph rewriting language it runs. Each note explains one idea briefly, then points to where it's used. The GrGen manual covers the language fully. These notes cover what you need to read and write Winter games.

## host-graph
kind: concept
needs: concept:graph-model concept:rule
up: 608804fd

**A Winter game keeps its world's state in a graph and changes it with rules.** The game (the *host*, in GrGen's terms) holds a `Graph`, a `Program` of rules, and an `Engine` that applies them ([[crates/winter-graph/src/lib.rs#file]]). The game's Rust code:
- **builds** the starting graph directly: `add_node`, `add_edge`, setting attributes;
- **changes** it by applying rules by name, with arguments ([[crates/winter-graph/src/engine.rs#apply]]);
- **reads** it back to decide what to draw and how bodies move.

Rules are declarative: a rule says "where you find *this* shape, make it into *that* shape", and the engine does the searching. That takes a whole class of bookkeeping out of game code. For how a complete game divides the work, see [[redraw:concept:graph-is-truth]].

The graph engine's design (cheap snapshots, background work, remembered causes) is described in [[docs/graph-engine.md]].

## graph-model
kind: concept
needs: concept:node-class concept:edge-class
up: 384ca4dd

A graph's **model** declares the kinds of node and edge it can contain, and their attributes, in a `.gm` file (GrGen's model language). A rule file starts with `#using "something.gm"` to use one. Nothing in a model *does* anything. It's the vocabulary rules are written in, checked by [[crates/winter-graph/src/check.rs#program-new]].

Example: [[redraw:rules/redraw.gm#file]].

## node-class
kind: concept

`node class Plot { medium:int; }` declares a kind of node. Every node in the graph has exactly one class, and every node of a class has all of its attributes ([[concept:attribute]]). Classes can be `abstract` (never instantiated, only inherited from: [[concept:inheritance]]).

## edge-class
kind: concept
needs: concept:node-class

`edge class On;` declares a kind of edge. Edges are directed (from a source node to a target node) unless declared `undirected`, and they can have attributes like nodes. In Winter games, relationships usually live in edges: "this wall stands on this plot", "you carry this word". Because an edge can be matched and rewired, relationships become something rules can reason about ([[redraw:activity:predict-model]]).

## attribute
kind: concept
needs: concept:node-class
up: 6d4f2f59

A typed value on every node (or edge) of a class: `int`, `double`, `boolean`, `string`, enums, node references, arrays. Rules read them in conditions and write them in `eval` ([[concept:eval]]). From Rust, read and write them by slot ([[crates/winter-graph/src/graph.rs#values]], [[crates/winter-graph/src/model.rs#slot]]).

## inheritance
kind: concept
needs: concept:node-class

`node class Wall extends Thing;` makes every `Wall` also a `Thing`. A pattern element typed `t:Thing` matches nodes of any subclass, so one rule can cover all kinds of thing ([[redraw:rules/redraw.gm#things]]). `T\A` in a pattern excludes a subclass: `t:Thing\Star` is any thing but a star. Multiple inheritance is allowed.

## rule
kind: concept
needs: concept:pattern
up: 608804fd

A **rule** has a *pattern* (what to find) and a *rewrite* (what to change it into). Written in `.grg` files:

```
rule Name(parameters) {
    pattern elements and conditions;
    modify { changes; }
}
```

Applying a rule means: find a match of the pattern ([[concept:pattern]]); if there is none, the rule fails and nothing changes; otherwise make the changes at that match. `modify` keeps everything not mentioned. GrGen also has `replace`, which deletes matched elements not mentioned again.

From Rust: [[crates/winter-graph/src/engine.rs#apply]]. Small examples: [[redraw:rules/redraw.grg#cast]], [[redraw:rules/redraw.grg#take]].

## pattern
kind: concept
needs: concept:node-class concept:edge-class
up: e245a066

A pattern is a small graph to look for: `a:Plot <-:Beside-> b:Plot` means "two `Plot` nodes, call them `a` and `b`, joined by a `Beside` edge in either direction". Elements can be named (`o:On`) so the rewrite can refer to them, or anonymous (`:Thing`) when they only need to exist.

The engine searches the graph for places that fit. Each fit is a **match**, and a binding of every pattern element to a graph element. Conditions narrow the matches ([[concept:condition]]), and nested patterns can require something *not* to exist ([[concept:negative]]).

To see matches rather than read about them: [[crates/winter-graph/src/engine.rs#find]], or [[redraw:demo:stepper]].

## isomorphic
kind: concept
needs: concept:pattern

By default, **different pattern elements match different graph elements**. In `a:Plot <-:Beside-> b:Plot`, `a` and `b` are never the same plot, even when a self-loop would fit. This is called isomorphic (injective) matching. `hom(a, b)` allows two elements to match the same thing.

## condition
kind: concept
needs: concept:pattern concept:attribute

`if { expression; }` inside a pattern. A match only counts if the expression is true for it. Conditions read attributes of matched elements (`a.wet > 0`), compare them, and call functions like `random()`. They can't change anything.

## eval
kind: concept
needs: concept:rule concept:attribute

`eval { p.medium = 3; }` inside `modify` sets attributes. All the assignments in an `eval` see the matched values *as they were at the match*, unless an earlier assignment in the same block changed them: `eval { p.wet = p.soon; p.soon = 0; }` reads `soon` before clearing it ([[redraw:rules/redraw.grg#dry]]).

## either-direction
kind: concept
needs: concept:edge-class concept:pattern

`a <-:Beside-> b` matches a directed `Beside` edge going **either way**: from `a` to `b`, or from `b` to `a`. Use it when an edge's direction carries no meaning, such as "these plots are neighbours". Each pair then needs only one edge ([[redraw:src/world.rs#beside-edges]]). Contrast `-->` (this direction only) and `--` (an edge declared `undirected`).

## rule-parameters
kind: concept
needs: concept:rule

`rule Take(w:You, t:Thing)` takes `w` and `t` as arguments from whoever applies it. Parameters are already-matched pattern elements, and the rest of the pattern is found around them. A rule with node parameters and no other pattern applies to exactly what it's given ([[redraw:rules/redraw.grg#cast]]). Parameters can't use type exclusion (`T\A`). Put that on a pattern element instead. From Rust, arguments are `Value`s: `node_id.into()`.

## negative
kind: concept
needs: concept:pattern

`negative { pattern }` inside a pattern: the match only counts if this pattern can **not** be found, given what's already matched. "You don't already carry a word" is `negative { w -:Carries-> :Thing; }` ([[redraw:rules/redraw.grg#take]]). GrGen calls this a negative application condition (NAC).

## delete
kind: concept
needs: concept:rule

`delete(x)` in `modify` removes a matched node or edge. Deleting a node also deletes its edges. To *move* something, delete its old edge and add a new one, as in `modify { delete(o); w -:Carries-> t; }`. The node keeps its identity, and anything pointing to it still does.

## exec
kind: concept
needs: concept:rule concept:sequence
up: ab1c10df

`exec(sequence)` inside `modify` runs a sequence of rules **after** the rule containing it has been applied. It's how one rule triggers others. A rule with an empty pattern and only an `exec` is a named, callable sequence ([[redraw:rules/redraw.grg#tick]]). 
A `modify` is not carried out from top to bottom. New elements are made first, then values are set, then things are deleted, and only then does `exec` run, whatever order they are written in. A `---` line does not change that: an `eval` after it still comes before every `exec`. Only `exec` and `emit` keep the order they are written in, among themselves. The whole order is in [[crates/winter-graph/src/rewrite.rs#phases]].

## sequence
kind: concept
needs: concept:rule

Sequences combine rule applications, with their own small language:
- `A ;> B`: A, then B, whatever happened (`<;` is the same, returning A's result);
- `A && B`: B only if A succeeded;
- `A*`: apply A until it fails;
- `[A]`: apply A to all its matches at once ([[concept:all-bracket]]).

They appear in `exec` ([[concept:exec]]), and can also be run from the host.

## all-bracket
kind: concept
needs: concept:sequence concept:pattern
up: 608804fd

`[A]` finds **every** match of A first, and only then rewrites each one. That's very different from `A*`, which rewrites one match, searches again, and repeats, so each step sees the previous one's changes. With `[A]`, no rewrite in the pass can create or remove a match for the same pass. It's the natural way to update many things "simultaneously", as in a cellular automaton ([[redraw:concept:double-buffer]]).

The catch, as GrGen's manual warns: when matches overlap (two matches share an element), both rewrites happen, one after the other, and the last one wins ([[redraw:activity:investigate-overlap]]). From Rust, this is `apply_all` ([[crates/winter-graph/src/engine.rs#apply]]).

## match-order
kind: concept
needs: concept:pattern
up: f483c5b8

GrGen promises no order in which matches are found, but rules come to rely on the one it has, so Winter follows GrGen's order. It was found by experiment, and is described in [[docs/graph-engine.md]]. Two facts matter in practice:
- `apply` rewrites the *first* match found, so which one that is decides what happens;
- after `apply`, the next search through the same list starts where that one stopped, whichever rule it is for: all the nodes of one class, or the edges at one node. The place is kept **in the graph**, by turning its lists round, so a snapshot carries on from the same place ([[crates/winter-graph/src/graph.rs#resume]]). Even a `test` that changes nothing moves it. `find` and `apply_all` do not.

Order depends a little on the engine too: each has its own plans for searching, made when a rule is first used, and a different plan can find a different match first ([[concept:search-plan]]).

If a rule's result must not depend on order, write conditions that make the match unique, or use `[A]` and make overlapping rewrites agree.

## random
kind: concept
needs: concept:condition
up: 3d373ced

`random()` in a rule gives a number in [0, 1) from a generator kept **in the graph**. `graph.seed(n)` sets it ([[crates/winter-graph/src/graph.rs#snapshot]]). Same seed, same graph and same rules give the same results, so tests and scripts involving chance are repeatable, and a snapshot carries on with the same sequence as the original would.

**In a condition it may be asked only once for the whole search.** `a:Plot; if { random() < 0.5; }` run as `[R]` takes all plots or none, not about half. See [[crates/winter-graph/src/plan.rs#random-once]] for why, and for how to get a chance for each match ([[activity:predict-coin]]).

## snapshot
kind: concept
needs: concept:host-graph
up: f3b4cc2e

A copy of a graph that costs about as much as what you then change, not what you copy ([[crates/winter-graph/src/graph.rs#snapshot]]). It makes three things cheap that are expensive in most engines:
- **undo**: keep snapshots and go back;
- **forecasting**: apply the real rules to a copy to see what would happen ([[redraw:src/game.rs#lens]]);
- **background work**: run rules on a copy on another thread, and merge the result back ([[docs/graph-engine.md]]).

## game-loop
kind: concept
needs: concept:fixed-step
up: 17935849

Winter owns the loop. A game implements the `Game` trait ([[crates/winter-app/src/run.rs#game-trait]]): `tick` moves the game on one step and `view` says what to draw. Winter calls them, from a window ([[crates/winter-app/src/run.rs#run-window]]) or from a script ([[crates/winter-app/src/run.rs#run-script]]). There are no component objects: a game is one value, which can own a graph, meshes and anything else.

## fixed-step
kind: concept

**Game time advances in ticks of exactly equal length**, 120 a second by default, however fast frames are drawn. Physics and rules then behave the same on every computer and in every run, which is what makes scripted tests ([[crates/winter-app/src/script.rs#file]]) and recorded demos reliable. To keep motion smooth, `view` gets `blend`, how far the frame is between the last tick and the next, and draws things between their two latest positions. Unity's `FixedUpdate` is the same idea, but here *all* game logic is in the fixed step.

## window
kind: concept
up: f689f103

In Winter's renderer, a **window** is a surface that shows another view: a mirror, a portal, or another scene entirely ([[crates/winter-render/src/scene.rs#window]]). The renderer draws what each window sees, then shows it on surfaces that name that window. Up to three per scene.

## media-rendering
kind: concept
up: dc16d0df

Winter can draw each surface in a **medium** (ASCII letters, chunky pixels or pencil strokes) instead of plain flat colour, with any mix of media in one picture. A game tags each instance with a medium and a word ([[crates/winter-render/src/media.rs#medium]]). The final shader pass draws each part of the picture in its medium ([[crates/winter-render/src/ink.wgsl#media]]). redraw is built on this ([[redraw:src/game.rs#draw]]).

## subgraph
kind: concept
needs: concept:host-graph concept:attribute concept:sequence
up: dfef80d7

**An attribute can hold a whole graph.** Declare it as `inside:graph;`, and a node can have a world in it: a room of a dungeon, the mesh of a thing, what is in a glass. The outer graph keeps the inner ones in a list, and the attribute holds only a number, `Value::Graph(id)`. So two attributes can name the *same* graph, and a change made through one is seen through the other. `copy(g)` makes a separate one.

Rules see one graph at a time. A pattern never reaches from the outer graph into an inner one. To work inside:
- in a sequence, `in room.inside { [Burn] }` applies the rules to the inner graph. Elements from outside can only be read there ([[crates/winter-graph/src/rewrite.rs#inside]]);
- from Rust, `graph.within(id, |inner| ...)` does the same ([[crates/winter-graph/src/graph.rs#within]]).

Both lend the inner graph the outer one's global variables and random numbers, and take them back after. `graph_mut` does not, so a rule run through it sees the inner graph's own.

Used in [[horizon:src/world.rs#file]] (each kind of thing is a mesh in a graph) and [[keepsake:src/world.rs#file]] (worlds in glasses, one named twice).

## background-job
kind: concept
needs: concept:snapshot
up: a326611d

**Rules can work on a copy of the graph on another thread, while the game goes on with the original.** `graph.in_background(|copy| ...)` starts one and returns a `Job`. When it is done there are two ways to use it:
- `into_result` hands over the copy, to look at and throw away. This is how a game shows what *would* happen, as in [[downstroke:src/world.rs#file]].
- `merge_into` puts what the job changed into the live graph, which may have changed too. If both changed the same thing, nothing is merged and you get a `Conflict` ([[crates/winter-graph/src/job.rs#merge]]). No demo uses this yet. The tests do.

Both wait if the job is not finished, so ask `is_finished` first. A game that must play the same way every time cannot act on whichever tick a job happens to finish. When it is played by a script, it can wait a fixed time and then take the result.

## changes-since
kind: concept
needs: concept:snapshot
up: 0dfd3d06

**The difference between a graph and an older snapshot of it can be found without looking at all of it.** Keep a snapshot, let rules run, then `graph.changes_since(&old)` gives the places of the nodes and edges that differ. Pages both still share are skipped whole ([[concept:paged-storage]]), so the cost follows the amount of change.

It lets a game keep something large made from a graph, such as a mesh for the graphics card, and remake only the parts that changed: [[leadlight:src/glaze.rs#file]], [[crates/winter-mesh/src/skin.rs#file]].

What you get are *places*, not ids: a place may have held one node before and another now, or none. Look in both graphs with `node_at(place)`. Changes to globals, objects and inner graphs are not in it ([[crates/winter-graph/src/graph.rs#changes]]).

## recorded-causes
kind: concept
needs: concept:rule concept:exec
up: 6fbe8039

**An engine can write down why everything happened.** After `engine.record(true)`, each time a rule is applied it keeps a `Firing`: the rule's name, what it matched and what it made. `take_history()` hands the list over. Follow an element back to the firing that made it, then to what *that* matched, and you have a chain of causes.

[[because:src/story.rs#file]] is a whole game made from this: what made each event is its cause. [[bylaw:src/world.rs#file]] counts how often each law was obeyed, and [[redraw:red/demos/stepper.rs#file]] shows which rules a tick ran. The order of the list, and what is left out of it, is in [[crates/winter-graph/src/engine.rs#history]].

To watch a program work rather than to ask why, `engine.trace(true)` keeps the same firings inside steps, one per rule applied, even where nothing happened, with which graph each was in and a callback for keyframes: [[crates/winter-graph/src/engine.rs#trace]].

## alternative
kind: concept
needs: concept:pattern
ask: activity:predict-both-cases
up: f2797002

**A choice of patterns inside a pattern.** At least one case must be found, or the whole pattern fails. Each match uses one:

```
alternative {
    Locked { d -:Needs-> k:Key; modify { delete(k); } }
    Open { negative { d -:Needs-> :Key; } }
}
```

Each case can have its own `modify`, and only the one that was found is carried out. `apply` takes the first case that fits, in the order written. **`[R]` gives a match for every case that fits**, so if two do, the rule is applied twice at the same place ([[activity:predict-both-cases]]). Make the cases exclude each other if you want only one.

How the engine tries them: [[crates/winter-graph/src/engine.rs#nested]].

## iterated
kind: concept
needs: concept:pattern
up: f2797002

**A part of a pattern that may be found any number of times in one match.** In one rule, "this stitch and *everything* that hangs from it" is

```
s:Stitch;
iterated { s -g:Hangs->; modify { delete(g); } }
```

The words differ only in how many are needed:

| | at least | at most |
|---|---|---|
| `iterated` | 0 | all there are |
| `multiple` | 1 | all there are |
| `optional` | 0 | 1 |

It takes as many as it can and never gives one back to let another part of the pattern fit. `iterated` and `optional` therefore never make a match fail.

Compare `[R]` ([[concept:all-bracket]]), which is many *matches* of a rule. This is one match with many parts, so the rule around it is applied once. Used well in [[selvedge:rules/selvedge.grg#file]]. How it is found: [[crates/winter-graph/src/engine.rs#nested]].

## hom
kind: concept
needs: concept:isomorphic

**`hom(a, b)` lets two elements of a pattern match the same thing**, where otherwise they must differ ([[concept:isomorphic]]). In [[bylaw:rules/bylaw.grg#file]] two pictures change places "on one block or between two": `b` and `c` are the blocks, and `hom(b, c)` is what allows the one block.

It counts for parameters too. A rule `R(a:A, b:A)` given the same node twice simply does not match, with no error, unless it says `hom(a, b)`.

With `hom`, a rule may delete `a` and set a value on `b` when they are one node. Ask yourself whether each change still makes sense then.

## subpattern
kind: concept
needs: concept:pattern concept:rule-parameters
up: 797dcc12

**A pattern with a name, used inside other patterns.** `pattern IsFirstNode(x:Node) { ... }` declares one, and `:IsFirstNode(x);` in a rule asks for it there. If it has a `modify`, give the use a name and call it in the rule's own rewrite: `p:Push(a, b); modify { p(); }`. Without that call its changes do not happen.

A subpattern can use itself, usually within an `optional` or `alternative`, to follow a chain of any length. Each step goes deeper into the stack: in a release build a chain of 400 was fine on the main thread, and 500 was an error ([[crates/winter-graph/src/engine.rs#stack]]).

## retype
kind: concept
needs: concept:node-class concept:rule
up: 5ca27629

**A node can become another class and stay the same node.** `modify { b:Ash<t>; }` turns the matched `t` into an `Ash`, called `b` from then on. Its edges stay, its id stays, and so do the values of attributes both classes have. Others start at their defaults. Edges can be retyped in the same way.

`m:B<a, b>` with more than one name *merges* them: the first becomes the new node, the others' edges are moved to it, and the others are deleted.

In a *pattern* the same brackets only look: `y:Door<x>` is found if `x` is a `Door`, and gives it a second name with that class.

In the rest of the rewrite the old name still reads the old values, also those the new class lacks: [[crates/winter-graph/src/rewrite.rs#initial-values]].

## redirect
kind: concept
needs: concept:edge-class concept:rule
up: 62196c70

**An edge can be moved to another node and stay the same edge**, with its attributes. The `!` stands at the end that moves:
- `a -e->! c;` makes the matched `e` end at `c`;
- `b !-e-> c;` makes it begin at `b`.

The other way is to delete it and make a new one ([[concept:delete]]), which loses its values and its identity. A moved edge goes to the end of its new node's list of edges, so it is found last ([[crates/winter-graph/src/graph.rs#lists]]).

## yield-def
kind: concept
needs: concept:iterated concept:eval
up: 5dddaaf8

**How a nested part of a pattern tells the rule around it something.** The outer rule declares a variable with `def`, and the nested part gives it a value with `yield`:

```
rule Weigh(b:Bag) {
    iterated { b -:Has-> i:Item; modify { --- eval { yield sum = sum + i.weight; } } }
    modify { --- def var sum:int = 0; eval { b.weight = sum; } }
}
```

A `def` node or edge works too: "one of these was found, and it is this one". `yield` can also stand in the pattern, in a `yield { }` block, which runs as soon as its own part is found, even if the whole match then comes to nothing. So a block there may set variables but not change the graph. Winter accepts the assignment without the word `yield`; GrGen does not, and the linter says so ([[concept:lint]]).

The two moments are kept apart in [[crates/winter-graph/src/rewrite.rs#phases]] and [[crates/winter-graph/src/engine.rs#yields]].

## computation
kind: concept
needs: concept:eval
up: ab6543f5

**Working things out in the rule language, without a pattern.** Three things help:
- `function f(var x:double) : double { return (x * x); }` returns one value and can be used in conditions;
- `procedure p(...)` may change the graph and is called with brackets round what it gives: `(a, b) = p(x);`;
- `var ::tick:int;` is a global variable, kept in the graph, so every snapshot has its own value.

A function that calls itself without end is stopped with an error, and so is one that goes a few hundred deep. Good small functions are in [[crease:rules/crease.grg#file]]. How they are run: [[crates/winter-graph/src/rewrite.rs#calls]].

## search-plan
kind: concept
needs: concept:pattern concept:match-order
up: 1c1b1c24

**The order in which a pattern's elements are looked for.** `a:Star -:On-> p:Plot` can start from the stars and follow the edge, or from the plots and follow it back. With 3 stars and 5,000 plots the first is far quicker. The engine begins with the edge written first and then always takes the step that looks cheapest, judged by how many elements each class has now. Only if that looks slow (over 2,000 steps) does it compare other starts ([[crates/winter-graph/src/plan.rs#plan]]). Conditions and `negative`s are put as early as what they need is known.

Two shortcuts change how long it takes, but not what is found or in what order: a pattern that needs a class nothing is of is not searched ([[crates/winter-graph/src/engine.rs#matches]]), and if something later in the pattern is rare, only what is joined to that is tried ([[crates/winter-graph/src/plan.rs#rare]]). Conditions with `random()` switch both off.

You do not write plans, but you feel them:
- a plan starts from the *first edge written* unless that looks slow and another start is more than twice as good, so writing order decides which match is found first, as in GrGen;
- a rule with two parts that nothing joins looks at every pair, and no shortcut helps;
- an engine keeps a plan until the graph's size has changed about threefold, so an engine made earlier can find another match first than one made now ([[crates/winter-graph/src/plan.rs#still-suits]]).

## compiled-rule
kind: concept
needs: concept:condition concept:eval concept:search-plan
up: e1e955dc

**A rule whose conditions and sums were turned into Rust when the program was built.** It means exactly what it means interpreted, and is only faster. A program opts in by writing the Rust in its `build.rs` and handing it over as it starts ([[crates/winter-graph/src/compiled.rs#file]]).

Three things keep it safe:
- the interpreter is always there, and does whatever the Rust doesn't, or gives up on;
- each piece has a mark, and one that no longer suits the rule file isn't used ([[crates/winter-graph/src/compiled.rs#with-compiled]]);
- `program.compare_compiled()` does everything both ways and names the first rule that differs ([[crates/winter-graph/src/compiled.rs#twin]]).

## paged-storage
kind: concept
needs: concept:snapshot

**Nodes, edges and values are kept in pages of 256, and copies share pages until one of them writes.** Copying a graph copies a list of pointers. The first write to a page that is shared copies that page only. That is why a snapshot of 200,000 nodes takes about 0.15 ms and the next write a few microseconds instead of a fraction of one ([[crates/winter-graph/examples/storage.rs#file]]).

Two pages that are the same page in memory need no comparing, which is what makes [[concept:changes-since]] and merging cheap. The code is short: [[crates/winter-graph/src/paged.rs#file]]. If you know Git, it is the same trick: unchanged parts are shared by pointer.

## lint
kind: concept
needs: concept:rule

**Advice on rules that are allowed but probably wrong.** The checker refuses what cannot run: unknown names, wrong types. The linter goes on to things such as a condition that is never true, a loop that never ends, a name nothing uses. It has three strengths: *warning* (probably a mistake), *information* (Winter takes it, GrGen would not) and *hint* (unused).

Run it with `cargo run -p winter-lint -- FILE...`, or see it as you type with the VS Code extension ([[editors/vscode/extension.js#file]]). It also reports **every** error, where `winter check` stops at the first. The advice is made in [[crates/winter-lint/src/lints.rs#file]].

## audio-as-graph
kind: concept
needs: concept:host-graph concept:graph-model

**Sound is a graph that rules rewrite.** Buses, effects, stems of music, sections and pools of sound effects are nodes ([[crates/winter-audio/src/audio.gm#file]]), and sound follows their `Feeds` edges. A rule that splices in a filter or queues a section changes what is heard.

Once a tick [[crates/winter-audio/src/conductor.rs#file]] copies the graph to the mixer and writes beats, levels and landed sections back. The mixer keeps the musical time by itself, on the audio thread ([[crates/winter-audio/src/core.rs#file]]): a tick is far too coarse to change on the beat. So the graph says *what* should happen and at which kind of moment, and the mixer says *when* it did.

How to use it and how to make music for it: [[docs/audio.md]]. An example: [[cadence:src/game.rs#file]].

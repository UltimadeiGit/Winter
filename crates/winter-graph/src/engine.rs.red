Notes on the engine: finding matches and applying rules.

## file
at: file
kind: overview
concepts: rule pattern match-order
hash: d7ca7a397c41

The engine finds where a rule's pattern occurs in a graph and applies the rule's changes there. The public surface is small: [[#apply]], [[#find]] and [[#history]]. Everything below `fn outside` is how matching works, which you don't need in order to use it.

To change the engine, read in this order:
1. [[#outside]]: from a name and arguments to a rule's number, and how errors come back.
2. [[#frames]]: where variables live.
3. [[#matches]]: one search from start to end, with [[#lock]] keeping elements apart.
4. [[#run]]: the search itself, step by step through a plan made in [[crates/winter-graph/src/plan.rs#file]]. [[#nested]] has the less common steps.
5. [[#apply-matches]]: from matches to changes. The changes themselves are in [[crates/winter-graph/src/rewrite.rs#file]].

How matches are ordered, and why, is in [[docs/graph-engine.md]] and [[concept:match-order]].

## engine-struct
at: 34-64
sym: /// Runs a program on graphs.
kind: purpose invariant pitfall
concepts: match-order
hash: 527d8c8bcf43
up: f483c5b8

An `Engine` holds *working state* for running one program: variables, which elements the current search has used (`stamps`, to keep matching isomorphic: [[concept:isomorphic]]), and plans for each rule ([[#planned]]).

**`resume` is not where the last search stopped.** It is only a flag, set while a search is ending. The place to carry on from is written into the *graph* ([[crates/winter-graph/src/graph.rs#resume]]), so a snapshot takes it along: a new engine on a snapshot finds the same match next as the old engine on the original would, if both have the same plan.

**The plans do make an engine depend on its past.** They are made from the size of the graph at the time and kept for a while, so an old engine and a new one can find a different match first in the same graph. Two engines on two copies are safest when the copies must agree exactly. An engine must not be shared between threads that work at once, so give each independent graph its own. redraw's lens does this for its copy ([[redraw:src/world.rs#split]]).

`output` collects what rules `emit`, and `history` is the record kept when [[#history]] is switched on.

## history
at: 174-185
sym: /// Starts or stops keeping a record
kind: usage
concepts: rule
hash: 5bd9c2129877

`record(true)` makes the engine keep a `Firing` for every rule applied, including rules run from sequences inside other rules: which rule, what it matched, and what it made. `take_history()` hands the list over and starts a new one. It's off by default because it costs memory on every rule, and because it turns off a faster way of applying rules that only set values ([[#apply-matches]]).

Three things to know when reading the list ([[concept:recorded-causes]]):
- **A rule comes before what it `exec`s**, because its `Firing` is added after its own changes and before the deferred work. But a rule run by an `exec` *inside an* `eval` comes before the rule around it.
- **Rules that change nothing leave no trace**: a `test` without `return` is passed over.
- `matched` has nested patterns and element parameters in it, but not what a `negative` looked at. `made` has new and retyped elements, so an element can be "made" more than once.

Elements in the list may have been deleted since. Look with `has_node` before reading them. redraw's stepper uses it to show which rules a `Tick` really ran ([[redraw:red/demos/stepper.rs#file]]).

## apply
at: 187-214
sym: /// Applies a rule to the first match found
kind: usage runtime
concepts: rule-parameters all-bracket
ask: activity:trace-order
hash: 1e7b4fafeea4
up: f3b4cc2e

The two ways to run a rule from Rust:
- `apply(graph, "Rule", &args)` rewrites the **first** match found. It returns `Ok(None)` if there was none, or `Ok(Some(values))` with what the rule `return`s. "No match" is a normal result, not an error.
- `apply_all` finds **every** match first and then rewrites each: the Rust equivalent of `[Rule]` in a sequence ([[concept:all-bracket]]). It returns how many there were.

`args` must match the rule's parameters in number and type: nodes as `Value::Node`, made with `node_id.into()`. A wrong count is a `RuntimeError`, not a panic. So is a missing rule name. Runtime errors from inside a rule, such as reading an attribute of null, also come back as `RuntimeError`.

**A runtime error does not undo anything.** What the rule had done before the error, and what earlier matches did in `apply_all`, stays in the graph. To be able to go back, keep a [[crates/winter-graph/src/graph.rs#snapshot]] first.

A node that has been deleted, is null, or has the wrong class for its parameter is *not* an error. The rule just does not match ([[#accepts]]).

Example: [[redraw:src/world.rs#apply]].

## find
at: 216-235
sym: /// Finds every match of a rule without applying it.
kind: usage
hash: 158b99bc4634

Every match of a rule, applying none of them. Each `Match` gives its elements by the names used in the rule: `m.get("a")` for `a:Plot`. `get` panics on a name that isn't in the rule.

A rule with an empty pattern has one match, with nothing in it. That is why `frames` counts matches and does not just cut up the list of values: there may be none to cut.

Good for questions ("what could happen?") and for tools. [[redraw:demo:stepper]] draws Spread's matches from this.

## firing
at: 26-33
sym: pub struct Firing
kind: purpose
concepts: recorded-causes
hash: 6058db57c59a

One use of a rule, as kept by [[#history]]. `matched` and `made` are lists without names. To know which element is which, look at its class, as [[because:src/story.rs#file]] does.

## found
at: 66-94
sym: pub(crate) type Parts
kind: purpose
concepts: iterated subpattern
hash: bb2f892c943e
up: 8278adba

How a match with nested patterns is kept. The outer pattern's values sit in `Matches::values`, one frame after another with no gaps, so a rule with 1,000 matches makes one allocation and not 1,000. What was found for each `iterated` or subpattern is a `Found`, in a list by **site**: a number the checker gives to each such place in a rule ([[crates/winter-graph/src/code.rs#parts]]). A `Found` has parts of its own, so the structure is a tree of the same shape as the match.

An `alternative` has no site. Its values are in the outer frame, and a slot says which case it was.

## match-names
at: 96-113
sym: pub struct Match {
kind: pitfall
concepts: pattern
hash: 1e1fe5644864

What [[#find]] gives. It holds a copy of the values, so it stays valid while the graph changes, but the elements in it may not: check with `has_node` after changing anything.

Only names of the rule's own pattern can be asked for. Names inside a `negative`, `iterated` or `alternative` make `get` panic.

## planned
at: 123-146
sym: struct Planned {
kind: rationale runtime pitfall
concepts: search-plan match-order
hash: ec53e6036edb

The plan for one rule, kept between uses. Comparing a plan with the graph takes longer than many searches, so it is only looked at on uses 1, 2, 4, 8, 16, and from then on every 32nd. Between those, an old plan is used even if the graph has grown a thousandfold.

**What this can do to you:** in an experiment, a rule was used once on a graph of 6 nodes. Three nodes were then added. That engine found one match first, a new engine found another. Both matches were right. Code that needs the *same* first match on two engines should make both at the same moment, or make the match unique.

## outside
at: 237-266
sym: fn outside<T>
kind: runtime invariant
concepts: rule-parameters
hash: ffda8094d2f9

The one way in from Rust. It looks the rule up by name (a hash of a string on every call: small, but not nothing in a loop over thousands), checks the number of arguments, does the work, and then takes the error, if any, and puts "in RULE:" before it.

**Errors are state, not return values.** Deep inside, a problem calls `fail`, which keeps the *first* one and returns a harmless value such as null. Everything that loops or recurses looks at `self.error` and stops. If you add a loop to the engine, it must do so too, or a broken rule may run for ever. Taking the error at the end is also what makes the engine fit for use again.

## frames
at: 277-313
sym: // Frames
kind: runtime invariant
concepts: rule
hash: 47df1c23b8f5

All variables of everything in progress are in one long `Vec<Value>`. Each rule, subpattern or function in progress has a **frame**: a stretch of it that begins at `base`. A variable is a number, its *slot* within the frame, given out by the checker. Reading one is an addition and an index.

`with_frame` adds a frame at the end and drops it after. The invariant is that whoever changes `base` puts it back. The places that do so by hand are [[#nested]] (`Use`) and [[#apply-matches]], and they are the ones to look at first if variables turn up with each other's values.

`index` gives `u32::MAX` for a slot with no element in it. That is the number you will see in a panic if a step runs before what it needs has been found.

## accepts
at: 317-333
sym: fn accepts(
kind: pitfall
concepts: rule-parameters
hash: 3bce1832f9e8
up: 8c80dcaa

Whether the arguments suit the parameters. If not, there is no match and no error. That is a deliberate convenience: a rule can be applied to a node that may have died. It also hides mistakes: passing the wrong node, or null, looks exactly like "the rule did not apply".

A value for a `var` parameter is not checked at all. The comment says the checker has made sure of it, which is true for calls between rules. **From Rust nothing has**: `Value::Int` for a `double` parameter gets in, and is found out later, if a rule does arithmetic with it ([[crates/winter-graph/src/rewrite.rs#arithmetic]]).

## matches
at: 335-396
sym: pub(crate) fn matches(
kind: runtime subgoals
concepts: pattern isomorphic
hash: 3f05d34efef3
up: f483c5b8

One search, start to end:
1. Give up if there is an error already or the arguments do not suit ([[#accepts]]).
2. Make the `stamps` long enough for every element.
3. Get a plan ([[#planned]]).
4. Begin a new scope and lock the arguments. If the same node was given twice without `hom`, there is no match ([[concept:hom]]).
5. [[#run]] the plan. For each full match, the closure copies the frame into `matches`. It returns true, "stop", when there are `limit` of them.
6. Undo the locks and go back to the outer scope.

Only a search that stops because it has *enough* sets `resume`, and only then is the place remembered ([[crates/winter-graph/src/graph.rs#resume]]). So `apply` moves the starting place. `apply_all` and `find`, which have no limit, do not. That is why the methods take `&mut Graph` even for a `test`.

## lock
at: 398-427
sym: fn enter_scope
kind: rationale invariant
concepts: isomorphic hom
ask: activity:investigate-lonely
hash: b1e72bc0126e

How two parts of a pattern are kept from matching the same thing, without clearing anything between searches. Every search gets a new number, its **scope**. Using an element writes the scope into its stamp. A stamp with another number is from an old search and means "free".

`trail` remembers each stamp's old value, so that going back is a matter of undoing ([[#run]]). When scopes run out at 2^32, all stamps are cleared once.

A `negative` begins a scope of its own, in which only what it mentions is locked. **So an unmentioned outer element is free, and a `negative` can match it:** `a:A; negative { b:A; }` never matches, as `b` can always be `a` ([[activity:investigate-lonely]]).

## run
at: 449-582
sym: /// Goes through every way
kind: runtime rationale
concepts: search-plan pattern
hash: 1a7f70da2fc2
up: 728f55f7

The heart of the engine: backtracking search, written as recursion. Each call does the first step of the plan in every way it can, and for each way calls itself with the rest. When no steps are left, `done` is called with a full match in the frame.

`done` says whether to **stop**. False means "go on looking", and the search undoes its last choice and tries the next. True goes all the way up. This is why every step has the same ending: run the rest, undo the locks, return if stopped.

The steps, in the words of [[crates/winter-graph/src/plan.rs#steps]]:
- `Lookup`: every element of some classes;
- `Follow`: every edge at a node, and the node beyond. A loop is in both of a node's lists, so the second pass leaves it out;
- `Beyond`: the far end of an edge that was followed before;
- `Ends`: the nodes of an edge. Undirected or `<-->` edges are tried both ways round;
- `Check`: a condition.

Values are not cleared on the way back, only overwritten. Slots can hold leftovers from choices that were given up, which is why [[#intact]] has to be careful.

## stack
at: 584-595
sym: /// The less common steps
kind: rationale pitfall
concepts: subpattern
hash: 625cfc494d0c
up: 088d251d

One step of a plan is one level of recursion, so the size of `run`'s stack frame matters. That is all this split is for: `#[inline(never)]` keeps the large local variables of rare steps out of the common ones.

**How deep a pattern can go depends on the thread.** On Windows' main thread (1 MiB of stack), in a release build, a subpattern that calls itself along a chain was fine with 400 nodes, and with 500 it was an error: "this goes too deep, and may be calling itself without end". A debug build has less room. Linux usually gives the main thread 8 MiB, so what works there can be too deep on Windows. A job has 64 times as much ([[crates/winter-graph/src/job.rs#background]]).

The error is there because a stack overflow cannot be caught and ends the program. `can_go_deeper` is asked wherever rules can call themselves: here for subpatterns, in [[#apply-matches]] and in [[crates/winter-graph/src/rewrite.rs#calls]]. How it knows is in [[crates/winter-graph/src/stack.rs#file]].

Long *sequences* had the same trouble until the checker began to flatten them ([[crates/winter-graph/src/check.rs#sequences]]).

## nested
at: 596-780
sym: match step {
kind: runtime subgoals pitfall
concepts: alternative iterated subpattern negative
hash: ee494e663ee7
up: b1ca20ad

The steps for nested patterns. They differ in who decides what comes next:

1. **`Absence`** (`negative` and `independent`) runs its own steps to the first match and throws the match away. Only whether there was one counts.
2. **`Alternative`** runs each case with the rest of the plan *inside* it. If the rest fails for the first case, the second is tried. With no limit on matches, all fitting cases give one each ([[concept:alternative]]).
3. **`Iterate`** runs its steps to a first match, over and over, and keeps each. What one repetition used is locked again before the next. It is greedy: it never tries again with fewer. A repetition that uses nothing new ends it, or it would go on for ever.
4. **`Use`** (a subpattern) makes a new frame, but goes back to the *caller's* frame to run the rest, and returns to its own for the next try. So the rest of the plan runs while the subpattern's frame is still there.

Elements of nested patterns are looked for after everything in the outer pattern, wherever they are written ([[crates/winter-graph/src/plan.rs#plan]]).

## absence-panic
at: 652-671
sym: Step::Absence {
kind: runtime invariant
concepts: negative
hash: d91e5196ef9f
up: 08dde5ef

Before the search inside begins, the outer elements that the `negative` or `independent` names are locked, so that nothing inside can be the same one:

```
rule R { a:A; negative { a; b:A; } }      // there is no other A
```

This is all that naming `a` by itself does. In a condition it would not be locked ([[crates/winter-graph/src/check.rs#patterns]]).

**Each must have been found by now.** The loop does not check: an empty slot would give `u32::MAX` as an index, and a panic. The planner sees to it ([[crates/winter-graph/src/plan.rs#absence-ready]]).

## yields
at: 778-781
sym: Step::Yield(body)
kind: runtime
concepts: yield-def
hash: cb290ff0b8da
up: ab1c10df

A `yield { }` block in a pattern runs as the last step of its own pattern, while the search is still going on. It can run many times for matches that are then thrown away.

So it may set variables and `emit`, and nothing else. The checker refuses `yield { a.v = 3; }`, `yield { rem(a); }`, global variables, procedures and `exec`: a search must leave the graph as it was. A function called from it could still change something, which the linter warns of. A `yield` in a nested `modify` runs once per match, much later ([[crates/winter-graph/src/rewrite.rs#phases]]).

## apply-matches
at: 808-887
sym: pub(crate) fn apply_matches(
kind: runtime invariant subgoals
concepts: all-bracket exec
hash: 1bbda0aa8a03
up: ab1c10df

From matches to changes, one match after another:
1. If anything has been deleted since the matches were found, see whether this one is still whole ([[#intact]]), and pass over it if not. The test is one comparison of `graph.deletions` in the usual case.
2. Copy the match into a new frame and carry out the rewrite ([[crates/winter-graph/src/rewrite.rs#phases]]).
3. Add to the history.
4. Do what was put off: `exec` and `emit` after `---`, each in a *copy* of the frame as it was at the end of the rewrite.

So with `[R]`, the `exec` of the first match runs before the rewrite of the second. `count`, and what `apply_all` returns, is how many were applied, which can be fewer than were found.

**Only existence is checked again, not conditions.** If the first match sets `x.done = true`, a second match of the same `x` found under `if { !x.done; }` is applied all the same ([[concept:all-bracket]]).

A class can change too, by retyping, and the match is applied all the same. If it then uses an attribute that the new class does not have, that is an error, unless the new class has another attribute in the same slot: then it gets that one.

## evaluate-matches
at: 892-925
sym: /// For rules that change no structure.
kind: rationale
concepts: eval
hash: aca0b71863a1
up: 947292b2

A fast way for the most common kind of rule, those that only have an `eval`: work directly in the packed list of matches instead of copying each into a frame. `only_evaluates` is worked out by the checker, and must be false if the rewrite has anything else ([[crates/winter-graph/src/check.rs#patterns]]). If you add a kind of rewrite, add it to that list, or it will be left out in silence.

It is not used while recording, since `Firing`s need the rest.

## intact
at: 944-975
sym: /// Whether everything a pattern matched
kind: invariant
concepts: all-bracket
hash: 561bb8b34a90

Is everything in this match still there? It follows the pattern and not simply the frame, because slots of alternatives that were tried and given up still hold elements that were no part of the match. The slot of an alternative says which case to look at.

Subpatterns are not looked into. Rewrites pass over elements that are gone, so nothing breaks, but a rule may be applied where part of its subpattern has been deleted by an earlier match.

[[#history]] uses `note_matched` just below, which walks the same tree. Change one, and look at the other.

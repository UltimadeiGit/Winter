These notes are about the advice: what is allowed but unwise, and what GrGen would refuse. For how a file gets here, see [[crates/winter-lint/src/lib.rs#problems]].

## file
at: file
kind: overview
concepts: lint
hash: 117ab5bdd4ac

One walk over the syntax tree, with 20 kinds of advice given along the way. It runs only on programs that the checker has passed, so names exist and types suit.

**The parts:**

- names that GrGen reserves ([[#words]]);
- scopes, and who uses what ([[#declare]], [[#scoped]], [[#call]]);
- patterns ([[#pattern]], [[#never-matches]], [[#iterated-endless]]);
- rewrites ([[#rewrite]], [[#wrong-side]], [[#deleted]]);
- statements and expressions ([[#settings]], [[#same]], [[#division]]);
- sequences ([[#endless]]).

**To add a lint:** call `warn` or `differs` at the right point of the walk ([[#levels]]). Then add its name to `package.json` and the table in the README under `editors/vscode`, or VS Code marks it as unknown in the settings, and add a case to `warns_about_what_makes_no_sense` or `warns_about_what_grgen_refuses` ([[crates/winter-lint/tests/lints.rs#file]]).

## words
at: 24-105
sym: const RESERVED
kind: rationale
hash: 9d4d85674bb8

Winter's lexer has no keywords: `edge`, `exact` and `pattern` are ordinary words that the parser reads by where they stand ([[crates/winter-graph/src/syntax/lexer.rs#file]]). GrGen reserves them. This table is what lets the linter say so.

`BUILT_IN` is odder. GrGen lets *one* thing be called `double` and refuses the second, so those uses are gathered during the walk and only reported at the end if there are two or more (`borrowed_names`). Rules and routines do not count towards it.

Both only give information: Winter does not mind. Writing the name in single quotes, `'edge'`, suits both engines and silences the first.

### deeper
The lists were found by giving GrGen the same text, says the header of the tests. I have not run GrGen to confirm them.

## lint
at: 108-124
sym: pub fn lint
kind: usage
hash: 81901013cd06
up: 0405db7a

The only way in. `is_quoted` is a function because the syntax tree has forgotten whether a name was in quotes: the caller goes back to the text to look.

Findings carry a `Position`. [[crates/winter-lint/src/lib.rs#to-place]] turns it into something to underline.

## thing
at: 133-142
sym: struct Thing
kind: subgoals
hash: b3ce62ab1825

What the walk remembers for each name:

- `kind`: node, edge or variable, with its class if known, for [[#never-matches]] and `hom`;
- `is_output`: a `def` of a pattern or rewrite, which GrGen wants set with `yield`;
- `is_used`: set by `mention`;
- `unused`: what to call it in the hint. **`None` means never complain**, which is how loop variables and the names in a rule's own pattern are let off.

Things are never removed. A scope holds indices into the list, so a finding can still point at a thing after its scope has closed.

## settings
at: 144-154
sym: enum Setting
kind: rationale
hash: 60c0d14bc79d

The same statement can be fine in one place and refused by GrGen in another, so the walk carries where it is. `if` is allowed in `eval` after the `---` and not before it. Setting an attribute is allowed in a procedure and not in a function.

`within_setting` also puts the count of loops back to 0. An `exec` inside a loop is not itself in that loop, so a `break` there has nothing to break.

## levels
at: 184-191
sym: fn warn
kind: usage
hash: dd89fe16d709
up: 4176cbea

The choice between these two is the meaning of the advice:

- `warn`: hardly anyone means this, whichever engine runs it.
- `differs`: **works in Winter, refused by GrGen**. Only information, as a game that will never be run in GrGen can ignore it.

Hints for unused things call `report` themselves. The levels are only defaults: a user's `grgen.lint.levels` setting can change them in the editor ([[editors/vscode/extension.js#show]]), but not on the command line.

## everything
at: 193-255
sym: fn everything
kind: runtime
hash: 3bfc4512e796

The order is: model, globals, rules, subpatterns, functions, procedures, then the two that need the whole picture: borrowed names and unused routines.

Rules are never reported as unused. The game calls them by name from Rust, which the linter cannot see. For the same reason a rule's pattern is read with `is_private: false` ([[#pattern]]).

## scoped
at: 304-326
sym: fn scoped
kind: runtime
hash: c0ac48cf00f6

Opens a scope, reads what is in it, and on the way out reports whatever was declared and never mentioned. Sorting the indices puts the hints in order of declaration, as a `HashMap` has none.

A leading `_` silences the hint. That is the thing to do for a parameter that a rule must have but does not need.

## declare
at: 332-353
sym: fn declare
kind: pitfall
concepts: negative
hash: a1f74bdaa390

Where `hidden-name` comes from. It is a warning rather than information because the mistake is so easy to make:

```grgen
rule W { x:A; negative { x:A; } }
```

This reads as "x is an A, but not...". In fact `x:A` declares *another* node, which hides the first. To say something about the same `x`, write it without a class: `negative { x -:E-> :A; }`. See [[activity:investigate-lonely]] for what a second, unrelated node in a `negative` does.

Setting `also` on the last finding is what gives the editor its link to the name that is hidden.

## call
at: 361-366
sym: fn call
kind: runtime
hash: eeaf527db51d

A function that only calls itself is still unused, so a call from within does not count. It looks one step only: `f` calling `g` and `g` calling `f`, with nothing else calling either, gives no hint.

## pattern
at: 390-470
sym: fn pattern
kind: subgoals
concepts: pattern
hash: d9450e57fe5a

Three passes over the same items, because a pattern may use a name before the line that declares it.

1. Declare every node, edge and `def`.
2. Declare what the rewrite's parameters and `def`s add.
3. Read everything that mentions names: conditions, nested patterns, uses of subpatterns.

The rewrite goes last, in a scope of its own inside the pattern's.

**`is_private`** says whether anything outside can read the match by its names. It is false for a rule's own pattern, since Rust can ask a match for `"a"` ([[crates/winter-graph/src/engine.rs#file]]), and true for anything nested and for subpatterns. That is why an unused node is only hinted at inside `negative`, `iterated` and the like.

## iterated-endless
at: 442-448
sym: finds_anything
kind: pitfall
concepts: iterated
hash: 54b32ad5f8ba
up: 51fac2a6

`iterated { if { a.v > 0; } }` takes nothing new, so nothing says how often it should match. `finds_anything` looks for a node or an edge of its own. A subpattern or a nested pattern counts too, whatever is in it, but not a `negative` or an `independent`.

**In Winter it does not run for ever**: the engine stops after the first repetition that used nothing new ([[crates/winter-graph/src/engine.rs#nested]]). So it happens once, which is what `optional` or a plain condition would say more clearly.

An `optional` matches at most once, so it is let off.

## never-matches
at: 532-573
sym: fn can_match
kind: runtime
concepts: node-class
hash: f69095c64e2f

Asks the model whether *any* class could fill this place. Three ways to fail:

- the class is abstract and has no descendants;
- a directed class is drawn without an arrow, or an undirected one with one;
- `\` leaves out every class that is left.

It knows only about classes. `if { a.v > 3 && a.v < 2; }` is just as hopeless and is not noticed.

## rewrite
at: 628-697
sym: fn rewrite
kind: runtime
concepts: rule
hash: 0ee3612a7c47
up: 0bcafcaa

Winter does the parts of a rewrite in a fixed order, whichever side of the `---` they are on ([[crates/winter-graph/src/rewrite.rs#phases]]). GrGen cares. `late` is the number of items before the `---`, so `i >= late` means "after it".

Everything about sides comes from that comparison: `wrong-side` ([[#wrong-side]]), and `early-eval`, through the setting that `eval` is read in ([[#settings]]).

## deleted
at: 636-643
sym: let mut deleted
kind: pitfall
concepts: rule
hash: 62aa3e5e2d0b

What is deleted is gathered first, because `exec`, `return` and a kept node may be written before the `delete` and still suffer from it.

It catches `delete(a); --- exec(T(a));`: by the time `T` runs, `a` is gone. It looks only for the bare name. `exec(T(a.v))` is not mentioned. Nor is anything about another name for the same node, or an `exec` inside `if` in an `eval`.

## wrong-side
at: 732-767
sym: fn side
kind: rationale
hash: 661e50845245

GrGen's rule in one table: nodes, edges, `delete` and the rewrites of subpatterns go before the `---`; `evalhere`, `emit`, `emithere`, `exec` and `def` go after. `eval` and `return` may be on either side.

No rule file in the demos breaks this (I ran the linter over them all), though Winter would run them either way. A new rule that does stands out.

## assign
at: 916-933
sym: fn assign
kind: runtime
hash: 4eebdd7e0f0b

A target is not a use. `def var i:int; i = 3;` still leaves `i` unused, unless it is an output, where handing the value outwards is the point.

`missing-yield` is about those outputs. Winter takes `n = 3` and `yield n = 3` alike for a `def` in a pattern; GrGen insists on the second ([[concept:yield-def]]).

## division
at: 1053-1067
sym: Divide | Remainder
kind: pitfall
hash: 5de6537c99f5

`1/2` is 0, because both are whole numbers. Dividing by a written `0` is always reported, whatever is on the left. Apart from that, the lint fires only when both are written out and something is lost: `4/2` is fine, and `a.v/2` is not looked at, though it loses a half just as often.

## endless
at: 1182-1199
sym: fn never_changes
kind: pitfall
concepts: sequence
ask: activity:predict-endless
hash: 8851fa24bfa1

`[Test]*` or `Test*`: a `test` changes nothing, so if it succeeds once it always will. The same goes for a rule that is only asked about (`?Rule*`), for `true*` and for a block of computations. A test with outputs, or one whose arguments call something, is let off, as either could make the next time different.

**What it does not find** is most endless loops:

- `(A && B)*` with two tests. Only a single rule is looked at.
- `Grow*` where `Grow` adds a node and asks for nothing. It changes the graph, so it is not judged at all.

No warning is not a promise that a sequence ends.

## same
at: 1337-1353
sym: fn is_same
kind: rationale
hash: c6a367ac7b20

Two expressions are the same if they are *written* the same, name for name. `random() == random()` is not, since a call can give something else the second time, and `a.v + 1 == 1 + a.v` goes unnoticed.

It is used for comparing something with itself, for assigning it to itself and for a choice with two equal sides.

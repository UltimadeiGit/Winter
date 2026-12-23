Notes on checking a rule file.

## file
at: file
kind: overview
hash: 6588571d1476

Checks a parsed rule file against GrGen's rules of the language: types, names, where each construct may appear, and what Winter does not support. The result is a `Program`. It's long because the language is. As a user you need only [[#program-new]]. The same checks power `winter check FILE` and the VS Code linter in `editors/vscode` ([[crates/winter-lint/src/lib.rs#file]]).

It does two jobs at once: it finds mistakes, and it *translates* the tree in [[crates/winter-graph/src/syntax/ast.rs#file]] into [[crates/winter-graph/src/code.rs#file]]. So there is no way to check without translating, and none to run without checking.

Reading order: [[#passes]] for the whole, [[#body]] and [[#scopes]] for names and slots, then [[#patterns]], [[#rewrites]], [[#expressions]] and [[#sequences]].

## program-new
at: 76-80
sym: impl Program {
kind: usage
concepts: graph-model rule
hash: 29ebb5650689
up: 496300da

`Program::new(&syntax::load(path)?)` turns a parsed file into something an [[crates/winter-graph/src/engine.rs#engine-struct|Engine]] can run, or returns the first problem found. Call it once at start-up and share the result with `Arc`, as [[redraw:src/world.rs#new]] does.

`winter check FILE` on the command line shows the first problem too, as it uses this method. To see *every* problem, use `Program::check`, or run `cargo run -p winter-lint -- FILE` ([[concept:lint]]).

## passes
at: 82-165
sym: /// Checks a parsed rule file, and carries on
kind: runtime subgoals
concepts: rule
hash: 631a9bf662f3

Three passes, since rules can use what is written further down:
1. **Headings**: globals, and the name, parameters and results of everything that can be called. If any is wrong it stops here, as everything after would be full of mistakes that follow from it.
2. **Patterns alone**, for the names in each rule. A `for` over matches reads them by name (`m.a`), perhaps from a rule further on.
3. **Everything**, patterns included, this time with rewrites.

Patterns are checked twice, so each mistake in one comes up twice. `note` keeps it once.

**The numbers of rules are places in these lists.** `declare` gives a name the number of names so far, and the list of rules must come out in the same order with none missing. That holds because a program with any mistake is thrown away at the end.

## body
at: 62-74
sym: struct Body<'a> {
kind: purpose
concepts: rule
hash: e274c6d0133b

What is known while one rule is checked. `next` is the next free slot. It only goes up, so nested scopes never share slots. A rule with many variables has a big frame, which is copied for every match.

## problems
at: 175-196
sym: impl Shared {
kind: rationale
concepts: lint
hash: 04f5e1c58555

How checking goes on after a mistake. A function returns its first mistake with `?` as usual. Where several things can be checked apart from each other, `each` (below) notes a mistake and goes on with the next.

The danger is mistakes that only follow from others: a node whose class is unknown makes every use of it "wrong". So names that failed are declared all the same where possible, `block` stops when a statement did not declare what later ones may use, and `side` passes over a failed rule in a sequence only if it returned nothing. If you add a check and one mistake gives five messages, look here. `a_mistake_does_not_cause_others` in [[crates/winter-lint/tests/lints.rs#file]] tests for it.

## scopes
at: 379-421
sym: fn slot(&mut self) -> Slot
kind: runtime
concepts: rule
hash: 7194656b1837
up: 134169e1

Names are looked for from the innermost scope outwards. A nested pattern, rewrite or block is a scope. The same name twice in *one* scope is a mistake. A name that hides one further out is allowed, which GrGen refuses, and the linter warns ([[crates/winter-lint/src/lints.rs#declare]]).

## element
at: 458-557
sym: fn element(
kind: runtime
concepts: pattern inheritance retype
hash: c89b22914e30

One node or edge in a pattern. Without a class it is a mention of something found elsewhere. With one, it is new, and the set of classes it may have is worked out: the class and its descendants, without those after `\`, without abstract ones, and for edges only those that can be drawn that way.

If the set is empty the pattern can never match. That is no mistake here. The linter says so.

## path
at: 559-635
sym: fn path(
kind: runtime invariant
concepts: edge-class pattern
hash: dca165db5780
up: 4452cc38

`a -e:E-> b <-- c`, piece by piece. An edge with no class written gets a built-in one by **number**: 0 for `?--?` (any), 2 for `--` (undirected), 1 for an arrow. These are the roots declared first in [[crates/winter-graph/src/model.rs#names]], and must agree with it. `rewrite_path` has the same numbers for new edges.

## patterns
at: 637-705
sym: /// Checks a pattern and, if asked, its rewrite.
kind: runtime invariant
concepts: pattern condition
hash: 7f7aaeea35a0
up: b082f96e

Elements first, then everything else, so a condition can stand above what it mentions.

`only_evaluates` at the end lists every other part of a rewrite. It lets the engine take a short cut that looks at `eval` blocks only ([[crates/winter-graph/src/engine.rs#evaluate-matches]]). **Add a new kind of rewrite and forget it here, and rules that also have an `eval` will leave it out in silence.**

## nested-patterns
at: 707-832
sym: /// Anything in a pattern but what it declares.
kind: runtime pitfall
concepts: hom negative iterated alternative
hash: a9913deed791

Conditions, `hom`, and patterns within patterns.

`hom(a, b)` only works on elements declared in *this* pattern, before it or after, or given to it. For a `negative`, `mentioned` collects outer elements that its paths name. A name that only stands in a condition or `hom` is not among them, so `negative { b:A; if { b != a; } }` does not lock `a`. The condition does the work.

## rewrites
at: 864-945
sym: fn rewrite(
kind: runtime subgoals
concepts: rule retype
hash: d62718b0b889

1. Go through the paths and give a slot to everything new, so that values can mention it.
2. Check classes and starting values of the new elements.
3. Mark retyped elements as `kept` ([[#kept]]).
4. Check the rest: deletions, `eval`, `exec`, returns.
5. For `replace`, turn everything matched and not mentioned into a deletion.

In step 5 "mentioned" means in a *path*. Something only used in an `eval` of a `replace` is deleted.

## kept
at: 1728-1740
sym: let (slot, value_type) = self.attribute
kind: runtime pitfall
concepts: retype
hash: 21f26ebd93f6
up: 61405f7a

After `b:B<a>`, the old name `a` still means the old values. When something reads `a.x`, a slot is set aside, and the engine saves all old values there before retyping ([[crates/winter-graph/src/rewrite.rs#keep]]). If nothing reads them, nothing is saved.

**Starting values are checked before `kept` is filled** (step 2 before step 3 in [[#rewrites]]). So `@(z = a.only)` is turned into a plain read of the element, which is of its new class by the time it runs: a wrong value or a panic. See [[crates/winter-graph/src/rewrite.rs#initial-values]]. Retyped elements have it worse, as their values are checked in step 1.

## convert
at: 1569-1609
sym: /// Whether a value of one type can go
kind: runtime
concepts: computation
hash: 3e94596975ee

What turns into what without being asked: a whole number or enum into a `double`, an enum into an `int`, and **anything into a string**. The last is convenient for `emit`. It also means that giving a node where text is wanted is no mistake.

A `double` never becomes an `int` by itself. Write `(int)x`. `null` suits text, elements, objects and graphs, but not numbers or arrays.

## expressions
at: 1675-1742
sym: fn expr(
kind: runtime
concepts: eval
hash: 14c6a018f87a

Gives the code for an expression, and its type. A name in an expression can be a variable, an element or a class, and is looked for in that order of closeness, so a node called `Plot` hides the class `Plot`.

Reading `m.a` of a match becomes an index into the array of the match's values, with the number of `a`'s slot. That relies on pass 2 of [[#passes]] giving `a` the same slot as pass 3. It does, as elements get their slots before any nested part or rewrite.

## operators
at: 1873-1995
sym: fn binary(
kind: pitfall
concepts: computation
hash: d53c9ebd86ea
up: e9692bd7

`&` and `|` on booleans in an *expression* are the same as `&&` and `||`: the second side may not be looked at. In a *sequence* they are different ([[crates/winter-graph/src/rewrite.rs#sequences]]).

Between classes, `<` and `<=` mean "derives from". `+` joins text if either side is text. Two graphs cannot be compared, only a graph with `null`.

## functions
at: 1997-2160
sym: fn function(&mut self, name
kind: usage
concepts: computation
hash: 284e29427fa2

Built-in functions and what they take. Functions in the rule file are looked for first, so a file can define its own `Math`-less `min` but also hide a built-in one by accident.

`Math::min`, `Math::max` and `Math::abs` keep whole numbers whole. If one side is a double, both become doubles. All other `Math` functions give doubles.

## sequences
at: 2196-2389
sym: /// One side of an operator.
kind: runtime rationale
concepts: sequence
hash: ed15e6f014ba

- **A name alone may be a rule or a boolean variable.** Rules win. So a rule called `ok` makes a variable `ok` unreadable in a sequence, without a word.
- A chain `A ;> B ;> C` comes from the parser leaning to the left, as deep as it is long. It is unrolled with a loop and becomes one `Each`. Other operators are unrolled here too, but still make nested code.
- Bodies of `if`, `while`, `for` and `in` are scopes. A variable declared inside is not seen after.
- A repeated part, `(...)*`, is not a scope: a variable declared inside goes on existing.

A test runs a sequence of 3,000 rules ([[crates/winter-graph/tests/rules.rs#file]]).

## split
at: 2392-2402
sym: /// Separates conditions joined by
kind: rationale pitfall
concepts: condition random
hash: ab654915ad4d
up: 3a8cfece

`if { a.x > 0 && b.y > 0; }` becomes two conditions, so that the first is tried before `b` is looked for. Good for speed, and the same in meaning, *unless a condition has an effect or is random*. `random()` is both: split off, it is asked before anything is found, once for the whole search. See [[crates/winter-graph/src/plan.rs#random-once]].

Notes on the parser.

## file
at: file
kind: overview
concepts: rule
hash: 518769c14fb8

Reads by hand-written methods that call each other, one for each part of the language ("recursive descent"). There is no generated code and no grammar file. The names of the methods are the grammar.

To add something to the language:
1. a variant in [[crates/winter-graph/src/syntax/ast.rs#file]];
2. reading it here, in [[#pattern-item]], [[#rewrite-item]], [[#statement]], [[#expressions]] or [[#sequences]];
3. its meaning in [[crates/winter-graph/src/check.rs#file]], and running it;
4. the linter's two readers, [[crates/winter-lint/src/lints.rs#file]] and [[crates/winter-lint/src/names.rs#file]];
5. a case in `tests/fixtures/meaning.grg`, with GrGen's output if GrGen has it.

## item
at: 26-50
sym: /// Reads declarations up to the next file
kind: runtime
hash: de072b7371c2
up: d4dbca22

The parser stops at each include and hands the name to [[crates/winter-graph/src/syntax/load.rs#loader]], which reads that file and calls again. So this one never opens a file.

## skip-item
at: 52-87
sym: /// After a mistake, goes to where
kind: rationale
concepts: lint
hash: 33f0c4fe5eaa

How to go on after a mistake: look for a word that can begin a declaration, on a later line, indented **no further** than the broken one. Counting brackets would not do, as a missing bracket is the most usual mistake.

It relies on people indenting. A rule file with everything on one line loses all that follows a mistake. If you add a word that begins a declaration, add it to `STARTS` too.

## tokens
at: 89-201
sym: // Tokens
kind: runtime
concepts: rule
hash: 55d58c69950c

The small tools: `peek` looks, `accept` takes a symbol if it is there, `expect` takes it or fails. `sees_word_then("if", "{")` looks two ahead. That is what lets `if` or `hom` be used as names elsewhere: most words are keywords only when *followed by the right symbol*. A few are always taken as such where they can stand, among them `def`, `in`, `true`, `false`, `null` and `new`, and in statements `return`, `break` and `continue`.

`attempt` tries something and goes back if it fails, throwing the error away. It is used where two tokens are not enough, for `(a, b) = ...`. A mistake inside an attempt is therefore reported as something else, further on.

`list` allows a comma after the last item.

## model-item
at: 205-284
sym: fn model_item(
kind: runtime
concepts: node-class edge-class
hash: 12cedbc3067a

Enums and classes. In a class body, `name:type;` declares an attribute, and `name = value;` gives an inherited one another default. Forgetting the type therefore gives the message "there is no attribute with this name", and that from the model, not from here.

A class without `node` or `edge` is a class of *objects*: values with attributes outside the graph.

## rule-item
at: 307-409
sym: fn rule_item(
kind: runtime pitfall
concepts: rule subpattern
hash: 519a9fc2174f

One declaration in a rule file. "A test cannot change the graph" is enforced here, by `only_looks`: its `modify` may have nothing but `return`, and the same goes for every pattern nested in it, since their rewrites run as well. `replace` is refused even if it is empty, because it deletes what it does not name. Subpatterns need no look: their changes only happen when a `modify` calls them.

## parameter
at: 420-451
sym: fn parameter(
kind: runtime
concepts: rule-parameters
hash: 14b2924cc0c9

Three kinds: `x:Node`, `-e:Edge->`, and `var n:int`. **Without `var`, `n:int` is read as a node of class `int`**, and it is the type that settles it later. An edge is drawn like an edge, but nothing says which nodes it joins. A class with exceptions or a cast is refused here.

## pattern-item
at: 529-596
sym: fn pattern_item(
kind: runtime
concepts: pattern subpattern
hash: 2855188c63ed

One item of a pattern. The close call is at the end: `x:Door(y);` uses a subpattern and `x:Door;` finds a node. The bracket right after the name decides. Everything not recognised is taken for a path, so a misspelt `negativ { ... }` gives "expected ';', found '{'".

## path
at: 598-662
sym: fn path(
kind: runtime
concepts: edge-class redirect
hash: 2b573a8608d5
up: d7d800f2

Nodes and edges in turn, as long as something that can begin an edge follows. A node may be left out (`-:E-> b`), or be a dot.

An edge is read piece by piece: `!` (moves this end), `<` or `?`, a dash, perhaps an element, a dash, `>`, `?`, `!`. See [[crates/winter-graph/src/syntax/lexer.rs#symbols]] for why it is not one token.

## element-class
at: 684-717
sym: fn element_class(
kind: runtime
concepts: retype inheritance
hash: c6890b74666b

`T`, `T\A`, `T\(A + B)`, `T<x>`, `typeof(x)`, `clone<x>`. In `x:T<-:E- y` the `<` begins an edge and not a cast. The parser tells by the dash after it.

## rewrite-item
at: 739-828
sym: fn rewrite(&mut self)
kind: runtime
concepts: rule
hash: e196121edfd3
up: ced9cbb2

What can stand in `modify`. It keeps what comes before and after `---` apart, but the checker puts both lists together again. **Where the `---` stands makes no difference to Winter**. It does to GrGen, and the linter tells you where that matters ([[crates/winter-lint/src/lints.rs#rewrite]]).

A name followed by a bracket is a call of a subpattern's rewrite, so a misspelt `delet(x)` becomes "no pattern was matched under this name".

## statement
at: 841-926
sym: /// In a sequence's
kind: runtime
concepts: eval
hash: 621e71840cda

One statement of an `eval`, function or procedure. An assignment and a call both begin with an expression, so that is read first, and then the next token decides.

In `exec({ x = 1 })` the last semicolon may be missing. In `eval` it may not.

## expressions
at: 965-1078
sym: // Expressions
kind: runtime pitfall
concepts: computation
hash: dde16e1feefe

`binary` goes through a table from the loosest operator to the tightest, each level reading the next as its sides. Three things differ from what you may expect:
- `==` binds *looser* than `<`, as in C, and `&` looser than both. Write `(a & b) == c` with brackets;
- `in` is on the level of comparisons;
- only `string`, `int`, `double` and `boolean` can be cast to with `(int)x`.

## sequences
at: 1169-1241
sym: fn sequence(&mut self) -> Parsed
kind: runtime pitfall
concepts: sequence
hash: c72d7c0f585b

From loosest to tightest: `;>` and `<;`, `||`, `&&`, `|`, `^`, `&`, `!`, then `*`, `+` and `[2:5]`. So `A ;> B && C` is `A ;> (B && C)`, and `!A*` is `!(A*)`, which is always false. `$` before an operator makes the order of its sides random.

`=> x` stores success. It comes after `*`, `+` and `[2:5]`, so `A* => ok` stores the result of the whole repetition, but it binds tighter than all the others: `!A => ok` stores whether `A` itself succeeded. `A && B => ok` stores only the success of `B`. Use brackets, as [[keepsake:rules/keepsake.grg#file]] does.

## single-sequence
at: 1254-1384
sym: fn single_sequence(
kind: runtime pitfall
concepts: sequence subgraph
hash: 56bf04f18dee

Anything that can stand between operators. In `x = value`, the value is an *expression* and takes `&&` and `||` with it: `ok = true && Mk` is read as `ok = (true && Mk)`, and complains that there is nothing called `Mk`. End an assignment with `;>`.

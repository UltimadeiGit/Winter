A path into the engine: from running a rule file at the command line to changing what the rule language can do.

## how-rules-run
kind: path
concepts: rule pattern search-plan lint

**How rules run, from the text to the graph.** Fifteen steps, most of them short; steps 6 to 11 are the heart. You'll learn to:
- run a rule file without a game, and find out what is wrong with it;
- say which match a rule will find, in what order its rewrite happens, and why;
- find your way in `crates/winter-graph`: what each file turns into what;
- avoid the mistakes that surprise people most: lonely `negative`s, one coin for all, rules that never end;
- add something to the rule language, and test it.

You should have read some rules before, such as those of redraw ([[redraw:path:how-redraw-works]] is a gentler start). Rust helps from step 4 on. Ask the tutor when it gets in the way.

`winter` stands for `cargo run -q --release -p winter-cli --`, run from the root of the repository. The first build takes a while.

## step-run
kind: step
visit: [[red/activities/activities#trace-order]]
ask: activity:trace-order

**1. Run some rules.** No window and no game: a rule file, and the names of rules to apply. Six are applied and five of them print something. Trace what they print, then run them.

Keep one question for the whole path: *the first `Pick` took ball 3 and the second took ball 2. Nothing in the rule says so. Who decided?* By step 8 you can point at the lines.

## step-check
kind: step
visit: [[crates/winter-lint/src/lib.rs#problems]]
up: 295819a8

**2. Find out what is wrong.** Run `winter check crates/winter-graph/tests/fixtures/town.grg`. It stops at the first mistake. Then run `cargo run -q -p winter-lint -- red/activities/rules/phases.grg`: no mistakes, but advice.

Read how the linter gets both from the same engine, in three stages. Which stage did each of your two runs reach? [[concept:lint]] says what the levels mean.

## step-text
kind: step
visit: [[crates/winter-graph/src/lib.rs#file]]

**3. From text to tree.** Read the overview of the crate for the order of the files, then [[crates/winter-graph/src/syntax/lexer.rs#file]], [[crates/winter-graph/src/syntax/parser.rs#file]] and [[crates/winter-graph/src/syntax/ast.rs#file]].

Do this: copy `order.grg` and `lesson.gm` out of the repository, take the `;` after `b:Ball` away, and check it. Then put it back and write `b:Bell`. One of the two mistakes is the parser's and one is not. How can you tell from what you read?

## step-graph
kind: step
visit: [[crates/winter-graph/src/graph.rs#file]]
up: 6eaf9557

**4. What rules work on.** The graph's own notes. Look for two things: what an id is made of ([[crates/winter-graph/src/graph.rs#ids]]), and in which order the nodes of a class are kept ([[crates/winter-graph/src/graph.rs#lists-by-class]]). The second is half of the answer to step 1.

## step-pages
kind: step
visit: [[crates/winter-graph/src/paged.rs#file]]

**5. Why a snapshot is nearly free.** Before you read, guess: 200,000 nodes and 600,000 edges, how long does a copy take? And the first write after it, against an ordinary one?

Run `cargo run --release -p winter-graph --example storage` and compare. Then read how pages make it so, and [[concept:snapshot]] for what games do with it.

## step-checker
kind: step
visit: [[crates/winter-graph/src/check.rs#passes]]
up: 2677f6ba

**6. From tree to program.** The checker finds mistakes and, in the same go, turns names into numbers: each node of a pattern gets a *slot* ([[crates/winter-graph/src/code.rs#slot]]). From here on, the engine never looks up the name of a node or an attribute.

Take `rule D` in `red/activities/rules/lonely.grg` and list what must have a slot. Then read [[crates/winter-graph/src/check.rs#nested-patterns]].

## step-plan
kind: step
visit: [[crates/winter-graph/src/plan.rs#file]]
up: 058f8df8

**7. From program to plan.** A pattern says *what*, not where to start. The plan decides, by what looks cheapest in the graph at hand ([[crates/winter-graph/src/plan.rs#cheapest]]).

Take redraw's `Take(w:You, t:Thing) { t -o:On-> p:Plot; ... }`. Where would you start looking, and why not with `p`? Then read why a plan can change while a game runs, and with it which match comes first ([[crates/winter-graph/src/plan.rs#still-suits]]).

## step-search
kind: step
visit: [[crates/winter-graph/src/engine.rs#run]]
up: 7141dde0

**8. The search.** Follow [[crates/winter-graph/src/engine.rs#apply]], [[crates/winter-graph/src/engine.rs#matches]] and then `run`, which walks the plan forwards, and backwards when something does not fit.

Now answer the question from step 1 in two sentences: one for "why 3", one for "why then 2". Check yourself against [[concept:match-order]].

## step-nested
kind: step
visit: [[crates/winter-graph/src/engine.rs#lock]]
ask: activity:investigate-lonely
up: 7277d9f6

**9. Patterns within patterns.** Four small rules with a `negative`, one of which can never match. Then [[activity:predict-both-cases]], for an `alternative` in which two cases fit. Read [[crates/winter-graph/src/engine.rs#nested]] afterwards.

## step-coin
kind: step
visit: [[crates/winter-graph/src/plan.rs#random-once]]
ask: activity:predict-coin
up: d86d2e3d

**10. When a condition is asked.** As early as possible: that is what makes searches fast ([[crates/winter-graph/src/plan.rs#settle]]). It also has a consequence that few expect. Predict it, then run it.

Afterwards, look through the rules of a demo for `random()` in an `if`. What does each really do?

## step-rewrite
kind: step
visit: [[crates/winter-graph/src/rewrite.rs#phases]]
ask: activity:trace-phases
up: 0bcafcaa

**11. The rewrite.** What happens in a rewrite has a fixed order that is not the order on the page. Do the trace **before** reading the note, or it gives the answer away.

## step-sequences
kind: step
visit: [[crates/winter-graph/src/rewrite.rs#sequences]]
ask: activity:predict-endless
up: e9692bd7

**12. Rules in a row.** How `exec` runs a sequence, and what ends a `*`. After the prediction, do [[activity:modify-link]]: a rule that never ends, for you to end, with an automatic check.

## step-rust
kind: step
visit: [[crates/winter-graph/src/engine.rs#file]]
ask: activity:parsons-embed

**13. From the outside.** The few calls with which a game uses all this. Then the harder part, work in the background: read [[concept:background-job]] and [[crates/winter-graph/src/job.rs#file]], and do [[activity:explain-two-bridges]].

## step-tests
kind: step
visit: [[crates/winter-graph/tests/rules.rs#file]]
up: c700b0d3

**14. What must not change.** Run `cargo test --release -p winter-graph`. Then read what the comparison with GrGen fixes, order of matches included ([[crates/winter-graph/tests/rules.rs#as-grgen]]).

Think of a change to the plan that would make a search faster and leave every rule's meaning alone. Would this test let it through?

## step-make
kind: step
visit: [[activity:make-arcsin]]
up: de1a0ee3

**15. Add to the language.** A new function for rules, in a copy of the crate, with an automatic check. It touches the enum, the checker and the rewrite: the same journey as this path, in three lines.

From here, [[crates/winter-lint/src/lints.rs#file]] shows how to add advice, and the pitfalls [[crates/winter-graph/src/plan.rs#cast-fault]] and [[crates/winter-graph/src/engine.rs#absence-panic]] are faults waiting for someone who has come this far.

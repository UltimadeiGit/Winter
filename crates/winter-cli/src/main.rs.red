Notes on the winter command.

## file
at: file
kind: overview usage
hash: be51d9bfbb24

A tool for whoever works on the engine or writes rules, and not a way to run games, each of which is a program of its own. Two of its commands are about rules and four about a test room:
- `winter check FILE` and `winter graph FILE RULE...`: read rules, and try them out ([[#check]], [[#graph]]);
- `winter play`, `run`, `shot`, `bench`: a stand-in character in a small room ([[crates/winter-cli/src/sandbox.rs]], [[crates/winter-cli/src/test_room.rs]]).

From the repository's root: `cargo run --release -p winter-cli -- check demos/redraw/rules/redraw.grg`. The program is called `winter`, the package `winter-cli`. `winter` as a package is the library that games depend on ([[crates/winter/src/lib.rs]]).

It names the engine's crates one by one rather than going through that library. It shows which parts can be used alone.

## help
at: 12-34
sym: const HELP
kind: invariant
hash: c6aa57a74f24

Written by hand, defaults and all. The numbers in square brackets are repeated from [[#parse]], and nothing checks that they agree. One option is missing from it: `--seeds N`, which only [[#graph]] takes.

## allocator
at: 36-39
sym: /// Rules make many small
kind: rationale
hash: 90027955f23a

Rules make and drop many small lists, and Windows' own heap is slow at that. `mimalloc` takes its place for the whole program with these two lines. It isn't part of the engine: a program chooses its allocator, a library can't. **A game that runs heavy rules should add the same lines** to its own `main.rs`, or it will be slower than what you measure here. Of the demos only seasons does.

Which rules are heavy is a matter of how many matches they find and copy: see [[crates/winter-graph/src/engine.rs]].

## run
at: 60-83
sym: fn run(mut args
kind: runtime pitfall
hash: d2e998be8720

`check` and `graph` are dealt with first, as they take rule names where the others take options. For `run` the script must come **straight after the word**: `winter run --out x s.script` takes `--out` for the script and complains about `x`.

An unknown command is only noticed after its options have been read, so a mistake in both is reported as one in the options.

[[#run-script]] and [[#graph]] have the details.

## parse
at: 85-139
sym: fn parse(mut args
kind: usage
hash: 1bf4bfcbd0b4

Every option takes a value, and every command accepts all of them, also those that mean nothing to it (`bench --out`, or `play --size`: the window is always 1280 × 720). `numbers` reads any fixed count of numbers: how many follows from what it's assigned to, as in `let [w, h] = numbers(…)`.

The defaults are written out again in [[#help]].

## check
at: 141-156
sym: fn check(path
kind: usage
concepts: rule graph-model
hash: ced0442992a3
up: 384ca4dd

Does what a game does at its start, and stops there: read the files, then check them against the model ([[crates/winter-graph/src/check.rs#program-new]]). If this passes, `Program::new` in the game will pass as well.

It looks for *errors*. For rules that are allowed but probably wrong there is the linter: `cargo run -p winter-lint -- FILE`.

The counts in its answer are of the whole program, with everything `#using` and `#include` brought in.

## graph
at: 158-207
sym: /// Applies rules one after another
kind: usage pitfall
concepts: rule random
hash: 014654c4e44d

The quickest way to try a rule out with no Rust at all. It begins with an **empty** graph, so the first rule named must build something. Then each rule is applied once, in the order given:

```text
$ winter graph red/activities/rules/coin.grg Setup TossEach
seed 1: Setup applied in 0.23 ms, 1000 nodes, 0 edges
  Each took 538 of 1000
seed 1: TossEach applied in 0.18 ms, 1000 nodes, 0 edges
  Ball 1000
```

- What rules `emit` is printed before the line about the rule.
- Rules can't be given arguments here, and one that needs some stops with an error. To test one with parameters, write a rule that finds them and calls it.
- "no match" isn't a failure, and the exit code is still 0. A *wrong* rule name is an error.
- `--seeds N` starts again N times with other random numbers ([[concept:random]]), for rules like a dungeon grammar.
- The last line counts each class **exactly**, without its subclasses.

The first application of a rule includes making its plan, so don't judge its speed by that ([[concept:search-plan]]). One engine serves all seeds.

## run-script
at: 218-234
sym: fn run_script(options
kind: usage
concepts: scripted-play
hash: 8991b557220e
up: 05f8c9fc

How any game's `run` command looks: read the text, make the game, parse the script *with that game's bindings*, make the folder, play, and print one line about how it ended ([[crates/winter-app/src/run.rs#run-script]]). The last line matters more than it seems: an agent or a test reads that, and never has to look at a picture.

## shot
at: 236-246
sym: fn shot(options
kind: usage
concepts: window media-rendering
hash: 6ca1c74869af
up: 2f5700ab

The renderer without a game or a window, in four calls: `Gpu::headless`, `Renderer::for_images`, `capture`, `save_png`. Start from here to draw something in a tool of your own.

`--show objects` and `--show normals` save what the ink lines are found from ([[crates/winter-render/src/renderer.rs#view]]). When a line is missing or there's one too many, look there first.

## bench
at: 248-275
sym: fn bench(options
kind: usage
hash: 4c7da4d6c5b9
up: a0b6d706

Times each frame until the GPU has finished with it, so it includes what `--frames` in a window leaves out ([[crates/winter-app/src/run.rs#describe]]). Waiting after every frame keeps CPU and GPU from working at the same time, so the times are longer than in a real game. Use it to compare two versions, always with `--release`.

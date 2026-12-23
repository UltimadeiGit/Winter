These notes explain how files become a list of problems, and what a name means. The advice itself is in [[crates/winter-lint/src/lints.rs#file]].

## file
at: file
kind: overview
concepts: lint
hash: 4c7ff18c4658

Two functions for editors and for the `winter-lint` program. `check` says what is wrong; `meaning` says what a name refers to.

- **Errors are not made here.** They come from `syntax::read` and `Program::check` in winter-graph, the same code that a game runs. So a file with no errors here loads, and one with errors does not ([[crates/winter-graph/src/check.rs#file]]).
- **Advice** (warnings, information, hints) is added only when there are no errors ([[#problems]]).

Read [[#check]], [[#problems]] and [[#place]] for the first half, then [[#meaning]] and [[#declaration]] for the second. What ties both together is [[#tops]]: a file is judged as part of whatever includes it.

## source
at: 22-27
sym: pub struct Source
kind: usage
concepts: lint
hash: e6ea6d3ff982

A file to check. `text: None` means "read it from the disk"; `Some` is what an editor holds and has not saved. The same type is what `--json` reads ([[crates/winter-lint/src/main.rs#file]]).

Give **every** file you have, not only the one being edited. A source also stands in for the file when another one includes it, and a file that is included is only understood through its includer ([[#tops]]).

## level
at: 29-36
sym: pub enum Level
kind: invariant
hash: c8248a35ceaf
up: 4176cbea

The order matters: worst first. `main.rs` fails when `p.level <= Level::Warning`, so a new level has to go in at its place in the order. `rename_all = "lowercase"` gives the names that the VS Code extension looks up in its `SEVERITY` table ([[editors/vscode/extension.js#show]]), so a new level needs an entry there too.

What each stands for:

- **Error**: Winter will not run the file.
- **Warning**: it runs, but can hardly be what was meant.
- **Information**: it runs in Winter, and GrGen 8.6 refuses it.
- **Hint**: nothing uses it.

## place
at: 38-45
sym: pub struct Place
kind: invariant
concepts: lint
hash: 8ec3e2f56354

Two ways to count live side by side here. `Position`, from winter-graph, counts lines and columns from 1, in characters. `Place`, for editors, counts both from 0, and columns in UTF-16 units. An emoji before a mistake is one character and two units.

`Texts::place` is the only way from one to the other ([[#to-place]]), and `main.rs` adds 1 again when it prints for people. If underlines are off by one, look for a place that was made by hand.

## check
at: 69-89
sym: pub fn check
kind: runtime
concepts: lint
hash: e20f8a239b11

What it does with, say, a model `m.gm` and two rule files that use it:

1. Find the files that no other includes ([[#tops]]). Here, the two rule files.
2. Get the problems of each, with all it includes. A mistake in `m.gm` turns up twice.
3. Put them into a `BTreeMap` keyed by the problem itself, with a count. That removes the repeats, and sorts by file, line and column, since `Place` comes first in `Problem`.
4. Keep an `unused-routine` only if the count equals the number of tops that include the file.

Step 4 is there because a shared function that one game leaves alone is not unused if another calls it. All other problems need only one top to report them.

### deeper
The result depends on what you pass in. A file with a function that only `other.grg` calls gives `nothing uses the function` if you check a different includer alone. The extension passes every file in the workspace; on the command line that is up to you.

## meaning
at: 109-152
sym: pub fn meaning
kind: runtime
concepts: lint
hash: 295b3382a515
up: f46f3ed8

Answers "what is this name?" for hovering, going to a definition and finding references.

1. Resolve every name in every top ([[crates/winter-lint/src/names.rs#resolve]]).
2. Find the mention under the cursor. `start..=end` takes in the end, so a cursor just after a word still counts.
3. Follow it to its declaration.
4. Gather the mentions of the same declaration from **all** tops that include its file. This is why finding references to a class in a model finds them in every game that uses it.

Nothing is kept from one call to the next: each hover reads and parses everything again.

It works on files with mistakes too, as far as they could be read: unlike `problems`, it never asks for the checker's opinion.

## tops
at: 155-167
sym: fn tops
kind: rationale
concepts: lint
hash: 8eb752aab4a8

A file such as `actions/fire.grg` usually has no `#using` of its own. Checked alone, every class in it would be unknown. So files that another given file includes are only looked at through it.

The loop at the end is for files that include each other in a ring, none of which is a top. It takes any one of them.

**What catches people out:** run `winter-lint part.grg` on an included file alone, and you get errors such as `'A': there is no such class`. Name the file that includes it instead, or as well.

## problems
at: 182-220
sym: fn problems
kind: rationale
concepts: lint
hash: ca63d9298fd8
up: 96e72dc8

Three stages, and each runs only if the one before found nothing:

1. mistakes in syntax, from the parser;
2. mistakes in meaning, from the checker;
3. advice, from [[crates/winter-lint/src/lints.rs#lint]].

A half-read file would make the checker complain about things that are in the other half. The price is that fixing the last error can bring up a crop of warnings that were there all along. One syntax mistake in a shared model silences the rest for every game that uses it.

Stage 3 can therefore take for granted that names exist and types suit. A lint need not check that again.

## texts
at: 224-227
sym: struct Texts
kind: invariant
hash: c60cb571a415

Every file is read once per call, and both the parser and `place` get it from here. If they read separately, a file saved between the two would have its underlines in the wrong place.

The keys are tidied paths ([[#tidy]]). Look a path up without tidying it and unsaved text is silently ignored: `get` falls back to the disk.

## to-place
at: 278-289
sym: fn place(&self
kind: runtime
hash: 6138fc0b0b06

A `Position` is only a point: winter-graph does not record where a thing ends. So the width of the underline is worked out here from the text, by taking whatever word, quoted string or single symbol begins there (`word`, further down).

## declaration
at: 294-335
sym: fn declaration
kind: runtime
hash: 6b38804ed9ed

The text shown on hovering is cut out of the source, not made from the syntax tree, so it looks as its author wrote it. It runs from the start of the declaration (its line, or after the last `;`, `}` or `{` before the name) to the first `;` or closing brace outside all brackets (`end_of_declaration`), and at most 16 lines are shown.

Comments count if they are `//` lines directly above, with no empty line between, or on the same line after the end. A `/* */` comment is not picked up. `rules_in_sequences` in [[crates/winter-lint/tests/names.rs#file]] shows both kinds joined.

## tidy
at: 387-407
sym: fn tidy
kind: pitfall
hash: 4d3138c54227

The same file can be reached as `../m.gm`, `rules/../m.gm` or with a drive letter in either case. All must be one key, or a model would be counted as two files and be a top of its own.

`canonicalize` does that, but only for files that exist. On Windows it also puts `\\?\` in front, which editors do not understand, so that is taken off. For a file that is only in memory, as in the tests ([[crates/winter-lint/tests/lints.rs#file]]), the dots are resolved by hand.

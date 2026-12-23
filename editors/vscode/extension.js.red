## file
at: file
kind: overview
concepts: lint
hash: fd413e3fb297
up: a2a9d84a

The VS Code extension: it runs `winter-lint` and shows what it says. **There is no knowledge of the language here.** Colours come from `syntaxes/grgen.tmLanguage.json`, and everything else from the linter ([[crates/winter-lint/src/main.rs#json]]).

`activate` is one long function whose parts share a few variables. What happens when you type: [[#events]] → `schedule` waits 200 ms → [[#check]] → [[#sources]] → [[#run]] → [[#show]].

I have read this file and not run it.

**What catches people out:** the extension has its own copy of the linter, in `bin`. Change the language in `crates/winter-graph` and the editor goes on judging by the old one until you build it again ([[editors/vscode/build.mjs#file]]). To work on the linter, point the setting `grgen.lint.path` at `target/debug/winter-lint`.

## check
at: 41-69
sym: async function check
kind: runtime
hash: cfd1f9dc0927

Only one linter at a time. If something changes while one runs, `again` is set, and one more run follows when it ends, however many changes there were. Without this, slow runs would pile up and an old answer could land on top of a new one.

`warned` keeps a broken linter from putting up a message at every key. It is cleared by the next run that works.

## sources
at: 72-82
sym: async function sources
kind: runtime
hash: fb700f7c1ccf
up: db7a8bf7

Every rule and model file in the workspace, with the text of those that are open and not saved. All of them go each time, as a change to a model can break any file that uses it ([[crates/winter-lint/src/lib.rs#source]]).

Open files are included even if `grgen.lint.exclude` leaves them out of the search.

## run
at: 84-105
sym: function run
kind: runtime
hash: 1cc0e5287063

One process for each question, hovers included. A request goes in as JSON and the answer comes back the same way.

An exit code other than 0 means that the linter broke, not that it found problems. The empty handler for errors on `stdin` is needed: if the program stops before reading everything, Node would otherwise throw, and take the extension down in place of the clearer message from `close`.

## show
at: 107-131
sym: function show
kind: rationale
hash: b9009776c275

Where the user's own levels apply. **An error can be neither turned off nor softened**, as the game would not run; everything else can.

`unused-` and `unreachable` get the tag that fades the text. A new lint about unused things fades without a change here if its name begins with `unused-` ([[crates/winter-lint/src/lints.rs#file]]).

The old problems are cleared before the new ones are set, so a file with none left does not keep its underlines.

## meaning
at: 134-142
sym: async function meaning
kind: runtime
hash: 319fe8801dd5
up: 61dd46f2

Hover, definition and references are the same question with different parts of the answer shown. VS Code counts lines and columns from 0, in UTF-16 units, exactly as `Place` does, so nothing is converted ([[crates/winter-lint/src/lib.rs#place]]).

A failure goes to the output channel and gives `null`. A message box for each hover would be worse than no hover.

## events
at: 186-204
sym: context.subscriptions.push
kind: subgoals
hash: 204edf771520

- what the extension made, so that VS Code can take it down;
- files that appear, change or go on the disk, by another program or a `git checkout`;
- documents that are opened, closed or edited;
- folders and settings that change;
- the three providers and the command `GrGen: Check All Files`.

The last line starts the first check, without waiting for an event.

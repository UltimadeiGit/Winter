## file
at: file
kind: overview
concepts: lint
hash: 492f901684e9

The `winter-lint` program, in two modes over the same library ([[crates/winter-lint/src/lib.rs#file]]).

- `winter-lint FILE...` is for people and scripts ([[#list]]).
- `winter-lint --json` is for editors: one request on its input, one answer on its output, then it ends ([[#json]]).

Try it: `cargo run -p winter-lint -- demos/redraw/rules/redraw.grg`.

## json
at: 38-52
sym: fn json
kind: invariant
hash: e1d164240387
up: 39ccce24

The contract with [[editors/vscode/extension.js#run]]:

- `{"files": [{"path", "text"}]}` gives a list of problems. Add `"at": {"path", "line", "column"}` to get the meaning of a name, or `null`.
- Lines and columns count from 0 ([[crates/winter-lint/src/lib.rs#place]]).
- **Finding problems is a success.** The exit code is 0 however many there are, and 2 if the request makes no sense. The extension treats anything but 0 as a broken linter.

The names in the answer are the names of the Rust fields. Rename a field of `Problem` or `Meaning` and the extension breaks with nothing to warn you: no test runs the two together.

## list
at: 55-76
sym: fn list
kind: usage
hash: 49f5efbfa6e9

Prints `file:line:column: level: message [lint]`, counting from 1, a form that most editors and terminals turn into a link.

The exit code is 1 if there is an error **or a warning**, and 0 if there is only information or hints, so it can guard a commit or a build. `winter check` is different: it stops at the first error and gives no advice.

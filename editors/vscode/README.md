# GrGen for Winter

Colours GrGen rule (`.grg`) and model (`.gm`) files in VS Code, and checks them as they are
edited, unsaved changes included.

- **Errors** come from Winter's own parser and checker, so they are exactly what would
  stop Winter from running the file. All are shown, not only the first. While a file has
  mistakes in its syntax, only those are shown for it and what includes it.
- **Warnings** are for what is allowed but can hardly be meant: patterns that never
  match, loops that never end, names that hide others, missing returns and so on.
- **Information** is for what Winter takes but GrGen 8.6 refuses.
- **Hints** fade what nothing uses. A name that begins with `_` is left alone.

A model is checked together with every rule file that uses it, and an included rule file as
part of those that include it. The colours cover all of GrGen, even what Winter lacks.

Pointing at a name shows its declaration and the comments on it. Going to a definition
(F12, or Ctrl and a click) and finding references (Shift+F12) work too. All of these know
about scopes, inherited attributes and included files.

## Settings
| Setting | |
|---|---|
| `grgen.lint.levels` | how serious each kind of advice is, such as `{ "unused-name": "off", "early-eval": "warning" }` |
| `grgen.lint.enabled` | whether to check at all |
| `grgen.lint.exclude` | files to leave alone |
| `grgen.lint.path` | another `winter-lint` to use |

The kinds of advice, with what they usually are:

| | |
|---|---|
| `never-matches` | warning: A node or edge that no class suits, so the pattern can never match. |
| `endless` | warning: A repetition that nothing can end. |
| `hidden-name` | warning: A name that hides another from further out. GrGen refuses it. |
| `deleted` | warning: Something deleted that is also kept, returned or passed on. |
| `missing-return` | warning: A function or procedure that can end without returning anything. |
| `outside-loop` | warning: break or continue with no loop around it. |
| `unreachable` | warning: Statements after return, break or continue. |
| `duplicate-case` | warning: Two cases of an alternative with the same name. |
| `pointless-hom` | warning: hom with things that could never be the same. |
| `same-thing` | warning: Comparing something with itself, or giving it its own value. |
| `division` | warning: Whole numbers that lose a fraction when divided, or division by zero. |
| `early-eval` | information: GrGen refuses this in an eval before the ---. |
| `wrong-side` | information: GrGen wants this on the other side of the ---. |
| `missing-yield` | information: GrGen wants yield when setting a def variable. |
| `missing-rewrite` | information: GrGen wants nested patterns to have a rewrite if what they are in does. |
| `impure-function` | information: GrGen does not let functions change the graph. |
| `const-changed` | information: GrGen does not let attributes of const classes be set. |
| `reserved-name` | information: A name that GrGen keeps for itself. |
| `unused-name` | hint: A parameter, variable, node or edge that nothing uses. Start its name with _ to keep it. |
| `unused-routine` | hint: A function, procedure or pattern that nothing uses. |

## Building
`npm install` once, then `node build.mjs --install` builds the linter, packs it with the
extension and gives it to VS Code. **Do this again whenever the language in
`crates/winter-graph` changes**, as the extension has its own copy. `npm test` checks the
colours against every rule file in the repository.

The linter works without VS Code too: `cargo run -p winter-lint -- FILE...` fails if there are
errors or warnings.

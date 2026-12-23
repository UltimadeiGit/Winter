## file
at: file
kind: overview
concepts: lint
hash: a409befd75ad
up: cfe29ff6

What hovering would show. Each test writes some rules with a `|` where the cursor is:

```
told("rule Go { a:Ro|om; }")
```

`told` gives the kind, the text shown and the line of the declaration, and `ask` the whole answer, with comments and mentions. Lines count from 0, and `#using "m.gm"` is line 0 of the rules. A line number may therefore belong to either file: the answer from `told` does not say which.

To add a case for new syntax, put the `|` in a *use* of the name, not its declaration: a declaration is always found ([[crates/winter-lint/src/names.rs#symbols]]).

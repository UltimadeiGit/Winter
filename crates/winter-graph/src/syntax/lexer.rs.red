Notes on splitting text into tokens.

## file
at: file
kind: overview
concepts: rule
hash: bfed714dd3f4
up: 77a3c6ad

Turns a file into tokens, each with its [[crates/winter-graph/src/syntax/mod.rs#position]], all at once before any parsing. A mistake here, such as a comment that never ends, stops the whole file, unlike mistakes in the parser.

## symbols
at: 21-27
sym: const SYMBOLS
kind: rationale
concepts: edge-class
hash: 46e579adc9bf

**Longest first**, as the first that fits is taken: `;>` must stand before `;`. `->` is missing on purpose. In `-e:T<x>->` and `a - -b > c` the same characters mean different things, and only the parser knows which it is in.

`---` *is* a token, so `a --- b` is never a pair of edges.

If you add a symbol, put it by length and change the array's size.

## words
at: 117-154
sym: fn token(
kind: pitfall
concepts: rule
hash: 47b4fd697aac
up: c63f7ffe

There are no keywords at this level. `rule` and `x` are both `Word`s, and the parser decides by place. That is why Winter lets you call a node `long` or `pattern` where GrGen does not ([[crates/winter-lint/src/lints.rs#words]]).

A name in single quotes, `'type'`, is a `Quoted` and is never taken for a keyword.

## number
at: 156-179
sym: fn number(
kind: pitfall
concepts: computation
hash: dc73d91dae62

`1` is an `int`, `1.0` and `1d` are `double`s. `1.` is an `int` and a dot. Other endings, such as `1f`, are refused, and there is no `1e5`. The largest whole number is 2,147,483,647, and the smallest one, -2,147,483,648, cannot be written, since the minus is a token of its own.

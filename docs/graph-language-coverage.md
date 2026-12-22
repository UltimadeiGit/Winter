# Graph language: required coverage

The minimum language, taken from the reference grammars (a dungeon grammar, Tutorial,
RNGTest, CompositionTest, Sandbox). Every item here must work in Winter.

## Ground rules
- **Syntax:** GrGen's own, unchanged, so its manual applies to Winter. Any
  extension or change needs the owner's agreement first.
- **Source:** written independently, from the manual and observed behaviour, not
  translated from GrGen's code.
- **Speed:** must match GrGen, shown by benchmarks. Run the same grammar on the
  same graphs in both, and compare matching and rewriting time apart from
  start-up and compilation. Include graphs far larger than the reference ones.

## Model
- node / edge / undirected edge classes; `abstract`, `const`; multiple inheritance
- internal object classes (`class CPIndex`), created with `new T@(...)`
- enums; attributes with defaults, and defaults overridden in subclasses
- int, double, boolean, string, enum, `array<T>`, node/edge/object-typed attributes

## Patterns
- directed, undirected and arbitrary-direction (`?-e-?`) edges; anonymous and dangling elements
- type exclusion `T\A` and `T\(A + B)`; dynamic types `typeof(x)` and type comparison
- type casts on the left-hand side `:T<x>`
- isomorphic matching by default, `hom(...)` to relax it
- `negative`, `alternative`, `iterated`, `multiple`, `optional`, all nestable
- subpatterns with parameters, including recursive ones
- attribute conditions; `isReachableOutgoing`, `countIncoming`, `countOutgoing`

## Rewriting
- `modify` and `replace`; create, delete, `clone<x>`, attribute initialisers `@(...)`
- retyping `:T<x>`, node merging `:T<a, b>`, edge redirection `!-e->` and `-e->!`
- `eval`, `evalhere`, deferred `exec` and `emit`; `def` variables, `yield` both ways
- subpattern rewrite parameters `p(--- yield r)`
- procedures `add`, `rem`, `retype`, `redirectTarget`; `random()`

## Computations and rule application
- functions, procedures, `if`/`else`, integer-range `for`, ternary, string casts, array methods
- global variables, both `var` and `ref`; rule and test parameters and return values
- sequences: `;>`, `&&`, `|`, `!`, `*`, `[r]`, `$[r]`, weighted choice `$.(...)`,
  `if{;}`, `for{m:match<t> in [?t]; ...}`, `=> var`, sequence computations `{ ... }`
- `#include`, `#using`

## Shell equivalents
- graph creation, named elements, seeded runs, rule execution, graph inspection
- display settings: grouping by containment, colours, shapes, labels

## Added since
- subgraphs: the type `graph`, `copy(g)`, `copy(this)`, and `in g { … }` in sequences

## Not used by the reference grammars
`independent`, match filters, attribute indices, packages, persistence, parallel matching.

## Comparing against GrGen 8.6
- Compare results by structure and invariants. Matching random choices seed for
  seed would require reproducing GrGen's generator and match order.
- GrGen 8.6 crashes at compile time when a pattern nested in a case refers to an
  edge that the case itself type-casts. Mentioning both edges in the nested
  pattern (`-e->; -cast->;`) avoids it.

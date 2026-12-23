Notes on Downstroke's README: where to begin.

## file
at: file
kind: overview
concepts: stroke-as-seed ways seven-birds
hash: b6dd6b8ecbfa
up: 0c7ab007

Downstroke is a game where you paint a way across a scroll. It's a good one to study for two ideas. **Growth is written as rules**, about 820 lines of them ([[rules/downstroke.grg]]), so no Rust code knows how bamboo grows or that a bridge is a bridge. And **everything grows in one graph**, so things painted minutes apart find each other.

**To learn it, follow the path [[path:how-downstroke-works]].** It goes from watching a bridge grow to adding a bird of your own, in twelve steps.

If you'd rather explore:
- what can be on the scroll: [[rules/downstroke.gm]];
- how it grows, and in which order: [[rules/downstroke.grg#tick]];
- how a line becomes one of five things: [[src/gesture.rs#read]];
- walking, painting and showing it: [[src/game.rs]];
- how it comes to look like ink: [[src/brush.rs]] and [[src/finish.wgsl]].

To see it without playing, open [[demo:drinking-bridge]] or [[demo:moonlit-lake]].

## engine-claims
at: 33-47
sym: ## What the engine does in it
kind: purpose
concepts: foresight ways
hash: d3f189feaabc
up: efa7304e

Each claim in this list, and where to check it:

| Claim | Where |
|---|---|
| A stroke is a start symbol | [[concept:stroke-as-seed]], [[rules/downstroke.grg#plant]] |
| What you paint later finds what you painted before | [[rules/downstroke.grg#drink]], then [[rules/downstroke.grg#lengthen]], then [[rules/downstroke.grg#land]] |
| The path is part of the graph | [[concept:ways]] |
| It looks ahead | [[concept:foresight]], [[src/world.rs#look-ahead]] |
| The ink is a finish of its own | [[src/finish.wgsl#file]], over what [[src/brush.rs#file]] lays down |

"Eight seconds" is 85 ticks of a tenth of a second ([[src/game.rs#constants]]).

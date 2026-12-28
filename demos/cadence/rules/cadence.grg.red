Notes on Cadence's rules.

## file
at: file
kind: overview usage
concepts: audio-as-graph rule
hash: 3a0a2f6dae46

One rule builds the audio graph, and the rest answer to the `Director`, whose mood and switches [[cadence:src/game.rs#file]] sets. Three things to copy from:

- **Sections**: `QueueSection` asks for the mood's section, and `ClearStaleQueue` takes the wish back if the mood changes before the bar. That one runs first, so there is never more than one `Queued` edge.
- **Stems**: calm and skirmish share a section, and differ by which stems are up.
- **Effects**: `SpliceMuffle` puts a `LowPass` into an edge, and `RemoveMuffle` joins the ends again. The mixer smooths both over ([[winter:crates/winter-audio/src/core.rs#declick]]).

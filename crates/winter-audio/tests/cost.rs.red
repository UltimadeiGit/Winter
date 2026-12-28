Notes on measuring.

## file
at: file
kind: overview usage
concepts: audio-as-graph
hash: 3ff2a5b6a250

Ignored in ordinary runs, since numbers from a busy machine prove nothing. On one desktop computer in release: `sync` 16 µs a tick, a second of sound 9.5 ms, the slowest 16.7 ms of sound 0.4 ms. The graph is that of a large game: 60 stems of which 12 sound, 80 pools, ten effects a second, a listener that moves.

The time of `sync` is that of [[crates/winter-audio/src/conductor.rs#file]] with a change every half second. A change costs more, since a plan is made ([[crates/winter-audio/src/mixer.rs#apply-graph]]).

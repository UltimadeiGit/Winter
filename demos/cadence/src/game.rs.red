Notes on Cadence's game.

## file
at: file
kind: overview
concepts: audio-as-graph host-graph
hash: ed58e2abb2ec

Each tick: buttons to the `Director`, the rules of [[cadence:rules/cadence.grg#file]], then [[winter:crates/winter-audio/src/conductor.rs#sync]]. The picture is drawn from the same graph, with levels and beats as the mixer wrote them back, so what is seen is what is heard.

When a script runs there is no device, and the mixer renders tick by tick instead. All clips are loaded before the window opens. A game with more of them would load on a thread ([[winter:docs/audio.md]]).

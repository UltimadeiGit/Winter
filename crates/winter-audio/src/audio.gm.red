Notes on the classes of an audio graph.

## file
at: file
kind: overview pitfall
concepts: audio-as-graph graph-model
hash: f6e2e060e270

The whole vocabulary that [[./conductor.rs#file]] reads. Attributes are of two sorts, and only the comments tell them apart: most are the game's and are only read, while `rms` and, on a `SyncGroup`, `tempo`, `bar`, `beat`, `beat_phase`, `beat_tick` and `bar_tick` are written at every sync, so that a rule's value there is lost.

`tempo` exists beside `bpm` because one attribute can't be both. When `bpm` was written back, a section with a tempo of its own overwrote the group's, and the next section without one went on at the wrong speed.

**What will go wrong:** a `Feeds` path that doesn't reach a `Master` is silent, without a message. `beat_tick` holds for one sync, so rules that react to it have to run once in every tick.

The slots are looked up by name when a `Conductor` is made. A class or attribute that is renamed here panics there, in any test.

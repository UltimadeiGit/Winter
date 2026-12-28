Notes on winter-audio's public face.

## file
at: file
kind: overview rationale
concepts: audio-as-graph
hash: ba7491656dc5

Two ways in, one mixer. A game may play clips through [[./mixer.rs#audio|Audio]], or keep a graph of [[./audio.gm#file]]'s classes that rules rewrite and [[./conductor.rs#file|Conductor]] mirrors into it. In reading order:

1. [[./audio.gm#file]]: what an audio graph is made of.
2. [[./conductor.rs#file]]: the graph, once a tick, to and from the mixer.
3. [[./mixer.rs#file]]: the calls and messages, on the game's threads.
4. [[./core.rs#file]]: the audio thread, where time and sound are.
5. [[./dsp.rs#file]], [[./decode.rs#file]], [[./device.rs#file]]: filters and the limiter, files, the machine's output.

The crate knows `winter-graph` and nothing of windows or drawing, so an audio graph can be tested without either. `CompiledGraph` and all it is made of are private on purpose: the graph is the interface, and the form in which it reaches the mixer has changed once already.

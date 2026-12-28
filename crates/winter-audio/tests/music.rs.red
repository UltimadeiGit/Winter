Notes on testing musical time.

## file
at: file
kind: overview pitfall
concepts: audio-as-graph
hash: 0be82b2cf7c4

Most clips here are one loud frame followed by silence (`click`), so that a test can say *which frame* something fell on, and constant or seamless ones where a step would show. Everything comes out `latency_frames()` late ([[crates/winter-audio/src/dsp.rs#limiter]]), which each test adds.

## lands-once
sym: fn a_section_that_lands_between
kind: rationale
concepts: audio-as-graph

`Rig::play` can't show this error, because `sync_headless` reports straight after rendering. With a device, the graph that arrives next was read before. So this one calls `sync` and `render_seconds` in the order of a real game ([[crates/winter-audio/src/core.rs#adopt]]).

## no-clicks
sym: fn changes_do_not_click
kind: usage
concepts: audio-as-graph

Each change is made at the top of a low wave, where a cut shows most. A tone of 200 Hz moves by 0.0066 a frame at most, and a cut by 0.5. New ways to change a graph belong in this list ([[crates/winter-audio/src/core.rs#declick]]).

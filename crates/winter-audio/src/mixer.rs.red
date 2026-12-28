Notes on the mixer as a game sees it.

## file
at: file
kind: overview rationale
concepts: audio-as-graph
hash: ccc3ce098277

The half of the mixer that runs on the game's threads. The other is [[./core.rs#file]]. Between them are two mailboxes: `Inbox` with commands and at most one plan, `Outbox` with reports and rubbish.

The audio thread must never wait, or the sound breaks up: at 10 ms a callback, one lock held for a while is heard. So it only ever *tries* the mailboxes, and if one is busy, takes the next turn. What would take long is done on this side: decoding, sorting the graph, making long buffers, and freeing memory ([[#trash]]).

## audio
sym: pub struct Audio {
kind: invariant
concepts: audio-as-graph

Locks are always taken in the order of `clips`, `made`, `inbox`. `outbox` is only locked alone. `core` belongs to whoever renders, normally the one callback, so that lock is free in practice.

A poisoned lock is used all the same (`lock`): a panic in one thread of the game would otherwise turn every later call about sound into another.

## register-clip
sym: pub fn register_clip(
kind: invariant
concepts: audio-as-graph

Clips are found by name on this side, when a plan is made, and the audio thread is told of later ones by a command. Both hold `clips` until they have posted their message. Otherwise a plan could be made without a clip, overtaken by the clip's command, and adopted after it, and that stem would stay silent for good.

## apply-graph
sym: pub(crate) fn apply_graph(
kind: rationale invariant
concepts: audio-as-graph

A plan replaces one that wasn't fetched yet, since only the latest graph matters. But a reverb's buffers are made once, for the first plan that has it: `made` remembers which. If that plan is the one thrown away, the next takes them over (`inherit`), or [[./core.rs#adopt]] would find neither old nor new ones.

## set-bus-gain
sym: pub fn set_bus_gain(
kind: rationale
concepts: audio-as-graph

A volume of its own that multiplies the bus's `target`. It used to set the same gain as the graph, so that the player's setting lasted until a rule next touched anything.

## trash
sym: pub(crate) enum Trash
kind: rationale
concepts: audio-as-graph

Freeing a stem gives several megabytes back to the system, which may take longer than a callback has. So whatever the audio thread lets go of is sent back, and dropped by the next call from this side: `poll_telemetry`, or any command. `unload_clip` therefore gives the memory back a moment later, after the next render and the next call.

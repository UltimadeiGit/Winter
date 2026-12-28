Notes on keeping a mixer in step with a graph.

## file
at: file
kind: overview rationale
concepts: audio-as-graph host-graph
hash: 97386920e97b

A mirror, like [[crates/winter-mesh/src/skin.rs#file]]: the graph is the truth, and this copies it outward once a tick. Only clocks, levels and landed sections come back. The whole graph is read each time and compared with the last reading, since `Graph` can't say cheaply what changed when it isn't snapshotted. With 60 stems and 80 pools that takes about 16 µs ([[../tests/cost.rs#file]]), most of the work being skipped: names are `Arc`s that are shared, not copied, and an equal reading isn't sent.

The random numbers for variants and jitter are its own, so that sound can't change the luck of the game.

## sync
sym: pub fn sync(&mut self
kind: runtime invariant
concepts: audio-as-graph

The order matters. **Report first, then send**: a section that landed since the last tick has to be in the graph before the graph is read, or the reading would ask for it again. That still leaves a gap, since the audio thread may land one between the two. `seen` closes it ([[./core.rs#adopt]]).

`sync_headless` sends, renders, and then reports, so a test sees the effect of its change within the same call.

**Triggers go last**, so that one may be fired in the tick that made its pool.

## send
sym: fn send(&mut self
kind: rationale
concepts: audio-as-graph

The listener is sent by itself. It moves in nearly every tick of a game, and as part of the graph it would make every reading a new one: a whole plan built, sent and adopted 60 times a second.

## report
sym: fn report(&mut self
kind: invariant pitfall
concepts: host-graph

A key is a `NodeId` in bits, and by the time that the mixer answers, rules may have deleted the node or, in a new graph, given the same bits to one of another class. So each is checked for being there and of the right class.

Of the `Queued` edges only those to the section that landed are removed. A rule may have asked for the next one in the meantime.

Values are written only if they differ (`put`). Writing copies memory that a snapshot of the graph shares ([[crates/winter-graph/src/graph.rs#file]]), and most of the 150 levels are 0 most of the time.

## triggers
sym: fn fire_triggers(
kind: runtime pitfall
concepts: audio-as-graph

Every `Trigger` is deleted here, whether it played or not: dropped by the cooldown, aimed at an empty pool, or without a clip. They were only marked at first, which left a rule to clean up, and a slow leak in each game that forgot it.

The cooldown counts game time given to `sync`, not the mixer's. Triggers that wait for a beat count from when they were fired, so two within one beat start together, twice as loud. Give such a pool a cooldown of a beat.

`max_voices` is passed on instead of being checked here. The number of voices known on this side is up to a callback old, and the mixer can end the oldest at the right moment ([[./core.rs#voices]]).

## numbers
sym: /// A number that isn't one
kind: rationale
concepts: audio-as-graph

Rules can divide by zero. One NaN that got into a reverb would go round in it forever, and all sound with it. [[./core.rs#render-block]] keeps one out of the limiter as well.

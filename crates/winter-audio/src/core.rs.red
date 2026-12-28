Notes on the audio thread's half of the mixer.

## file
at: file
kind: overview
concepts: audio-as-graph
hash: a9ad9bb8efc9

What makes the sound. In reading order: `Plan`, which the main thread prepares ([[./mixer.rs#apply-graph]]); `Node`, `Group` and `Voice`, which live here; `Core::adopt`, where a new graph takes the place of the old; the clock; and the making of a block.

**Two kinds of things sound.** *Nodes* of the graph, of which stems and ambiences have clips, and *voices*, which come and go by themselves: one-shots, stingers, and what a stem leaves behind when it jumps.

**No click may come from here.** Four things see to it: gains move for at least 5 ms ([[./dsp.rs#smoothed]]), a clip that ends high is let down ([[#mix]]), a stem that jumps leaves its old sound to a voice ([[#leave-tail]]), and all else that breaks off is covered at the end ([[#declick]]). The test `changes_do_not_click` tries them ([[../tests/music.rs#file]]).

It was one loop over frames at first, with every node looked at 48 000 times a second. Blocks of up to 128 frames do the same with most of the decisions made once. Blocks end where something may happen, so nothing is less exact for it ([[#render]]).

## boundary
sym: fn boundary(
kind: invariant rationale
concepts: audio-as-graph

**The one place where musical time becomes frames.** At 97.3 bpm a bar isn't a whole number of frames. Adding up rounded bars would drift by up to half a frame a bar. So the n-th beat is always worked out from the start of the section, and every stem, beat and section end asks here and gets the same answer. The `1e-4` keeps 22 050.000 000 1 from becoming 22 051.

## dsp-kept
sym: enum Dsp {
kind: rationale
concepts: audio-as-graph

`Kept` stands for "you have it already". Without it each new plan would bring along 2 seconds of empty delay line for every `Delay`, only to have it thrown away. Filters are small and always come new, and are swapped for the old one if there is one.

## group
sym: struct Group {
kind: invariant
concepts: audio-as-graph

`pos` counts from the entry of the section and **doesn't go back when the section loops**. A stem outside any section, such as a 16-bar loop under an 8-bar one, then plays through, and the rounds of both begin on the same frames. Where a section loops is only a question of which bar it is.

`beat` and `half_bar` are kept beside `pos` so that nothing has to be searched for in each block. After a change of tempo `find_place` finds them again.

## look-up-section
sym: fn look_up_section(
kind: rationale
concepts: audio-as-graph

The tempo is looked up from section and group whenever either changes, and never stored as a change. So a section with `bpm = 0` always has the group's, whatever was played before it, and a first section with a tempo of its own has it from the start.

## round-bars
sym: fn round_bars(
kind: rationale pitfall
concepts: audio-as-graph

**A stem repeats by bars, not by its clip's length.** Encoders and resampling leave clips a few frames too long or short. Repeating by length, one stem would run ahead of the others by those frames each time.

Within 20 ms of whole bars, it is taken for that many. Otherwise it is rounded up, with silence after it. So a 4-bar clip with a reverb tail of one second counts as 5 bars, unless `loop_bars` or the length of its section says 4.

With `pitch` the clip runs faster and is measured as that much shorter, which is what a clip made for another tempo needs.

## declick
sym: struct Declick {
kind: rationale pitfall
concepts: audio-as-graph

Deleting a filter, a bus or a stem makes the output jump from one value to another between two frames. Fading would need the old graph to go on beside the new one. Instead the size of the jump is added to what follows, and taken away over 3 ms, which turns the step into a slope.

It can't tell a jump from the natural distance between two frames, so it is only armed when something heard was cut. Arming it at every change would blur the start of a note that happens to begin then.

## obey-receive
sym: pub fn receive(
kind: invariant
concepts: audio-as-graph

The plan before the commands: a `Play` for a bus that isn't known is dropped, and its bus may be in the plan that came with it ([[./conductor.rs#sync]]).

## adopt
sym: fn adopt(&mut self
kind: subgoals invariant
concepts: audio-as-graph

Everything in both graphs goes on as if nothing had happened, matched by its key:

1. **Clocks.** Position and transitions stay. `desc.seen` says how many landings the graph had heard of when it was read. If there were more since, its `Playing` and `Queued` are of the past and are ignored. Without that check, any change of the graph in the tick of a landing made the section land twice, a bar apart, with its stinger.
2. **Nodes.** Gains, filters, cursors and ducking move over. New stems in a running clock, and new ambiences, fade in.
3. **Cuts.** Something heard that is gone, or feeds another way, arms [[#declick]].
4. **Voices** find their bus again, or end with it. Letting them go on without their bus would bypass its volume.
5. **`Playing`, moved by hand**, is entered at once.

Nothing is freed here: the old graph goes out as rubbish ([[./mixer.rs#trash]]).

## leave-tail
sym: fn leave_tail(
kind: runtime rationale
concepts: audio-as-graph

Called when a stem is about to jump: at the end of a round, and when its section is left. The rest of the clip becomes a voice on the same bus.

- **A new round**: what is past the loop's end rings out over the beginning. Fewer than 8 frames are taken for rounding.
- **Another section, in the middle of a round**: it goes on and fades over `crossfade`.
- **Another section, just at the end of a round**: it rings out as in a new round, since a reverb's tail shouldn't be cut for ending well.

A clip that goes on for more than 5 seconds past its loop is taken for more music and faded.

## voices
sym: fn make_room_on(
kind: rationale
concepts: audio-as-graph

The oldest gives way, not the newest: what was just hit has to be heard, and the oldest is mostly its own quiet end. It fades for 15 ms, during which there is one voice more than the cap. Voices waiting for a beat count too.

At 128 in all, one is cut off at once ([[#declick]]). Loops, stingers and tails go last.

## keep-time
sym: fn keep_time(
kind: runtime invariant
concepts: audio-as-graph

Between two blocks, in this order: sections land; stems find their round, leaving tails; stem gains that waited begin to move; voices that waited are let go. A stinger, the new section's first frame and a trigger on the same beat therefore fall on one frame. Test: `a_queued_section_lands_with_its_stinger_on_the_bar` in [[../tests/music.rs#file]].

## render
sym: pub fn render(&mut self
kind: runtime
concepts: audio-as-graph

A block ends at the next beat or half bar of any clock that runs, so whatever waits for one happens between blocks. Half bars are needed beside beats because in 3/4 they fall between two.

## render-block
sym: fn render_block(
kind: runtime rationale
concepts: audio-as-graph

Voices go into the buffers of their buses, then each node adds what feeds it, in an order in which all of that is done already. Then master volume, [[#declick]], [[./dsp.rs#limiter]].

Ducks go by their trigger's peak in the *last* block. In this one, the trigger may come after its target in the order, and whether it does depends on the graph. 3 ms late but always the same is better.

## mix
sym: fn mix(
kind: rationale pitfall
concepts: audio-as-graph

Where position and step are whole, frames are taken as they are. Only pitched sounds are interpolated.

A clip that ends above silence is held at its last value and let down over 96 frames, 2 ms. A stem whose clip is a few frames short is carried over the gap by the same. A clip played with `looping`, or an ambience, is not helped: if its end and start don't fit, that is heard in every round.

# Audio in Winter

`winter::audio` plays clips, and it plays a graph: buses, effects, the stems and sections of adaptive
music, and pools of sound effects are nodes, and rules decide what is heard by changing them. Making
the sound itself, sample by sample, stays in Rust.

## Playing clips

```rust
let (audio, live) = winter::audio::LiveOutput::open();
audio.load_clip("hit", "assets/hit.ogg")?;
audio.play(PlayParams::clip("hit").bus("sfx").gain(0.9).pitch(1.05))?;
```

- **Keep `live`**: sound stops when it is dropped. `open` never fails. Without a device it renders in
  step with the clock into nothing, so that music keeps its time. If a device is unplugged or another
  becomes the default, it moves over within a second or so.
- `audio` is an `Arc<Audio>`, and every method may be called from any thread.
- `set_bus_gain(name, gain, fade)` and `set_master_gain` are for a settings menu. They count on top of
  what the graph says.
- `Audio::new(rate)` is a mixer without a device. `render_seconds` and `write_wav` hear it in tests.
  All sound comes out `latency_frames()` late, 3 ms, because the limiter looks ahead.

## Playing a graph

Include `crates/winter-audio/src/audio.gm` in the game's model, or pass `winter::audio::SCHEMA` to
`syntax::parse`. The file says what each class and attribute means. Then once a tick, after the rules:

```rust
conductor.sync(&mut graph, seconds);          // Conductor::new(&graph, audio) made it
```

It sends the graph to the mixer if it changed, plays and deletes every `Trigger`, and writes back
clocks, `rms` levels and landed sections. In tests, `sync_headless` also renders the tick. An audio
graph may live in the game's own graph or in one of its own that outlasts rooms.

**Routing.** Sound follows `Feeds` edges, which must end at a `Master`. Splicing a `LowPass` or
`Reverb` into an edge puts it into the sound. `Ducks` turns its target down while its source is loud.
A cycle of `Feeds` is cut somewhere. Rules may delete or rewire anything while it plays: the cut is
smoothed over 3 ms, but it is a cut. To let something fade, set its `target` to 0 first and delete
it later. What a deleted bus or pool was playing ends with it.

**Stems.** Those joined to one `SyncGroup` by `SyncedTo` share its clock, and stay together to the
frame for as long as they play. Rules set `target` and `fade`. With `quantize = Quantize::BAR` a new
target only begins to count at the next bar. `SyncGroup.playing = false` fades the stems out and holds
the clock.

**Sections.** `Playing` points at the present section. When a rule adds a `Queued` edge to another,
the mixer waits for the moment that the `Transition` between them names (without one, the next bar),
and then on one and the same frame:

1. stems of the old section go on as they were and fade over `crossfade`; if their loop had just ended,
   what is left of the clip rings to its end;
2. the `stinger` begins;
3. the new section begins at its first bar, with stems at their targets, at its own `bpm` or, if that
   is 0, at the group's.

The next `sync` moves `Playing` and removes `Queued`. Deleting `Queued` before then cancels, and
pointing it elsewhere replaces. Have at most one. Moving `Playing` by hand changes over at once.
`SyncGroup.tempo` is the tempo now. `SyncGroup.bpm` is only ever read.

**Effects.** A `Trigger` with a `Fires` edge to a `CuePool` plays one of its `Variant`s. During the
pool's `cooldown` it is dropped. Beyond `max_voices` the pool's oldest voice fades out. `Fires` to a bus
plays the trigger's own `clip`. With `quantize` it waits for the clock of its `SyncedTo` group, or of
the only one. 128 voices can sound at once.

## Making stems

1. **One tempo, whole bars, from bar 1 beat 1.** Export all stems of a section with the same length.
   A stem starts again after as many bars as its clip lasts, at most after `Section.bars`. A clip within
   20 ms of whole bars counts as that many. Any other is taken to the next bar.
2. **Tails.** Either wrap the reverb's tail into bar 1, or export it past the last bar, up to 5 seconds. It
   then rings over the next round. If the clip is not as long as the section, say where the loop is
   with `loop_bars`, or the tail counts as another bar.
3. **OGG Vorbis, FLAC or WAV**, at any rate. Their length is kept to the frame. MP3 files made without
   gapless data begin with silence.
4. **Leave headroom.** What plays at once should stay below full scale. The limiter then changes nothing,
   and otherwise turns the whole mix down.
5. **Mono where it does no harm.** Basses and most effects lose nothing by it.
6. **`pitch` is speed.** A stem at another pitch still starts again on its bar, so it only fits if its clip was
   made for the tempo divided by that pitch.

## Memory and loading

Clips are decoded when loaded, and held as 16-bit samples at the mixer's rate. At 48 kHz a second
takes 96 KB in mono and 192 KB in stereo. 5 stems for each of 3 sections of 45 seconds take 130 MB in
stereo. Four such tracks take 520 MB, so load the one that is needed next and `unload_clip` the last.

Decoding and resampling take a fraction of a second for a minute of sound. Do it on a thread:

```rust
let audio = audio.clone();
std::thread::spawn(move || audio.load_clip("cave_bass", "assets/cave_bass.ogg"));
```

A stem whose clip comes late joins in at the place where it would have been. `has_clip` tells when a
section is ready to be queued, and `clip_memory` how much is loaded.

## Cost

Measured in release on one desktop computer, with 60 stems of which 12 sound, 80 pools, ten effects a
second, a reverb, a duck and a moving listener: `sync` takes about 0.02 ms a tick, and a second of sound
about 10 ms of one core. `crates/winter-audio/tests/cost.rs` measures it.

[demos/cadence](../demos/cadence/README.md) is an example to play with.

Notes on the parts that work on samples.

## file
at: file
kind: overview rationale
concepts: audio-as-graph
hash: 0cfc0a03ac17

Filters, reverb, delay, ducking, the limiter, and panning, for [[./core.rs#file]]. None allocates after it is made.

The filters are Cytomic's state-variable kind rather than biquads, since rules sweep their cutoff while they sound, and a biquad can blow up when its coefficients move fast. Values that decay towards zero are set to it below 1e-20 (`flush_denormal`): processors are many times slower with denormal numbers, so a mix would cost most just after it fell silent.

Effects say whether they are still ringing. A reverb or delay that isn't, and is fed nothing, is skipped. It is judged by what is left in it: after a fixed 3 seconds, as it was at first, a large room was still at about -50 dB, and stopped with a tick.

## smoothed
sym: pub struct Smoothed {
kind: rationale
concepts: audio-as-graph

Straight lines, never shorter than 5 ms, whatever `fade` a rule asks for. A gain that jumps is a click, and nobody means one by `fade = 0`. A new value, on the other hand, starts where it is told, so that a note at the start of a section comes in at full.

## ducker
sym: pub struct DuckerEnv {
kind: rationale
concepts: audio-as-graph

Two followers in a row. The first holds the trigger's peaks for some 40 ms, the second moves by `attack` and `release`. With only the second, it followed the wave itself: a note of 50 Hz crosses zero 100 times a second, and the music under it fluttered along.

Being on or off by `threshold` makes the depth the same for quiet and loud effects. The trigger is measured after its own gain, so effects that the player has turned off don't duck the music.

## limiter
sym: pub struct Limiter {
kind: rationale invariant
concepts: audio-as-graph

For each frame the gain is found that would keep it below the ceiling. The least of the last 3 ms counts, is let up slowly (80 ms), and is averaged over 3 ms, while the sound itself is delayed by as much. So the gain is all the way down when the peak comes out, and got there in a slope. Left and right share it, or the middle would wander.

**Below the ceiling, samples come out untouched**, which a test holds it to. The earlier soft clipping began at 0.85 and bent every loud wave; twenty effects at once were a buzz.

The delay is `Audio::latency_frames`: 144 frames at 48 kHz, less one. Clocks don't count it, nor what the device adds.

## spatial
sym: pub fn spatial_gains(
kind: pitfall
concepts: audio-as-graph

Closer than `ref_dist` a sound moves to the middle. By direction alone, one that passes through the listener would jump from ear to ear. In the middle each side has 0.71, so a spatial sound is 3 dB quieter than the same without a place.

Notes on clips and how files become them.

## file
at: file
kind: overview rationale
concepts: audio-as-graph
hash: 350fc2d1c172

Files are decoded whole, by symphonia, and resampled once to the mixer's rate, so that playing a stem is copying. Streaming from disk would save memory, but a stem has to be able to come in within a block, and five of them at once.

## clip
sym: pub struct Clip {
kind: rationale
concepts: audio-as-graph

16 bits, since clips are nearly all the memory that sound takes: 45 seconds of stereo are 8.6 MB instead of 17.3. The noise that this adds is at about -98 dB, below what a lossy file has already lost. Mono is kept as one channel.

Lossy files often decode to a little over full scale. `scale` stretches the range for such a clip rather than cutting its peaks.

Numbers for whole games are in [[docs/audio.md]].

## resample
sym: fn resample(input
kind: rationale invariant
concepts: audio-as-graph

A windowed sinc of 32 lobes to each side. A minute of stereo takes 0.2 s. It was a straight line between neighbours, which folds everything above the new rate's half back into the sound: cymbals came out as whistling. Now a sine of 5 kHz is right to 0.001, and one of 23.99 kHz vanishes at 44.1 kHz ([[../tests/mixer.rs#file]]). The filter starts to fall at about 18 kHz.

**The length** is rounded to the nearest frame, so a clip is never more than half a frame off. [[./core.rs#round-bars]] takes care of that half.

**At the edges** the first and last values are held. With zeros beyond, both ends of a seamless loop would dip, once in every round. The far end can't be used instead, because one-shots don't loop, and the start of the next hit would be heard at the end of this one.

## gapless
sym: // Without this the padding
kind: pitfall
concepts: audio-as-graph

Encoders work in blocks, and the last is filled up. Our test file of 100 003 frames came out as 100 928 without this: 21 ms of silence, in the middle of every loop. Files that fit into a single page of Ogg may need the container's length on top, which is why there is a `truncate` further down, for Vorbis only. An MP3's length may be an estimate.

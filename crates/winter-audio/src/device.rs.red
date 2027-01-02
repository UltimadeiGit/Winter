Notes on sound going out to the machine.

## file
at: file
kind: overview rationale
concepts: audio-as-graph
hash: f48639ec4e16

A cpal stream is bound to the device that it was opened on, may not be moved between threads, and just stops when the device goes. So a thread of its own opens it, watches it and opens the next one, and the [[./mixer.rs#audio|Audio]] never notices more than a gap.

## open
sym: pub fn open()
kind: usage pitfall
concepts: audio-as-graph

Keep the `LiveOutput` for as long as there should be sound. A test should use `Audio::new` instead, which stands still until it is rendered: this one runs with the clock on the wall even without a device.

## watch
sym: fn watch(
kind: runtime
concepts: audio-as-graph

Looks twice a second. Three signs count: an error from the stream, two seconds without a callback, and a default device of another name. The last is needed because Windows leaves a stream on the old device when headphones are plugged in. Two devices with the same name aren't told apart.

Tried on one Windows machine, where it opens, plays and closes. Unplugging was **not** tried, for want of hands.

## nobody
sym: fn play_to_nobody(
kind: rationale
concepts: audio-as-graph

If nothing rendered, clocks would stand still, and a rule that waits for a section to land would wait forever, on just those machines that have no sound.

## feed
sym: struct Feed {
kind: rationale
concepts: audio-as-graph

The mixer's rate is fixed by the first device, since all clips are resampled to it. If a later one has another, the finished mix is fitted by a cubic curve, which isn't as good as [[./decode.rs#resample]] in the top octave, but needs no reloading. After a restart of the game the rate is right again.

## play
sym: pub fn play(audio
kind: usage

Plays a mixer that exists already, which [[#open]] does with the one that it has just made. Dropping the output and calling this later is a pause: nothing renders meanwhile, so music goes on at the very place where it was. A phone that is put away needs it, since nobody else stops the sound. If the device has another rate by then, [[#feed]] makes up for it.

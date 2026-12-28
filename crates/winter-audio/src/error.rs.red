Notes on what can go wrong with audio.

## file
at: file
kind: overview
concepts: audio-as-graph
hash: fd593d19e739

Written by hand, since a dependency for four variants isn't worth it. `Device` never reaches a game: [[./device.rs#open]] doesn't fail, and only prints it. `MissingClip` comes back from `Audio::play`, but a `Trigger` has nobody to give it to, so [[./conductor.rs#triggers]] prints it once for each clip.

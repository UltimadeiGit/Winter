Notes on whole.script: the whole game, played by a machine.

## file
at: file
kind: overview runtime pitfall
concepts: scripted-play fixed-step
hash: c40264e5e3f1
up: 4481d132

Input for one complete play-through, 7,862 ticks or 65 seconds of game time. The test `it_can_be_played_from_start_to_finish` plays it on every run ([[src/game.rs#tests]]), and [[demo:whole-game]] shows it with pictures.

**Don't edit it by hand.** It was written by the test `write_it_down`, which walks by searching for a way and notes each press as it goes. The many `axis move` lines are stretches of at most 30 ticks, each aimed afresh at the next plot.

In order, with the tick at which each law is cut:
1. **456**: the wood's law is turned, and the wood is thinned.
2. **1529**: water beside water becomes nothing beside nothing.
3. The river's law is carried to the fire (from 1925), and trades a NOTHING for a TREE. The fire's law is then turned. **3249**: fire beside fire becomes fire beside nothing.
4. **4475**: stone beside you becomes nothing. Now you can walk through the wall.
5. That law is carried to the edge and trades its NOTHING for a FRAME: frame beside frame becomes frame beside nothing.

The script knows nothing about the world: after a change to the map, the walking speed or the length of a step it will most likely walk into something, and the test fails. Then write it again, as [[README.md]] says.

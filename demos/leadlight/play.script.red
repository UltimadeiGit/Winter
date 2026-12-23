Notes on the recorded game.

## file
at: file
kind: overview
concepts: winter:scripted-play
hash: 02589e20b01b
up: 9ba1a55e

A whole game of 5,246 ticks (44 seconds), written by the test `record` ([[src/game.rs#record]]). Don't edit it by hand. The game's own planner chose every line ([[src/game.rs#plan]]), which is why it steers every 4 ticks and never hesitates.

What happens when, found by playing it one tick at a time:

| tick | |
|---|---|
| 40 | blue reaches the whale |
| 136 to 157 | melts to green, lights the weed |
| 466 | red into the coral: the sea is done, the bars to the hills open |
| 833, 1266, 1596 | boat, house, tree: the sky opens |
| 1819, 2199 | comet, cloud |
| 2268 to 2306 | lets a pane fall, so as to be clear, and lights the moon |
| 2418 to 3710 | eight petals |
| 3845 | the heart, and the last light |

It counts 24 melts, 14 cracks and 1 fall. The last 1,400 ticks only wait for the light to run through the window. [[demo:whole-game]] plays it with pictures.

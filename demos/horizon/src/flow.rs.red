Notes on flow.rs: the world on its own thread, a little ahead of the picture.

## file
at: file
kind: overview
concepts: world-ahead
hash: 1466bc15a153
up: 8198eb95

`Flow` stands between the game and the [[src/world.rs#world|World]]. The game sends orders, a thread named "world" carries them out one after another, and what each tick changed comes back as a `Frame`.

82 lines, two channels, no locks. It works because the game never looks at the graph. All it gets are patches to meshes, and those it can own.

The game's half of the arrangement is [[src/game.rs#go-on]].

This isn't Winter's background job ([[winter:concept:background-job]]), which runs rules on a *copy* while the original goes on. Here there is one graph, and it lives on the thread.

## orders
at: 12-17
sym: enum Order
kind: purpose invariant
concepts: world-ahead
hash: 689ffa9f3c2c
up: 7bcd8136

All that can be asked of the world. Orders are carried out strictly in the order they were sent. So `Act` takes effect after every tick that was already asked for, and the game can work out at which tick a `Wake` happens without being told ([[src/game.rs#wake]]).

Only `Tick` is answered. The effect of the others shows in the next frame.

## new
at: 26-51
sym: impl Flow
kind: runtime
concepts: world-ahead
hash: 91d0e54d6dd2

The world is made here, on the caller's thread, so a mistake in the rules comes back as an error and the game doesn't start. Only then does the world move to its thread.

The thread ends by itself when `Flow` is dropped: the channel closes, and `for order in ordered` runs out. If the world panics, the thread is gone, and the next order or `take` stops the game with "the world is still there".

## ask-and-take
at: 57-66
sym: pub fn ask(&mut self)
kind: usage invariant pitfall
concepts: world-ahead
hash: 61c4b71c7e4f
up: a5f80ee3

`ask` returns at once. `take` waits for the next frame if it isn't ready. `owed` counts asked minus taken, and must be above 0 when `take` is called: at 0, a debug build panics on the subtraction and a release build waits for a frame that nobody ordered.

Waiting is what keeps a script repeatable: a slow machine takes longer but shows the same frame at the same time ([[winter:concept:scripted-play]]). The price is that a tick which takes too long holds up the picture. While the land falls some do ([[README.md#numbers]]). Being ahead by four ticks hides the shorter ones.

## go-back
at: 76-81
sym: pub fn go_back(&mut self)
kind: runtime rationale
concepts: undo-patches world-ahead
hash: 1b6e15faf483

Frames that were asked for and not shown belong to a future that won't happen. They are taken and thrown away first. If they stayed, the first `take` after the return would hand out one of them as if it were new.

Notes on flow.rs: the present and the future, each on a thread of its own.

## file
at: file
kind: overview
concepts: repeatable-future two-clocks snapshot
hash: eb783008f00c
up: f3682288

The game's own thread never touches a world. It sends orders to one thread, which keeps the present, and that one feeds a second, which keeps half a year ahead. What comes back is a finished [[src/look.rs#look-struct|Look]], good for drawing and nothing else.

```text
game --Order--> present --Ahead--> future
  ^---- Look ----'                    |
  ^-------------- Look ---------------'
```

Read [[#orders]], then [[#live]], then [[#look-ahead]]. Two worlds are kept by copying the graph once and applying the same rules to both ([[src/world.rs#split]]). There is no code for forecasting as such.

## refresh
at: 20-22
sym: /// How many ticks go by
kind: rationale pitfall
concepts: player-as-a-node
hash: 410dacd88845
up: 29ed12f2

The forecast is run with nobody there, but you are there, and where you stand strains the ground ([[rules/seasons.grg#tire]]). So it slowly goes wrong as you walk about. Every 601 ticks, a minute, it starts over anyway.

It does *not* start over when you move to another plot. That would happen several times a second, and it would never catch up.

## orders
at: 24-42
sym: enum Order {
kind: purpose
concepts: player-as-a-node
hash: f27dd4dae2db

Everything the game may ask for: let a tick pass, apply one of the player's rules, include the graph in the picture. Orders wait in line, so a rule asked for between two ticks is applied between them.

`Tick` carries the plot you stand on, or `None` if you're in the air, on the mirror or on a floating clod. Those don't strain the ground.

`Ahead` is boxed because a `World` is large, and an enum is as big as its largest case.

## new
at: 44-62
sym: pub fn new(world: World
kind: runtime
hash: dacc463946de

Half a year in ticks is `year × 0.5 / 0.1`: 1,200 at the usual 240 seconds.

There are no locks anywhere. A world belongs to one thread, and moves by being sent. That's also what makes the compiler sure of it: `move` hands `world` to the thread, and this function can't use it afterwards.

When the game ends its `Flow` is dropped, the channels close, and both threads return.

## waiting
at: 80-104
sym: /// The world after the last tick
kind: usage runtime
concepts: scripted-play
hash: a6a50208c2ce
up: 8146b690

Both ask for a `Look`, and differ in what they do when there are several. `present` takes exactly one, the answer to one `tick`. `future` empties the channel and keeps the newest, as an old forecast is of no use.

With `wait`, they block until there is one. Scripts need that ([[src/game.rs#seasons-struct]]).

If a rule fails, its thread panics and prints why. The game notices when the channel is closed and stops as well.

## spawn
at: 106-113
sym: fn spawn(name
kind: rationale
hash: 8420cff28fd0
up: bffe99b2

A new thread gets 2 MB of stack from Rust. 64 MB is asked for because the engine recurses while it matches ([[winter:crates/winter-graph/src/engine.rs#run]]). The comment gives recursive patterns as the reason. These rules have none, so this looks like a precaution.

## live
at: 115-162
sym: /// Both of these end when
kind: runtime subgoals pitfall
concepts: player-as-a-node repeatable-future
hash: bc40979e74c9
up: 6200248d

For each order:
- **Act**: apply the rule, and if it did something, make sure the next tick starts a new forecast (`since = REFRESH`). A lamp you couldn't pick up changes nothing.
- **ShowGraph**: remember it. It shows from the next `Look` on.
- **Tick**: update where you stand if that has changed, apply Tick, tell the future, and send a `Look`.

`Ahead::StartFrom` gets the world *after* the tick, so the copy is of the newest present.

**A small fault:** `stood` begins as `None`, but the world handed over does have a `Stands` edge ([[src/main.rs#begin]]). As long as the game asks for `None`, the two seem equal, and nobody calls `leave`. If you begin over the sea (`--at 0,60,0` in winter), the plot at the island's middle is trodden on by somebody who isn't there, until you first stand on land. Checked by printing both: 20 ticks out of 20 asked for `None` with the edge still in place.

## look-ahead
at: 164-198
sym: fn look_ahead
kind: runtime subgoals
concepts: repeatable-future
hash: 687332ff2d01
up: 8644638b

One number runs this: `behind`, how many ticks are still to do.
- **A new start**: take the copy, send the player away, and set `behind` to half a year.
- **The present ticked**: one more to do.
- **No orders waiting**: do one tick. If that was the last, send a `Look`.

It asks for orders between any two ticks, so a new start doesn't have to wait for the old forecast to finish. It sleeps, in `recv`, only when it has caught up.

A forecast is sent only on arrival. While it hurries through half a year you see the old one, which is why the mirror ripples meanwhile ([[src/game.rs#mirror-window]]).

`start.leave()` makes it a forecast of the island *without you*.

## tests
at: 200-223
sym: #[cfg(test)]
kind: usage invariant
concepts: repeatable-future
hash: 271cf8470e68

The central promise, tested exactly: the forecast's ground and every instance's place equal what comes 301 ticks later (one tick now, and 300 for half of a 60-second year). `==` on floats is meant. "Close" would hide a rule whose result depends on something that isn't in the graph.

If you write a rule or engine change that breaks this, look for what the two worlds don't share.

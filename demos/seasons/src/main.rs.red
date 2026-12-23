Notes on main.rs: starting the game, playing a script, and letting years go by without a picture.

## file
at: file
kind: overview
concepts: game-loop scripted-play
hash: 479d24c49c39

Reads what you typed and starts one of three things ([[#run]]): the game in a window, a script, or a report on years with nobody playing. The last is the quickest way to see what a change to the rules does.

It also says how a game *begins*: with some of the year already gone, and you put on the island only then ([[#begin]]).

## help
at: 23-57
sym: const HELP
kind: usage
hash: ba4b18dd5b33
up: fd22dc97

The controls, options and colours of the graph view, as text. The controls repeat [[src/game.rs#bindings]] and the colours repeat [[src/web.rs#web-new]]. Nothing checks that they agree.

## allocator
at: 59-62
sym: /// The simulation makes many
kind: rationale
hash: 36c1afe43385
up: 413a3799

Replaces the memory allocator for the whole program with mimalloc. The comment gives the reason: many small, short-lived pieces of memory, made on both of the threads in [[src/flow.rs#new]], and Windows' own heap is slow at that.

## run
at: 83-119
sym: fn run()
kind: usage
concepts: scripted-play
hash: 64ee191cf971
up: 0e238cba

- `seasons`: a window ([[winter:crates/winter-app/src/run.rs#run-window]]).
- `seasons run SCRIPT FOLDER`: play a script, save its pictures, print one line about how things stand at the end ([[winter:crates/winter-app/src/run.rs#run-script]], [[src/game.rs#describe]]). See [[demo:a-year-from-one-spot]].
- `seasons years N`: numbers only ([[#report]]).

A script is played with `patient` set, a window without. That one flag decides whether the game waits for its other threads ([[src/game.rs#seasons-struct]]).

## parse
at: 121-167
sym: fn parse(mut args
kind: runtime usage
hash: 56b0024b2865

Whatever begins with `--` is an option and takes the next word as its value, *whatever that is*. So `--at -3,4,90` works although the value begins with a dash. Other words are kept in order.

`--at X,Z,DEG` is in metres from the middle of the drawing, with z to the south. The island reaches from -37 to 35 across and from -31 to 26 down.

**`--length` is not a speed** ([[concept:rates-per-tick]]). A year of 60 seconds isn't the usual year four times faster. It's an island where hardly anything has time to grow or crack.

## begin
at: 169-190
sym: /// The game at the time of year
kind: runtime subgoals
concepts: player-as-a-node
hash: 91ec4020612e
up: 8e75e692

1. Make the island and remember the plot marked `P`.
2. Take the player away, so the ground there isn't trodden on all year.
3. Tick until the year asked for. `--year 0.95` is 2,208 ticks, so it takes a while to start.
4. Put the player back with the rule Stand ([[rules/seasons.grg#stand]]).
5. Load the tuning, start the game, and move the body if `--at` says so.

The body is moved in step 5, but the walker in the graph is still at `P` until you first stand on land. See the fault described in [[src/flow.rs#live]].

## report
at: 192-244
sym: /// Lets years pass with nobody there
kind: usage pitfall
concepts: rates-per-tick
ask: activity:predict-length
hash: dc312a95ac8b

Sixteen lines a year: how many of everything, where the water is, and the time a tick takes, 4 to 8 ms on the machine these notes were made on, depending on what else it was doing. Add `water` × 901, `sky` and `mirror`, and you get about 541 on every line ([[concept:closed-water]]).

`float` counts tethers and `parts` counts `Of` edges. `sunk` is plots more than 0.2 down.

**Somebody is there.** The comment and the help say "with nobody there", but unlike `begin` this never calls `leave`. The walker stands at `P` for all those years and treads on it. After one year that plot had all 6 seams broken and was 4 metres down. With `leave` it had 4 broken and hadn't dropped, and there were 1,269 rifts in all instead of 1,273.

Notes on time: from uneven frames to even ticks.

## file
at: file
kind: overview
concepts: fixed-step blend
hash: 4376fd5b84ab
up: 5ee8f121

Two small clocks, used one after the other in [[crates/winter-app/src/run.rs#frame]]:
1. [[#pacer]] turns "how long since I was last woken up" into "how long the last frame was really on the screen";
2. [[#fixed-step]] turns that into a number of ticks, and how far the picture is into the next one.

Scripts use neither. They only ask `FixedStep` how long a tick is.

## fixed-step
at: 5-42
sym: /// Longest stretch of time to catch up on
kind: purpose runtime invariant
concepts: fixed-step blend
ask: activity:trace-blend
hash: 5510c2914640

Keeps the time not yet used up in `waiting`. A frame of 16.7 ms at 120 ticks a second gives 2 ticks and leaves almost nothing. At 144 frames a second, 6.9 ms each, a frame gives one tick or none, and never two.

What's left, as a part of a tick, is `blend`. It stays below 1, because a whole tick would have been taken out (rounding can make it show as 1.0). `Game::view` gets it ([[concept:blend]]).

**At most 8 ticks are ever owed**, about 67 ms. After a stall, such as a debugger or a slow load, the rest is thrown away. Without a limit, a game whose ticks take longer than they last would owe more each frame, and never catch up. So below about 15 frames a second a game runs in slow motion rather than in jumps.

Durations are kept in whole nanoseconds, so nothing is lost by adding thousands of frames. A tick is 8,333,333 ns, a third of a nanosecond short of 1/120 s.

## pacer
at: 44-87
sym: /// Finds out how long each frame is really seen for.
kind: rationale runtime subgoals
concepts: blend
hash: 5451e9564c4f
up: 18c27048

A 60 Hz screen shows every frame for 16.7 ms. But the program is woken now after 15, now after 18, so moving things by its own clock makes them jerk a little even when no frame is missed. This guesses what the screen did:
1. **How many refreshes was that?** The nearest whole number, at least one. A missed frame counts as two.
2. **How long is one?** The system says, but roughly (59 can mean 59.94), so the figure is corrected by 2% of the difference with each frame, and no single frame can claim that a refresh lasts more than 1.4 or less than 0.7 times what was thought.
3. **Give out whole refreshes**, and remember in `behind` how far that is from the clock. 2% of it is paid back each frame, too little to see, so that game time never drifts from real time.
4. **Give up if it doesn't fit**: off by more than three quarters of a refresh, or over a quarter of a second. Then the clock's own time is passed on, and it starts again.

Without a known refresh rate it does nothing, and `knows_screen` says so, for whoever can find out later ([[crates/winter-app/src/run.rs#refresh]]). The test shows what it buys: waking up to 6 ms unevenly, what's given out stays within 0.3 ms of even after 200 frames, and over 5,000 frames the sum is within 10 ms of the clock.

The numbers 0.02, 0.7, 1.4 and 0.75 look chosen by trial (inferred). `--frames N` shows how well it does on your screen ([[crates/winter-app/src/run.rs#describe]]).

## tests
at: 94-139
sym: #[cfg(test)]
kind: usage
hash: da8536b39da1

Neither clock ever reads the time itself. It's handed in as a `Duration`, so frames that arrive badly can be made up and tested. `frames_are_evened_out_and_keep_to_the_clock` is the one to run after touching [[#pacer]]'s numbers.

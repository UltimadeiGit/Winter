Notes on the script that plays the whole game.

## file
at: file
kind: overview usage
concepts: scripted-play fixed-step
hash: 358fbec2e2dc
up: fed1b044

A recording of one whole game, 20,456 ticks or about 170 seconds, which runs in well under a minute. The test `it_can_be_played_from_beginning_to_end` plays it and expects the seal to be set and at least seven birds ([[src/game.rs#tests]]). The even steps, such as `0.3550 -0.0850` for twenty ticks running, suggest that a program wrote it and not a hand (inferred).

What it paints, by tick of the `press paint` line:

| Tick | Stroke | Way across |
|---|---|---|
| 1432 | bamboo at the first edge | the 5.5 wide gap at x = 14 |
| 3736 | a mountain | up to the ledge at 31.7 |
| 6625, 7059 | a river, then bamboo | the 10 wide gap at 42 |
| 10013 | a moon | the lake at 64, over lotus leaves |
| none | it waits for birds | the gulf at 90 |
| 15919 | `tap paint` sets the seal | |

It ends with "one mountain, one river, two stands of bamboo, one moon, and eight birds came".

**Pitfall:** it only works with seed 1 and today's rules. Any rule that draws a random number earlier than before changes everything that grows after it ([[winter:concept:random]]). If the test fails after you change a rule, look at the pictures before you blame the rule: `cargo run --release -p downstroke -- run demos/downstroke/play.script FOLDER`.

Notes on the script that plays the whole game.

## file
at: file
kind: overview usage pitfall
concepts: scripted-play
hash: 242f15f455fa
up: 12fc8393

Keepsake from the first step to the last, as input: 8,582 ticks, or 71.5 seconds at 120 a second. The test `it_can_be_played_to_the_end` plays it and then checks that you are out and are held by yourself ([[src/game.rs#tests]]). It is the best evidence that a change hasn't broken a puzzle.

The four comments that begin a section are the four puzzles: the rock, the pencil bridge, the press and your twin, and the giant twin on the big plate. After them you carry the globe to the exit and lift yourself out at tick 5,218. Nothing has to be pressed for the next 27 seconds, which are the ending ([[src/game.rs#outwards]]).

Run it from `demos/keepsake` with `cargo run --release -p keepsake -- run play.script SOME_FOLDER`. As it has no `shot` lines it saves no pictures and needs no graphics card. It prints one line saying where things ended up ([[src/game.rs#describe]]).

**Pitfall:** it holds directions for exact numbers of ticks, so it depends on `SPEED`, on where everything stands and on how wide you are. Move a hedge by half a metre and the script may walk into it, miss everything after, and fail the test although the game is fine. The remedy is to write that part of the script again, not to undo the hedge.

To take pictures along the way, copy it and add lines such as `1500 shot bridge.png`. Ticks must never go backwards in a script, so put each one in its place rather than at the end ([[winter:crates/winter-app/src/script.rs]]).

Notes on crease's automatic player, which plays the whole game and writes it down.

## file
at: file
kind: overview
concepts: scripted-play thinking-ahead
hash: c33348c72333
up: c57b3607

Someone who plays the game by its controls, knowing the way. It serves two ends:
- `crease script FILE` gives a script of a whole game, to run or to take pictures from. The one written now is about 1,350 lines;
- the test in [[#tests]] shows that the game can be finished.

It gets its knowledge from the same solver as the hint ([[src/world.rs#solve]]) and acts only through buttons and the stick. **Nothing about the pages is written here.** If a page is changed, it finds the new way by itself.

## act
at: 22-35
sym: /// Does something, then lets
kind: runtime
concepts: scripted-play
hash: cd8d4446b464

The trick of the file: do one thing by running a *tiny script* on the game, and write the same line into the long one, with the time so far. So what is written is exactly what was played.

An instruction applies on the first tick of its little script. `Tick::number` starts again at 0 each time, so this only works for a game that keeps its own clock, as crease does.

## settle
at: 37-45
sym: fn settle
kind: runtime
hash: e7eb297de475
up: c3300c50

Waits for the paper to lie still, as [[src/game.rs#situation]] tells it, looking every 6 ticks. It gives up after 10 seconds, so a fold that never ends is an error and not a test that hangs.

## walk
at: 47-74
sym: fn walk(&mut self
kind: runtime subgoals
concepts: three-positions
hash: a3f6caa96bb5
up: f8a438e4

1. Find the next scrap on the shortest way ([[src/world.rs#reach]] gives the way back from the goal).
2. Push the stick towards its middle, for 3 ticks, and look again.
3. Stop within 0.08 of the middle of the last one.

The stick is worked out as the opposite of what [[src/game.rs#walk]] does with it: page to desk by `frame`. The camera's turn is left out, as this player never looks around. **A script written here fails if the view is turned first.**

## page
at: 85-123
sym: fn page(&mut self
kind: runtime subgoals
concepts: thinking-ahead
hash: 7e1e732480b0
up: 8b91768a

Again and again, up to 40 times:
1. If a whole key can be reached, go and get it. The solver takes for granted that you do ([[src/world.rs#gather]]).
2. Ask the solver, from the situation as it is *now*, and do only its first move. Solving again each time is slower but can't go wrong if something turns out otherwise.
3. If no moves are needed, walk to the seal.

It doesn't look for moths. A played game ends "with 3 of 4 moths": three happen to be made on the shortest way.

Before folding it waits 60 ticks, so the flap is lifted and can be seen.

## play
at: 126-149
sym: /// Plays from the first page
kind: runtime
hash: de86d8f7cfa9
up: 364e8ad7

All pages, then the last four folds, with 340 ticks before each. That is just longer than the longest of them ([[src/game.rs#lasts]]). Then 1,400 ticks to watch it fly.

## tests
at: 151-171
sym: #[cfg(test)]
kind: usage
concepts: scripted-play fixed-step
hash: eda4117e3ea8

- A whole game, played and written, and then **the script played on a new game**, in one go. That the second also reaches the end shows that the game is the same each time it is given the same input.
- Everything can be done with a gamepad.

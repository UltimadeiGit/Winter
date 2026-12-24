Notes on world.rs: the graph that is the island, how it's built, and how time passes in it.

## file
at: file
kind: overview subgoals
concepts: host-graph repeatable-future
hash: c0c6dbc506e3
up: 413a3799

`World` is a graph, the rules for it and an engine to apply them, and nothing about you or about pictures. Two of them exist while the game runs, each on its own thread ([[src/flow.rs#new]]).

In reading order:
1. [[#names]]: class and slot numbers, looked up once.
2. [[#new]] and [[#split]]: the two ways to get a world.
3. [[#act]]: the two ways to change one.
4. [[#sea]], [[#standing]], [[#year]]: small questions about it.
5. [[#lay-out]] and [[#lay-seams]]: from [[island.txt]] to a graph.

What it all *looks* like is worked out elsewhere, from a finished world ([[src/look.rs#file]]).

## constants
at: 7-13
sym: /// Distance between the middles
kind: invariant pitfall
concepts: rates-per-tick
hash: 52f5c567d274
up: 2a2eb702

- `SPACING` is 2.0, and [[src/land.rs#constants]] has half of it as `HALF = 1.0`. Change one and there are gaps between the plots.
- `TICK` is 0.1, and so is `::dt` in [[rules/seasons.grg#begin]]. If they differ, the year and the game's clock drift apart.

**The two files are read at different times.** `RULES` is only a path, and the rules are read each time the program starts. So a change to a rule needs a restart, not a build. `ISLAND` is `include_str!`, so the drawing is built *into* the program. After editing it, build again (`cargo run` does). A program started by its .exe shows the old island.

## names
at: 15-41
sym: /// Where the attributes the program
kind: purpose rationale
concepts: attribute node-class edge-class
hash: 2050a3e05151
up: b36c0478

The numbers behind the names in [[rules/seasons.gm]], looked up once. Asking an edge "are you a rift?" is then a comparison of two numbers.

`gap`, `strain` and `grain` are single slots though there are two classes of seam. An attribute has the same slot in every class that has it ([[winter:crates/winter-graph/src/model.rs#slot]]), so `gap`, looked up on `Rift`, works on `Joined` too.

It's kept in an `Arc`, so both worlds share one.

## names-new
at: 43-96
sym: impl Names {
kind: runtime invariant
hash: 2c037322dc84
up: 2374af66

Every `expect` here is a promise by the rule files. A class renamed there stops the game at its start with "the rules define it".

`edges()` lists all ten edge classes that can occur, by hand. The graph view draws only what is in the list ([[src/web.rs#web-new]]). A new edge class that isn't added is simply not drawn; the test there notices, if such an edge exists by year 0.62.

## reading
at: 98-117
sym: /// Reads a number kept by a node.
kind: usage pitfall
concepts: attribute
hash: 0b44e5fc6e92
up: 4c9bb035

Two ways to read an attribute. `of` looks the name up each time, which is fine for a few plants. `slot` gives the number, for a loop over all 901 plots ([[src/land.rs#new]]).

**`number` gives 0 for anything that isn't a number**, without a word. Ask for a `boolean` and you get 0.

## new
at: 129-147
sym: /// The island as it was made
kind: runtime
concepts: random repeatable-future
hash: cb6fc124ced9
up: 91626cb6

From files to a living world: load and check the rules, make an empty graph, seed its random numbers, lay out the island, apply Begin ([[rules/seasons.grg#begin]]).

The seed is always 7, so every game starts with the same island and the same future. What differs is what you do.

The argument is the *length* of the year in seconds. The time of year is reached by ticking, in [[src/main.rs#begin]].

## split
at: 148-158
sym: /// A copy to look ahead with
kind: usage rationale
concepts: snapshot repeatable-future
hash: abf0e0e5968b
up: f3b4cc2e

A second world that starts out the same and then goes its own way. The graph is a snapshot, which copies pages only when one side writes to them ([[winter:crates/winter-graph/src/graph.rs#snapshot]]). The engine is a new one, because an engine can't be used by two threads at once. Nothing is lost by that: where the last search stopped is kept in the graph, so the snapshot has it ([[winter:concept:match-order]]).

The new engine makes its own search plans. Does that spoil the forecast? Tried: a world was split at years 0.03, 0.3, 0.7 and 1.2, and both were given 1,200 ticks. Light, heat, water, sinking, rifts and roots of every plot were equal to the last bit each time.

## act
at: 160-172
sym: pub fn tick(&mut self)
kind: usage
concepts: rule-parameters player-as-a-node
hash: c1771e516ac7
up: 830bdc19

The only two ways the rules are applied from Rust. `tick` lets a tenth of a second pass ([[rules/seasons.grg#tick]]).

`act` is for the player's rules. It puts the walker in front of the arguments you give, since they all begin with `w:Walker`. So `world.act("PutLamp", &[plot.into()])` applies `PutLamp(w, plot)`. It says whether the rule matched. An `Err` means a real mistake, such as a rule that doesn't exist.

## sea
at: 174-183
sym: pub fn global(&self
kind: runtime rationale
concepts: mirror
hash: 879d528fbeb2

`level` in the graph is right for a full sea and wrong for a puddle: with almost no water it hovers near the lowest ground. To make the mirror come up *from below*, `sea` lowers it by up to 9 metres while it holds less than 45 units. At its fullest it has 450, so this matters only at the start and the end of a winter.

## standing
at: 185-199
sym: pub fn standing(&self)
kind: usage pitfall
concepts: player-as-a-node
hash: bdf10b46c5c9
up: 99765d5b

`standing` follows the walker's `Stands` edge. `leave` deletes it, straight from Rust and not by a rule. It's the one place where the program changes the running world's graph itself.

"Nobody there" is worth having: tests use it to see what the island does alone, and the forecast is run that way ([[src/flow.rs#look-ahead]]). What you carry stays with you.

## year
at: 201-204
sym: /// The time in years
kind: pitfall
concepts: season-by-place
hash: 6727595defdc
up: 4da86f29

The time goes on past 1: 1.5 is halfway between the second summer and the second autumn. Tests wait for `until(&mut alone, 1.1)`, and the title shows its whole part plus one ([[src/game.rs#title]]). For the time of year, take the part after the point.

It's the time at a place with `lag` 0. No plot needs to be there.

## lay-out
at: 207-256
sym: /// Builds the island from its drawing.
kind: runtime subgoals pitfall
concepts: host-graph season-by-place
hash: 0a87d598ec77
up: 6200248d

1. **Skip the comment** at the top of the file, up to the first line that is neither `#` nor empty.
2. **Take each row two bytes at a time**: a digit for the height, then what is there. Anything but a digit is a gap.
3. **Place it.** Odd rows go half a step to the right, and rows are 2 × 0.866 apart. That makes a hex grid with all neighbours 2.0 apart.
4. **Shape it.** A step in height is 0.42, with some noise on top. Heights run from 0.47 to 3.25.
5. **Set its lag** by how far north-east it is, bent by noise, which is why seasons arrive as a wavy front.
6. **Put things on it**: lamp, seed, sundial, player.

**What to watch when editing the drawing** ([[island.txt#file]]): which rows are shifted goes by their number, so adding *one* row at the top shifts all the others the other way. A letter it doesn't know is passed over in silence. With no `P`, starting fails, in [[src/main.rs#begin]].

## lay-seams
at: 258-285
sym: let grain = model.edges
kind: runtime
concepts: edge-class ways-between-plots
hash: 2f1953ba1009
up: e46586b1

Joins each plot to the ones east, south-west and south-east. The other three directions come from the neighbours' turn, so each pair gets one edge. `below = c + r % 2` allows for the shifted rows. 2,578 seams in all.

`grain` is how strong each seam is. `(noise - 0.5).abs()` is close to 0 along winding lines, where the noise crosses a half. Those are the **veins** that cracks follow ([[rules/seasons.grg#tear]]). Strengths run from 0.61 to 2.03, 1.16 on average.

## noise
at: 287-300
sym: /// Smooth noise between 0 and 1.
kind: usage
hash: 6c15832ab25c
up: 00292f55

Random values on whole coordinates, blended smoothly in between. The same place always gives the same number, and nothing is stored. Used for heights, lag, grain, the tint of the ground ([[src/land.rs#corners]]) and the paths of motes ([[src/game.rs#motes]]).

It has nothing to do with `random()` in the rules, whose generator is in the graph.

## tests
at: 302-378
sym: #[cfg(test)]
kind: usage
concepts: closed-water repeatable-future
hash: a3e95bc53fae
up: 6a95a459

Claims from the README and design, tested with no picture and no player:
- **A lamp decides whether a plant lives.** One autumn, two copies, four lamps moved in one of them. It prints "0 live alone, 4 by a lamp". See [[rules/seasons.grg#melt]].
- **Two years go as they do in GrGen**, to the last digit ([[rules/check.grg#file]]).
- **Water is neither made nor lost** in a year.
- **Plants keep their distance**: up to year 0.6, no two stand on neighbouring plots ([[rules/seasons.grg#sprout]]).
- **No plot gets two seeds** when two plants wither in the same tick ([[rules/seasons.grg#wither]]).

Run them with `cargo test --release -p seasons`. All 18 tests of the game took 17 seconds in a release build. Some let whole years of 901 plots go by, which a debug build does far more slowly.

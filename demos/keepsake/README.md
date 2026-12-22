# Keepsake

You live in a snow globe, and that globe stands on your own table. Reach into it, and a
giant hand comes out of your sky. The exit is a long way up. Who could lift you out?

`cargo run --release -p keepsake` plays it, in about five minutes. It is drawn as a
risograph print: four inks, each with its own halftone and grain, none quite in place.

| | Keyboard and mouse | Gamepad (PlayStation / Xbox) |
|---|---|---|
| Walk, or move your hand | W A S D | left stick |
| Look around | mouse | right stick |
| Take, put, pull | E, Space or left click | cross / A |
| Reach into a globe | Q or right click | square / X |
| Go into a globe | F | triangle / Y |
| Take your arm out | Q or Backspace | circle / B |
| Start again | R | options / menu |

- **What you take out of a globe is nine times smaller, and what you put in is nine times
  larger.** The world in the globe is the one you are in, so either happens to you, too.
- **The press copies a globe.** From then on the two worlds go their own ways, and you
  can carry things from one to the other.
- **Nothing is ever too large to move.** What you cannot lift here you can lift in the
  globe.

`--chapter N` begins further on, from 1 to 5. `keepsake run play.script FOLDER` plays
all of it by itself (from this folder), as the tests do.

## What the engine does

- **Each world is a graph, and a globe refers to one.** The outermost graph is a shelf
  with one `Glass` for each world, which holds that world as an attribute. A globe has
  the number of its glass. So a world can stand inside itself: it is one graph, and there
  is nothing to keep in step.
- **You are always in a graph that some globe shows.** Going in is `here.place = g.inside`.
  Taking and putting are rules that work on two graphs at once, which may be the same.
- **The press is one word**, `copy(g.inside)`. The globes in a print still have the old
  numbers, so they show the first world. That is how you get home: further in.
- **The end is an edge.** You always have what you hold on a `Holds` edge. When you pick
  yourself up, it goes from you to you.
- **No picture is shown inside another.** The world in each globe is drawn again from its
  graph, three globes down and two worlds up, as some 3,000 to 5,500 instances. What
  happens in one is there in all of them in the same frame.

The rules are in `rules/keepsake.grg`, and the inks in `src/riso.wgsl`, which the game
gives to the engine as its finish.

# Bylaw

A woodcut whose laws can be picked up and changed. `cargo run --release -p bylaw` plays
it, and `bylaw help` lists the controls. It takes a few minutes.

You stand in a picture that is held together by five laws. Each is carved in a block, as
two things side by side and what they become: *tree beside nothing becomes tree beside
tree*. Whatever the blocks say happens, everywhere, for as long as they say it. Between
you and the edge of the picture are a wood, a river, a fire and a wall.

| | Keyboard and mouse | Gamepad (PlayStation / Xbox) |
|---|---|---|
| Walk, look | W A S D, mouse | sticks |
| Read a law; take a picture, and let it change places with another | Space or left click | cross / A |
| Turn a law around, so that it runs backwards | Q | triangle / Y |
| Carry a law, set it down | E | square / X |
| Cut the law you changed | E | square / X |
| Leave it as it was | F or right click | circle / B |
| Undo, as often as you like | Z or Backspace | L1 / left bumper |
| Start again | R | options / menu |

- **While a law is open you see a proof**, in blue: what would happen, played out from now.
  Nothing has happened until you cut it.
- **Pictures are never made or lost.** Laws that are near each other, or in your hands, can
  trade them.
- **A law that is carried sleeps.** Set down, it spreads out again from where it stands.
- There is more than one law that lets you out. Some of the wrong ones are worth seeing.

## What the engine does here
- **The laws are GrGen rules.** `src/law.rs` writes one as text from the pictures on its
  block, and the engine compiles it with `rules/bylaw.grg` while the game runs. That
  usually takes less than a millisecond. The middle of the rule is shown above the block.
- **The laws are in the graph that they change.** Blocks, pictures, plots and you are all
  nodes, so a snapshot holds the world together with its laws. A proof is such a snapshot,
  with the changed law let loose in it. So is each step of undoing.
- **No set of laws can hang or flood the world.** A law gives plots another class, and never
  adds or deletes any. A plot that has changed is left alone until the next step, so every
  step ends. A test runs all 2,401 laws that can be written, each next to one that never
  rests.
- Laws never change the plot that you or a block stand on.
- `engine.record` tells which law was obeyed, which is why its block jumps.

## How it is printed
`src/print.wgsl` is the finish. Every tone is made of cuts that taper at both ends, and run
along what they are on: down the crowns of trees, across stones, away from the sun. Red
and blue are plates of their own, which never quite line up with the black. Even the
letters are shapes in the world, cut by the same shader.

## Tests
`whole.script` plays the game to its end by the real controls. If the world changes, write
it again with `cargo test --release -p bylaw -- --ignored write_it_down`.

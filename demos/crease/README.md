# Crease

The world is a sheet of paper on a desk, and you are a paper figure on it. Fold the
sheet along its creases, so that places far apart touch, and walk from one to the
other, on either side of the paper. There is a red crane to wake on each of four pages.
The last folds are for the whole sheet. It should take three to eight minutes.

`cargo run --release -p crease` plays it, and `crease help` lists the controls.

| | Gamepad (PlayStation / Xbox) | Keyboard and mouse |
|---|---|---|
| Walk, look around | sticks | W A S D, mouse |
| Fold | cross / A | Space or left click |
| Unfold the last fold | circle / B | Q or right click |
| Choose another crease | R1, L1 / RB, LB | E, F |
| Ask what to do | triangle / Y | H |
| Start the page again | options / menu | R |

- The far side of the crease folds over to yours. A side cannot land on you.
- If you stand on a flap when it unfolds, you stay where you are, and the rest of the
  world turns over under you. That is how to get to the back.
- Two printed halves of a picture that touch become the real thing: a bridge, a key, a
  moth. The moths are extra. There is one on each page.

## What the engine does in it
- `rules/crease.gm` and `rules/crease.grg` are the whole of what paper can do. The
  sheet is a graph of scraps, and lies on a graph of places. A fold is a rewrite that
  moves scraps to the places across the crease. What touches, what meets and where you can
  walk are other rules that match on the result, so nothing about any page is written out.
- To unfold is to go back to where the fold began, by the same rules. A fold that would
  drop you in the water is tried on a snapshot of the graph first.
- The hint is a search through folds nobody has made, on snapshots, on another thread.
- The GPU moves the paper: `src/sheet.rs` gives each point a path for the next moment, and
  the points follow it until the next one.
- `src/crane.rs` folds the sheet you walked on, footprints and all, into a crane. The
  first two folds are exact: a test checks that no paper stretches.
- `src/surface.wgsl` is the paper, its prints and the light of the lamp
  (`Settings::surface`), and `src/finish.wgsl` the shade between sheets
  (`Settings::finish`).

`crease script FILE` writes a script of someone playing the whole game, and
`crease run FILE FOLDER` plays one. The tests do both.

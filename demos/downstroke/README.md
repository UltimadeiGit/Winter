# Downstroke

A handscroll that is painted by walking along it. The brush gives only the first line
of each thing. Let go, and it grows by itself into bamboo, a mountain, a river or a moon.
Bridges, birds and ink come of what you painted, and at the end the whole scroll is
rolled out for you to see. `cargo run --release -p downstroke` plays it. It takes a
few minutes.

## How to play

Walk to the pavilion at the far end. The journey goes to the left, as handscrolls are read
from right to left. Where the ground stops, paint a way on.

| Stroke | What grows |
| --- | --- |
| upward | bamboo. It bows over a gap and becomes a bridge |
| tall and jagged | a mountain, with pines, mist and a path over it |
| a low wave | a river. It runs downhill, and bamboo that drinks from it grows longer |
| a closed circle | the moon if it is in the sky, a stone if it is on the ground |

| | Gamepad (PlayStation / Xbox) | Keyboard and mouse |
| --- | --- | --- |
| Walk, or choose at a fork | left stick | WASD or arrows |
| Move the brush | right stick | mouse |
| Paint, let go to plant | hold R2 / RT, R1 or cross / A | left button or Space |
| Wash a stroke away | square / X | right button or Q |
| A new scroll | hold options / menu | hold R |

The pool in the corner is your ink. It fills again by itself up to a point. Washing a
stroke away gives most of its ink back, and so does the dew that hangs from what you grew.
While you still hold the brush down, a faint picture shows what the stroke would become.

## What the engine does in it

- **A stroke is the start symbol of a graph grammar.** `rules/downstroke.grg` is all that
  happens in the world: how culms follow culms, how a ridge splits into folds, where
  water runs, which birds come and where they settle.
- **Everything is one graph**, so what you paint later finds what you painted before.
  No code says "a river helps a bridge". One rule lets roots by water drink, another lets
  bamboo that drank grow on, and a third joins its tip to the ground it lands on.
- **The path is part of the graph too.** The traveller walks along `Way` edges. A bridge is
  one because a rule added such an edge, and not because of its shape.
- **It looks ahead.** The faint picture is a copy of the whole world in which your stroke has
  already grown for eight seconds, made in the background as you draw.
- **The ink is a finish of its own** (`src/finish.wgsl`) over washes: paint that darkens
  what is behind it, in the order it was laid down. It creeps into the paper, pools at its
  edges and breaks up where the brush is dry.

The seal reads 山水, "mountains and water", which is the word for landscape painting.

## Checking it

`play.script` plays it from beginning to end, and one of the tests uses it.
`downstroke run demos/downstroke/play.script FOLDER` saves pictures along the way, and
`downstroke after SCRIPT` lets you play on from where a script ends.

Notes on crease's finish: the last touch on every pixel.

## file
at: file
kind: overview
concepts: finish-shader
hash: 0e0b2da69657
up: 99bf2e88

The second half of the look. [[src/surface.wgsl]] has coloured and lit every surface. This goes over the finished picture and adds what needs a pixel's *neighbours*: shade where sheets lie close, light on cut edges, darker corners and grain. It takes the place of the engine's ink lines ([[winter:crates/winter-render/src/ink.wgsl#file]]).

`params.tune` is how the game talks to it, and only the order tells what is what. It must be the order in [[src/game.rs#view]]:

| | |
|---|---|
| `tune[0].x` | half the height of the view, at distance 1 |
| `tune[0].y` | how far to fade to black: 1 at the start, gone after 0.8 s |
| `tune[0].z` | how deep the shade is. Always 1 |
| `tune[1]`, `[2]`, `[3]` | the camera's right, up and back |

## spot
at: 5-10
sym: fn spot
kind: runtime
hash: 769ac5e5978d

From a pixel back to a point in space, as seen from the camera: x right, y up, and forwards is negative z. The depth map holds near / distance, so dividing once gives the distance. Where there is nothing, the depth is 0, and `max` puts it very far away. [[#shade]] compares such points.

## finish
at: 12-63
sym: fn finish(pixel: vec2i)
kind: runtime subgoals pitfall
concepts: surface-numbers
hash: 5225c45d11a3
up: a01645d0

1. The middle of the pixel's four samples: smooth edges.
2. For all but the background and the words: [[#shade|shade]], then edges.
3. An edge is where a neighbour is a step *behind* this surface. It gets a warm, light line, as cut paper has. Not on the desk.
4. Darker towards the corners of the picture.
5. A soft limit for bright colours, grain, and the fade from black.

**Pitfall:** `6u` and `3u` are `LABEL` and `DESK`, as bare numbers. The names are in [[src/surface.wgsl#kinds]], which is another shader and can't be seen from here.

Shade and edges use the one sample at the pixel's middle, not all four, which would cost four times as much.

## shade
at: 30-46
sym: let spin = random
kind: runtime rationale
hash: ac6d64d3b76c

How closed in is this point? 16 points around it are turned back into places in space. Each that rises above this surface takes some light away, less the further off it is.

There are two rings: 8 points within 0.16 of a square, for one sheet on another (layers are only 0.04 apart), and 8 within 0.75, for trees and people. One size couldn't do both.

This is what makes the edge of a flap visible at all, as layers are so thin. The shade is brown because light between sheets of paper has been through paper.

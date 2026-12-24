Notes on finish.wgsl: what the paper makes of the ink.

## file
at: file
kind: overview subgoals
concepts: finish-shader layers-of-ink
hash: 4d850079d8a6

The last step of each picture, in place of the engine's ink lines ([[winter:concept:finish-shader]]). By now all strokes lie on the picture as flat, soft-edged colour ([[src/brush.rs#file]]). For each pixel this shader:
1. finds out where on the scroll it is, and on what: [[#where]], [[#kinds]];
2. makes the paper: [[#paper]];
3. lets ink creep, pool and gather in it: [[#creep]], [[#edges]], [[#pigment]].

`color_at`, `id_at`, `smooth_noise` and `params` aren't defined here. They are the engine's, from the file this is put into ([[winter:crates/winter-render/src/ink.wgsl#file]]).

## ink-at
at: 6-8
sym: fn ink_at
kind: rationale
hash: 62ba3faed9b0

Turns a colour into an amount of ink, by `-log`, and [[#pigment]] turns it back by `exp(-ink)`. Light that passes through ink loses a *share* each time, so two layers multiply. As logarithms they add up, and "a bit more ink" is a plain sum. White is 0. `0.006` keeps black from being infinite.

There is one amount for each colour channel, which is how the red seal stays red.

## where
at: 14-22
sym: fn finish
kind: runtime invariant
hash: 4d909b080f21
up: bdf96da5

`at` is the pixel's place in the world, so the grain of the paper stays with the paper as the view moves. It is worked out from `tune[0]`, which [[src/game.rs#view]] fills in: the middle of the view, and how much of the world is in it from top to bottom.

`scale`, how much of the world one pixel is, is worked out here and not in the game. Only here the size of the real picture is known (`size`), and a window can have any size. If `scale` were off, the grain would slide against the ink while you walk.

`plain` averages four samples, which fits the engine's usual `supersample` of 2.

## kinds
at: 24-40
sym: if kind != 1u
kind: invariant
hash: f232a5665d99
up: 4ae8443f

`kind` is the `surface` number of what's here, written in [[src/game.rs#scroll]] as a bare number: 1 paper, 2 silk and its gold trim, 3 the rollers, 4 the table. Only paper goes on past this block. A wash doesn't change the number, so ink on paper is still "paper".

## paper
at: 42-49
sym: // The paper: long fibres
kind: runtime
hash: c53a3470e0ec

Fibres are noise stretched 14 times along x and bent by slower noise. `near` fades fibres, grain and specks when the view draws back, as at the end when the whole scroll is seen. Detail finer than a pixel would flicker.

## creep
at: 51-56
sym: // Ink creeps a little way out
kind: runtime
hash: 21d98866f44c

The pixel doesn't look at itself but at a place a little to the side, up to about 0.065 of the world away, in a direction that varies over the paper. Straight edges become ragged that way, with no change to the triangles.

If that place isn't on paper any more the pixel is plain paper, so the silk doesn't bleed in.

## edges
at: 57-69
sym: var around = vec3f(0.0)
kind: runtime
hash: 79266623717f

Compares the ink here with the average of eight places round about, up to 0.085 of the world away. More here than around means an edge, and it gets darker, as real ink does where it dries last. Less here means it's just outside, and it gets a faint halo where the fibres allow.

`smoothstep(0.02, 0.25, here)` leaves the thinnest washes without a dark edge.

## pigment
at: 70-75
sym: // Pigment gathers
kind: runtime
hash: 347321f5adb4

Thin ink shows the grain and strong ink covers it: `thin` is 1 for no ink and falls quickly. The last line lays the ink over the paper ([[#ink-at]]).

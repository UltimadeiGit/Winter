# Leadlight

You are a bird of glass in a church window, and night has got into it. Give each
dark shape the colour it waits for, and light comes back through it. Light a
whole part of the window and the iron bar above it gives way: first the sea, then
the hills, then the sky. After that you paint the rose as you like, and last of
all you are the piece that is missing in the middle.

    cargo run --release -p leadlight

## How to play

You are made of the glass you are in. You can fly through glass of your own
colour and through finished glass. Lead keeps you out of everything else.

| | Gamepad | Keyboard and mouse |
|---|---|---|
| Fly | left stick | WASD |
| Melt the lead ahead of you: two panes become one, and their colours mix | cross | space or left button |
| Crack your pane, and the ones the crack runs on into | square | E or right button |
| Let your pane fall out, and be clear | triangle | Q or middle button |
| See the whole window | L1 or L2 | Tab |
| Start again | options | R |

Red and yellow make orange, yellow and blue make green, red and blue make violet.
All three together would let no light through, so they do not mix. A crack takes a
mixture apart: step to the side you want while it is still hot. While a shape is
dark, night seeps out of it into the glass around. Fly into that to burn it off.

You cannot lose, and nothing you do can spoil the window. What you have cracked,
melted and painted stays in the picture at the end.

## What the engine does in it

- **The window is a graph.** Corners, sides, chips and panes are nodes, and there
  is no other copy of the shape of the window. See `rules/leadlight.gm`.
- **Everything that happens to it is a rule**, in `rules/leadlight.grg`. A crack
  cuts sides and chips in two and finds its own way into the next pane, because
  the next pane is only an edge away. Melting turns lead into a drip, then into
  nothing. Light, night and the bars spread from pane to pane the same way. The
  last light starts from the heart and cuts nearly every pane in the window again.
- **Only what changed is drawn anew.** The graph says what has changed since the
  last frame, and `src/glaze.rs` patches just those sides of the mesh.
- **One mesh is both window and light.** The coloured light on the floor is the
  window again, laid down flat, so it follows every crack.
- **The look is the game's own finish**, `src/finish.wgsl`: thick glass with
  streaks and bubbles, glow, beams through the dust, and the stone of the church.

## Trying it without playing

    cargo run --release -p leadlight -- run demos/leadlight/play.script FOLDER

plays `play.script` from start to finish. It was written by the test `record`, in
which the game plays itself. Run that again after changing the window or the
rules:

    cargo test --release -p leadlight record -- --ignored --nocapture

`--frames N` opens the window for N frames and closes it.

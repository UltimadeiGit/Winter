# Selvedge

A short game in a knitted world. `cargo run --release -p selvedge` plays it, and
`selvedge help` lists the controls. It takes a few minutes.

You are a shorn sheep, and the land is wool. Pull a loose end and the land runs,
stitch by stitch, and winds itself around you. Knit it in again at an edge, and new
land grows there. What you knit decides what it does:

| Pattern | What it does |
|---|---|
| Plain | A short bridge |
| Rib | Climbs a cliff |
| Lace | Lets light through, so flowers grow and hold it up |
| Cable | Reaches far, and takes more yarn |

Yarn is never made or lost, so every bridge leaves a hole somewhere. A bridge can be
pulled back in again. A moth eats at the edges until you baa at it. Three buttons
are off the path. The last loose end holds everything.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk | WASD | Left stick |
| Look | Mouse | Right stick |
| Pull | Q or left click | Square or L2 |
| Knit | E or right click | Triangle or R2 |
| Change pattern | Tab, Shift | R1, L1 or the d-pad |
| Hop | Space | Cross |
| Baa | F | Circle |
| Start again | Backspace | Options |

- `rules/selvedge.gm` and `rules/selvedge.grg` are how wool behaves. Each of the
  33798 stitches is a node, and holds on to the one it was knitted after and the one
  below it. `Pull` can only take a stitch that nothing hangs from.
- `src/world.rs` runs the rules, and keeps where each stitch is drawn.
- `src/wool.wgsl` is the game's own finish: fibres, fuzz, and light from a window.
- `play.script` plays the whole game by its real controls. The tests run it.
- `selvedge --at X` starts further east, and `selvedge --end` shows the last pull.

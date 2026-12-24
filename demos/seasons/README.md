# Seasons

A small island whose year is simulated by graph rewriting. `cargo run --release -p
seasons` plays it, and `seasons help` lists the controls and options.

- `rules/seasons.gm` says what the world is made of, and `rules/seasons.grg` how it
  works. Both are ordinary GrGen files, read when the demo starts.
- `island.txt` is the premade part: a drawing of the island, to be edited by hand.
- `tuning.toml` is how the player moves. Changes apply when saved.

The graph view (G, or the view button) shows the world as it really is: every
node and edge, where the thing it stands for would be. You can still walk around and
do everything in it. `seasons help` says what the colours mean.

## What happens, and why
| Season | What it does | Because |
|---|---|---|
| Spring | Plants leave the ground, with earth to stand on | Bulbs swell until they lift more than the plant weighs |
| Summer | Two far places become one | Lamps stand on ground that is hot enough at both |
| Autumn | The ground comes apart | Dry seams strain until they break, and cracks spread from their ends |
| Winter | Liquid rises, and shows half a year from now | The water that left the ground comes back down |

Every place keeps its own time of year, so the seasons cross the island as fronts,
and two are always mixed. No rule asks which season it is; each depends on how much
of one there is, and on light, heat and water.

The world knows about the player only as a node. A lamp lights, warms and in winter
melts, so where it stands decides which plants live, where the ground stays wet and
which places fold together. Plants hold the ground around them together and shade
what is below. Seeds grow where they are planted. Standing on the ground in autumn
strains it.

## How it runs
The present ticks ten times a second on one thread. On another, a copy of the world
runs half a year ahead and keeps in step. When the player changes something, it
starts over from the new present, and the mirror ripples until it has caught up.
What the mirror shows is therefore a real forecast: `the_forecast_comes_true` tests
that it matches what then happens, exactly, if nobody interferes.

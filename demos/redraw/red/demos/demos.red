Demos: ways to see redraw's world and rules at work. Each is launched from a tooltip or the RED panel.

## stepper
kind: demo
concepts: rule pattern all-bracket double-buffer
about: [[rules/redraw.grg#file]]
up: da1e31ca

**The graph stepper.** The real world graph, built by [[src/world.rs#new]] and drawn as hexagons coloured by medium. You drive it with the real rules from [[rules/redraw.grg]]:
- **click a plot** to `Cast` on it;
- **Tick** runs one rule tick (Spread, then Dry);
- **Matches** lists every match of `Spread` *before* anything is applied, and outlines them: arrows from `a` to `b`;
- **Undo** goes back one step, using a graph snapshot ([[winter:concept:snapshot]]);
- hover a plot to see its attributes (`medium`, `wet`, `soon`).

It runs [[red/demos/stepper.rs#file|a small program]] that links the game's own `world.rs`. What you see is the game's world, not a re-creation of it. In a sandbox ([[activity:modify-reach]]), it runs your edited rules instead.

### config
```json
{
  "runner": "graph-stepper",
  "command": ["cargo", "run", "--quiet", "-p", "redraw", "--bin", "redraw-stepper"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/fresh.js", "run", "--quiet", "--bin", "redraw-stepper"],
  "layout": { "class": "Plot", "x": "x", "y": "z" },
  "color": { "attr": "medium", "values": { "1": "#1f9e6f", "2": "#86b83c", "3": "#d8d2c2" }, "names": { "1": "ASCII", "2": "pixels", "3": "pencil" } },
  "mark": { "attr": "wet", "label": "wet" },
  "attached": { "edge": "On", "colors": { "Wall": "#8b5a3c", "Water": "#2f6fd0", "Tree": "#1d5a2a", "Star": "#f5b821" } },
  "click": { "label": "Cast here", "run": "apply Cast n{node}" },
  "buttons": [
    { "label": "Tick", "run": "apply Tick" },
    { "label": "Tick ×9", "run": "apply Tick", "repeat": 9 },
    { "label": "Matches of Spread", "run": "find Spread a b", "arrows": ["a", "b"] },
    { "label": "Undo", "run": "undo" }
  ]
}
```

## lake-script
kind: demo
concepts: fixed-step media-laws
about: [[src/game.rs#tests]]
up: 84914a48

**Crossing the lake.** Plays a script of input through the real game, with no window, and shows the pictures it takes. You start outside the pixel region facing its star, cast twice (pixels → ASCII → pencil), and walk across water that is now only drawn.

This is the positive half of the test `the_lake_can_be_crossed_only_once_drawn` ([[src/game.rs#tests]]), with screenshots added. Try editing the script: remove the second `tap cast` and watch yourself sink ([[src/world.rs#cell-floor]]).

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "redraw", "--bin", "redraw", "--", "run", "{script}", "{out}", "--at", "7.13,-3.71,-62.54"],
  "cwd": "../.."
}
```

### script
```
0    tap cast
10   shot 1-cast-once.png
150  tap cast
240  shot 2-cast-twice.png
300  axis move 0 1
380  shot 3-onto-the-lake.png
500  shot 4-walking-on-water.png
640  shot 5-the-star.png
641  end
```

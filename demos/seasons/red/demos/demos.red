Demos: the island at work. Each plays a script through the real game with no window, and shows the pictures it took. The first part of a run is silent: the game lets the year go by until the time asked for.

## a-year-from-one-spot
kind: demo
concepts: season-by-place player-as-a-node
about: [[rules/seasons.grg#file]]
up: 29ed12f2

**From spring to winter without taking a step.** You stand by the sundial while time is hurried along, from year 0.25 to 0.81.

What to look for:
1. *Spring*: plants hang in the air on their clods, each with a line to its plot.
2. *Summer*: one plant still hangs over the hill, with a corner of another at the right edge. Most of the others have withered in the air, new ones stand on the ground, and two ways through are open by the lamps.
3. *Autumn begins*: a crack, right under your feet. The rest of the ground in the picture is whole. It was the first on the whole island. By now there are others in the far south-west, where autumn comes early. That's [[rules/seasons.grg#tire]]: standing strains it.
4. The same moment as a **graph**. Seams that strain turn from blue to orange. The red ones have broken, and the white ones broke just now ([[src/web.rs#file]]).
5. *Coming apart*: a chasm has opened round the plot you stand on, and there are seeds where plants withered. Soon that plot sinks, and you go down with it.
6. *The mirror rises* out of the chasms, which are everywhere by now. You are waist-deep in it. Look closely at what it reflects.

Try `tap lamp` near a lamp early on, or walk away from the spot before autumn: does it still crack first there?

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "seasons", "--", "run", "{script}", "{out}", "--year", "0.25", "--size", "960x540"],
  "cwd": "../.."
}
```

### script
```
0    press hurry
180  shot 1-spring.png
720  shot 2-summer.png
1300 shot 3-autumn-begins.png
1301 tap graph
1330 shot 4-seams-straining.png
1331 tap graph
1450 shot 5-coming-apart.png
2000 shot 6-the-mirror-rises.png
2001 end
```

## through-a-fold
kind: demo
concepts: fold
about: [[src/game.rs#travel]]
up: 847c86bc

**Walking 18 metres in one step.** It is late summer (year 0.43), and you walk into the way through beside a lamp.

What to look for:
1. *Before*: the disc shows ground that lies elsewhere, and the sky above it.
2. *At the way in*: a ring round the foot of the lamp says you could take it.
3. *Beyond*: you have gone through and the camera hasn't. It looks at you *through* the window: the ground under you is 18 metres from the ground round the lamp ([[src/game.rs#view]]).
4. The same moment as a **graph**. The thick gold line at the lamp is the `Fold` edge ([[rules/seasons.grg#gather]]). The white one ties you to your plot, on the other side.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "seasons", "--", "run", "{script}", "{out}", "--year", "0.43", "--at", "1.22,-2.12,46.99", "--size", "960x540"],
  "cwd": "../.."
}
```

### script
```
20   shot 1-before.png
30   axis move 0 1
95   shot 2-at-the-way-in.png
170  shot 3-beyond.png
171  axis move 0 0
172  tap graph
200  shot 4-the-graph.png
201  end
```

## into-the-mirror
kind: demo
concepts: mirror repeatable-future
about: [[src/game.rs#sinking]]
up: 35be0423

**Standing still on the future.** Winter, year 0.95, on the frozen-looking sea south of the island. You do nothing at all.

What to look for:
1. The island is grey and broken. Its reflection has plants in it, some of them floating: that's year 1.45. You aren't reflected.
2. You sink slowly.
3. After 3.6 seconds it lets go of you, and you're gone.
4. You fall out of the sky.
5. You land by the south shore, on the mirror once more.

Add `0 axis move 0 -1` as the first line of the script. You then walk backwards, out to sea, and it bears you for as long as you keep going.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "seasons", "--", "run", "{script}", "{out}", "--year", "0.95", "--at", "0,34,0", "--size", "960x540"],
  "cwd": "../.."
}
```

### script
```
20   shot 1-half-a-year-ahead.png
300  shot 2-sinking.png
470  shot 3-let-go.png
640  shot 4-out-of-the-sky.png
900  shot 5-back-on-land.png
901  end
```

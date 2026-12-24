Demos: two short scenes, painted by scripts in the real game.

## drinking-bridge
kind: demo
concepts: stroke-as-seed foresight ways scripted-play
about: [[rules/downstroke.grg#drink]]
up: 8ba7dad0

**Bamboo that drinks.** You stand at the second gap, 10 wide, which bamboo alone can't cross. The script paints a low wave for a river, then bamboo by the edge.

What to look for in the pictures:
1. **A wave.** The word "river" by the brush, and faintly what it would become: water under the grass that falls over the edge.
2. **What it would become.** The bamboo isn't planted yet. The faint bridge over the gap is a copy of the world, eight seconds on ([[concept:foresight]]). Compare it with picture 5: the real one comes down in a slightly different place.
3. **It drinks.** The river has run to the edge and falls. The bamboo grows, taller than the paper.
4. **It bows**. The dark dot behind its foot is young bamboo coming up, which is full-grown in picture 5.
5. **It has landed** and has sunk into an arch. The advice at the bottom is already about the *next* obstacle, though nobody has moved ([[concept:furthest-ahead]]).
6. **Crossing**, with a crane that has come for the bamboo.

Try: take out the line `410 press paint`. The brush still moves as before but paints no river, and the bamboo falls short: it hangs in the gap, and the traveller stays at the edge.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "downstroke", "--", "run", "{script}", "{out}", "--at", "42"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/in-sandbox.js", "run", "{script}", "{out}", "--at", "42"]
}
```

### script
```
# a low wave for water, back from the edge
400 motion brush 12.5 3.4
410 press paint
416 motion brush -0.5 0.04
422 motion brush -0.5 -0.2
428 motion brush -0.5 0.04
434 motion brush -0.5 -0.2
440 motion brush -0.5 0.04
446 motion brush -0.5 -0.2
452 motion brush -0.5 0.04
458 motion brush -0.5 -0.2
464 motion brush -0.5 0.04
470 shot 1-a-wave.png
471 release paint
# bamboo by the edge
490 motion brush -1 -0.7
500 press paint
506 motion brush 0 0.5
512 motion brush 0 0.5
518 motion brush 0 0.5
524 motion brush 0 0.5
530 motion brush 0 0.5
536 motion brush 0 0.5
542 motion brush 0 0.5
548 motion brush 0 0.5
554 motion brush 0 0.5
580 shot 2-what-it-would-become.png
581 release paint
760 shot 3-it-drinks.png
1040 shot 4-it-bows.png
1840 shot 5-it-has-landed.png
1841 axis walk -1 0
2100 shot 6-crossing.png
2101 end
```

## moonlit-lake
kind: demo
concepts: ways one-coin layers-of-ink
about: [[rules/downstroke.grg#open]]
up: 6319cb8b

**What moonlight does to a lake.** The script closes a circle in the sky and waits.

What to look for:
1. **A circle.** It's called "moon" because it is high enough above the ground. Lower down it would be a stone ([[src/gesture.rs#read-round]]).
2. **The moon** is bare paper in a shaded sky ([[src/draw.rs#moon]]).
3. **The leaves open**, about six seconds later and all ten in the same tick ([[concept:one-coin]]).
4. **A way over.** The leaves are out, and some have flowers. The reflection lies under the moon.
5. **Crossing**, at the height of the leaves.

Try: in the first line change `0 3.1` to `0 -1`, so the circle is closed lower down. It becomes a stone in the lake, and one stone is no way across.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "downstroke", "--", "run", "{script}", "{out}", "--at", "64"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/in-sandbox.js", "run", "{script}", "{out}", "--at", "64"]
}
```

### script
```
400 motion brush 0 3.1
410 press paint
414 motion brush -0.52 0.1
418 motion brush -0.45 0.29
422 motion brush -0.3 0.43
426 motion brush -0.13 0.51
430 motion brush 0.08 0.53
434 motion brush 0.26 0.46
438 motion brush 0.42 0.32
442 motion brush 0.51 0.15
446 motion brush 0.53 -0.05
450 motion brush 0.47 -0.24
454 motion brush 0.34 -0.4
458 motion brush 0.18 -0.5
462 motion brush -0.03 -0.53
466 motion brush -0.22 -0.48
470 motion brush -0.39 -0.37
474 motion brush -0.49 -0.2
480 shot 1-a-circle.png
481 release paint
640 shot 2-the-moon.png
1250 shot 3-leaves-open.png
1440 shot 4-a-way-over.png
1441 axis walk -1 0
1740 shot 5-crossing.png
1741 end
```

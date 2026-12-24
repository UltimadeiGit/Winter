Demos: Leadlight played by scripts, with pictures. Each is launched from a tooltip or the RED panel.

## first-light
kind: demo
concepts: colour-bits spark-wave crack-line winter:scripted-play
about: [[rules/leadlight.grg#catch]]
up: a4ee1ca8

**The first 200 ticks of a game**: blue into the whale, blue and yellow into green, green into the weed, and one crack.

What to look for:
1. `1-night`: you are the small blue bird over the whale's tail. Each figure is dark but for one bright piece, which shows what it waits for. The window lies on the floor a second time, as light.
2. `2-whale`: light has got a few panes into the whale's tail. The panes with a spark on them are white. The first cuts glow orange.
3. `3-green`: 2 ticks after a melt. You are green, with drops of hot lead beside you. In the whale, the wave has left everything behind it cut in pieces.
4. `4-crack`: one tick after the crack. A glowing line goes down through the glass, with yellow on its left. You are blue, having been on the right of it, and the text tells you to pick a side.
5. `5-runs-on`: the crack has run up through the blue as well. It bends a little at each lead.

Things to try in the script:
- move `3-green` from 138 to 136, the tick of the melt. You are green already;
- take out `160 tap crack`, and the glass stays whole and you stay green;
- add shots at 48, 60, 72 and 84, to see one step of the wave each time.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "leadlight", "--", "run", "{script}", "{out}"],
  "cwd": "../.."
}
```

### script
```
0 axis move -0.92 -0.40
4 axis move -0.92 -0.40
8 axis move -0.92 -0.40
12 axis move -0.92 -0.40
16 axis move -0.92 -0.40
20 axis move -0.91 -0.40
24 axis move -0.91 -0.41
28 axis move -0.97 0.23
30 shot 1-night.png
32 axis move -0.79 0.62
36 axis move -0.18 0.98
40 axis move 0.76 0.40
44 axis move 0.90 -0.43
48 axis move 0.87 -0.49
52 axis move 0.84 -0.54
56 axis move 0.81 -0.58
60 axis move 0.77 -0.63
64 axis move 0.96 -0.27
68 axis move 0.98 -0.22
70 shot 2-whale.png
72 axis move 0.99 -0.16
76 axis move 0.64 -0.77
80 axis move 0.55 -0.84
84 axis move 0.39 -0.92
88 axis move 0.33 -0.94
92 axis move 0.27 -0.96
96 axis move 0.20 -0.98
100 axis move -0.81 0.58
104 axis move 0.22 -0.98
108 axis move 0.24 -0.97
112 axis move 0.27 -0.96
116 axis move 0.51 -0.86
120 axis move 0.54 -0.84
124 axis move 0.58 -0.81
128 axis move 0.62 -0.78
132 axis move 0.41 -0.91
136 axis move 0.40 -0.92
136 tap melt
138 shot 3-green.png
140 axis move 0.75 0.66
144 axis move 0.20 0.98
148 axis move -0.09 1.00
152 axis move -0.32 0.95
156 axis move -0.56 0.83
160 axis move 0.00 0.00
160 tap crack
161 shot 4-crack.png
162 axis move 0.99 0.14
176 axis move -0.08 1.00
176 shot 5-runs-on.png
180 axis move -0.83 0.56
184 axis move -0.09 1.00
188 axis move -0.12 0.99
192 axis move -0.14 0.99
196 axis move -0.05 0.62
200 axis move 0.99 0.12
201 end
```

## whole-game
kind: demo
concepts: tiers light-on-screen winter:scripted-play
about: [[rules/leadlight.grg#crown]]
up: 9c119708

**The recorded game, from the first dark figure to the last light.** You write only when to take pictures. [[red/demos/whole-game.js#file|A small program]] puts them into [[play.script]] and plays that with the real game.

What to look for:
1. `1-the-sea`: you are violet, about to crack your glass for the red in it. Whale and weed are lit and cut small, and the coral is dark but for its jewel. The glass above the iron is dull: it's `Shut`.
2. `2-the-iron-gives-way`: a third of a second after the coral. The iron between sea and hills glows from side to side, and above it most glass has its full colour, with a front of white panes moving on. Round the bird are cracks through violet, with red on one side and blue on the other.
3. `4-into-the-rose`: the bars round the rose glow. Pale violet pieces are falling in front of the window: the pane that was let go for the moon.
4. `6-the-last-light` and `7-further`: a ring of white panes goes outwards from the heart. Behind it the glass of the background is cut into rays ([[rules/leadlight.grg#fade]]). One second lies between the two.
5. `8-whole`: daylight. Follow a colour from the window down its beam to the floor ([[concept:light-on-screen]]).

Useful ticks for shots of your own are in the table in [[play.script]].

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["node", "demos/leadlight/red/demos/whole-game.js", "{script}", "{out}"],
  "cwd": "../.."
}
```

### script
```
400  shot 1-the-sea.png
500  shot 2-the-iron-gives-way.png
1500 shot 3-the-hills.png
2350 shot 4-into-the-rose.png
3840 shot 5-one-piece-missing.png
3960 shot 6-the-last-light.png
4080 shot 7-further.png
5245 shot 8-whole.png
5246 end
```

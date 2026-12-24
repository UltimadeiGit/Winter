Demos: three plays of bylaw by script, with no window. Each runs the real game and shows the pictures it takes.

## thinning
kind: demo
concepts: law-as-rule proof scripted-play
about: [[rules/bylaw.grg#turn]]
up: 16a2a703

**Turning the first law.** You start in a full wood. The law beside you is turned round, looked at as a proof, and cut. It takes four seconds of game time.

What to look for:
- **2 and 3**: blue means that nothing has happened yet ([[concept:proof]]). The strip over the pictures is the middle of the rule that was just written and compiled ([[src/law.rs#motto]]).
- **4**, a quarter of a second after cutting: the wood is still nearly whole. A changed law starts with a reach of 0 ([[concept:reach]]).
- **5**: the wood is thinned, but not gone. No tree has another beside it. Why that is where it stops is [[activity:predict-turned]].

Try: add `tap undo` before the last picture. Or put `tap leave` in place of `tap carry`, and see that a proof leaves no trace.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "bylaw", "--", "run", "{script}", "{out}"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/fresh.js", "run", "--release", "--quiet", "--", "run", "{script}", "{out}"]
}
```

### script
```
0    axis move 0 0
30   shot 1-the-wood.png
60   tap turn
75   shot 2-turning.png
260  shot 3-proof.png
300  tap carry
330  shot 4-cut.png
480  shot 5-thinned.png
481  end
```

## wrong-order
kind: demo
concepts: laws-in-the-graph proof reach
about: [[src/world.rs#laws]]
up: e92c3566

**Everything burns.** The wood is thinned and the river taken away. Then you go back and turn the first law round again, so that trees grow. Before you run it, do [[activity:predict-burn]].

What to look for:
- **4 and 5** are the proof. It shows the whole disaster beforehand, as it runs the real rules on a copy.
- **6 to 9** are the same events for real, a little slower: a step every 0.175 s, against 0.1 s in the proof ([[src/game.rs#constants]]).
- **7 to 9**: nobody told trees about fire. Two laws that know nothing of each other do this together. Trees grow over empty ground until they touch the fire, and fire takes any tree beside it. The river was all that kept the two apart.
- **9**: the caption speaks of the fire, since no wood is left ([[src/game.rs#story]]). You and the blocks are unharmed, each on your own plot ([[concept:protected-ground]]).

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "bylaw", "--", "run", "{script}", "{out}"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/fresh.js", "run", "--release", "--quiet", "--", "run", "{script}", "{out}"]
}
```

### script
```
0 axis move 0 0
60 tap turn
96 axis move 0 0
156 tap carry
192 axis move 0 0
380 shot 1-thinned.png
392 axis move -1.000 -0.000
422 axis move -1.000 -0.000
431 axis move -0.494 0.869
461 axis move -0.495 0.869
470 axis move -0.500 0.866
500 axis move -0.500 0.866
509 axis move -0.500 0.866
539 axis move -0.500 0.866
547 axis move -0.500 0.866
577 axis move -0.500 0.866
586 axis move 0.506 0.863
616 axis move 0.505 0.863
625 axis move 0 0
649 tap pick
685 tap right
721 tap pick
757 tap right
793 tap pick
829 tap carry
865 axis move 0 0
960 shot 2-river-gone.png
965 axis move 1.000 -0.010
995 axis move 1.000 -0.009
1004 axis move 0.490 -0.872
1034 axis move 0.491 -0.871
1043 axis move 0.500 -0.866
1073 axis move 0.501 -0.866
1082 axis move 0.500 -0.866
1112 axis move 0.500 -0.866
1120 axis move 0 0
1144 axis move 0 0
1170 shot 3-back-at-the-first-law.png
1184 tap turn
1220 axis move 0 0
1500 shot 4-proof-regrown.png
1700 shot 5-proof-burning.png
1820 tap carry
1856 axis move 0 0
1900 shot 6-cut.png
2250 shot 7-fire-arrives.png
2380 shot 8-spreading.png
2740 shot 9-all-of-it.png
2756 end
```

## whole-game
kind: demo
concepts: pictures-kept proof printing
about: [[whole.script#file]]
up: 724134f3

**The whole game, to the end.** One way to solve it, so don't look if you want to play it first. The input is [[whole.script]] with pictures added. If that script is ever written again, this copy must be too.

What to look for:
- **04**: a trade that goes wrong. The river's NOTHING has gone to the fire's law, and the proof shows fire spreading over empty ground. Turning the law round puts it right (**05**).
- **06 and 07**: a law about you clears the stones beside you as you walk.
- **08**: two laws open at once. The one in your hands is asleep, but it can trade ([[concept:pictures-kept]]).
- **10 and 11**: the camera rises, the uncut wood outside is cleared away, and the picture lies on its side as a finished print ([[src/game.rs#camera]]).

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "bylaw", "--", "run", "{script}", "{out}"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/fresh.js", "run", "--release", "--quiet", "--", "run", "{script}", "{out}"]
}
```

### script
```
0 axis move 0 0
180 tap turn
216 axis move 0 0
400 shot 01-wood-proof.png
456 tap carry
492 axis move 0 0
852 axis move -1.000 -0.000
882 axis move -1.000 -0.000
891 axis move -0.494 0.869
921 axis move -0.495 0.869
930 axis move -0.500 0.866
960 axis move -0.500 0.866
969 axis move -0.500 0.866
999 axis move -0.500 0.866
1007 axis move -0.500 0.866
1037 axis move -0.500 0.866
1046 axis move 0.506 0.863
1076 axis move 0.505 0.863
1085 axis move 0 0
1109 tap pick
1145 tap right
1181 tap pick
1217 tap right
1253 tap pick
1289 axis move 0 0
1500 shot 02-river-proof.png
1529 tap carry
1565 axis move 0 0
1925 tap carry
1961 axis move -0.508 0.861
1991 axis move -0.509 0.861
2000 axis move 0.510 0.860
2030 axis move 0.508 0.861
2039 axis move -0.510 0.860
2069 axis move -0.511 0.859
2078 axis move 0.510 0.860
2108 axis move 0.512 0.859
2117 axis move 0.500 0.866
2147 axis move 0.499 0.867
2156 axis move 0.500 0.866
2186 axis move 0.500 0.866
2194 axis move 0.500 0.866
2200 shot 03-carrying.png
2224 axis move 0.500 0.866
2233 axis move 0.500 0.866
2263 axis move 0.500 0.866
2272 axis move 0.500 0.866
2302 axis move 0.500 0.866
2311 axis move 0.500 0.866
2341 axis move 0.500 0.866
2349 axis move 0 0
2373 tap pick
2409 tap left
2445 tap left
2481 tap pick
2517 tap left
2553 tap left
2589 tap left
2625 tap left
2661 tap left
2697 tap pick
2733 axis move 0 0
2800 shot 04-a-bad-trade.png
2973 tap turn
3009 axis move 0 0
3200 shot 05-fire-proof.png
3249 tap carry
3285 tap carry
3321 axis move 0 0
3681 axis move -0.505 0.863
3711 axis move -0.507 0.862
3720 axis move -0.500 0.866
3750 axis move -0.499 0.866
3759 axis move 0.514 0.858
3789 axis move 0.514 0.858
3798 axis move -0.513 0.859
3828 axis move -0.512 0.859
3837 axis move 0.512 0.859
3867 axis move 0.510 0.860
3876 axis move -0.511 0.859
3906 axis move -0.511 0.859
3915 axis move -0.500 0.866
3945 axis move -0.499 0.866
3954 axis move -0.500 0.866
3984 axis move -0.500 0.866
3992 axis move -0.500 0.866
4022 axis move -0.500 0.866
4031 axis move 0 0
4055 tap pick
4091 tap right
4127 tap pick
4163 tap right
4199 tap pick
4235 axis move 0 0
4400 shot 06-a-law-about-you.png
4475 tap carry
4511 axis move 0.508 0.861
4541 axis move 0.508 0.862
4550 axis move -0.510 0.860
4580 axis move -0.507 0.862
4589 axis move -0.500 0.866
4619 axis move -0.500 0.866
4628 axis move -0.500 0.866
4658 axis move -0.500 0.866
4666 axis move -0.500 0.866
4696 axis move -0.500 0.866
4705 axis move -0.500 0.866
4735 axis move -0.500 0.866
4744 axis move -0.500 0.866
4774 axis move -0.500 0.866
4783 axis move 0 0
4800 shot 07-through-the-wall.png
4807 axis move -0.481 -0.877
4837 axis move -0.483 -0.876
4847 axis move 0.515 -0.857
4877 axis move 0.516 -0.856
4886 axis move 0.500 -0.866
4916 axis move 0.499 -0.867
4925 axis move 0.500 -0.866
4955 axis move 0.500 -0.866
4963 axis move 0.500 -0.866
4993 axis move 0.500 -0.866
5002 axis move 0 0
5026 tap carry
5062 axis move -0.500 0.866
5092 axis move -0.500 0.866
5102 axis move -0.500 0.866
5132 axis move -0.500 0.866
5140 axis move 0.500 0.866
5170 axis move 0.502 0.865
5179 axis move 0.500 0.866
5209 axis move 0.500 0.866
5218 axis move 0.500 0.866
5248 axis move 0.500 0.866
5257 axis move 0.500 0.866
5287 axis move 0.500 0.866
5295 axis move 0.500 0.866
5325 axis move 0.500 0.866
5334 axis move 0 0
5358 tap pick
5394 tap right
5430 tap right
5466 tap right
5502 tap pick
5538 tap right
5574 tap right
5610 tap right
5646 tap right
5682 tap pick
5718 axis move 0 0
5800 shot 08-edge-proof.png
5958 tap carry
5994 axis move 0 0
6354 axis move -0.509 0.861
6384 axis move -0.509 0.861
6393 axis move -0.500 0.866
6423 axis move -0.500 0.866
6432 axis move -0.500 0.866
6462 axis move -0.500 0.866
6470 axis move 0.502 0.865
6500 axis move 0.502 0.865
6509 axis move -0.507 0.862
6539 axis move -0.505 0.863
6548 axis move 0 0
6572 axis move 0 1
6600 shot 09-out.png
6662 axis move 0 0
7000 shot 10-rising.png
7800 shot 11-the-print.png
7862 end
```

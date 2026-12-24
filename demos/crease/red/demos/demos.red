Demos: the real game, played by scripts, with pictures. Each is launched from a tooltip or the RED panel, and opens no window. In a sandbox they run your changed copy.

## first-page
kind: demo
concepts: fold-as-rewrite scripted-play
about: [[rules/crease.grg#fold]]
up: 7e57f875

**Page 1, start to end.** A river, no bridge, and a crane on the other side. The script folds the far end over once and walks round.

What to look for in the six pictures:
1. The arrow shows which side would fold and where to. You are at the front, so it's the far end.
2. Halfway over. Trees and houses have lain down.
3. The back of the paper covers the river: a way across. **Look at where the moth's wing was**: its other half was on the back of the far end, they met, and a moth is flying.
4. and 5. You walk over the back. Your footprints are printed on it. The pale blue lines are the creases of the big crane at the end.
6. You stepped on the seal, and the crane is awake.

**Try:** take out the line with `tap fold` and run it again. You walk along the river and can't get over it. Or add `600 tap unfold` before the line at 680: you're on the flap then, so the whole page turns over, and you have the crane's side below you.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "crease", "--", "run", "{script}", "{out}", "--page", "1"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/sandbox.js", "run", "{script}", "{out}", "--page", "1"]
}
```

### script
```
130  shot 1-the-far-side-waits.png
140  tap fold
215  shot 2-coming-over.png
300  shot 3-a-way-across.png
310  axis move 0 1
450  axis move 1 0
570  shot 4-on-the-back-of-the-paper.png
680  axis move 0 -1
800  shot 5-at-the-seal.png
840  axis move 0 0
900  shot 6-awake.png
901  end
```

## the-back
kind: demo
concepts: turned-over fold-in-time
about: [[rules/crease.grg#unfold]]
up: 7f4bdf19

**Page 2: riding a flap.** The crane is on the back of the paper. You step well away from the crease, fold a corner over, walk onto it and unfold.

1. You're in the near right corner. From where the page begins, neither crease could be folded ([[activity:predict-on-you]]).
2. You stand on the flap, on the back of the paper.
3. and 4. The unfolding. **You and the flap stay still, and all the rest swings round below you.** In the graph it's the flap that moved ([[activity:predict-ride]]).
5. The whole back. The crane is there, near left, with water in between.

**Try:** leave out the walk (the lines at ticks 500 and 660), so that you're still beside the flap when you unfold. Then the flap goes back and the page doesn't turn.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "crease", "--", "run", "{script}", "{out}", "--page", "2"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/sandbox.js", "run", "{script}", "{out}", "--page", "2"]
}
```

### script
```
120  axis move 0.53 -0.85
278  axis move 0 0
330  shot 1-stand-clear.png
335  tap fold
500  axis move -0.38 0.92
660  axis move 0 0
690  shot 2-on-the-flap.png
700  tap unfold
790  shot 3-the-world-turns.png
850  shot 4-still-turning.png
960  shot 5-the-back.png
961  end
```

## last-folds
kind: demo
concepts: crane-from-a-square moving-paper
about: [[src/crane.rs#file]]
up: e04e7b7e

**From four pages to a crane.** The end of the game, on paper nobody has walked on. Each `tap fold` starts the next fold.

1. The four pages as one sheet. All that was printed on them has come along, each shape on top of the one before ([[src/crane.rs#ink-height]]).
2. Collapsing: the sheet stands on its corners.
3. The petal fold: long and thin.
4. The neck and tail go up.
5. The wings come down.
6. and 7. It flies, with the small ones following.

You ride on the middle of the sheet all the time, which ends as the crane's back. To see any part in more detail, add more `shot` lines. The folds take 1.8 to 2.6 seconds, 216 to 312 ticks.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "crease", "--", "run", "{script}", "{out}", "--whole", "0"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/sandbox.js", "run", "{script}", "{out}", "--whole", "0"]
}
```

### script
```
200  shot 1-four-pages.png
210  tap fold
380  shot 2-corners-in.png
530  tap fold
690  shot 3-long-and-thin.png
850  tap fold
1000 shot 4-neck.png
1130 tap fold
1350 shot 5-wings.png
1700 shot 6-flying.png
2400 shot 7-the-end.png
2401 end
```

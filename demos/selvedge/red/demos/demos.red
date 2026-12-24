Demos: the real game, played by scripts without a window, with the pictures they take. Each can be started from a tooltip or the RED panel, and the script can be edited first.

## first-bridge
kind: demo
concepts: winding loose-end yarn-conserved
about: [[rules/selvedge.grg#pull]]
up: d3a871ac

**A tree becomes a bridge, and a fleece again.** The first puzzle, in eleven seconds of play. Watch the counter in the corner and the *colours*:

1. **1-pull**: the hat is coming off its needle from the top. The counter says 34, and the fleece is green and white, like the top of the hat.
2. **2-wound**: all 167 stitches. The fleece is red outside, for the red brim came off last.
3. **3-bridge**: the counter says 104, so the bridge took 63: nine rows of seven. It begins **red** and turns green, as the ball is used from the outside in.
4. **4-back**: on the next island, with the bridge being pulled back over your shoulder: 148.
5. **5-again**: 167 once more, and the fleece is just as red as in the second picture.

**Try:** take out the lines `1121 press pull` and `1281 release pull`. The bridge stays, and 104 is all you have. Or press too early: move `697  press knit` up to `560`, before you get to the edge. You are told to go to one, and holding the button on doesn't help. It has to be pressed anew.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "selvedge", "--", "run", "{script}", "{out}"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/sandbox.js", "run", "{script}", "{out}"]
}
```

### script
```
60   axis move 1 0.25
165  axis move 0 0
193  press pull
260  shot 1-pull.png
400  shot 2-wound.png
493  release pull
499  axis move 1 -0.1
689  axis move 0 0
697  press knit
917  release knit
920  shot 3-bridge.png
923  axis move 1 0
1113 axis move 0 0
1121 press pull
1200 shot 4-back.png
1281 release pull
1290 shot 5-again.png
1291 end
```

## lace-and-flowers
kind: demo
concepts: reach joined
about: [[rules/selvedge.grg#bloom]]
up: afc12503

**Lace over a gap six times too wide for it.** You start at the flowers with everything west of there in your ball. The sheep walks on slowly as it knits.

- **1-held**: a dozen or so flowers have shot up through the lace and open. Each holds a row, so the lace behind the sheep is held up, and the count begins again from there. The flowers further on, in the sea, are still low.
- **2-across**: on the next island. 307 stitches are left of 403, so 24 rows of lace took 96.

**Now see plain fail.** Change the script so that it begins with these lines, in place of the first one:

```
0    tap back
1    tap back
1    axis move 1 0
```

Two steps back from lace is plain. No flower grows, the bridge sags and stops after 12 rows, and the sheep stands at its end over the sea with 319 stitches and nowhere to go. The words for that are in [[src/game.rs#too-far]].

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "selvedge", "--", "run", "{script}", "{out}", "--at", "45"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/sandbox.js", "run", "{script}", "{out}", "--at", "45"]
}
```

### script
```
0    axis move 1 0
90   axis move 0.6 0
90   press knit
250  shot 1-held.png
450  shot 2-across.png
700  end
```

## last-pull
kind: demo
concepts: yarn-conserved winding owed-stitches
about: [[src/game.rs#end]]
up: 9bff4670

**The end of the game: everything unravels, and is knitted into one blanket.** `--end` plays it by itself. It gives the end away, so finish the game first if you care about that.

1. **1-sill**: the camera draws back. All of the world lies on a window sill, and its thread runs to the sheep.
2. **2-half**: the west has gone, sky and sea with it. The fleece dwarfs the sheep's head.
3. **3-first-rows**: nothing is left but a ball. The first rows of the blanket lie behind it, in the dyes the picture wants, which is not the order they were wound in ([[src/game.rs#knit-whole]]).
4. **4-bands**: firs, hearts, sheep, diamonds and stars, the patterns from the islands' sides ([[src/land.rs#blanket]]).
5. **5-blanket**: 131 rows of 258, and not a stitch over. The upper part is stripes, of whatever was left.

Notice how fast it goes: 33,798 stitches off and on again, each by a rule of its own.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "selvedge", "--", "run", "{script}", "{out}", "--end"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/sandbox.js", "run", "{script}", "{out}", "--end"]
}
```

### script
```
200  shot 1-sill.png
900  shot 2-half.png
1800 shot 3-first-rows.png
2600 shot 4-bands.png
3700 shot 5-blanket.png
3701 end
```
